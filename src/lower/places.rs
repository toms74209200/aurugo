use crate::go;
use crate::lower::changes::Moment;
use crate::lower::statements::Destination;
use crate::lower::{Form, Lifted, Lowering, boxed, form, member, name_of_value};
use crate::names::HelperName;
use crate::primitive::{Arithmetic, Integer};
use crate::program::{Change, Expr, Place, Step, Storage, StoredField, Taking, Type};

#[derive(Clone, Copy)]
enum Printed {
    Once,
    Twice,
}

enum Evaluated<'a> {
    Field(&'a StoredField, &'a Type),
    Element { index: Lifted, read_at: Moment },
}

impl Evaluated<'_> {
    fn calls(&self) -> bool {
        match self {
            Evaluated::Field(..) => false,
            Evaluated::Element { index, .. } => !index.before.is_empty() || index.value.calls(),
        }
    }
}

enum Settled<'a> {
    Field(&'a StoredField, &'a Type),
    Element(go::Expr),
}

impl Settled<'_> {
    fn is_in_place(&self) -> bool {
        match self {
            Settled::Field(field, _) => field.storage == Storage::Direct,
            Settled::Element(index) => !index.calls(),
        }
    }
}

struct Reached<'a, const N: usize> {
    before: Vec<go::Statement>,
    read: go::Expr,
    steps: Vec<Settled<'a>>,
    arguments: [go::Expr; N],
}

struct Opened {
    before: Vec<go::Statement>,
    target: go::Target,
    after: Vec<go::Statement>,
}

impl Opened {
    fn around(self, change: impl FnOnce(go::Target) -> go::Statement) -> Vec<go::Statement> {
        let changed = [change(self.target)];
        let statements = self.before.into_iter().chain(changed);
        statements.chain(self.after).collect()
    }
}

pub(super) struct Taken {
    pub(super) lifted: Lifted,
    pub(super) after: Vec<go::Statement>,
}

fn list(target: &go::Target) -> go::Expr {
    go::Expr::from(target.clone())
}

impl Lowering<'_, '_> {
    pub(super) fn assign(&mut self, place: &Place<Type>, value: &Expr<Type>) -> Vec<go::Statement> {
        let started = self.changes.now();
        let reached = self.reached(place, [], Printed::Once, Self::nothing);
        let is_in_place = reached.steps.iter().all(Settled::is_in_place);
        let statements = if is_in_place && reached.before.is_empty() {
            let opened = self.opened(place, reached.steps);
            self.deliver(value, &Destination::Place(opened.target))
        } else {
            let lifted = self.value(value);
            let Lifted { before, value } = self.before_place(&reached, &value.ty, lifted, started);
            let stored = self.store(place, reached.steps, value);
            let before = before.into_iter().chain(reached.before);
            before.chain(stored).collect()
        };
        self.changes.add(self.names[&place.local].clone());
        statements
    }

    pub(super) fn calculate(
        &mut self,
        place: &Place<Type>,
        operator: Arithmetic,
        value: &Expr<Type>,
    ) -> Vec<go::Statement> {
        let Reached {
            before,
            read,
            steps,
            arguments: [value],
        } = match value.ty {
            Type::Reference(_) => self.reached(place, [value], Printed::Twice, Self::one),
            _ => {
                let lifted = self.value(value);
                let read_at = self.changes.now();
                let reached = self.reached(place, [], Printed::Twice, Self::nothing);
                let Lifted { before, value } =
                    self.before_place(&reached, &value.ty, lifted, read_at);
                Reached {
                    before: before.into_iter().chain(reached.before).collect(),
                    read: reached.read,
                    steps: reached.steps,
                    arguments: [value],
                }
            }
        };
        let value = self.calculation(operator, None, read, value);
        self.changes.add(self.names[&place.local].clone());
        let stored = self.store(place, steps, value);
        before.into_iter().chain(stored).collect()
    }

