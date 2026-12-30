use crate::collections::{Reading, reading};
use crate::go;
use crate::lower::changes::Moment;
use crate::lower::statements::Destination;
use crate::lower::{Lifted, Lowering, converted, ty};
use crate::names::{HelperName, LocalName, Package};
use crate::primitive::{Counting, Cut, Integer, Limit, Sign};
use crate::program::{
    Adapter, AdapterWith, Counted, Expr, Kind, Listed, Local, LocalId, LoopForm, LoopId, Parts,
    Statement, Type, Usage,
};

pub(super) struct Enclosing {
    label: String,
    used_label: Option<LocalName>,
    destination: Destination,
}

struct CountedBody {
    name: LocalName,
    started: Moment,
    is_read: bool,
    is_changed: bool,
    discard: Option<go::Statement>,
    body: Vec<go::Statement>,
}

struct Steps<'e> {
    of: Integer,
    ends: [&'e Expr<Type>; 2],
    limit: Limit,
    step: &'e Expr<Type>,
    size: StepSize,
}

#[derive(Clone, Copy)]
enum StepSize {
    Literal(LastStep),
    MayBeZero,
}

#[derive(Clone, Copy)]
enum LastStep {
    Fits,
    MayOverflow,
}

pub(super) enum Innermost {
    Loop,
    Switch,
}

pub(super) fn may_reach_surrogates(start: &go::Expr, end: &go::Expr) -> bool {
    let starts_after = matches!(start, go::Expr::Character('\u{e000}'..));
    let ends_before = matches!(end, go::Expr::Character(..'\u{e000}'));
    !starts_after && !ends_before
}

fn literal(value: &Expr<Type>) -> Option<i128> {
    let Kind::Integer {
        sign, magnitude, ..
    } = value.kind
    else {
        return None;
    };
    let magnitude = i128::try_from(magnitude).ok()?;
    Some(match sign {
        Sign::Positive => magnitude,
        Sign::Negative => -magnitude,
    })
}

fn index_in_rust(name: LocalName, counter: &LocalName) -> go::Statement {
    let ty = go::Type::Integer(Integer::Usize);
    let init = go::Expr::Call {
        callee: go::Callee::Conversion(ty.clone()),
        arguments: vec![go::Expr::Local(counter.clone())],
    };
    go::Statement::Var { name, ty, init }
}

fn largest(of: Integer) -> Option<i128> {
    of.largest_on_every_platform().try_into().ok()
}

fn steps(iterator: &Expr<Type>) -> Option<Steps<'_>> {
    let Kind::Adapted {
        iterator,
        adapter: Adapter::With(AdapterWith::StepBy, step),
    } = &iterator.kind
    else {
        return None;
    };
    let Kind::Counted {
        of: Counted::Integers(of),
        cut: Cut::Between([start, end], limit),
    } = &iterator.kind
    else {
        return None;
    };
    let left_out = match limit {
        Limit::Excluded => 1,
        Limit::Included => 0,
    };
    let largest_end = match &end.kind {
        Kind::Read {
            method: Reading::Alone(reading::Alone::Len),
            ..
        } => largest(Integer::Isize),
        _ => literal(end),
    };
    let by = literal(step).filter(|by| *by > 0 && Some(*by) <= largest(*of));
    let after_last = by.zip(largest_end).map(|(by, end)| end - left_out + by);
    let has_distances = !of.is_signed() || literal(start) >= Some(0);
    let size = match (by, after_last) {
        (Some(_), Some(after)) if Some(after) <= largest(*of) => StepSize::Literal(LastStep::Fits),
        (Some(_), _) if has_distances => StepSize::Literal(LastStep::MayOverflow),
        (None, _) if *of == Integer::Usize => StepSize::MayBeZero,
        _ => return None,
    };
    Some(Steps {
        of: *of,
        ends: [start, end],
        limit: *limit,
        step,
        size,
    })
}

impl Lowering<'_, '_> {
    pub(super) fn looping(
        &mut self,
        label: Option<&String>,
        form: &LoopForm<Type>,
        body: &[Statement<Type>],
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let enclosing = Enclosing {
            label: label.cloned().unwrap_or_else(|| "loop".to_string()),
            used_label: None,
            destination: destination.clone(),
        };
        match form {
            LoopForm::Endless => {
                let (label, body) = self.turns(enclosing, |lowering| lowering.statements(body));
                let clause = go::Clause::Endless;
                vec![go::Statement::For {
                    label,
                    clause,
                    body,
                }]
            }
            LoopForm::While(conditions) => {
                let (label, (clause, body)) =
                    self.turns(enclosing, |lowering| lowering.while_all(conditions, body));
                vec![go::Statement::For {
                    label,
                    clause,
                    body,
                }]
            }
            LoopForm::Each { parts, items } => {
                let Lifted {
                    before,
                    value: items,
                } = self.value(items);
                let (label, ([key, value], body)) =
                    self.turns(enclosing, |lowering| match *parts {
                        Parts::Listed(listed) => lowering.listed(listed, body),
                        Parts::Entry { key, value } => lowering.each([key, value], body),
                        Parts::Member(member) => {
                            let ([member], body) = lowering.each([member], body);
                            ([member, None], body)
                        }
                    });
                let shows_order = match parts {
                    Parts::Listed(_) => false,
                    Parts::Entry { .. } | Parts::Member(_) => key.is_some() || value.is_some(),
                };
                let items = match shows_order {
                    true => self.helped(HelperName::InOrder, None, vec![items]),
                    false => items,
                };
                let clause = go::Clause::Each { key, value, items };
                let turns = go::Statement::For {
                    label,
                    clause,
                    body,
                };
                before.into_iter().chain([turns]).collect()
            }
            LoopForm::Backward { parts, items } => {
                let Lifted { before, value } = self.value(items);
                let items = self.backward(value);
                let (label, ([key, value], body)) =
                    self.turns(enclosing, |lowering| lowering.listed(*parts, body));
                let clause = go::Clause::Each { key, value, items };
                let turns = go::Statement::For {
                    label,
                    clause,
                    body,
                };
                before.into_iter().chain([turns]).collect()
            }
            LoopForm::Lent {
                counting,
                parts,
                items,
            } => self.lent_in_turn(enclosing, (*counting, *parts, items), body),
            LoopForm::Values { variable, iterator } if let Some(steps) = steps(iterator) => {
                let [start, end] = steps.ends;
                let (before, mut values) = self.operands([start, end, steps.step]);
                let step = values.remove(2);
                let ends = [values.remove(0), values.remove(0)];
                let (label, (clause, body)) = self.turns(enclosing, |lowering| {
                    lowering.stepped(*variable, &steps, (ends, step), body)
                });
                let turns = go::Statement::For {
                    label,
                    clause,
                    body,
                };
                before.into_iter().chain([turns]).collect()
            }
            LoopForm::Values { variable, iterator } => {
                let Lifted { before, value } = self.value(iterator);
                let over = self.helped(HelperName::ValuesOf, None, vec![value]);
                let (label, ([variable], body)) =
                    self.turns(enclosing, |lowering| lowering.each([*variable], body));
                let clause = go::Clause::Range { variable, over };
                let turns = go::Statement::For {
                    label,
                    clause,
                    body,
                };
                before.into_iter().chain([turns]).collect()
            }
            LoopForm::For {
                variable,
                counting,
                start,
                limit,
                end,
            } => {
                let (before, [first, last]) = self.pair(start, end);
                let ty = &start.ty;
                let (label, (clause, body)) = self.turns(enclosing, |lowering| {
                    lowering.counted(*variable, ty, *counting, (first, *limit, last), body)
                });
                let turns = go::Statement::For {
                    label,
                    clause,
                    body,
                };
                before.into_iter().chain([turns]).collect()
            }
        }
    }

