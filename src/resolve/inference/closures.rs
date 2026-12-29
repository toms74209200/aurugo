use std::collections::{BTreeSet, HashSet};
use std::iter;
use std::ops::Range;

use crate::error::{Error, Reason};
use crate::program::{
    Call, Callee, Closure, Copied, Effect, Expr, Kind, LocalId, Root, Statement, Step, Usage,
};
use crate::resolve::flow::{Event, Held};
use crate::resolve::generics::LibraryTrait;
use crate::resolve::inference::fitting::Fit;
use crate::resolve::inference::matching::Matched;
use crate::resolve::inference::references::OpenPlace;
use crate::resolve::inference::statements::Evaluated;
use crate::resolve::inference::unsettled::Unsettled;
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::names::Namespace;
use crate::resolve::unknowns::{
    Changes, FunctionSlots, Identity, Inferred, Origin, SlotOf, Unknown, Value,
};
use crate::syntax::{self, Capturing};

#[derive(Clone, Copy)]
pub(super) enum Due {
    Nothing,
    Value(Inferred),
    Undecided,
}

impl Due {
    pub(super) fn value(self) -> Option<Inferred> {
        match self {
            Due::Value(ty) => Some(ty),
            Due::Nothing | Due::Undecided => None,
        }
    }
}

pub(super) struct Captured {
    line: usize,
    capturing: Capturing,
    pub(super) copied: Copied,
    usage: Usage,
    changes_inside: Range<usize>,
    replaced_until: usize,
    used_until: usize,
    closure: Identity,
}

pub(super) struct Replaced {
    root: Root,
    is_in_box: bool,
    used_before: Vec<usize>,
}

#[derive(PartialEq)]
enum State {
    OfLocal(LocalId),
    OfClosure(Identity),
}

type OpenClosure = Closure<Inferred, Unknown>;