    pub(super) fn change(
        &mut self,
        place: &Place<Type>,
        change: &Change<Type>,
    ) -> Vec<go::Statement> {
        let (before, changed) = match change {
            Change::Push(value) => {
                let reached = self.reached(place, [value], Printed::Twice, Self::one);
                let [value] = reached.arguments;
                let opened = self.opened(place, reached.steps);
                let changed = opened.around(|place| {
                    let callee = go::Callee::Append;
                    let arguments = vec![list(&place), value];
                    let value = go::Expr::Call { callee, arguments };
                    go::Statement::Assign { place, value }
                });
                (reached.before, changed)
            }
            Change::Insert { key, value } => {
                let reached = self.reached(place, [key, value], Printed::Once, Self::both);
                let [key, value] = reached.arguments;
                let opened = self.opened(place, reached.steps);
                let changed = opened.around(|map| {
                    let place = map.element(key);
                    go::Statement::Assign { place, value }
                });
                (reached.before, changed)
            }
            Change::Remove(key) => {
                let reached = self.reached(place, [key], Printed::Once, Self::one);
                let [key] = reached.arguments;
                let opened = self.opened(place, reached.steps);
                let changed = opened.around(|map| go::Statement::Call {
                    callee: go::Callee::Delete,
                    arguments: vec![list(&map), key],
                });
                (reached.before, changed)
            }
        };
        self.changes.add(self.names[&place.local].clone());
        before.into_iter().chain(changed).collect()
    }

    pub(super) fn taken(&mut self, place: &Place<Type>, taking: &Taking<Type>) -> Taken {
        let (before, opened, helper, arguments) = match taking {
            Taking::Last => {
                let reached = self.reached(place, [], Printed::Once, Self::nothing);
                let opened = self.opened(place, reached.steps);
                let arguments = vec![go::Expr::Pointer(Box::new(list(&opened.target)))];
                (reached.before, opened, HelperName::PopLast, arguments)
            }
            Taking::Replaced { key, value } => {
                let types = [&key.ty, &value.ty];
                let reached = self.reached(place, [key, value], Printed::Once, Self::both);
                let [key, value] = reached.arguments;
                let [key, value] = [(types[0], key), (types[1], value)]
                    .map(|(ty, argument)| self.generic(ty, argument));
                let opened = self.opened(place, reached.steps);
                let arguments = vec![list(&opened.target), key, value];
                (reached.before, opened, HelperName::InsertValue, arguments)
            }
            Taking::Removed(key) => {
                let ty = &key.ty;
                let reached = self.reached(place, [key], Printed::Once, Self::one);
                let [key] = reached.arguments;
                let key = self.generic(ty, key);
                let opened = self.opened(place, reached.steps);
                let arguments = vec![list(&opened.target), key];
                (reached.before, opened, HelperName::RemoveKey, arguments)
            }
        };
        self.changes.add(self.names[&place.local].clone());
        Taken {
            lifted: Lifted {
                before: before.into_iter().chain(opened.before).collect(),
                value: self.support.helped(helper, arguments),
            },
            after: opened.after,
        }
    }

    fn before_place(
        &mut self,
        reached: &Reached<'_, 0>,
        ty: &Type,
        value: Lifted,
        read_at: Moment,
    ) -> Lifted {
        let mut steps = reached.steps.iter();
        let has_index = steps.any(|step| matches!(step, Settled::Element(_)));
        match has_index && value.value.has_effect() {
            true => self.saved(ty, value),
            false => self.kept(ty, value, read_at),
        }
    }

    fn nothing(&mut self, []: [&Expr<Type>; 0]) -> (Vec<go::Statement>, [go::Expr; 0]) {
        (Vec::new(), [])
    }

    fn one(&mut self, [value]: [&Expr<Type>; 1]) -> (Vec<go::Statement>, [go::Expr; 1]) {
        let Lifted { before, value } = self.value(value);
        (before, [value])
    }

    fn both(&mut self, [first, second]: [&Expr<Type>; 2]) -> (Vec<go::Statement>, [go::Expr; 2]) {
        self.pair(first, second)
    }