    fn lent_in_turn(
        &mut self,
        enclosing: Enclosing,
        (counting, parts, items): (Counting, Listed, &Expr<Type>),
        body: &[Statement<Type>],
    ) -> Vec<go::Statement> {
        let (Lifted { before, value }, _) = self.with_after(|lowering| lowering.value(items));
        let saved = |lowering: &mut Self, value| {
            let before = Vec::new();
            let (name, before) = lowering.stored("items", &items.ty, Lifted { before, value });
            (go::Expr::Local(name), before)
        };
        let (value, stored) = match value.is_path() {
            true => (value, Vec::new()),
            false => saved(self, value),
        };
        let started = self.changes.now();
        let (index, element) = match parts {
            Listed::Element(element) => (None, element),
            Listed::Indexed { index, element } => (index, element),
        };
        let of_element = element.map(|local| ty(self.support.named, &self.locals[local.0].ty));
        let (label, (counter, [index, element], body)) = self.turns(enclosing, |lowering| {
            let (names, body) = lowering.each([index, element], body);
            (lowering.scope.introduce("index"), names, body)
        });
        let (value, replaced) = match self.changes.reach_names(started, &value) {
            true => saved(self, value),
            false => (value, Vec::new()),
        };
        let index = index.map(|name| index_in_rust(name, &counter));
        let element = element.zip(of_element).map(|(name, ty)| {
            let element = go::Expr::Index {
                receiver: Box::new(value.clone()),
                index: Box::new(go::Expr::Local(counter.clone())),
            };
            let init = element.address();
            go::Statement::Var { name, ty, init }
        });
        let key = (index.is_some() || element.is_some()).then_some(counter);
        let items = match counting {
            Counting::Up => value,
            Counting::Down => self.backward(value),
        };
        let turns = go::Statement::For {
            label,
            clause: go::Clause::Each {
                key,
                value: None,
                items,
            },
            body: index.into_iter().chain(element).chain(body).collect(),
        };
        let before = before.into_iter().chain(stored).chain(replaced);
        before.chain([turns]).collect()
    }

    fn backward(&mut self, items: go::Expr) -> go::Expr {
        self.support.packages.insert(Package::Slices);
        go::Expr::Call {
            callee: go::Callee::Backward,
            arguments: vec![items],
        }
    }

    fn listed(
        &mut self,
        listed: Listed,
        body: &[Statement<Type>],
    ) -> ([Option<LocalName>; 2], Vec<go::Statement>) {
        match listed {
            Listed::Element(element) => self.each([None, element], body),
            Listed::Indexed { index, element } => self.indexed([index, element], body),
        }
    }

    fn each<const N: usize>(
        &mut self,
        parts: [Option<LocalId>; N],
        body: &[Statement<Type>],
    ) -> ([Option<LocalName>; N], Vec<go::Statement>) {
        let locals = self.locals;
        let variables = parts.map(|part| {
            part.map(|local| {
                let Local { name, usage, .. } = &locals[local.0];
                let name = self.scope.introduce(name);
                self.named(local, name.clone());
                (name, *usage)
            })
        });
        let inside = self.scope.enter();
        let body = self.statements(body);
        self.scope.leave(inside);
        let discards = variables.iter().flatten().filter_map(|(name, usage)| {
            let variable = go::Expr::Local(name.clone());
            (*usage == Usage::OnlyChanged).then_some(go::Statement::Discard(variable))
        });
        let body = discards.chain(body).collect();
        let variables = variables.map(|variable| {
            let used = variable.filter(|(_, usage)| *usage != Usage::NeverRead);
            used.map(|(name, _)| name)
        });
        (variables, body)
    }

    fn indexed(
        &mut self,
        parts: [Option<LocalId>; 2],
        body: &[Statement<Type>],
    ) -> ([Option<LocalName>; 2], Vec<go::Statement>) {
        let ([index, element], body) = self.each(parts, body);
        let Some(name) = index else {
            return ([None, element], body);
        };
        let counter = self.scope.introduce("index");
        let index = index_in_rust(name, &counter);
        let body = std::iter::once(index).chain(body).collect();
        ([Some(counter), element], body)
    }

    fn turns<T>(
        &mut self,
        enclosing: Enclosing,
        build: impl FnOnce(&mut Self) -> T,
    ) -> (Option<LocalName>, T) {
        let outside = self.scope.enter();
        let innermost = std::mem::replace(&mut self.innermost, Innermost::Loop);
        let depth = self.loops.len();
        self.loops.push(enclosing);
        let turns = build(self);
        let label = self.loops[depth].used_label.take();
        self.loops.truncate(depth);
        self.innermost = innermost;
        self.scope.leave(outside);
        (label, turns)
    }