impl Inference<'_> {
    pub(super) fn local(&self, name: &str) -> Option<LocalId> {
        let block = self.types().scope.block_with(Namespace::Values, name);
        let hidden = block.map_or(0, |block| block.outside);
        let mut visible = self.visible[hidden..].iter().rev();
        visible.find(|id| self.locals[id.0].0 == name).copied()
    }

    pub(super) fn read(&mut self, line: usize, id: LocalId) -> OpenExpr {
        self.flow.takes(Event::Read {
            line,
            of: Held::Local(id),
        });
        self.used(id)
    }

    pub(super) fn copied(&mut self, line: usize, id: LocalId) -> OpenExpr {
        self.flow.takes(Event::Copied {
            line,
            of: Held::Local(id),
        });
        self.used(id)
    }

    pub(super) fn used(&mut self, id: LocalId) -> OpenExpr {
        self.reads.push(id);
        let ty = self.locals[id.0].1;
        self.uses.push(ty);
        let kind = Kind::Local(id);
        Expr { ty, kind }
    }

    pub(super) fn copied_from_behind(&mut self, line: usize, ty: Inferred) {
        let of = Held::BehindReference(ty);
        self.flow.takes(Event::Copied { line, of });
    }

    pub(super) fn lends(&mut self, operand: &OpenExpr) {
        let from = match operand.kind {
            Kind::Local(local) => Some(local),
            _ => None,
        };
        self.lent_from.push((operand.ty, from));
    }

    pub(super) fn second_state(&self) -> Option<Error> {
        let itself = |ty| match self.unknowns.found(ty) {
            Inferred::Reference(_) | Inferred::MutableReference(_) => None,
            Inferred::Value(value) => self.with_its_own_state(value),
        };
        let state = |held| match held {
            Held::Local(local) => {
                let (_, value) = self.unknowns.behind(self.locals[local.0].1);
                let closure = self.with_its_own_state(value);
                closure.map(|_| State::OfLocal(local))
            }
            Held::BehindReference(ty) => itself(ty).map(State::OfClosure),
        };
        let replaced = |local: LocalId| {
            let closure = itself(self.locals[local.0].1);
            let lent_only_by_it = closure.filter(|closure| {
                let mut lent = self.lent_from.iter();
                lent.all(|(ty, from)| *from == Some(local) || itself(*ty) != Some(*closure))
            });
            let behind = lent_only_by_it.map(State::OfClosure);
            iter::once(State::OfLocal(local)).chain(behind).collect()
        };
        let (line, of) = self.flow.used_after_a_copy(state, replaced)?;
        let construct = "copy of a closure that changes what it captured";
        let name = match of {
            Held::Local(local) => self.locals[local.0].0.clone(),
            Held::BehindReference(_) => "closure".to_string(),
        };
        let reason = Reason::Meaning { construct, name };
        Some(Error { line, reason })
    }

    fn with_its_own_state(&self, value: Value) -> Option<Identity> {
        let Value::Function(slots) = value else {
            return None;
        };
        let Effect::OnlyItself = self.unknowns.effect(slots.identity) else {
            return None;
        };
        let closure = self.unknowns.last_identity(slots.identity);
        let captured = self.captured.iter();
        let mut captured =
            captured.filter(|captured| self.unknowns.last_identity(captured.closure) == closure);
        let is_copy = captured.all(|captured| match captured.capturing {
            Capturing::AsUsed => false,
            Capturing::ByMove => {
                let ty = self.locals[captured.copied.of.0].1;
                self.has(ty, LibraryTrait::Copy) != Fit::No
            }
        });
        is_copy.then_some(closure)
    }

    pub(super) fn called_value(
        &mut self,
        line: usize,
        name: &str,
        callee: OpenExpr,
        arguments: &[syntax::Expr],
    ) -> Result<Evaluated, Error> {
        let unsupported = |construct| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        };
        let open = |slot| Inferred::Value(Value::Open(slot));
        let slots = match self.unknowns.behind(callee.ty).1 {
            Value::Function(slots) => slots,
            Value::Open(_) => return unsupported("call of a value without a known type"),
            Value::Box(_) => return unsupported("call of a Box"),
            _ => {
                let reason = Reason::Types;
                return Err(Error { line, reason });
            }
        };
        let types: Vec<Inferred> = slots.parameters.types().collect();
        if types.len() != arguments.len() {
            return unsupported("number of arguments for");
        }
        let arguments = arguments.iter().zip(types);
        let arguments = arguments.map(|(argument, ty)| self.passed(argument, ty));
        let arguments: Vec<OpenExpr> = arguments.collect::<Result<_, _>>()?;
        self.uses.push(callee.ty);
        let result = slots.result.map(|result| {
            let origin = Origin {
                line,
                of: SlotOf::Call,
            };
            open(self.unknowns.slot(origin, Some(open(result))))
        });
        let check = match result.map(|ty| self.unknowns.found(ty)) {
            Some(Inferred::MutableReference(_)) => Self::leaving,
            _ => Self::staying,
        };
        arguments
            .iter()
            .try_for_each(|argument| check(self, line, argument))?;
        let callee = Callee::Value(Box::new(callee));
        let call = Call { callee, arguments };
        Ok(match result {
            None => Statement::Call(call).into(),
            Some(ty) => {
                let kind = Kind::Call(call);
                Expr { ty, kind }.into()
            }
        })
    }

    pub(super) fn item(
        &mut self,
        path: &syntax::Path,
        expected: FunctionSlots,
    ) -> Result<OpenExpr, Error> {
        let line = path.last.name.line;
        let names = expected.parameters.types().enumerate();
        let names: Vec<String> = names.map(|(position, _)| position.to_string()).collect();
        let arguments = names.iter().map(|name| syntax::Expr {
            line,
            kind: syntax::Kind::Local(name.clone()),
        });
        let kind = syntax::Kind::Path {
            path: path.clone(),
            fields: syntax::Fields::Tuple(arguments.collect()),
        };
        let parameters = names.into_iter().map(|name| syntax::ClosureParameter {
            pattern: syntax::Pattern {
                line,
                form: syntax::PatternForm::Binding(name),
            },
            ty: None,
        });
        let called = syntax::Closure {
            capturing: Capturing::AsUsed,
            parameters: parameters.collect(),
            result: None,
            body: Box::new(syntax::Expr { line, kind }),
        };
        let (ty, closure) = self.closure(line, &called, Some(expected))?;
        for parameter in &closure.parameters {
            self.locals[parameter.0].0 = "value".to_string();
        }
        let kind = Kind::Closure(closure);
        Ok(Expr { ty, kind })
    }

    pub(super) fn value_of_local(
        &mut self,
        (line, name): (usize, &str),
        id: LocalId,
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let found = self.unknowns.found(self.locals[id.0].1);
        let called = self.unknowns.expected_function(expected);
        let called = called.filter(|expected| {
            matches!(found, Inferred::Value(Value::Function(slots))
                if slots.result.is_some() != expected.result.is_some())
        });
        let Some(called) = called else {
            let read = self.copied(line, id);
            let is_shared = expected.is_some_and(|expected| self.expects_shared(expected));
            return Ok(match found {
                Inferred::MutableReference(_) if is_shared => {
                    self.as_shared(line, Unsettled::local(id, read.ty))
                }
                Inferred::MutableReference(_)
                    if !expected
                        .is_some_and(|expected| self.is_behind_more_boxes(read.ty, expected)) =>
                {
                    self.reborrowed(id, read.ty)
                }
                _ => read,
            });
        };
        let text = name.to_string();
        let path = syntax::Path::from(syntax::Name { line, text });
        let calling = self.item(&path, called)?;
        self.copied(line, id);
        Ok(calling)
    }

    pub(super) fn copies(&self) -> Result<Vec<(Copied, Usage)>, Error> {
        let copies = self.captured.iter().map(|captured| {
            let of = captured.copied.of;
            let changes = &captured.changes_inside;
            let unsupported = |construct| {
                let name = self.locals[of.0].0.clone();
                let reason = Reason::Meaning { construct, name };
                let line = captured.line;
                Error { line, reason }
            };
            let is_copied = match captured.capturing {
                Capturing::ByMove => self.changes[changes.start..].contains(&Root::Itself(of)),
                Capturing::AsUsed => {
                    let mut replaced = self.replaced_while_used(captured, of);
                    if replaced.clone().any(|replaced| replaced.is_in_box) {
                        return Err(unsupported(
                            "change in a Box before the last use of a closure",
                        ));
                    }
                    replaced.next().is_some()
                }
            };
            let mut changed = self.changes[changes.clone()].iter();
            let is_shared = captured.capturing == Capturing::AsUsed
                && changed.any(|root| match root {
                    Root::Itself(local) => *local == of,
                    Root::Behind(local) => self.bound_through(*local).any(|local| local == of),
                });
            if is_copied && is_shared {
                let construct = "replacement before the last use of a closure that changes";
                return Err(unsupported(construct));
            }
            Ok(is_copied.then_some((captured.copied, captured.usage)))
        });
        copies.filter_map(Result::transpose).collect()
    }

    pub(super) fn opened_before_a_new_target(&self) -> HashSet<LocalId> {
        let still_open = self.still_open.iter().copied();
        let still_open =
            still_open.filter(|local| self.is_changed_in(0..self.changes.len(), *local));
        let captured = self.captured.iter().filter(|captured| {
            self.is_changed_in(captured.changes_inside.clone(), captured.copied.of)
        });
        let opened = captured.flat_map(|captured| {
            let opened = self.opened_through(captured.copied.of);
            opened.filter(move |local| {
                self.opened_behind(*local).is_some_and(|reference| {
                    let mut replaced = self.replaced_while_used(captured, reference);
                    replaced.any(|replaced| replaced.root == Root::Itself(reference))
                })
            })
        });
        still_open.chain(opened).collect()
    }

    fn is_changed_in(&self, changes: Range<usize>, sought: LocalId) -> bool {
        let changed = self.changes[changes].iter();
        let changed = changed.filter_map(|root| match root {
            Root::Behind(local) => Some(*local),
            Root::Itself(_) => None,
        });
        let mut changed = changed.flat_map(|local| self.opened_through(local));
        changed.any(|local| local == sought)
    }

    fn replaced_while_used<'r>(
        &'r self,
        captured: &'r Captured,
        local: LocalId,
    ) -> impl Iterator<Item = &'r Replaced> + Clone {
        let closure = self.unknowns.last_identity(captured.closure);
        let replaced = self.replaced[captured.replaced_until..].iter();
        replaced.filter(move |replaced| {
            let since = replaced.used_before.iter().copied();
            let since = since.filter(|before| *before >= captured.used_until).min();
            let uses = since.map_or(&[][..], |before| &self.uses[before..]);
            let mut uses = uses.iter();
            replaced.root.local() == local
                && uses.any(|ty| self.held_by(*ty, HashSet::new()).contains(&closure))
        })
    }

    fn held_by(&self, ty: Inferred, held: HashSet<Identity>) -> HashSet<Identity> {
        let functions = self.unknowns.functions_run_by(ty).into_iter();
        functions.fold(held, |mut held, function| {
            if !held.insert(function) {
                return held;
            }
            let captured = self.unknowns.captured_by(function).iter();
            captured.fold(held, |held, ty| self.held_by(*ty, held))
        })
    }

    pub(super) fn replaced(&mut self, place: &OpenPlace) {
        self.changing(place);
        let mut steps = place.steps.iter();
        if let (Root::Itself(local), []) = (place.root, &place.steps[..]) {
            self.flow.takes(Event::NewValue { of: local });
        }
        if steps.all(|step| matches!(step, Step::Field(..) | Step::Unboxed(_))) {
            let of_loops = self.loops.iter().map(|enclosing| enclosing.used_before);
            self.replaced.push(Replaced {
                root: place.root,
                is_in_box: place.is_in_box(),
                used_before: of_loops.chain([self.uses.len()]).collect(),
            });
        }
    }

    pub(super) fn parameter(
        &mut self,
        pattern: &syntax::Pattern,
        ty: Inferred,
    ) -> Result<(LocalId, Option<Statement<Inferred, Unknown>>), Error> {
        let outside = self.visible.len();
        let pattern = self.alternative(pattern, Matched::new(ty), outside)?;
        let (local, taken_apart) = self.introduced(pattern, ty);
        Ok((local.unwrap_or_else(|| self.hidden(ty)), taken_apart))
    }

    pub(super) fn closure(
        &mut self,
        line: usize,
        source: &syntax::Closure,
        expected: Option<FunctionSlots>,
    ) -> Result<(Inferred, OpenClosure), Error> {
        let unsupported = |construct| {
            let name = "closure".to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let parameters = source.parameters.iter();
        let (types, due) = match expected {
            Some(FunctionSlots {
                parameters, result, ..
            }) => {
                let open = |slot| Inferred::Value(Value::Open(slot));
                let due = result.map_or(Due::Nothing, |slot| Due::Value(open(slot)));
                (parameters.types().collect(), due)
            }
            None => {
                let open = parameters.map(|parameter| self.unknowns.open(parameter.pattern.line));
                (open.collect::<Vec<_>>(), Due::Undecided)
            }
        };
        if types.len() != source.parameters.len() {
            return Err(unsupported("number of parameters for"));
        }
        let due = match &source.result {
            None => due,
            Some(written) => {
                let written = self.written_type(written)?;
                match (due, written) {
                    (Due::Undecided, Inferred::UNIT) => Due::Nothing,
                    (Due::Undecided, written) => Due::Value(written),
                    (Due::Nothing | Due::Value(_), written) => {
                        self.same(line, written, due.value().unwrap_or(Inferred::UNIT))?;
                        due
                    }
                }
            }
        };

        let visible = self.visible.len();
        let changes_before = self.changes.len();
        let replaced_before = self.replaced.len();
        let first = LocalId(self.locals.len());
        let around = self.flow.enters_closure();
        let due = std::mem::replace(&mut self.due, due);
        let loops = std::mem::take(&mut self.loops);
        let is_in_closure = std::mem::replace(&mut self.is_in_closure, true);
        let reads = std::mem::take(&mut self.reads);
        let parameters = source.parameters.iter().zip(&types);
        let parameters = parameters.map(|(parameter, expected)| {
            let line = parameter.pattern.line;
            if let Some(written) = &parameter.ty {
                let written = self.written_type(written)?;
                self.same(line, written, *expected)?;
            }
            self.parameter(&parameter.pattern, *expected)
        });
        let parameters: Vec<_> = parameters.collect::<Result<_, _>>()?;
        let (parameters, taken_apart): (_, Vec<_>) = parameters.into_iter().unzip();
        let body = self.evaluated(&source.body, self.due.value())?;
        let body = self.returned(source.body.line, body)?;
        let reads = std::mem::replace(&mut self.reads, reads);
        self.loops = loops;
        self.is_in_closure = is_in_closure;
        let due = std::mem::replace(&mut self.due, due);
        self.flow.leaves_closure(source.capturing, around);
        self.visible.truncate(visible);

        let replaced = self.replaced[replaced_before..].iter();
        let replaced = replaced.map(|replaced| {
            let of_loops = self.loops.iter().map(|enclosing| enclosing.used_before);
            Replaced {
                root: replaced.root,
                is_in_box: replaced.is_in_box,
                used_before: of_loops.chain([self.uses.len()]).collect(),
            }
        });
        let replaced: Vec<_> = replaced.collect();
        self.replaced.extend(replaced);
        let changes_inside = changes_before..self.changes.len();
        let changed = self.changes[changes_inside.clone()].iter();
        let changed = changed.filter(|root| root.local() < first);
        let read_outside = reads.iter().filter(|local| **local < first).copied();
        let used = read_outside.chain(changed.clone().map(|root| root.local()));
        let captured: BTreeSet<LocalId> = used.collect();
        let (behind, changed): (Vec<Root>, Vec<Root>) =
            changed.partition(|root| matches!(root, Root::Behind(_)));
        let [behind, changed] = [behind, changed].map(|roots| {
            let locals = roots.into_iter().map(Root::local);
            locals.collect::<BTreeSet<LocalId>>()
        });
        self.changed_behind_by_closures.extend(&behind);
        let read: HashSet<LocalId> = reads.iter().copied().collect();
        self.reads.extend(reads);
        let (itself, others) = match source.capturing {
            Capturing::AsUsed => (BTreeSet::new(), &changed | &behind),
            Capturing::ByMove => {
                for local in &captured {
                    self.copied(line, *local);
                }
                (changed, behind)
            }
        };
        let types_of_captured = captured.iter().map(|local| self.locals[local.0].1);
        let effect = match (others.is_empty(), itself.is_empty()) {
            (false, _) => Effect::Outside,
            (true, false) => Effect::OnlyItself,
            (true, true) => Effect::Nothing,
        };
        let changes = Changes {
            effect,
            captured: types_of_captured.collect(),
        };
        let slots = self.unknowns.function(line, types, due.value());
        self.unknowns.changes(slots.identity, changes);
        let copies = captured.into_iter().map(|of| {
            let to = LocalId(self.locals.len());
            let (name, ty) = self.locals[of.0].clone();
            let ty = match (source.capturing, self.unknowns.found(ty)) {
                (Capturing::AsUsed, Inferred::MutableReference(to)) => Inferred::Reference(to),
                _ => ty,
            };
            self.locals.push((name, ty));
            let copied = Copied { of, to };
            self.captured.push(Captured {
                line,
                capturing: source.capturing,
                copied,
                usage: match read.contains(&of) {
                    true => Usage::Read,
                    false => Usage::OnlyChanged,
                },
                changes_inside: changes_inside.clone(),
                replaced_until: self.replaced.len(),
                used_until: self.uses.len(),
                closure: slots.identity,
            });
            copied
        });
        self.shared.extend(&others);
        let taken_apart = taken_apart.into_iter().flatten();
        let closure = Closure {
            copies: copies.collect(),
            parameters,
            result: due.value(),
            body: Evaluated {
                statements: taken_apart.chain(body.statements).collect(),
                end: body.end,
            }
            .into(),
        };
        let ty = Inferred::Value(Value::Function(slots));
        Ok((ty, closure))
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::program::{ChangedBy, Effect, Type, Usage};
    use crate::resolve::resolve;

    #[test]
    fn when_resolve_with_closure_then_returns_program_only_if_its_types_fit() {
        let cases = [
            ("let g = |a| a + 1; let b: u64 = g(2);", true),
            ("let g = |a: u8, b| a + b; let c: u8 = g(1, n);", true),
            ("let g = |a: u8, b| a + b; let c: i8 = g(1, n);", false),
            ("let g = |a| -> u8 { a }; g(n);", true),
            ("let g = |a| -> u8 { a }; g(true);", false),
            ("let g = || -> () { n }; g();", false),
            ("let g = || -> () { h(n) }; g();", true),
            ("let g = || {}; let b: () = g();", true),
            (
                "let g = |a| { if a { return 1; } n }; let b: u8 = g(true);",
                true,
            ),
            ("let g = |a| { if a { return true; } n };", false),
            ("let g = |a| { if a { return; } n };", false),
            ("let g = |a| { if a { return; } h(n) }; g(true);", true),
            ("let g = |a| { if a { return n; } h(n) };", false),
            ("let g = || panic!(); g();", true),
            ("let g; g = |a: u8| a; g(n);", true),
            (
                "let g = |(a, b): (u8, bool)| if b { a } else { n }; g((1, true));",
                true,
            ),
            ("let g = |&a: &u8| a; g(&n);", true),
            ("let g = |_| n; g(true);", true),
            ("let g = |a: u8| a; let i = &g; i(n); (*i)(n);", true),
            ("t(|a| a + n);", true),
            ("t(|a| { h(a); });", false),
            ("t(|a: bool| n);", false),
            ("t(|a| -> bool { true });", false),
            ("t(|a| -> bool { panic!() });", false),
            ("u(|a| -> u8 { panic!() });", false),
            ("let g = |a: u8| -> () {}; u(g);", true),
            ("let g = |z: u8| z; h(z);", false),
            ("t(|a| { return a });", true),
            ("u(|a| a == n);", false),
            ("u(|a| -> () {});", true),
            ("u(|a| -> u8 { a });", false),
            ("u(|a| h(a));", true),
            ("w(|| {});", true),
            ("w(|| { return; });", true),
            ("w(|| n);", true),
            ("let g = |a: u8| a; t(&g);", true),
            (
                "let g = |a: u8| h(a); x(g); x(&g); x(if n == 1 { g } else { g });",
                true,
            ),
            ("let g = |a: u8| m(()); u(g);", true),
            ("let g = |a: u8| {}; t(g);", false),
            ("t(k); t(S::of); t(m); u(h); w(|| ());", true),
            ("t(h);", false),
            ("u(k);", false),
            ("let k = |a: u8| a == 1; let b: bool = k(n);", true),
            (
                "let g = |o: Option<u8>| -> Option<u8> { Some(o? + 1) }; g(None);",
                true,
            ),
            ("let b = n; (b)(1);", false),
            ("e(|| i += 1); i = 5; e(|| i += 1);", true),
            (
                "let mut a = || i += 1; let mut b = || a(); b(); i = 5; e(|| {});",
                true,
            ),
            (
                "let mut a = || i += 1; a(); i = 5; let mut b = || {}; b();",
                true,
            ),
            (
                "let mut a = || i += 1; let mut b = || a(); let mut c = || b(); c(); i = 5;",
                true,
            ),
            (
                "let mut a = || i += 1; let mut b = || a(); let mut c = || b(); i = 5; c();",
                false,
            ),
            ("o.and_then(|a| { let b = o?; Some(a + b) });", true),
            ("o.and_then(|a| { let b = r?; Some(a + b) });", false),
        ];
        for (body, is_resolved) in cases {
            let source = format!(
                "struct S(u8); impl S {{ fn of(a: u8) -> u8 {{ a }} }}
                fn t(a: impl Fn(u8) -> u8) {{}} fn u(a: impl FnMut(u8)) {{}} fn w<T>(a: impl FnOnce() -> T) {{ let b: () = v(a()); }}
                fn v<T>(a: T) {{}} fn x<T>(a: impl Fn(u8) -> T) {{}} fn h(a: u8) {{}} fn k(a: u8) -> u8 {{ a }} fn m<T>(a: T) -> T {{ a }}
                fn e(mut a: impl FnMut()) {{}} fn f(n: u8, o: Option<u8>, r: Result<u8, u8>) {{ let mut i = 0;\n{body} }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.is_ok(), is_resolved, "{body}: {found:?}");
        }
    }

    #[test]
    fn when_resolve_with_unsupported_use_of_closure_then_returns_construct_with_its_line() {
        let copy = "copy of a closure that changes what it captured";
        let assignment = "replacement before the last use of a closure that changes";
        let in_box = "change in a Box before the last use of a closure";
        let cases = [
            (
                "let own = move || n += 1; let a = own;\nown();",
                copy,
                "own",
            ),
            ("let own = move || n += 1; t(own);\nt(own);", copy, "own"),
            (
                "let own = move || n += 1; let a = own; t(a);\nt(a);",
                copy,
                "a",
            ),
            ("let own = move || n += 1; loop {\nt(own); }", copy, "own"),
            ("let own = move || n += 1; let a = ||\nt(own);", copy, "own"),
            (
                "let own = move || n += 1; let a = move || own();\nown();",
                copy,
                "own",
            ),
            (
                "let own = move || n += 1; let a = move || own(); t(a);\nt(a);",
                copy,
                "a",
            ),
            (
                "let a =\n|| { v.push(1); v }; v = vec![]; a();",
                assignment,
                "v",
            ),
            (
                "let a =\n|| { v.push(1); v }; let b = || a(); v = vec![]; b();",
                assignment,
                "v",
            ),
            (
                "let a =\n|| { v.push(1); v }; let b = &a; v = vec![]; b();",
                assignment,
                "v",
            ),
            (
                "m(\n|| { v.push(1); v }, { v = vec![]; 1 });",
                assignment,
                "v",
            ),
            (
                "let a =\n|| { v.push(1); v }; m(a, { v = vec![]; 1 });",
                assignment,
                "v",
            ),
            (
                "let a =\n|b: u8| { v.push(b); v }; a({ v = vec![]; 1 });",
                assignment,
                "v",
            ),
            (
                "let a =\n|| { r.n = 1; r.q.a }; r.q.set(2); a();",
                assignment,
                "r",
            ),
            ("r.q.run(\n|| { r.n = 1; r.q.a });", assignment, "r"),
            (
                "let a =\n|| { r.n = 1; r.q.a }; loop { a(); let b = || r.q.a = 2; b(); }",
                assignment,
                "r",
            ),
            (
                "let a = || {}; let b = &a;\ni(b);",
                "result other than expected of a referenced",
                "closure",
            ),
            (
                "let own = move || { n += 1; }; i(own);\ni(own);",
                copy,
                "own",
            ),
            (
                "let a =\n|| { v.push(1); v }; loop { a(); v = vec![]; }",
                assignment,
                "v",
            ),
            (
                "let a =\n|| Some(v?);",
                "operator in a closure without a known result",
                "?",
            ),
            ("t(\n|a| a);", "number of parameters for", "closure"),
            (
                "let a = |b: u8| b;\na(1, 2);",
                "number of arguments for",
                "a",
            ),
            (
                "let a = |b: u8| b;\n(a)();",
                "number of arguments for",
                "closure",
            ),
            (
                "let a = |b| {\nb(1) };",
                "call of a value without a known type",
                "b",
            ),
            ("loop { let a = || {\nbreak }; }", "place of", "break"),
            ("'b: loop { let a = || {\ncontinue 'b }; }", "label", "'b"),
            (
                "let mut b = Box::new(&n); let a =\n|| **b; *b = &1; a();",
                in_box,
                "b",
            ),
            (
                "let mut b = Box::new((n, 1)); loop { let a =\n|| b.0; b.1 = 2; a(); }",
                in_box,
                "b",
            ),
            (
                "let mut b = Box::new((n, 1)); let b = &mut b; let a =\n|| b.0; let c = &mut b.1; a();",
                in_box,
                "b",
            ),
            (
                "let mut b = Box::new((n, 1)); let a =\n|| b.0; loop { a(); let mut c = || b.1 = 2; c(); }",
                in_box,
                "b",
            ),
            ("let a = Box::new(n);\na();", "call of a Box", "a"),
            ("let a = || n;\na.b();", "method of a closure", "b"),
            ("let a = || n;\na.b;", "field of a closure", "b"),
            ("let a = || n;\na.clone();", "clone of", "closure"),
            ("let a = || n;\na == a;", "equality of", "closure"),
            ("let a =\nSome(|| n);", "closure inside", "Some"),
            ("let a =\n(1, || n);", "closure inside", "(..)"),
            ("let a:\n&[_] = &vec![|| n];", "closure inside", "[_]"),
            ("let a =\n|| || n;", "closure inside", "|..|"),
            ("let a =\n|b| b; a(|| n);", "closure inside", "|..|"),
            ("let a =\n&mut || n;", "closure inside", "&mut"),
            ("v.iter()\n.map(|a| || n).count();", "closure inside", "map"),
            ("let a =\nt;", "function as a value", "t"),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "struct Q {{ a: u8 }} struct R {{ n: u8, q: Q }}
                impl Q {{ fn set(&mut self, a: u8) {{}} fn run(&mut self, a: impl FnMut() -> u8) {{}} }}
                fn m(a: impl FnMut() -> Vec<u8>, b: u8) {{}} fn i<T>(a: impl FnMut() -> T) {{}}
                fn t(a: impl FnMut()) {{}} fn f(mut n: u8, mut v: Vec<u8>, mut r: R) {{ {body} }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line: 5, reason }), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_repeated_use_of_closure_then_returns_program_if_it_has_no_state_of_its_own()
     {
        let cases = [
            "let a = move || { n; }; let b = a; t(a); t(b); loop { t(a); }",
            "let own = move || n += 1; own(); own(); (own)(); t(own);",
            "let own = move || n += 1; loop { own(); }",
            "loop { let own = move || n += 1; t(own); }",
            "let a = || { let own = move || n += 1; t(own); }; a(); a();",
            "let a = || { n = 1; h(n) }; let b = || a(); b();",
            "loop { let own; own = move || n += 1; t(own); }",
            "let a = move || { let mut b = n; b += 1; h(b) }; t(a); t(a);",
            "let a = || v.push(1); a(); v = vec![]; v.push(2);",
            "let a = || v.push(1); loop { a(); } loop { v = vec![]; }",
            "loop { let a = || v.push(1); a(); v = vec![]; }",
            "let a = || v.push(1); v[0] = 1; a();",
        ];
        for body in cases {
            let source = format!(
                "fn h(a: u8) {{}} fn t(a: impl FnMut()) {{}} fn f(mut n: u8, mut v: Vec<u8>) {{ {body} }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), None, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_closure_in_the_first_local_then_returns_program() {
        let source = "fn t(a: impl FnMut()) {} fn f() { let own; let mut n = 0; own = move || n += 1; t(own); }";
        let found = resolve(&parse(0, source).unwrap().items.into());
        assert_eq!(found.err(), None);
    }

    #[test]
    fn when_resolve_with_closure_after_a_new_target_then_returns_what_was_opened_before() {
        let cases = [
            (
                "let mut d = { let A(n) = o else { return }; move || *n += 1 }; o = h; d();",
                vec!["n"],
            ),
            (
                "let mut d = { let A(n) = o else { return }; || *n += 1 }; o = h; d();",
                vec!["n"],
            ),
            (
                "let mut d = { let A(n) = &mut *o else { return }; move || *n += 1 }; o = h; d();",
                vec!["n"],
            ),
            (
                "let mut d = { let A(n) = &mut p.e else { return }; move || *n += 1 }; p = q; d();",
                vec!["n"],
            ),
            (
                "let mut d = { let A(n) = o else { return }; let m = &mut *n; move || *m += 1 }; o = h; d();",
                vec!["n"],
            ),
            (
                "let mut d = { let N(a) = o else { return }; let P(n) = a else { return }; move || *n += 1 }; o = h; d();",
                vec!["a"],
            ),
            (
                "let mut d = { let N(a) = o else { return }; move || if let P(n) = a { *n += 1; } }; o = h; d();",
                vec!["a"],
            ),
            (
                "let mut d = { let A(n) = o else { return }; let mut c = move || *n += 1; move || c() }; o = h; d();",
                vec!["n"],
            ),
            (
                "let mut d = { let A(n) = o else { return }; same(move || *n += 1) }; o = h; d();",
                vec!["n"],
            ),
            (
                "let mut d = { let A(n) = o else { return }; v.iter().map(move |a| { *n += a; *n }) }; o = h; d.next();",
                vec!["n"],
            ),
            (
                "let mut d = { let A(n) = o else { return }; move || *n += 1 }; for a in 0..2 { d(); if a == 1 { o = h; break; } } d();",
                vec!["n"],
            ),
            (
                "let mut d = { let A(n) = o else { return }; move || *n += 1 }; d(); o = h;",
                vec![],
            ),
            (
                "if let A(n) = o { let mut d = || *n += 1; d(); } o = h; let c = || 1; c();",
                vec![],
            ),
            (
                "let d = { let A(n) = o else { return }; *n += 1; move || *n }; o = h; d();",
                vec![],
            ),
            (
                "let mut d = { let A(n) = &mut p.e else { return }; move || *n += 1 }; p.f = 1; d();",
                vec![],
            ),
            (
                "let mut d = { let A(n) = &mut *p.b else { return }; move || *n += 1 }; p = q; d();",
                vec!["n"],
            ),
            (
                "let mut d = { let A(n) = &mut p.i.0 else { return }; move || *n += 1 }; p = q; d();",
                vec!["n"],
            ),
            (
                "let mut d = { let A(n) = &mut (*p.i).0 else { return }; move || *n += 1 }; p.i.1 = 1; d();",
                vec![],
            ),
            (
                "let mut d = { let N(a) = o else { return }; let L(l) = a else { return }; let P(n) = &mut **l else { return }; move || *n += 1 }; o = h; d();",
                vec![],
            ),
            ("if let A(n) = &mut p.i.0 { p = q; *n += 1; }", vec!["n"]),
            ("if let A(n) = &mut p.i.0 { *n += 1; p = q; }", vec!["n"]),
            (
                "if let N(a) = &mut p.i.0 { let P(n) = a else { return }; p = q; *n += 1; }",
                vec!["a"],
            ),
            (
                "if let A(n) = &mut p.i.0 { bump(n, { p = q; 4 }); }",
                vec!["n"],
            ),
            (
                "if let V(w) = &mut p.i.0 { w.push({ p = q; 4 }); }",
                vec!["w"],
            ),
            ("if let A(n) = &mut p.i.0 { p = q; p.f = *n; }", vec![]),
            ("if let A(n) = &mut p.i.0 { *n += 1; } p = q;", vec![]),
            (
                "let mut d = move || if let A(n) = o { *n += 1; }; o = h; d();",
                vec![],
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum I {{ P(u8), L(Box<I>), Q }} enum E {{ A(u8), N(I), V(Vec<u8>), B }} use E::*; use I::*; struct S {{ e: E, b: Box<E>, i: Box<(E, u8)>, f: u8 }}
                fn same<F: FnMut()>(f: F) -> F {{ f }} fn bump(n: &mut u8, k: u8) {{ *n += k; }}
                fn f<'a>(mut o: &'a mut E, h: &'a mut E, mut p: &'a mut S, q: &'a mut S, v: &'a [u8]) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let locals = program.functions[2].locals.iter();
            let opened = locals.filter(|local| local.changed_by == ChangedBy::AfterANewTarget);
            let opened: Vec<&str> = opened.map(|local| local.name.as_str()).collect();
            assert_eq!(opened, expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_closure_that_matches_an_old_target_then_returns_error_if_it_changes_it() {
        let cases = [
            ("if let Some(n) = m { *n += 1; }", Some("m")),
            ("if let Some(n) = m { let i = n; *i += 1; }", Some("m")),
            (
                "if let Some(n) = m { let i = &mut *n; *i += 1; }",
                Some("m"),
            ),
            ("if let E::A(n) = e { *n += 1; }", Some("e")),
            ("if let E::A(n) = &mut *e { *n += 1; }", Some("e")),
            ("let (n, _) = p; *n += 1;", Some("p")),
            ("if let Some(n) = m { i = *n; }", None),
            (
                "if let Some(n) = m { let mut j = *n; j += 1; i = j; }",
                None,
            ),
            ("let (n, _) = p; i += *n;", None),
        ];
        for (body, name) in cases {
            let source = format!(
                "enum E {{ A(u8), B }} fn f<'a>(mut m: &'a mut Option<u8>, k: &'a mut Option<u8>, mut e: &'a mut E, g: &'a mut E, mut p: &'a mut (u8, u8), q: &'a mut (u8, u8)) {{
                    let mut i = 0; let mut d =\n|| {{ {body} }}; m = k; e = g; p = q; d(); }}"
            );
            let construct = "replacement before the last use of a closure that changes";
            let expected = name.map(|name| {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 3, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_new_target_beside_a_closure_given_back_then_returns_error_if_it_runs() {
        let cases = [
            ("let mut d = same(\n|| *o += 1); o = h; d();", Some("o")),
            (
                "let mut d = same(same(\n|| *o += 1)); o = h; d();",
                Some("o"),
            ),
            ("let mut d = s.give(\n|| *o += 1); o = h; d();", Some("o")),
            (
                "let mut d = S::<u8>::of(\n|| *o += 1); o = h; d();",
                Some("o"),
            ),
            (
                "let mut d = loop { break same(\n|| *o += 1); }; o = h; d();",
                Some("o"),
            ),
            (
                "let c =\n|| *o += 1; let mut d = if b { same(c) } else { c }; o = h; d();",
                Some("o"),
            ),
            (
                "let mut d = same(\n|| *o += 1); let mut e = move || d(); o = h; e();",
                Some("o"),
            ),
            (
                "let mut d = same(\n|| *o += 1); loop { d(); if b { o = h; break; } } d();",
                Some("o"),
            ),
            ("run(same(\n|| *o += 1), { o = h; 1 });", Some("o")),
            (
                "let d = v.iter().map(with(\n|n| { *o += n; *n })); o = h; d.count();",
                Some("o"),
            ),
            (
                "let mut d = first(\n|| *o += 1, || *p += 1); o = h; d();",
                Some("o"),
            ),
            (
                "let mut d = first(|| *o += 1, || *p += 1); p = h; d();",
                None,
            ),
            ("let mut d = same(|| *o += 1); d(); o = h;", None),
            ("run(same(|| *o += 1), 1); o = h;", None),
            ("let mut d = same(move || *o += 1); o = h; d();", None),
        ];
        for (body, name) in cases {
            let source = format!(
                "struct S<T>(T); impl<T> S<T> {{ fn give<F: FnMut()>(&self, f: F) -> F {{ f }} fn of<F: FnMut()>(f: F) -> F {{ f }} }}
                fn same<F: FnMut()>(f: F) -> F {{ f }} fn with<F: FnMut(&u8) -> u8>(f: F) -> F {{ f }} fn run<F: FnMut()>(mut f: F, a: u8) {{ f(); }}
                fn first<F: FnMut(), G: FnMut()>(f: F, mut g: G) -> F {{ g(); f }}
                fn f<'a>(mut o: &'a mut u8, h: &'a mut u8, mut p: &'a mut u8, s: S<u8>, v: &[u8], b: bool) {{ {body} }}"
            );
            let construct = "replacement before the last use of a closure that changes";
            let expected = name.map(|name| {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 5, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_new_target_beside_a_closure_in_a_chain_then_returns_error_if_it_runs() {
        let consumers = [
            ("t.extend(", ");"),
            ("t.extend(", ".map(|a| a + 1));"),
            ("s.extend(", ".map(|a| a.to_string()));"),
            ("m.extend(", ".map(|a| (a, a)));"),
            ("k.extend(", ");"),
            ("for a in ", " {}"),
            ("", ".collect::<Vec<_>>();"),
            ("", ".sum::<u8>();"),
            ("", ".next();"),
            ("", ".nth(1);"),
            ("", ".fold(0, |a, b| a + b);"),
            ("", ".for_each(|a| {});"),
            ("", ".any(|a| a == 1);"),
        ];
        let construct = "replacement before the last use of a closure that changes";
        for (before, after) in consumers {
            for (chain, end, name) in [
                (
                    "v.iter().map(\n|a| { *o += a; *a }).take({ o = h; 2 })",
                    "",
                    Some("o"),
                ),
                (
                    "v.iter().map(\n|a| { *o += a; *a }).take(2)",
                    "o = h;",
                    None,
                ),
            ] {
                let source = format!(
                    "use std::collections::{{HashMap, HashSet}};
                    fn f<'a>(mut o: &'a mut u8, h: &'a mut u8, v: &[u8], mut t: Vec<u8>, mut s: String, mut m: HashMap<u8, u8>, mut k: HashSet<u8>) {{ {before}{chain}{after} {end} }}"
                );
                let expected = name.map(|name| {
                    let name = name.to_string();
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 3, reason }
                });
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), expected, "{before}{chain}{after}");
            }
        }
    }

    #[test]
    fn when_resolve_with_new_target_after_a_closure_given_back_then_returns_a_copy_if_it_runs() {
        let cases = [
            ("let d = same(|| *o); o = h; d();", 1),
            ("let c = same(|| *o); let d = same(|| c()); o = h; d();", 1),
            ("let c = || *o; let d = lent(&c); o = h; d();", 1),
            (
                "let c = || *o; let e = Some(&c); let d = || e.unwrap()(); o = h; d();",
                1,
            ),
            (
                "let c = || *o; let e = (1, &c); let d = || (e.1)(); o = h; d();",
                1,
            ),
            (
                "let c = || *o; let e = vec![&c]; let d = e.iter().map(|c| c()); o = h; d.count();",
                1,
            ),
            (
                "let c = || *o; let e = vec![&c]; v.iter().zip(&e).map({ o = h; |(_, c)| c() }).count();",
                1,
            ),
            ("let c = || *o; S(&c).with(|c| c(), { o = h; 1 });", 1),
            ("\"a\".replace(test(|c| *o == 1), { o = h; \"b\" });", 1),
            ("let d = first(|| *o, || *p); o = h; p = h; d();", 1),
            (
                "let mut t = Vec::new(); t.extend(v.iter().map(|a| a + *o).take({ o = h; 2 }));",
                1,
            ),
            (
                "let mut s = String::new(); s.extend(\"a\".split(|a| *o == 1).take({ o = h; 2 }));",
                1,
            ),
            (
                "v.iter().zip(v.iter().map(|a| a + *o).take({ o = h; 2 })).count();",
                1,
            ),
            (
                "let d = v.iter().zip(v.iter().map(|a| a + *o).take({ o = h; 2 }));",
                0,
            ),
            (
                "v.iter().flat_map(|a| v.iter().map(|b| b + *o).take({ o = h; 2 })).count();",
                1,
            ),
            (
                "let d = v.iter().flat_map(|a| v.iter().map(|b| b + *o)); o = h; d.count();",
                1,
            ),
            (
                "v.iter().map(|a| v.iter().map(|b| b + *o).take({ o = h; 2 })).flatten().count();",
                1,
            ),
            (
                "let c = || *o; let e = vec![&c]; let mut i = e.iter(); let mut d = || i.next().unwrap()(); o = h; d();",
                1,
            ),
            (
                "let c = || *o; let e = vec![&c]; let mut i = v.iter().zip(&e); let mut d = || { let (_, c) = i.next().unwrap(); c() }; o = h; d();",
                1,
            ),
            ("let d = same(|| *o); d(); o = h;", 0),
            ("let d = same(|| *o); o = h; let e = || 1; same(e)();", 0),
            ("let d = same(|| *o); o = h; g();", 0),
        ];
        for (body, copies) in cases {
            let source = format!(
                "struct S<T>(T); impl<T> S<T> {{ fn with(&self, f: impl Fn(&T) -> u8, a: u8) -> u8 {{ f(&self.0) + a }} }}
                fn same<F: Fn() -> u8>(f: F) -> F {{ f }} fn lent<F: Fn() -> u8>(f: &F) -> &F {{ f }} fn test<F: Fn(char) -> bool>(f: F) -> F {{ f }}
                fn first<F: Fn() -> u8, G: Fn() -> u8>(f: F, g: G) -> F {{ g(); f }}
                fn f<'a>(mut o: &'a u8, h: &'a u8, mut p: &'a u8, v: &[u8], g: impl Fn() -> u8) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let changed = program.functions.last().unwrap().locals.iter();
            let changed = changed.skip(5);
            let changed = changed.filter(|local| local.usage != Usage::NeverRead);
            let copied = changed.filter(|local| ["o", "p"].contains(&local.name.as_str()));
            assert_eq!(copied.count(), copies, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_locals_and_closures_then_returns_what_changes_each() {
        let source = "fn f(a: u8, mut b: u8, mut c: u8, mut d: u8, e: &mut u8) {
            b += a; *e = b; let mut g = || c += 1; g(); let mut h = move || { d += 1; d }; h();
        }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let locals = program.functions[0].locals.iter();
        let locals = locals.map(|local| (local.name.as_str(), local.changed_by));
        let expected = vec![
            ("a", ChangedBy::Nothing),
            ("b", ChangedBy::Statements),
            ("c", ChangedBy::Closures),
            ("d", ChangedBy::Statements),
            ("e", ChangedBy::Statements),
            ("c", ChangedBy::Nothing),
            ("g", ChangedBy::Nothing),
            ("d", ChangedBy::Statements),
            ("h", ChangedBy::Nothing),
        ];
        assert_eq!(locals.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn when_resolve_with_closure_given_back_then_returns_what_it_changes() {
        let cases = [
            ("let d = same(|| 1);", Effect::Nothing),
            ("let d = same(|| n);", Effect::Nothing),
            ("let d = same(move || { n += 1; n });", Effect::OnlyItself),
            ("let d = same(|| { n += 1; n });", Effect::Outside),
            ("let d = same(same(|| { n += 1; n }));", Effect::Outside),
            ("let d = lent(&|| { n += 1; n });", Effect::Outside),
            ("let d = S.given(|| { n += 1; n });", Effect::Outside),
            (
                "let d; let e = || { n += 1; n }; d = same(e);",
                Effect::Outside,
            ),
            (
                "let mut e = same(|| { n += 1; n }); let d = || e();",
                Effect::Outside,
            ),
            (
                "let mut e = same(|| { n += 1; n }); let d = same(|| e());",
                Effect::Outside,
            ),
            (
                "let mut e = same(move || { n += 1; n }); let d = same(move || e());",
                Effect::OnlyItself,
            ),
            (
                "let e = with(|a| { n += a; n }); let d = v.iter().map(e);",
                Effect::Outside,
            ),
            (
                "let e = with(|a| a + 1); let d = v.iter().map(e);",
                Effect::Nothing,
            ),
            (
                "let mut e = v.iter().map(with(|a| { n += a; n })); let d = same(|| e.next().unwrap());",
                Effect::Outside,
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct S; impl S {{ fn given<F: FnMut() -> u8>(&self, f: F) -> F {{ f }} }}
                fn same<F: FnMut() -> u8>(f: F) -> F {{ f }} fn lent<F: FnMut() -> u8>(f: &F) -> &F {{ f }}
                fn with<F: FnMut(&u8) -> u8>(f: F) -> F {{ f }}
                fn f(mut n: u8, v: &[u8]) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions.last().unwrap().locals.iter();
            let found = locals.rfind(|local| local.name == "d").unwrap();
            let behind = match &found.ty {
                Type::Reference(behind) => behind,
                ty => ty,
            };
            let is_expected = matches!(behind, Type::Function { effect, .. } | Type::Iterator(_, effect) if *effect == expected);
            assert!(is_expected, "{body} {behind:?}");
        }
    }
}