    fn reached<'a, const N: usize>(
        &mut self,
        place: &'a Place<Type>,
        arguments: [&Expr<Type>; N],
        printed: Printed,
        evaluate: impl FnOnce(&mut Self, [&Expr<Type>; N]) -> (Vec<go::Statement>, [go::Expr; N]),
    ) -> Reached<'a, N> {
        let is_lifted = |value: &Expr<Type>| form(value) > Form::Expression;
        let lifted_step =
            |step: &Step<Type>| matches!(step, Step::Element(index) if is_lifted(index));
        let last_lifted = match arguments.iter().any(|value| is_lifted(value)) {
            true => Some(place.steps.len()),
            false => place.steps.iter().rposition(lifted_step),
        };
        let steps = place
            .steps
            .iter()
            .enumerate()
            .map(|(position, step)| match step {
                Step::Field(field, ty) => Evaluated::Field(field, ty),
                Step::Element(index) => Evaluated::Element {
                    index: match last_lifted {
                        Some(last) if position < last => self.fixed(index),
                        _ => self.value(index),
                    },
                    read_at: self.changes.now(),
                },
            });
        let steps: Vec<_> = steps.collect();
        let (before_arguments, arguments) = evaluate(self, arguments);
        let calls = !before_arguments.is_empty() || arguments.iter().any(go::Expr::calls);
        let last_call = match calls {
            true => Some(steps.len()),
            false => steps.iter().rposition(Evaluated::calls),
        };
        let start = Reached {
            before: Vec::new(),
            read: go::Expr::Local(self.names[&place.local].clone()),
            steps: Vec::new(),
            arguments,
        };
        let steps = steps.into_iter().enumerate();
        let reached = steps.fold(start, |mut reached, (position, step)| {
            let is_before_call = last_call.is_some_and(|last| position < last);
            match step {
                Evaluated::Field(field, ty) => {
                    reached.read = member(reached.read, field);
                    reached.steps.push(Settled::Field(field, ty));
                }
                Evaluated::Element { index, read_at } => {
                    let usize = Type::Integer(Integer::Usize);
                    let index = self.kept(&usize, index, read_at);
                    let is_saved = match (is_before_call, printed) {
                        (true, _) => index.value.has_effect(),
                        (false, Printed::Twice) => index.value.calls(),
                        (false, Printed::Once) => false,
                    };
                    let (more, index) = match is_saved {
                        true => {
                            let (name, before) = self.stored("index", &usize, index);
                            (before, go::Expr::Local(name))
                        }
                        false => (index.before, self.index(index.value)),
                    };
                    reached.read = go::Expr::Index {
                        receiver: Box::new(reached.read),
                        index: Box::new(index.clone()),
                    };
                    reached.steps.push(Settled::Element(index));
                    let check =
                        is_before_call.then(|| go::Statement::Discard(reached.read.clone()));
                    reached.before.extend(more.into_iter().chain(check));
                }
            }
            reached
        });
        let before = reached.before.into_iter().chain(before_arguments);
        Reached {
            before: before.collect(),
            ..reached
        }
    }

    fn opened(&mut self, place: &Place<Type>, steps: Vec<Settled<'_>>) -> Opened {
        let start = Opened {
            before: Vec::new(),
            target: self.names[&place.local].clone().into(),
            after: Vec::new(),
        };
        steps.into_iter().fold(start, |mut opened, step| {
            let (field, ty) = match step {
                Settled::Element(index) => {
                    opened.target = opened.target.element(index);
                    return opened;
                }
                Settled::Field(field, ty) => (field, ty),
            };
            let place = opened.target.field(field.name.clone());
            match field.storage {
                Storage::Direct => Opened {
                    target: place,
                    ..opened
                },
                Storage::Boxed => {
                    let lifted = Lifted {
                        before: Vec::new(),
                        value: go::Expr::Unboxed(Box::new(list(&place))),
                    };
                    let (name, opening) = self.stored(name_of_value(ty), ty, lifted);
                    let value = boxed(go::Expr::Local(name.clone()));
                    opened.before.extend(opening);
                    let closing = [go::Statement::Assign { place, value }];
                    Opened {
                        before: opened.before,
                        target: name.into(),
                        after: closing.into_iter().chain(opened.after).collect(),
                    }
                }
            }
        })
    }

    fn store(
        &mut self,
        place: &Place<Type>,
        mut steps: Vec<Settled<'_>>,
        value: go::Expr,
    ) -> Vec<go::Statement> {
        let into_box =
            steps.pop_if(|step| !matches!(step, Settled::Element(_)) && !step.is_in_place());
        let opened = self.opened(place, steps);
        opened.around(|target| match into_box {
            Some(Settled::Field(field, _)) => go::Statement::Assign {
                place: target.field(field.name.clone()),
                value: boxed(value),
            },
            _ => go::Statement::Assign {
                place: target,
                value,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_assign_with_index_then_returns_the_value_before_it() {
        let cases = [
            ("v[a][1] = 2", "v[a][1] = 2"),
            ("v[0] = vec![a]", "v[0] = []uint{a}"),
            ("v[a][1] = c(a)", "v[a][1] = C(a)"),
            (
                "v[c(a)][1] = v[1][a]",
                "var value uint = v[1][a]
                v[C(a)][1] = value",
            ),
            (
                "v[{ a = 1; a }][0] = a",
                "var value2 uint = a
                var value uint
                {
                a = 1
                value = a
                }
                v[value][0] = value2",
            ),
            (
                "v[0][{ a = 1; a }] = 5",
                "_ = v[0]
                var value uint
                {
                a = 1
                value = a
                }
                v[0][value] = 5",
            ),
            (
                "v[{ a = 1; a }][0] = v[1][1]",
                "var value2 uint = v[1][1]
                var value uint
                {
                a = 1
                value = a
                }
                v[value][0] = value2",
            ),
            (
                "v[0][1] = if a == 1 { 2 } else { return }",
                "if a == 1 {
                v[0][1] = 2
                } else {
                return
                }",
            ),
            (
                "v[c(a)][1] = if a == 1 { 2 } else { 3 }",
                "var value uint
                if a == 1 {
                value = 2
                } else {
                value = 3
                }
                v[C(a)][1] = value",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn c(a: usize) -> usize {{ a }} fn f(mut v: Vec<Vec<usize>>, w: Vec<usize>, mut a: usize) {{ {body} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_calculate_with_index_then_returns_it_read_once() {
        let cases = [
            ("v[a][1] += 2", "v[a][1] = add(v[a][1], 2)"),
            (
                "for b in &w { v[c(a)][1] += b; }",
                "for _, b := range w {
                var index uint = C(a)
                v[index][1] = add(v[index][1], b)
                }",
            ),
            (
                "v[c(a)][1] -= a",
                "var index uint = C(a)
                v[index][1] = sub(v[index][1], a)",
            ),
            (
                "v[a][c(a)] *= c(1)",
                "var value uint = C(1)
                _ = v[a]
                var index uint = C(a)
                v[a][index] = mul(v[a][index], value)",
            ),
            (
                "v[0][{ a = 1; a }] += a",
                "var value2 uint = a
                _ = v[0]
                var value uint
                {
                a = 1
                value = a
                }
                v[0][value] = add(v[0][value], value2)",
            ),
            (
                "v[a][1] += v[a][0]",
                "var value uint = v[a][0]
                v[a][1] = add(v[a][1], value)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn c(a: usize) -> usize {{ a }} fn f(mut v: Vec<Vec<usize>>, w: Vec<usize>, mut a: usize) {{ {body} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_change_with_place_then_returns_the_statement_of_go() {
        let cases = [
            ("v[0].push(a);", "v[0] = append(v[0], a)"),
            (
                "v[c(a)].push(1);",
                "var index uint = C(a)
                v[index] = append(v[index], 1)",
            ),
            (
                "v[c(a)].push(c(2));",
                "var index uint = C(a)
                _ = v[index]
                v[index] = append(v[index], C(2))",
            ),
            ("v.push(vec![]);", "v = append(v, []uint{})"),
            (
                "v[0].push({ a = 1; a });",
                "_ = v[0]
                var value uint
                {
                a = 1
                value = a
                }
                v[0] = append(v[0], value)",
            ),
            (
                "v[a].push({ a = 1; a });",
                "var value2 uint = a
                _ = v[value2]
                var value uint
                {
                a = 1
                value = a
                }
                v[value2] = append(v[value2], value)",
            ),
            ("m.insert(a, 1);", "m[a] = 1"),
            (
                "m.insert(a, { a = 1; a });",
                "var value2 uint = a
                var value uint
                {
                a = 1
                value = a
                }
                m[value2] = value",
            ),
            (
                "n[c(1)].insert(c(a), c(3));",
                "var index uint = C(1)
                _ = n[index]
                n[index][C(a)] = C(3)",
            ),
            ("m.remove(&a);", "delete(m, a)"),
            ("m.remove(&c(1));", "delete(m, C(1))"),
            ("n[a].remove(&1);", "delete(n[a], 1)"),
            ("v[a].clear();", "v[a] = []uint{}"),
            ("m.clear();", "m = map[uint]uint{}"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn c(a: usize) -> usize {{ a }} fn f(mut v: Vec<Vec<usize>>, mut m: HashMap<usize, usize>, mut n: Vec<HashMap<usize, usize>>, mut a: usize) {{ {body} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_taken_with_place_then_returns_the_helper_that_changes_it() {
        let cases = [
            (
                "let b = v.pop();",
                "var b Option[[]uint] = popLast(&v)
                _ = b",
            ),
            (
                "let b = v[c(a)].pop();",
                "var b Option[uint] = popLast(&v[C(a)])
                _ = b",
            ),
            (
                "let b = m.insert(a, 1);",
                "var b Option[uint] = insertValue(m, a, 1)
                _ = b",
            ),
            (
                "let b = m.insert(c(a), { a = 1; a });",
                "var value uint = C(a)
                var value2 uint
                {
                a = 1
                value2 = a
                }
                var b Option[uint] = insertValue(m, value, value2)
                _ = b",
            ),
            (
                "let b = m.remove(&a);",
                "var b Option[uint] = removeKey(m, a)
                _ = b",
            ),
            (
                "let b = e.insert(1, E::B(2));",
                "var b Option[E] = insertValue(e, 1, E(EB{Field0: 2}))
                _ = b",
            ),
            ("v.pop();", "popLast(&v)"),
            (
                "match m.remove(&1) { Some(b) => a = b, None => a = 1 }",
                "var option Option[uint] = removeKey(m, 1)
                if option.some {
                var b uint = option.value
                a = b
                } else {
                a = 1
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn c(a: usize) -> usize {{ a }} enum E {{ A, B(u8) }} fn f(mut v: Vec<Vec<usize>>, mut m: HashMap<usize, usize>, mut e: HashMap<u8, E>, mut a: usize) {{ {body} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_opened_with_boxed_fields_then_returns_a_new_box_after_the_change() {
        let cases = [
            (
                "h.t.v.push(1);",
                "var value T = h.T.Get()
                value.V = append(value.V, 1)
                h.T = NewBox(value)",
            ),
            (
                "h.t.v[0] = 1",
                "var value T = h.T.Get()
                value.V[0] = 1
                h.T = NewBox(value)",
            ),
            (
                "h.t.v[0] += a",
                "var value T = h.T.Get()
                value.V[0] = add(h.T.Get().V[0], a)
                h.T = NewBox(value)",
            ),
            (
                "let b = h.t.v.pop();",
                "var value T = h.T.Get()
                var option Option[uint8] = popLast(&value.V)
                h.T = NewBox(value)
                var b Option[uint8] = option
                _ = b",
            ),
            (
                "l[0].t.v[1] = 2",
                "var value T = l[0].T.Get()
                value.V[1] = 2
                l[0].T = NewBox(value)",
            ),
            (
                "l[0].t.v.push({ a = 1; a });",
                "_ = l[0]
                var value uint8
                {
                a = 1
                value = a
                }
                var value2 T = l[0].T.Get()
                value2.V = append(value2.V, value)
                l[0].T = NewBox(value2)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct T {{ h: Option<&'static H>, v: Vec<u8> }} struct H {{ t: T }} fn f(mut h: H, mut l: Vec<H>, mut a: u8) {{ {body} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_operands_with_change_after_an_element_then_returns_the_element_read_before_it() {
        let cases = [
            ("g(v[0], c(1));", "G(elementAt(v, 0), C(1))"),
            ("g(v[0], a);", "G(v[0], a)"),
            (
                "g(v[0], { v[0] = 1; a });",
                "var value uint = v[0]
                var value2 uint
                {
                v[0] = 1
                value2 = a
                }
                G(value, value2)",
            ),
            (
                "g(v.len(), { v.push(1); a });",
                "var value2 uint = uint(len(v))
                var value uint
                {
                v = append(v, 1)
                value = a
                }
                G(value2, value)",
            ),
            (
                "g(m.len(), { m.remove(&1); a });",
                "var value uint = uint(len(m))
                var value2 uint
                {
                delete(m, 1)
                value2 = a
                }
                G(value, value2)",
            ),
            (
                "v[0] == c(1) && a == 1;",
                "_ = elementAt(v, 0) == C(1) && a == 1",
            ),
            ("vec![v[0], c(1)];", "_ = []uint{elementAt(v, 0), C(1)}"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn c(a: usize) -> usize {{ a }} fn g(a: usize, b: usize) -> bool {{ true }} fn f(mut v: Vec<usize>, mut m: HashMap<usize, usize>, mut a: usize) {{ {body} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }
}