    fn counted(
        &mut self,
        variable: Option<LocalId>,
        counted: &Type,
        counting: Counting,
        (start, limit, end): (go::Expr, Limit, go::Expr),
        body: &[Statement<Type>],
    ) -> (go::Clause, Vec<go::Statement>) {
        let CountedBody {
            name,
            started,
            is_read,
            is_changed,
            discard,
            body,
        } = self.counted_body(variable, body);
        let ty = ty(self.support.named, counted);
        let from_zero = matches!(start.number(), Some((_, 0)));
        if let (Counting::Up, Limit::Excluded, true) = (counting, limit, from_zero) {
            let clause = go::Clause::Range {
                variable: (is_read || is_changed).then_some(name),
                over: converted(end, ty),
            };
            return (clause, discard.into_iter().chain(body).collect());
        }

        let (counter, copied) = self.counter(name, is_changed, &ty);
        let only_characters = (*counted == Type::Char && may_reach_surrogates(&start, &end))
            .then(|| self.without_surrogates(&counter));
        let (start, end, saved) = match counting {
            Counting::Up => (start, end, "end"),
            Counting::Down => (end, start, "start"),
        };
        let limit = match (limit, end.number(), counted) {
            (Limit::Excluded, ..) => go::CountLimit::Excluded,
            (Limit::Included, _, Type::Char) => go::CountLimit::Included,
            (Limit::Included, Some((sign, magnitude)), Type::Integer(integer))
                if integer.goes_on_after(sign, magnitude, counting) =>
            {
                go::CountLimit::Included
            }
            (Limit::Included, ..) => go::CountLimit::IncludedExtreme {
                more: self.scope.introduce("more"),
            },
        };
        let end = self.count_end(started, saved, end);
        let clause = go::Clause::Count {
            counting,
            counter,
            start: converted(start, ty),
            end,
            limit,
        };
        let before = only_characters.into_iter().chain(copied).chain(discard);
        (clause, before.chain(body).collect())
    }

    fn stepped(
        &mut self,
        variable: Option<LocalId>,
        steps: &Steps<'_>,
        ([start, end], step): ([go::Expr; 2], go::Expr),
        body: &[Statement<Type>],
    ) -> (go::Clause, Vec<go::Statement>) {
        let CountedBody {
            name,
            started,
            is_changed,
            discard,
            body,
            ..
        } = self.counted_body(variable, body);
        let ty = go::Type::Integer(steps.of);
        let (counter, copied) = self.counter(name, is_changed, &ty);
        let end = self.count_end(started, "end", end);
        let step = match steps.size {
            StepSize::Literal(_) => go::CountOperand::InPlace(step),
            StepSize::MayBeZero => {
                let step = self.helped(HelperName::StepOf, None, vec![step]);
                go::CountOperand::Saved(self.scope.introduce("step"), step)
            }
        };
        let limit = match (steps.limit, steps.size) {
            (Limit::Excluded, StepSize::Literal(LastStep::Fits)) => go::StepLimit::Excluded,
            (Limit::Included, StepSize::Literal(LastStep::Fits)) => go::StepLimit::Included,
            (Limit::Excluded, StepSize::Literal(LastStep::MayOverflow) | StepSize::MayBeZero) => {
                go::StepLimit::ExcludedExtreme
            }
            (Limit::Included, StepSize::Literal(LastStep::MayOverflow) | StepSize::MayBeZero) => {
                go::StepLimit::IncludedExtreme {
                    more: self.scope.introduce("more"),
                }
            }
        };
        let clause = go::Clause::Steps(Box::new(go::Steps {
            counter,
            start: converted(start, ty),
            end,
            step,
            limit,
        }));
        let before = copied.into_iter().chain(discard);
        (clause, before.chain(body).collect())
    }

    fn counted_body(&mut self, variable: Option<LocalId>, body: &[Statement<Type>]) -> CountedBody {
        let locals = self.locals;
        let source = variable.map(|local| &locals[local.0]);
        let name = source.map_or("i", |Local { name, .. }| name);
        let name = self.scope.introduce(name);
        if let Some(local) = variable {
            self.named(local, name.clone());
        }
        let started = self.changes.now();
        let inside = self.scope.enter();
        let body = self.statements(body);
        self.scope.leave(inside);
        let is_read = source.is_some_and(|Local { usage, .. }| *usage == Usage::Read);
        let is_changed = self
            .changes
            .reach(&self.scope, started, &go::Expr::Local(name.clone()));
        let discard =
            (is_changed && !is_read).then(|| go::Statement::Discard(go::Expr::Local(name.clone())));
        CountedBody {
            name,
            started,
            is_read,
            is_changed,
            discard,
            body,
        }
    }

    fn counter(
        &mut self,
        name: LocalName,
        is_changed: bool,
        ty: &go::Type,
    ) -> (LocalName, Option<go::Statement>) {
        match is_changed {
            false => (name, None),
            true => {
                let counter = self.scope.introduce("next");
                let init = go::Expr::Local(counter.clone());
                let ty = ty.clone();
                (counter, Some(go::Statement::Var { name, ty, init }))
            }
        }
    }

    fn count_end(&mut self, started: Moment, name: &str, end: go::Expr) -> go::CountOperand {
        match end.is_path() && !self.changes.reach(&self.scope, started, &end) {
            true => go::CountOperand::InPlace(end),
            false => go::CountOperand::Saved(self.scope.introduce(name), end),
        }
    }

    fn without_surrogates(&mut self, counter: &LocalName) -> go::Statement {
        let counter = go::Expr::Local(counter.clone());
        go::Statement::If(Box::new(go::If {
            condition: self.unicode(go::UnicodeFunction::IsSurrogate, counter),
            then: vec![go::Statement::Continue(None)],
            otherwise: go::Else::Nothing,
        }))
    }

    pub(super) fn switching<T>(&mut self, build: impl FnOnce(&mut Self) -> T) -> T {
        let innermost = std::mem::replace(&mut self.innermost, Innermost::Switch);
        let switch = build(self);
        self.innermost = innermost;
        switch
    }

    pub(super) fn left(
        &mut self,
        target: LoopId,
        value: Option<&Expr<Type>>,
    ) -> Vec<go::Statement> {
        let label = match self.innermost {
            Innermost::Loop if self.is_innermost(target) => None,
            _ => Some(target),
        };
        let left = |lowering: &mut Self| {
            let label = label.map(|target| lowering.label(target));
            go::Statement::Break(label)
        };
        let Some(value) = value else {
            return vec![left(self)];
        };
        let destination = self.loops[target.0].destination.clone();
        let delivered = self.deliver(value, &destination);
        let left = match destination {
            Destination::Return => None,
            Destination::Place(_) | Destination::Discard => Some(left(self)),
        };
        delivered.into_iter().chain(left).collect()
    }

    pub(super) fn continued(&mut self, target: LoopId) -> go::Statement {
        let label = match self.is_innermost(target) {
            true => None,
            false => Some(self.label(target)),
        };
        go::Statement::Continue(label)
    }

    fn is_innermost(&self, target: LoopId) -> bool {
        target.0 + 1 == self.loops.len()
    }

    fn label(&mut self, target: LoopId) -> LocalName {
        let Enclosing {
            label, used_label, ..
        } = &mut self.loops[target.0];
        let used = used_label.get_or_insert_with(|| self.labels.introduce(label));
        used.clone()
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_looping_with_each_form_then_returns_its_clause() {
        let cases = [
            (
                "loop {}",
                "for {
                }",
            ),
            (
                "while a == 1 {} None",
                "for a == 1 {
                }
                return None[uint8]()",
            ),
            (
                "while g(a)? == 1 {} None",
                "for {
                var option Option[uint8] = G(a)
                if !option.some {
                return None[uint8]()
                }
                if !(option.value == 1) {
                break
                }
                }
                return None[uint8]()",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn g(a: u8) -> Option<u8> {{ g(a) }} fn f(a: u8) -> Option<u8> {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_looping_with_elements_that_change_then_returns_a_pointer_to_each() {
        let cases = [
            (
                "for x in &mut v { *x += 1; }",
                "for index := range v {
                var x *int32 = &v[index]
                *x = add(*x, 1)
                }",
            ),
            (
                "for x in v.iter_mut() { *x += 1; }",
                "for index := range v {
                var x *int32 = &v[index]
                *x = add(*x, 1)
                }",
            ),
            (
                "for x in r { *x += 1; }",
                "for index := range *r {
                var x *int32 = &(*r)[index]
                *x = add(*x, 1)
                }",
            ),
            (
                "for x in r.into_iter() { *x += 1; }",
                "for index := range *r {
                var x *int32 = &(*r)[index]
                *x = add(*x, 1)
                }",
            ),
            (
                "for x in l.iter_mut() { *x += 1; }",
                "for index := range l {
                var x *int32 = &l[index]
                *x = add(*x, 1)
                }",
            ),
            (
                "for p in &mut s.items { p.x += 1; }",
                "for index := range s.Items {
                var p *P = &s.Items[index]
                p.X = add(p.X, 1)
                }",
            ),
            (
                "for row in &mut grid { for cell in row { *cell += 1; } }",
                "for index := range grid {
                var row *[]int32 = &grid[index]
                for index := range *row {
                var cell *int32 = &(*row)[index]
                *cell = add(*cell, 1)
                }
                }",
            ),
            (
                "for (a, b) in &mut pairs { *a += *b; }",
                "for index := range pairs {
                var value *Tuple2[int32, int32] = &pairs[index]
                var a *int32 = &value.Field0
                var b int32 = value.Field1
                *a = add(*a, b)
                }",
            ),
            (
                "for (i, x) in v.iter_mut().enumerate() { *x += i as i32; }",
                "for index := range v {
                var i uint = uint(index)
                var x *int32 = &v[index]
                *x = add(*x, int32(i))
                }",
            ),
            (
                "for (i, x) in v.iter_mut().enumerate().rev() { *x += i as i32; }",
                "for index := range slices.Backward(v) {
                var i uint = uint(index)
                var x *int32 = &v[index]
                *x = add(*x, int32(i))
                }",
            ),
            (
                "for x in v.iter_mut().rev() { *x += 1; }",
                "for index := range slices.Backward(v) {
                var x *int32 = &v[index]
                *x = add(*x, 1)
                }",
            ),
            (
                "for _ in &mut v { n += 1; }",
                "for range v {
                n = add(n, 1)
                }",
            ),
            (
                "for x in &mut v { n += 1; }",
                "for range v {
                n = add(n, 1)
                }",
            ),
            (
                "for (i, _) in v.iter_mut().enumerate() { w[i] = 1; }",
                "for index := range v {
                var i uint = uint(index)
                w[i] = 1
                }",
            ),
            (
                "for (_, x) in v.iter_mut().enumerate() { *x = 1; }",
                "for index := range v {
                var x *int32 = &v[index]
                *x = 1
                }",
            ),
            (
                "for mut x in &mut v { x = &mut w[0]; }",
                "for index := range v {
                var x *int32 = &v[index]
                _ = x
                x = &w[0]
                }",
            ),
            (
                "for p in t.items.iter_mut() { p.x += 1; }",
                "for index := range t.Items {
                var p *P = &t.Items[index]
                p.X = add(p.X, 1)
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct P {{ x: i32 }} struct S {{ items: Vec<P> }}
                fn f(mut v: Vec<i32>, mut w: Vec<i32>, r: &mut Vec<i32>, l: &mut [i32], mut s: S, mut grid: Vec<Vec<i32>>, mut pairs: Vec<(i32, i32)>, t: &mut S, mut n: usize) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_looping_with_values_of_a_map_that_change_then_returns_them_stored_after_each_change() {
        let cases = [
            (
                "for (k, v) in &mut m { if *v > *k { *v = 1; break; } *v += k; }",
                "for _, k := range keysOf(m) {
                var v uint8 = m[k]
                if v > k {
                v = 1
                m[k] = v
                break
                }
                v = add(v, k)
                m[k] = v
                }",
            ),
            (
                "for v in t.items.values_mut() { v.n += 1; }",
                "for _, key := range keysOf(t.Items) {
                var v S = t.Items[key]
                v.N = add(v.N, 1)
                t.Items[key] = v
                }",
            ),
            (
                "for (&k, (a, b)) in &mut p { *a = k; b.push(1); }",
                "for _, k := range keysOf(p) {
                var value Tuple2[uint8, []uint8] = p[k]
                var a *uint8 = &value.Field0
                var b *[]uint8 = &value.Field1
                *a = k
                p[k] = value
                *b = append(*b, 1)
                p[k] = value
                }",
            ),
            (
                "for (mut k, v) in &mut m { k = &1; *v = *k; }",
                "for _, key := range keysOf(m) {
                var k uint8 = key
                var v uint8 = m[key]
                k = 1
                v = k
                m[key] = v
                }",
            ),
            (
                "for h in w.values_mut() { for v in h.values_mut() { *v = 1; } }",
                "for _, key := range keysOf(w) {
                var h map[uint8]uint8 = w[key]
                for _, key2 := range keysOf(h) {
                var v uint8 = h[key2]
                v = 1
                h[key2] = v
                }
                }",
            ),
            (
                "for (k, _) in &mut m { n = *k; }",
                "for _, k := range keysOf(m) {
                n = k
                }",
            ),
            (
                "for _ in &mut m { n = 1; }",
                "for range keysOf(m) {
                n = 1
                }",
            ),
            (
                "for v in m.values_mut() { n = *v; }",
                "for _, key := range keysOf(m) {
                var v uint8 = m[key]
                n = v
                }",
            ),
            (
                "m.iter_mut().for_each(|(k, v)| *v += k); n = 1;",
                "for _, k := range keysOf(m) {
                var v uint8 = m[k]
                v = add(v, k)
                m[k] = v
                }
                n = 1",
            ),
            (
                "w.values_mut().for_each(|h| h.values_mut().for_each(|v| { if *v > 1 { return; } *v = 1; }));",
                "for _, key := range keysOf(w) {
                var h map[uint8]uint8 = w[key]
                for _, key2 := range keysOf(h) {
                var v uint8 = h[key2]
                if v > 1 {
                continue
                }
                v = 1
                h[key2] = v
                }
                }",
            ),
            (
                "m.values_mut().for_each(|v| { for i in 0..3 { if *v > i { return; } *v = i; } return g(v); });",
                "loop:
                for _, key := range keysOf(m) {
                var v uint8 = m[key]
                for i := range uint8(3) {
                if v > i {
                continue loop
                }
                v = i
                m[key] = v
                }
                G(&v)
                m[key] = v
                continue
                }",
            ),
            (
                "for v in l[n as usize].values_mut() { n = 1; *v = 1; }",
                "var value *map[uint8]uint8 = &l[uint(n)]
                for _, key := range keysOf(*value) {
                var v uint8 = (*value)[key]
                n = 1
                v = 1
                (*value)[key] = v
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ n: u8 }} struct T {{ items: HashMap<u8, S> }} fn g(v: &mut u8) {{ *v = 1; }}
                fn f(mut m: HashMap<u8, u8>, t: &mut T, mut p: HashMap<u8, (u8, Vec<u8>)>, mut w: HashMap<u8, HashMap<u8, u8>>, l: &mut [HashMap<u8, u8>], mut n: u8) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_looping_with_elements_of_what_the_body_replaces_then_returns_them_stored_before() {
        let cases = [
            (
                "for x in &mut v[1..] { *x = 0; }",
                "var items []int32 = v[1:]
                for index := range items {
                var x *int32 = &items[index]
                *x = 0
                }",
            ),
            (
                "for x in grid[n].iter_mut() { n += 1; *x = 0; }",
                "var items []int32 = grid[n]
                for index := range items {
                var x *int32 = &items[index]
                n = add(n, 1)
                *x = 0
                }",
            ),
            (
                "for x in owned(&mut v) { *x = 0; }",
                "var value *[]int32 = Owned(&v)
                for index := range *value {
                var x *int32 = &(*value)[index]
                *x = 0
                }",
            ),
            (
                "for x in r.iter_mut() { *x = 0; r = &mut *o; break; }",
                "var items []int32 = *r
                for index := range items {
                var x *int32 = &items[index]
                *x = 0
                r = o
                break
                }",
            ),
            (
                "for (i, x) in r.iter_mut().enumerate().rev() { *x = 0; if i == 1 { r = o; break; } }",
                "var items []int32 = *r
                for index := range slices.Backward(items) {
                var i uint = uint(index)
                var x *int32 = &items[index]
                *x = 0
                if i == 1 {
                r = o
                break
                }
                }",
            ),
            (
                "r = o; for x in r.iter_mut() { *x = 0; }",
                "r = o
                for index := range *r {
                var x *int32 = &(*r)[index]
                *x = 0
                }",
            ),
            (
                "for x in &mut v[1..] { *x = 0; } for x in &mut v[2..] { *x = 0; }",
                "var items []int32 = v[1:]
                for index := range items {
                var x *int32 = &items[index]
                *x = 0
                }
                var items2 []int32 = v[2:]
                for index := range items2 {
                var x *int32 = &items2[index]
                *x = 0
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn owned(v: &mut Vec<i32>) -> &mut Vec<i32> {{ v }}
                fn f<'a>(mut v: Vec<i32>, mut r: &'a mut Vec<i32>, o: &'a mut Vec<i32>, mut grid: Vec<Vec<i32>>, mut n: usize) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_looping_with_names_of_the_translation_then_returns_other_names_for_it() {
        let cases = [
            (
                "for v in &mut v { *v += 1; }",
                "for index2 := range v {
                var v2 *int32 = &v[index2]
                *v2 = add(*v2, 1)
                }",
            ),
            (
                "for (index, x) in index.iter_mut().enumerate() { *x += index as i32; }",
                "for index3 := range index {
                var index2 uint = uint(index3)
                var x *int32 = &index[index3]
                *x = add(*x, int32(index2))
                }",
            ),
            (
                "for items in &mut items[1..] { *items += 1; }",
                "var items2 []int32 = items[1:]
                for index2 := range items2 {
                var items3 *int32 = &items2[index2]
                *items3 = add(*items3, 1)
                }",
            ),
            (
                "for x in &mut v { let index = *x; *x += index; }",
                "for index2 := range v {
                var x *int32 = &v[index2]
                var index2 int32 = *x
                *x = add(*x, index2)
                }",
            ),
            (
                "for (index, items) in v[1..].iter_mut().enumerate() { *items += index as i32; }",
                "var items2 []int32 = v[1:]
                for index3 := range items2 {
                var index2 uint = uint(index3)
                var items3 *int32 = &items2[index3]
                *items3 = add(*items3, int32(index2))
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn f(mut v: Vec<i32>, mut index: Vec<i32>, mut items: Vec<i32>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_left_with_value_then_returns_it_delivered_before_the_break() {
        let cases = [
            (
                "loop { break a }",
                "for {
                return a
                }",
            ),
            (
                "let b = loop { break a }; b",
                "var b uint8
                for {
                b = a
                break
                }
                return b",
            ),
            (
                "loop { break a }; a",
                "for {
                _ = a
                break
                }
                return a",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: u8) -> u8 {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_left_with_switch_around_it_then_returns_the_label_of_the_loop() {
        let cases = [
            (
                "loop { match a { 0 => break, _ => {} } }",
                "loop:
                for {
                switch a {
                case 0:
                break loop
                default:
                }
                }",
            ),
            (
                "loop { match a { 0 => continue, _ => {} } }",
                "for {
                switch a {
                case 0:
                continue
                default:
                }
                }",
            ),
            (
                "loop { match b { Some(_) => break, None => {} } }",
                "for {
                if b.some {
                break
                }
                }",
            ),
            (
                "loop { match a { 0 => loop { break }, _ => {} } }",
                "for {
                switch a {
                case 0:
                for {
                break
                }
                default:
                }
                }",
            ),
            (
                "loop { match b { Some(1) | None => break, Some(2) => {}, _ => {} } }",
                "loop:
                for {
                switch {
                case b.some && b.value == 1, !b.some:
                break loop
                case b.some && b.value == 2:
                default:
                }
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: u8, b: Option<u8>) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_label_with_outer_loop_then_returns_one_name_for_each_loop() {
        let cases = [
            (
                "'a: loop { loop { break 'a } }",
                "a:
                for {
                for {
                break a
                }
                }",
            ),
            (
                "'a: loop { loop { continue 'a } }",
                "a:
                for {
                for {
                continue a
                }
                }",
            ),
            (
                "'a: loop { 'a: loop { break 'a } }",
                "for {
                for {
                break
                }
                }",
            ),
            (
                "'go: loop { while true { if a { break 'go } continue 'go } }",
                "go_:
                for {
                for true {
                if a {
                break go_
                }
                continue go_
                }
                }",
            ),
            (
                "'a: while a { loop { break 'a } } 'a: loop { loop { break 'a } }",
                "a:
                for a {
                for {
                break a
                }
                }
                a2:
                for {
                for {
                break a2
                }
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: bool) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_counted_with_range_from_zero_then_returns_a_range_of_go() {
        let cases = [
            (
                "for i in 0..a { g(i); }",
                "for i := range a {
                G(i)
                }",
            ),
            (
                "for i in 0..9u8 { g(i); }",
                "for i := range uint8(9) {
                G(i)
                }",
            ),
            (
                "for i in 0..9isize { i; }",
                "for i := range 9 {
                _ = i
                }",
            ),
            (
                "for i in 0..a {}",
                "for range a {
                }",
            ),
            (
                "for _ in 0..a {}",
                "for range a {
                }",
            ),
            (
                "for mut i in 0..a { i = 1; }",
                "for i := range a {
                _ = i
                i = 1
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8, mut b: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_counted_with_other_start_then_returns_its_type_on_a_literal() {
        let cases = [
            (
                "for i in a..9 {}",
                "for i := a; i < 9; i++ {
                }",
            ),
            (
                "for i in 1..a {}",
                "for i := uint8(1); i < a; i++ {
                }",
            ),
            (
                "for i in 1..9isize {}",
                "for i := 1; i < 9; i++ {
                }",
            ),
            (
                "for _ in 1..a {}",
                "for i := uint8(1); i < a; i++ {
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8, mut b: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_counted_with_bytes_then_returns_them_with_their_type_at_the_start() {
        let cases = [
            (
                "for i in b'a'..=b'z' {}",
                "for i := uint8('a'); i <= 'z'; i++ {
                }",
            ),
            (
                "for i in b'\\0'..b'a' {}",
                "for range uint8('a') {
                }",
            ),
            (
                "for i in a..=b'\\xff' {}",
                "for i, more := a, true; more && i <= '\\xff'; i, more = i+1, i < '\\xff' {
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_counted_with_characters_then_returns_surrogates_left_out_only_where_they_can_be() {
        let skip = "if utf16.IsSurrogate(i) {
                continue
                }";
        let cases = [
            ("for i in 'a'..'z' {}", "for i := 'a'; i < 'z'; i++ {", ""),
            ("for i in 'a'..='z' {}", "for i := 'a'; i <= 'z'; i++ {", ""),
            ("for _ in 'a'..='z' {}", "for i := 'a'; i <= 'z'; i++ {", ""),
            (
                "for i in a..='\u{d7ff}' {}",
                "for i := a; i <= '\u{d7ff}'; i++ {",
                "",
            ),
            (
                "for i in '\u{e000}'..a {}",
                "for i := '\u{e000}'; i < a; i++ {",
                "",
            ),
            (
                "for i in '\u{e000}'..=char::MAX {}",
                "for i := '\u{e000}'; i <= '\\U0010ffff'; i++ {",
                "",
            ),
            ("for i in a..=b {}", "for i := a; i <= b; i++ {", skip),
            (
                "for i in '\u{d7ff}'..'\u{e000}' {}",
                "for i := '\u{d7ff}'; i < '\u{e000}'; i++ {",
                skip,
            ),
            (
                "for i in ('a'..='z').rev() {}",
                "for i := 'z'; i >= 'a'; i-- {",
                "",
            ),
            (
                "for i in (a..=b).rev() {}",
                "for i := b; i >= a; i-- {",
                skip,
            ),
            (
                "for i in ('\u{e000}'..=a).rev() {}",
                "for i := a; i >= '\u{e000}'; i-- {",
                "",
            ),
        ];
        for (body, clause, skipped) in cases {
            let source = format!("fn f(a: char, b: char) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected = [clause].into_iter().chain(skipped.lines()).chain(["}"]);
            let expected: Vec<&str> = expected.map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_counted_with_reversed_characters_then_returns_surrogates_left_out_after_the_step() {
        let source = "fn f(a: char) { for mut c in (a..a).rev() { c = 'b'; c; } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
\tfor next := a; next > a; {
\t\tnext--
\t\tif utf16.IsSurrogate(next) {
\t\t\tcontinue
\t\t}
\t\tvar c rune = next
\t\tc = 'b'
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_counted_with_changed_character_then_returns_surrogates_left_out_before_its_copy() {
        let source = "fn f(a: char) { for mut c in a..=a { c = 'b'; c; } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
\tfor next := a; next <= a; next++ {
\t\tif utf16.IsSurrogate(next) {
\t\t\tcontinue
\t\t}
\t\tvar c rune = next
\t\tc = 'b'
";
        assert!(file.contains(expected), "{file}");
        assert!(file.contains("\nimport \"unicode/utf16\"\n"), "{file}");
    }

    #[test]
    fn when_counted_with_included_end_then_returns_more_only_where_the_end_may_be_the_largest() {
        let cases = [
            (
                "for i in 0..=254u8 {}",
                "for i := uint8(0); i <= 254; i++ {
                }",
            ),
            (
                "for i in 0..=255u8 {}",
                "for i, more := uint8(0), true; more && i <= 255; i, more = i+1, i < 255 {
                }",
            ),
            (
                "for i in -9..=-1i8 {}",
                "for i := int8(-9); i <= -1; i++ {
                }",
            ),
            (
                "for i in 1..=a {}",
                "for i, more := uint8(1), true; more && i <= a; i, more = i+1, i < a {
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8, mut b: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_counted_with_end_then_returns_it_saved_unless_every_turn_reads_the_same() {
        let cases = [
            (
                "for i in 1..b { a; } b = 2;",
                "for i := uint8(1); i < b; i++ {
                _ = a
                }
                b = 2",
            ),
            (
                "for i in 1..b { b = 2; }",
                "for i, end := uint8(1), b; i < end; i++ {
                b = 2
                }",
            ),
            (
                "for i in 1..g(a) {}",
                "for i, end := uint8(1), G(a); i < end; i++ {
                }",
            ),
            (
                "for i in g(b)..({ b = 1; b }) {}",
                "var value uint8 = G(b)
                var value2 uint8
                {
                b = 1
                value2 = b
                }
                for i := value; i < value2; i++ {
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8, mut b: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_counted_with_variable_changed_in_the_body_then_returns_a_counter_beside_it() {
        let cases = [
            (
                "for mut i in 1..a { i += 1; }",
                "for next := uint8(1); next < a; next++ {
                var i uint8 = next
                _ = i
                i = add(i, 1)
                }",
            ),
            (
                "for mut i in 1..a { i = 1; }",
                "for next := uint8(1); next < a; next++ {
                var i uint8 = next
                _ = i
                i = 1
                }",
            ),
            (
                "for mut next in 1..a { next += 1; }",
                "for next2 := uint8(1); next2 < a; next2++ {
                var next uint8 = next2
                _ = next
                next = add(next, 1)
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8, mut b: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_counted_with_reversed_range_then_returns_its_values_from_the_last() {
        let cases = [
            (
                "for i in (0..a).rev() { i; }",
                "for i := a; i > 0; {
                i--
                _ = i
                }",
            ),
            (
                "for _ in (0..9u8).rev() {}",
                "for i := uint8(9); i > 0; {
                i--
                }",
            ),
            (
                "for i in (1..=a).rev() { i; }",
                "for i := a; i >= 1; i-- {
                _ = i
                }",
            ),
            (
                "for i in (0..=a).rev() {}",
                "for i, more := a, true; more && i >= 0; i, more = i-1, i > 0 {
                }",
            ),
            (
                "for i in (b..=a).rev() {}",
                "for i, more := a, true; more && i >= b; i, more = i-1, i > b {
                }",
            ),
            (
                "for i in (-127..=5i8).rev() {}",
                "for i := int8(5); i >= -127; i-- {
                }",
            ),
            (
                "for i in (-128..=5i8).rev() {}",
                "for i, more := int8(5), true; more && i >= -128; i, more = i-1, i > -128 {
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8, mut b: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_counted_with_start_of_a_reversed_range_then_returns_it_saved_before_the_end() {
        let cases = [
            (
                "for i in (g(a)..g(b)).rev() {}",
                "for start, i := G(a), G(b); i > start; {
                i--
                }",
            ),
            (
                "for i in (g(a)..=9).rev() {}",
                "for start, i, more := G(a), uint8(9), true; more && i >= start; i, more = i-1, i > start {
                }",
            ),
            (
                "for i in (b..a).rev() { b = 2; }",
                "for start, i := b, a; i > start; {
                i--
                b = 2
                }",
            ),
            (
                "for i in (a..b).rev() { b = 2; }",
                "for i := b; i > a; {
                i--
                b = 2
                }",
            ),
            (
                "for i in (b..({ b = 1; a })).rev() {}",
                "var value2 uint8 = b
                var value uint8
                {
                b = 1
                value = a
                }
                for i := value; i > value2; {
                i--
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8, mut b: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_counted_with_changed_variable_of_a_reversed_range_then_returns_a_counter_beside_it() {
        let cases = [
            (
                "for mut i in (0..a).rev() { i += 1; }",
                "for next := a; next > 0; {
                next--
                var i uint8 = next
                _ = i
                i = add(i, 1)
                }",
            ),
            (
                "for mut i in (1..=a).rev() { i += 1; }",
                "for next := a; next >= 1; next-- {
                var i uint8 = next
                _ = i
                i = add(i, 1)
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8, mut b: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_stepped_with_range_then_returns_a_step_that_never_overflows() {
        let cases = [
            ("(0..252u8).step_by(4)", "i := uint8(0); i < 252; i += 4"),
            (
                "(0..253u8).step_by(4)",
                "i := uint8(0); i < 253; i += min(4, 253-i)",
            ),
            ("(0..=251u8).step_by(4)", "i := uint8(0); i <= 251; i += 4"),
            (
                "(0..=252u8).step_by(4)",
                "i, more := uint8(0), true; more && i <= 252; i, more = i+4, 252-i >= 4",
            ),
            ("(-9..-1i8).step_by(127)", "i := int8(-9); i < -1; i += 127"),
            ("(b..9).step_by(2)", "i := b; i < 9; i += 2"),
            (
                "(0..v.len()).step_by(2147483648)",
                "i, end := uint(0), uint(len(v)); i < end; i += 2147483648",
            ),
            (
                "(0..=v.len()).step_by(2)",
                "i, end := uint(0), uint(len(v)); i <= end; i += 2",
            ),
            (
                "(0..v.len()).step_by(2147483650)",
                "i, end := uint(0), uint(len(v)); i < end; i += min(2147483650, end-i)",
            ),
            ("(a..n).step_by(2)", "i := a; i < n; i += min(2, n-i)"),
            ("(0..b).step_by(2)", "i := int8(0); i < b; i += min(2, b-i)"),
            (
                "(0..=b).step_by(2)",
                "i, more := int8(0), true; more && i <= b; i, more = i+2, b-i >= 2",
            ),
            (
                "(a..n).step_by(k)",
                "i, step := a, stepOf(k); i < n; i += min(step, n-i)",
            ),
            (
                "(a..=n).step_by(k)",
                "i, step, more := a, stepOf(k), true; more && i <= n; i, more = i+step, n-i >= step",
            ),
            (
                "(a..n).step_by(0)",
                "i, step := a, stepOf(0); i < n; i += min(step, n-i)",
            ),
            (
                "(g(0)..g(1)).step_by(g(2))",
                "i, end, step := G(0), G(1), stepOf(G(2)); i < end; i += min(step, end-i)",
            ),
        ];
        for (over, expected) in cases {
            let source = format!(
                "fn g(a: usize) -> usize {{ a }}
                fn f(a: usize, n: usize, k: usize, b: i8, v: &[u8]) {{ for i in {over} {{}} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let found = file.lines().find(|line| line.starts_with("\tfor "));
            assert_eq!(found, Some(&*format!("\tfor {expected} {{")), "{over}");
        }
    }

    #[test]
    fn when_stepped_with_range_whose_distances_may_overflow_then_returns_its_iterator() {
        let cases = [
            ("(b..c).step_by(2)", "iterRangeBy(b, c, 2)"),
            ("(-1..c).step_by(2)", "iterRangeBy(-1, c, 2)"),
            ("(b..=c).step_by(2)", "iterInclusiveBy(b, c, 2)"),
            ("(0..c).step_by(k)", "iterRangeBy(0, c, k)"),
            ("(0..c).step_by(0)", "iterRangeBy(0, c, 0)"),
            ("(0..u).step_by(k)", "iterRangeBy(0, u, k)"),
            ("(0..c).step_by(128)", "iterRangeBy(0, c, 128)"),
            ("(b..).step_by(2)", "iterFromBy(b, 2)"),
            ("(0..c).step_by(k).rev()", "revIter(iterRangeBy(0, c, k))"),
            (
                "(0..c).rev().step_by(k)",
                "stepByIter(revIter(iterRange(0, c)), k)",
            ),
        ];
        for (over, expected) in cases {
            let source = format!("fn f(k: usize, b: i8, c: i8, u: u8) {{ for i in {over} {{}} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let found = file.lines().find(|line| line.starts_with("\tfor "));
            let expected = format!("\tfor range valuesOf({expected}) {{");
            assert_eq!(found, Some(&*expected), "{over}");
        }
    }

    #[test]
    fn when_stepped_with_changes_in_the_body_then_returns_the_range_as_it_was() {
        let cases = [
            (
                "for mut i in (0..n).step_by(2) { i += 1; g(i); }",
                "for next := uint(0); next < n; next += min(2, n-next) {
                var i uint = next
                i = add(i, 1)
                G(i)
                }",
            ),
            (
                "for mut i in (0..=n).step_by(2) { i = 1; }",
                "for next, more := uint(0), true; more && next <= n; next, more = next+2, n-next >= 2 {
                var i uint = next
                _ = i
                i = 1
                }",
            ),
            (
                "for i in (0..n).step_by(2) { n = i; }",
                "for i, end := uint(0), n; i < end; i += min(2, end-i) {
                n = i
                }",
            ),
            (
                "for i in (0..n).step_by(n) { n = i; }",
                "for i, end, step := uint(0), n, stepOf(n); i < end; i += min(step, end-i) {
                n = i
                }",
            ),
            (
                "for step in (0..n).step_by(n) { g(step); }",
                "for step, step2 := uint(0), stepOf(n); step < n; step += min(step2, n-step) {
                G(step)
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: usize) {{}} fn f(mut n: usize) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_looping_with_each_collection_then_returns_only_the_parts_that_are_read() {
        let cases = [
            (
                "for b in &v { a = *b; }",
                "for _, b := range v {
                a = b
                }",
            ),
            (
                "for b in v { a = b; }",
                "for _, b := range v {
                a = b
                }",
            ),
            (
                "for _ in &v {}",
                "for range v {
                }",
            ),
            (
                "for b in v {}",
                "for range v {
                }",
            ),
            (
                "for mut b in v { b = 1; }",
                "for _, b := range v {
                _ = b
                b = 1
                }",
            ),
            (
                "for b in v.clone() { a = b; }",
                "for _, b := range slices.Clone(v) {
                a = b
                }",
            ),
            (
                "for b in v.iter().rev() { a = *b; }",
                "for _, b := range slices.Backward(v) {
                a = b
                }",
            ),
            (
                "for mut b in v.into_iter().rev() { b = 1; }",
                "for _, b := range slices.Backward(v) {
                _ = b
                b = 1
                }",
            ),
            (
                "for _ in v.iter().rev() {}",
                "for range slices.Backward(v) {
                }",
            ),
            (
                "for (b, _) in t.iter().rev() { a = *b; }",
                "for _, value := range slices.Backward(t) {
                var b uint8 = value.Field0
                a = b
                }",
            ),
            (
                "'b: for c in \"a\".chars().rev() { loop { continue 'b; } }",
                "b:
                for range slices.Backward([]rune(\"a\")) {
                for {
                continue b
                }
                }",
            ),
            (
                "for (b, c) in v.iter().enumerate().rev() { a = *c; a = b as u8; }",
                "for index, c := range slices.Backward(v) {
                var b uint = uint(index)
                a = c
                a = uint8(b)
                }",
            ),
            (
                "for (_, b) in v.into_iter().enumerate().rev() { a = b; }",
                "for _, b := range slices.Backward(v) {
                a = b
                }",
            ),
            (
                "for (b, _) in \"a\".bytes().enumerate().rev() { a = b as u8; }",
                "for index := range slices.Backward([]uint8(\"a\")) {
                var b uint = uint(index)
                a = uint8(b)
                }",
            ),
            (
                "for b in v.iter().rev().rev() { a = *b; }",
                "for b := range valuesOf(revIter(revIter(iterSlice(v)))) {
                a = b
                }",
            ),
            (
                "for b in 1.. { a = b; }",
                "for b := range valuesOf(iterFrom(uint8(1))) {
                a = b
                }",
            ),
            (
                "for _ in a.. { a = 1; }",
                "for range valuesOf(iterFrom(a)) {
                a = 1
                }",
            ),
            (
                "for (b, c) in &m { a = *b; }",
                "for b := range inOrder(m) {
                a = b
                }",
            ),
            (
                "for (_, c) in &m { a = c[0]; }",
                "for _, c := range inOrder(m) {
                a = c[0]
                }",
            ),
            (
                "for (b, mut c) in m { c.push(b); }",
                "for b, c := range inOrder(m) {
                c = append(c, b)
                }",
            ),
            (
                "for (mut b, c) in m { b = 1; }",
                "for b := range inOrder(m) {
                _ = b
                b = 1
                }",
            ),
            (
                "for b in &s { a = *b; }",
                "for b := range inOrder(s) {
                a = b
                }",
            ),
            (
                "for mut b in s { b = 1; }",
                "for b := range inOrder(s) {
                _ = b
                b = 1
                }",
            ),
            (
                "for (b, _) in p { a = b; }",
                "for value := range inOrder(p) {
                var b uint8 = value.Field0
                a = b
                }",
            ),
            (
                "for _ in &s {}",
                "for range s {
                }",
            ),
            (
                "for (_, _) in &m {}",
                "for range m {
                }",
            ),
            (
                "'b: for c in &v { for d in &v { if *d == *c { continue 'b; } } break; }",
                "b:
                for _, c := range v {
                for _, d := range v {
                if d == c {
                continue b
                }
                }
                break
                }",
            ),
            (
                "for a in { a = 1; vec![a] } { a; }",
                "var value []uint8
                {
                a = 1
                value = []uint8{a}
                }
                for _, a2 := range value {
                _ = a2
                }",
            ),
            (
                "for (b, _) in &t { a = *b; }",
                "for _, value := range t {
                var b uint8 = value.Field0
                a = b
                }",
            ),
            (
                "for _ in &m {}",
                "for range m {
                }",
            ),
            (
                "for (1, b) | (_, b) in &m { a = b[0]; }",
                "for value, value2 := range inOrder(m) {
                _ = value
                var b []uint8 = value2
                a = b[0]
                }",
            ),
            (
                "for b in &m { a = *b.0; }",
                "for value, value2 := range inOrder(m) {
                var b Tuple2[uint8, []uint8] = Tuple2[uint8, []uint8]{Field0: value, Field1: value2}
                a = b.Field0
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn f(v: Vec<u8>, m: HashMap<u8, Vec<u8>>, s: HashSet<u8>, p: HashSet<(u8, u8)>, mut a: u8, t: Vec<(u8, u8)>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }
}
