use crate::at_least_one::AtLeastOne;
use crate::collections::{Called, Changing, Reading, changing, reading};
use crate::error::{Error, Reason};
use crate::maps::{self, Held, Item, Parameter, Receiver, Returned};
use crate::program::{
    Access, Block, Change, Closure, Expr, Inserted, Kind, Lent, Place, Root, Statement, Step,
    Taking,
};
use crate::resolve::at_end::Asks;
use crate::resolve::from_end::FromEnd;
use crate::resolve::inference::iterators::Asked;
use crate::resolve::inference::matching::Matched;
use crate::resolve::inference::postponed::{Extended, Postponed};
use crate::resolve::inference::references::{Holding, OpenKind, OpenPlace, last_values};
use crate::resolve::inference::statements::Evaluated;
use crate::resolve::inference::unsettled::Unsettled;
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Asking, Inferred, Origin, Slot, SlotOf, Value, Way};
use crate::syntax;

#[derive(Clone, Copy)]
enum Lending {
    Entry,
    GetMut,
}

struct Modifying<'s> {
    line: usize,
    method: &'s syntax::Segment,
    by: &'s [syntax::Expr; 1],
}

pub(super) struct Entry<'s> {
    line: usize,
    lending: Lending,
    pub(super) of: &'s syntax::Expr,
    pub(super) method: &'s syntax::Segment,
    pub(super) arguments: &'s [syntax::Expr],
    key: &'s syntax::Expr,
    modifying: Vec<Modifying<'s>>,
}

fn unsupported(construct: &'static str, name: &syntax::Name) -> Error {
    let line = name.line;
    let name = name.text.clone();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

impl<'s> Modifying<'s> {
    fn new(source: &'s syntax::Expr) -> Option<Self> {
        let syntax::Kind::Method {
            method, arguments, ..
        } = &source.kind
        else {
            return None;
        };
        let is_plain = method.name.text == "and_modify" && method.arguments.is_empty();
        let by = <&[syntax::Expr; 1]>::try_from(arguments.as_slice()).ok()?;
        is_plain.then_some(Modifying {
            line: source.line,
            method,
            by,
        })
    }
}

impl<'s> Entry<'s> {
    pub(super) fn new(receiver: &'s syntax::Expr, outer: Option<&syntax::Segment>) -> Option<Self> {
        let syntax::Kind::Method {
            receiver: of,
            method,
            arguments,
        } = &receiver.kind
        else {
            return None;
        };
        if let (Some(_), Some(last)) = (outer, Modifying::new(receiver)) {
            let entry = Entry::new(of, Some(last.method))?;
            let modifying = entry.modifying.into_iter().chain([last]).collect();
            return Some(Entry { modifying, ..entry });
        }
        let outer = outer.map(|outer| outer.name.text.as_str());
        let lending = match (method.name.text.as_str(), outer) {
            ("entry", Some(_)) => Lending::Entry,
            ("get_mut", None | Some("unwrap" | "expect")) => Lending::GetMut,
            _ => return None,
        };
        let ([], [key]) = (method.arguments.as_slice(), arguments.as_slice()) else {
            return None;
        };
        Some(Entry {
            line: receiver.line,
            lending,
            of,
            method,
            arguments,
            key,
            modifying: Vec::new(),
        })
    }
}

impl Inference<'_> {
    pub(super) fn method_of_map(
        &mut self,
        name: &syntax::Name,
        (receiver, of, key): (OpenExpr, Receiver<Slot>, Slot),
        arguments: &[syntax::Expr],
    ) -> Result<Evaluated, Error> {
        let line = name.line;
        let changed = |inference: &mut Self, receiver| {
            let place = inference.changed_inside(receiver);
            place.ok_or_else(|| unsupported("target of the method", name))
        };
        if let ("extend", [source]) = (name.text.as_str(), arguments) {
            let place = changed(self, receiver)?;
            let change = Change::Library(self.extension_of_map((of, key), source)?);
            return Ok(Statement::Change { place, change }.into());
        }
        let is_lent_to_change = self.is_mutable(receiver.ty);
        let (references, _) = self.unknowns.behind(receiver.ty);
        let called = maps::method(&name.text, of).filter(|_| !is_lent_to_change);
        let called = called.and_then(|called| called.given(arguments));
        let called = called.ok_or_else(|| {
            let construct = match of {
                Receiver::MapTo(_) => "method of a HashMap",
                Receiver::Set => "method of a HashSet",
            };
            unsupported(construct, name)
        })?;
        let (kind, returned) = match called {
            Called::Reading(method, returned) => {
                let receiver = Box::new(receiver);
                let method = method.map(|given| self.argument_of_map(key, given));
                let method = method.transposed()?;
                (Kind::Read { receiver, method }, returned)
            }
            Called::Changing(method) => {
                let place = changed(self, receiver)?;
                let method = method.map(|given| self.argument_of_map(key, given));
                let change = Change::Library(method.transposed()?);
                return Ok(Statement::Change { place, change }.into());
            }
            Called::Taking(method, returned) => {
                let place = changed(self, receiver)?;
                let method = method.map(|given| self.argument_of_map(key, given));
                let taking = Taking::Library(method.transposed()?);
                (Kind::Taking { place, taking }, returned)
            }
        };
        let option = |inference: &mut Self, inside| {
            let origin = Origin {
                line,
                of: SlotOf::BuiltIn("Option"),
            };
            Value::Option(inference.unknowns.slot(origin, Some(inside)))
        };
        let entry = |inference: &mut Self, parts| {
            let of = SlotOf::BuiltIn("(..)");
            inference.unknowns.pair(Origin { line, of }, parts)
        };
        let ty = Inferred::Value(match returned {
            Returned::Usize => Value::USIZE,
            Returned::Bool => Value::Bool,
            Returned::OptionOfValue(value) => option(self, Inferred::Value(Value::Open(value))),
            Returned::OptionOfReference(value) => option(self, Inferred::Reference(value)),
            Returned::Each(item, held) => {
                let part = |slot| match (held, references) {
                    (Held::AsReceiver, 0) => Inferred::Value(Value::Open(slot)),
                    (Held::AsReceiver, _) | (Held::Lent, _) => Inferred::Reference(slot),
                };
                let item = match item {
                    Item::Key => part(key),
                    Item::Value(value) => part(value),
                    Item::Entry(value) => entry(self, [key, value].map(part)),
                };
                return Ok(self.each_of_map(line, item, kind).into());
            }
            Returned::MapInTurn(value) => {
                let ty = Inferred::Value(Value::HashMap(key, value));
                let receiver = Box::new(Expr { ty, kind });
                let method = Reading::Alone(reading::Alone::Entries);
                let parts = [key, value].map(|slot| Inferred::Value(Value::Open(slot)));
                let item = entry(self, parts);
                let kind = Kind::Read { receiver, method };
                return Ok(self.each_of_map(line, item, kind).into());
            }
        });
        Ok(Expr { ty, kind }.into())
    }

    fn each_of_map(&mut self, line: usize, item: Inferred, kind: OpenKind) -> OpenExpr {
        let asking = Asking {
            from_end: FromEnd::Never,
            ..Way::Stepped.into()
        };
        self.each_part(line, (item, asking), kind)
    }

    fn extension_of_map(
        &mut self,
        (of, key): (Receiver<Slot>, Slot),
        source: &syntax::Expr,
    ) -> Result<Changing<Box<OpenExpr>>, Error> {
        let line = source.line;
        let open = |slot| Inferred::Value(Value::Open(slot));
        let source = self.source(source)?;
        let (references, collection) = self.unknowns.behind(source.ty);
        let lent = |slot| match references {
            0 => open(slot),
            _ => Inferred::Reference(slot),
        };
        let is_shared = !self.is_mutable(source.ty);
        let (method, source, given) = match (of, collection) {
            (Receiver::MapTo(value), Value::HashMap(other, of_other)) if is_shared => {
                let given = vec![(lent(other), key), (lent(of_other), value)];
                (changing::With::CopyEntries, source, given)
            }
            (Receiver::Set, Value::HashSet(member)) if is_shared => {
                let given = vec![(lent(member), key)];
                (changing::With::CopyEntries, source, given)
            }
            (Receiver::MapTo(value), _) => {
                let source = match collection {
                    Value::HashSet(member) if references == 0 => {
                        let receiver = Box::new(source);
                        let method = Reading::Alone(reading::Alone::Members);
                        self.each_of_map(line, open(member), Kind::Read { receiver, method })
                    }
                    _ => source,
                };
                let (iterator, item) = self.extension_by_each(line, source)?;
                let origin = Origin {
                    line,
                    of: SlotOf::BuiltIn("(..)"),
                };
                let parts = [None; 2].map(|part| self.unknowns.slot(origin, part));
                let entry = self.unknowns.pair(origin, parts.map(open));
                self.same(line, item, entry)?;
                let [first, second] = parts.map(open);
                let given = vec![(first, key), (second, value)];
                (changing::With::InsertEntries, iterator, given)
            }
            (Receiver::Set, _) => {
                let (iterator, item) = self.extension_by_each(line, source)?;
                (changing::With::InsertMembers, iterator, vec![(item, key)])
            }
        };
        self.asked(Postponed::Extended(Extended { line, given }))?;
        Ok(Changing::With(method, Box::new(source)))
    }

    fn extension_by_each(
        &mut self,
        line: usize,
        source: OpenExpr,
    ) -> Result<(OpenExpr, Inferred), Error> {
        let by = (line, "extend");
        let Asked {
            iterator,
            item,
            asking,
        } = self.each_of(by, source, Asks::AtOnce)?;
        self.kept_at_once(by, &asking)?;
        Ok((iterator, Inferred::Value(Value::Open(item))))
    }

    fn argument_of_map(
        &mut self,
        key: Slot,
        (parameter, argument): (Parameter<Slot>, &syntax::Expr),
    ) -> Result<Box<OpenExpr>, Error> {
        let argument = match parameter {
            Parameter::Key => self.typed(argument, Inferred::Value(Value::Open(key))),
            Parameter::Value(value) => self.typed(argument, Inferred::Value(Value::Open(value))),
            Parameter::Sought => self.key(argument, key),
            Parameter::OtherSet => {
                let set = Inferred::Value(Value::HashSet(key));
                let set = self.unknowns.reference(argument.line, set);
                self.passed(argument, set)
            }
            Parameter::Predicate(of) => {
                let line = argument.line;
                let value = match of {
                    Receiver::MapTo(value) => {
                        let value = Inferred::Value(Value::Open(value));
                        let value = self.unknowns.mutable_reference(line, value);
                        Some(Inferred::MutableReference(value))
                    }
                    Receiver::Set => None,
                };
                let entry = [Inferred::Reference(key)].into_iter().chain(value);
                let holds = Some(Inferred::Value(Value::Bool));
                self.function(line, argument, (entry.collect(), holds))
            }
        };
        argument.map(Box::new)
    }

    pub(super) fn in_map(&self, map: &Unsettled) -> Option<[Slot; 2]> {
        match self.unknowns.steps(map.expr().ty).value {
            Value::HashMap(key, value) => Some([key, value]),
            _ => None,
        }
    }

    pub(super) fn value_lent(
        &mut self,
        (map, slots @ [_, value]): (Unsettled, [Slot; 2]),
        entry: &Entry<'_>,
        method: &syntax::Segment,
        arguments: &[syntax::Expr],
    ) -> Result<OpenExpr, Error> {
        let line = method.name.line;
        let ty = Inferred::Value(Value::Open(value));
        let name = method.name.text.as_str();
        self.reached_in_map((map, slots), entry, (line, ty), |inference| {
            let modifying = entry.modifying.iter();
            let modified_by = modifying.map(|modifying| inference.modifying(modifying, ty));
            let modified_by = modified_by.collect::<Result<_, _>>()?;
            let inserted = match (entry.lending, method.arguments.as_slice(), name, arguments) {
                (Lending::Entry, [], "or_insert", [value]) => {
                    Inserted::Value(inference.typed(value, ty)?)
                }
                (Lending::Entry, [], "or_insert_with", [function]) => {
                    let slots = inference
                        .unknowns
                        .function(function.line, Vec::new(), Some(ty));
                    let expected = Inferred::Value(Value::Function(slots));
                    Inserted::MadeBy(inference.typed(function, expected)?)
                }
                (Lending::Entry, [], "or_default", []) => {
                    let slots = inference.unknowns.function(line, Vec::new(), Some(ty));
                    let default = inference.default(line, ty);
                    Inserted::MadeBy(Expr {
                        ty: Inferred::Value(Value::Function(slots)),
                        kind: Kind::Closure(Closure {
                            copies: Vec::new(),
                            parameters: Vec::new(),
                            result: Some(ty),
                            body: Block {
                                statements: Vec::new(),
                                value: Some(Box::new(default)),
                            },
                        }),
                    })
                }
                (Lending::GetMut, [], "unwrap", []) => return Ok(Access::Unwrapped(None)),
                (Lending::GetMut, [], "expect", [message]) => {
                    let text = inference
                        .unknowns
                        .reference(line, Inferred::Value(Value::Str));
                    return Ok(Access::Unwrapped(Some(inference.typed(message, text)?)));
                }
                (Lending::Entry, ..) => {
                    return Err(unsupported("method of an entry of a HashMap", &method.name));
                }
                (Lending::GetMut, ..) => {
                    return Err(unsupported("method of a HashMap", &entry.method.name));
                }
            };
            Ok(Access::Entry {
                modified_by,
                inserted,
            })
        })
    }

    fn modifying(
        &mut self,
        Modifying { by: [by], .. }: &Modifying<'_>,
        value: Inferred,
    ) -> Result<OpenExpr, Error> {
        let value = self.unknowns.mutable_reference(by.line, value);
        let parameters = vec![Inferred::MutableReference(value)];
        self.function(by.line, by, (parameters, None))
    }

    pub(super) fn called_in_turn(
        &mut self,
        (of, read_before): (Unsettled, usize),
        entry: &Entry<'_>,
    ) -> Result<Unsettled, Error> {
        let first = (entry.line, entry.method, entry.arguments);
        let more = entry.modifying.iter();
        let more = more.map(|modifying| (modifying.line, modifying.method, &modifying.by[..]));
        let mut calls = [first].into_iter().chain(more);
        calls.try_fold(of, |of, (line, method, arguments)| {
            let called = self.method_on((of, read_before), method, arguments, None)?;
            Ok(self.value_of(line, called)?.into())
        })
    }

    pub(super) fn modified_alone(
        &mut self,
        source: &syntax::Expr,
    ) -> Result<Option<Evaluated>, Error> {
        let (syntax::Kind::Method { receiver, .. }, Some(last)) =
            (&source.kind, Modifying::new(source))
        else {
            return Ok(None);
        };
        let Some(entry) = Entry::new(receiver, Some(last.method)) else {
            return Ok(None);
        };
        let read_before = self.reads.len();
        let of = self.receiver(entry.of)?;
        let Some(slots @ [_, value]) = self.in_map(&of) else {
            let of = self.called_in_turn((of, read_before), &entry)?;
            let called = self.method_on((of, read_before), last.method, last.by, None)?;
            return Ok(Some(called));
        };
        let value = Inferred::Value(Value::Open(value));
        let line = last.method.name.line;
        let (place, key, by) = self.entered(((of, slots), line), &entry, |inference| {
            let more = entry.modifying.iter();
            let more = more.map(|modifying| inference.modifying(modifying, value));
            let more = more.collect::<Result<Vec<_>, _>>()?;
            let last = AtLeastOne::only(inference.modifying(&last, value)?);
            let by = more.into_iter().rev().map(AtLeastOne::only);
            Ok(by.fold(last, |after, by| by.followed_by(after)))
        })?;
        let change = Change::ValueIfAny { key, by };
        Ok(Some(Statement::Change { place, change }.into()))
    }

    pub(super) fn subject_of(
        &mut self,
        source: &syntax::Expr,
        expected: Option<Inferred>,
    ) -> Result<(OpenExpr, Matched), Error> {
        let line = source.line;
        let read_before = self.reads.len();
        let value = match Entry::new(source, None) {
            None => self.unsettled(source, expected)?,
            Some(entry) => {
                let of = self.receiver(entry.of)?;
                if let Some(slots @ [_, value]) = self.in_map(&of) {
                    let ty = Inferred::Value(Value::Option(value));
                    let access = |_: &mut Self| Ok(Access::IfAny);
                    let lent = self.reached_in_map((of, slots), &entry, (line, ty), access)?;
                    let kind = Kind::Dereference(Box::new(lent));
                    let value = Inferred::Value(Value::Open(value));
                    let reference = self.unknowns.mutable_reference(line, value);
                    let reference = Some(Inferred::MutableReference(reference));
                    let found = self.unknowns.slot(
                        Origin {
                            line,
                            of: SlotOf::Call,
                        },
                        reference,
                    );
                    let found = Inferred::Value(Value::Option(found));
                    return self.subject(line, Expr { ty, kind }.into(), found);
                }
                let of = (of, read_before);
                let called = self.method_on(of, entry.method, entry.arguments, expected)?;
                self.value_of(line, called)?.into()
            }
        };
        let ty = expected.unwrap_or(value.expr().ty);
        self.coerce(line, value.expr().ty, ty)?;
        self.subject(line, value, ty)
    }

    fn entered<A>(
        &mut self,
        ((map, [key, _]), line): ((Unsettled, [Slot; 2]), usize),
        entry: &Entry<'_>,
        access: impl FnOnce(&mut Self) -> Result<A, Error>,
    ) -> Result<(OpenPlace, Box<OpenExpr>, A), Error> {
        let map = self.innermost(map.itself());
        let Some(place) = self.changed_inside(map) else {
            return Err(unsupported("target of the method", &entry.method.name));
        };
        let changes_before = self.changes.len();
        let key = match entry.lending {
            Lending::Entry => self.typed(entry.key, Inferred::Value(Value::Open(key)))?,
            Lending::GetMut => self.key(entry.key, key)?,
        };
        let access = access(self)?;
        if let Root::Behind(local) = place.root {
            let construct = "argument that replaces the reference";
            self.still_behind((line, construct), local, changes_before)?;
        }
        Ok((place, Box::new(key), access))
    }

    fn reached_in_map(
        &mut self,
        map: (Unsettled, [Slot; 2]),
        entry: &Entry<'_>,
        (line, ty): (usize, Inferred),
        access: impl FnOnce(&mut Self) -> Result<Access<OpenExpr>, Error>,
    ) -> Result<OpenExpr, Error> {
        let (Place { root, mut steps }, key, access) = self.entered((map, line), entry, access)?;
        steps.push(Step::Value {
            key,
            access: access.map(Box::new),
            ty,
        });
        let place = Place { root, steps };
        Ok(Expr {
            ty: Inferred::MutableReference(self.unknowns.mutable_reference(line, ty)),
            kind: Kind::MutableBorrow(Lent::Place(place)),
        })
    }

    pub(super) fn not_lent_by_map(&self, line: usize, value: &OpenExpr) -> Result<(), Error> {
        let mut values = last_values(value).into_iter();
        match values.any(|value| value.lent_by_map().is_some()) {
            true => Holding::InMap.in_place(line),
            false => Ok(()),
        }
    }

    pub(super) fn not_lent_inside(&self, line: usize, value: &OpenExpr) -> Result<(), Error> {
        match value.kind {
            Kind::Control(_) => self.not_lent_by_map(line, value),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_value_lent_with_use_at_once_then_returns_a_program() {
        let cases = [
            "*m.entry(1).or_insert(2) += 1;",
            "*m.entry(1).or_insert(2) = 1;",
            "*m.entry(1).or_default() -= 1;",
            "*m.entry(1).or_insert_with(|| 2) += 1;",
            "*m.get_mut(&1).unwrap() += 1;",
            "*m.get_mut(&1).expect(\"a\") += 1;",
            "*(*b).entry(1).or_insert(2) += 1;",
            "*b.entry(1).or_insert(2) += 1;",
            "*w[0].entry(1).or_insert(2) += 1;",
            "m.entry(1).or_insert(2);",
            "{ m.entry(1).or_insert(2) };",
            "let _ = m.entry(1).or_insert(2);",
            "let c = *m.entry(1).or_insert(2);",
            "let c: &u8 = m.entry(1).or_insert(2);",
            "let c: &u8 = if a { m.entry(1).or_insert(2) } else { m.entry(2).or_insert(2) };",
            "let c = &*m.entry(1).or_insert(2);",
            "let c = m.entry(1).or_insert(2).clone();",
            "let c = m.entry(1).or_insert(2) == &mut 3;",
            "println!(\"{}\", m.entry(1).or_insert(2));",
            "r(m.entry(1).or_insert(2));",
            "match m.entry(1).or_insert(2) { 1 => {} _ => {} }",
            "match e.get_mut(&1).unwrap() { E::A(_) => {} E::B => {} }",
            "match *e.get_mut(&1).unwrap() { E::A(n) => r(&n), E::B => {} }",
            "(*m.entry(1).or_insert(2), a) = (1, true);",
            "s.entry(1).or_insert(S { n: 1 }).n = 1;",
            "s.entry(1).or_insert(S { n: 1 }).q();",
            "let mut c = HashMap::new(); *c.entry(1).or_insert(2u8) += 1;",
            "for c in v.get_mut(&1).unwrap() { *c += 1; }",
            "for c in v.entry(1).or_default().iter_mut() { *c += 1; }",
            "let mut c = HashMap::new(); c.entry(\"a\").or_insert_with(Vec::new).push(1);",
            "o = h; *o.entry(1).or_insert(2) += 1;",
            "*o.entry(1).or_insert(2) += { o = h; 1 };",
            "let c = m.entry(1).or_insert(2); *c += 1;",
            "let c = m.get_mut(&1).unwrap(); *c += 1;",
            "let c = &mut *m.entry(1).or_insert(2);",
            "let c = &mut s.get_mut(&1).unwrap().n;",
            "match e.get_mut(&1).unwrap() { E::A(n) => *n = 1, E::B => {} }",
            "match *e.get_mut(&1).unwrap() { E::A(ref mut n) => *n = 1, E::B => {} }",
            "let S { n } = s.get_mut(&1).unwrap();",
            "u(m.entry(1).or_insert(2));",
            "y.append(v.entry(1).or_default());",
            "let g = |c: &mut u8| *c += 1; g(m.entry(1).or_insert(2));",
            "if let Some(c) = m.get_mut(&1) { *c = 1; }",
            "if let Some(mut c) = m.get_mut(&1) { *c = 1; }",
            "if let Some(&mut c) = m.get_mut(&1) { y.push(c); }",
            "if let Some(1) = m.get_mut(&1) {}",
            "if let Some(S { n }) = s.get_mut(&1) { *n = 1; }",
            "if let Some(c) = (*b).get_mut(&1) { *c = 1; }",
            "if let Some(c) = b.get_mut(&1) { *c = 1; }",
            "while let Some(c) = m.get_mut(&1) { *c = 1; }",
            "match m.get_mut(&1) { Some(c) => *c = 1, None => { m.insert(1, 2); } }",
            "let Some(c) = m.get_mut(&1) else { m.insert(1, 2); return; }; *c = 1;",
            "a = matches!(m.get_mut(&1), Some(c) if *c > 1);",
            "if let Some(c) = t.get_mut(1) { c.or_insert(2); }",
            "let Some(c) = t.get_mut(1) else { return; }; c.or_insert(2);",
            "let c = |k: &'a mut HashMap<u8, Box<u8>>| { let d = &mut **k.entry(1).or_default(); return d; };",
            "let mut c: HashMap<u8, Option<u8>> = HashMap::new(); match *c.entry(1).or_insert(None) { ref mut d => *d = Some(1) }",
            "let c = None; let Some(d): Option<u8> = c else { return; }; r(&d);",
            "t.entry(1).or_insert(2);",
            "t.get_mut(1).unwrap();",
            "m.entry(1).and_modify(|c| *c += 1).or_insert(2);",
            "m.entry(1).and_modify(|c| *c += 1).and_modify(u).or_insert_with(|| 2);",
            "*m.entry(1).and_modify(u).or_default() += 1;",
            "let c = v.entry(1).and_modify(|c| c.push(1)).or_default(); c.push(2);",
            "e.entry(1).and_modify(|c| if let E::A(n) = c { *n = 1; }).or_insert(E::B);",
            "m.entry(1).and_modify(|c| *c += 1);",
            "m.entry(1).and_modify(|c| *c += 1).and_modify(u);",
            "b.entry(1).and_modify(u);",
            "w[0].entry(1).and_modify(u);",
            "t.entry(1).and_modify(1).or_insert(2);",
            "t.entry(1).and_modify(1);",
            "t.entry(1).and_modify(1).and_modify(2);",
        ];
        for body in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ n: u8 }} impl S {{ fn p(&mut self) -> &mut u8 {{ &mut self.n }} fn q(&mut self) {{}} }}
                #[derive(Clone)] enum E {{ A(u8), B }} struct T; impl T {{ fn entry(&self, a: u8) -> T {{ T }} fn and_modify(&self, a: u8) -> T {{ T }} fn or_insert(&self, a: u8) {{}} fn get_mut(&self, a: u8) -> Option<T> {{ None }} }}
                fn r(a: &u8) {{}} fn u(a: &mut u8) {{}} fn l(a: &mut u8) -> &mut u8 {{ a }} fn mm(a: &mut HashMap<u8, u8>) -> &mut HashMap<u8, u8> {{ a }}
                fn f<'a>(mut m: HashMap<u8, u8>, b: &'a mut Box<HashMap<u8, u8>>, mut w: Vec<HashMap<u8, u8>>, mut s: HashMap<u8, S>, mut e: HashMap<u8, E>, mut v: HashMap<u8, Vec<u8>>, t: T, mut o: &'a mut HashMap<u8, u8>, h: &'a mut HashMap<u8, u8>, mut a: bool, mut y: Vec<u8>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{body}: {program:?}");
        }
    }

    #[test]
    fn when_value_lent_with_reference_that_stays_then_returns_its_line() {
        let cases = [
            "let c =\nif a { m.entry(1).or_insert(2) } else { m.entry(2).or_insert(2) };",
            "let c = (\nm.entry(1).or_insert(2), 1);",
            "let c =\nif a { m.entry(1).or_insert(2) } else { return; };",
            "\nif a { m.entry(1).or_insert(2) } else { m.entry(2).or_insert(2) };",
            "*\n(if a { m.entry(1).or_insert(2) } else { m.entry(2).or_insert(2) }) += 1;",
            "let c = |k: &'a mut HashMap<u8, u8>|\nk.entry(1).or_insert(2);",
            "let c = loop { break\nm.entry(1).or_insert(2); };",
            "s.get_mut(&1).unwrap()\n.p();",
            "let c = s.get_mut(&1).unwrap(); c\n.p();",
            "let c; c =\nm.entry(1).or_insert(2);",
            "let mut c = &mut 1; let d = m.entry(1).or_insert(2);\nc = d;",
            "let c =\nl(m.entry(1).or_insert(2));",
            "let g = |c: &'a mut u8| c; let c =\ng(m.entry(1).or_insert(2));",
            "\nu(if a { m.entry(1).or_insert(2) } else { m.entry(2).or_insert(2) });",
            "\nlet c = match m.get_mut(&1) { Some(d) => d, None => return };",
            "\nlet c = if let Some(d) = m.get_mut(&1) { d } else { return };",
            "let Some(d) = m.get_mut(&1) else { return }; let c =\nl(d);",
            "let c = Some(\nm.entry(1).or_insert(2));",
            "let c = vec![\nm.entry(1).or_insert(2)];",
            "\nlet c = { let d = m.entry(1).or_insert(2); d };",
            "let c = |k: &'a mut HashMap<u8, u8>| { let d = k.entry(1).or_insert(2); return\nd; };",
        ];
        for body in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ n: u8 }} impl S {{ fn p(&mut self) -> &mut u8 {{ &mut self.n }} fn q(&mut self) {{}} }}
                #[derive(Clone)] enum E {{ A(u8), B }} struct T; impl T {{ fn entry(&self, a: u8) -> T {{ T }} fn or_insert(&self, a: u8) {{}} fn get_mut(&self, a: u8) -> Option<T> {{ None }} }}
                fn r(a: &u8) {{}} fn u(a: &mut u8) {{}} fn l(a: &mut u8) -> &mut u8 {{ a }} fn mm(a: &mut HashMap<u8, u8>) -> &mut HashMap<u8, u8> {{ a }}
                fn f<'a>(mut m: HashMap<u8, u8>, b: &'a mut Box<HashMap<u8, u8>>, mut w: Vec<HashMap<u8, u8>>, mut s: HashMap<u8, S>, mut e: HashMap<u8, E>, mut v: HashMap<u8, Vec<u8>>, t: T, mut o: &'a mut HashMap<u8, u8>, h: &'a mut HashMap<u8, u8>, mut a: bool, mut y: Vec<u8>) {{ {body} }}"
            );
            let construct = "reference to a value of a HashMap that is returned, stored or the value of a branch";
            let name = "&mut".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 5, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_value_lent_with_unsupported_method_then_returns_its_name_with_its_line() {
        let of_map = "method of a HashMap";
        let of_entry = "method of an entry of a HashMap";
        let target = "target of the method";
        let replaced = "argument that replaces the reference";
        let inside = "mutable reference inside";
        let never = "value of type";
        let cases = [
            (of_map, "entry", "m\n.entry(1);"),
            (of_map, "get_mut", "m\n.get_mut(&1);"),
            (of_map, "get_mut", "let c = m\n.get_mut(&1);"),
            (of_map, "get_mut", "if m\n.get_mut(&1).is_some() {}"),
            (inside, "Option", "if let\nc = m.get_mut(&1) {}"),
            (
                inside,
                "Option",
                "match m.get_mut(&1) { None => {}\nc => {} }",
            ),
            (inside, "Option", "if let\nc @ Some(_) = m.get_mut(&1) {}"),
            (
                target,
                "get_mut",
                "if let Some(c) = mm(&mut m)\n.get_mut(&1) {}",
            ),
            (
                replaced,
                "o",
                "if let Some(c) =\no.get_mut(&{ o = h; 1 }) {}",
            ),
            (of_map, "entry", "m\n.entry(1, 2).or_insert(2);"),
            (of_map, "get_mut", "m\n.get_mut(&1).unwrap_or(&mut 1);"),
            (of_map, "get_mut", "m\n.get_mut(&1).unwrap(1);"),
            (
                "type arguments of the method",
                "entry",
                "m\n.entry::<u8>(1).or_insert(2);",
            ),
            (
                of_entry,
                "and_modify",
                "let c = m.entry(1)\n.and_modify(|a| *a += 1);",
            ),
            (
                of_entry,
                "and_modify",
                "m.entry(1)\n.and_modify::<u8>(|a| *a += 1);",
            ),
            (
                of_entry,
                "and_modify",
                "m.entry(1)\n.and_modify::<u8>(|a| *a += 1).or_insert(2);",
            ),
            (
                of_entry,
                "and_modify",
                "m.entry(1)\n.and_modify().or_insert(2);",
            ),
            (
                of_entry,
                "key",
                "m.entry(1).and_modify(|a| *a += 1)\n.key();",
            ),
            (
                of_map,
                "get_mut",
                "m\n.get_mut(&1).and_modify(|a| *a += 1);",
            ),
            (
                target,
                "entry",
                "mm(&mut m)\n.entry(1).and_modify(|a| *a += 1);",
            ),
            (
                replaced,
                "o",
                "o.entry({ o = h; 1 })\n.and_modify(|a| *a += 1);",
            ),
            (
                of_entry,
                "and_modify",
                "match m.entry(1)\n.and_modify(u) { _ => {} }",
            ),
            (of_map, "get_mut", "m\n.get_mut(&1).and_modify(u).unwrap();"),
            (never, "!", "t\n.entry(return).and_modify(1).or_insert(2);"),
            (never, "!", "t.entry(1)\n.and_modify(return).or_insert(2);"),
            (never, "!", "t.entry(1)\n.and_modify(return).and_modify(2);"),
            (replaced, "o", "o.entry(1)\n.and_modify({ o = h; u });"),
            (
                replaced,
                "o",
                "o.entry(1).and_modify({ o = h; u })\n.or_insert(1);",
            ),
            (of_entry, "key", "m.entry(1)\n.key();"),
            (of_entry, "or_insert", "m.entry(1)\n.or_insert::<u8>(2);"),
            (target, "entry", "mm(&mut m)\n.entry(1).or_insert(2);"),
            (replaced, "o", "o.entry(1)\n.or_insert({ o = h; 1 });"),
            (replaced, "o", "o.entry({ o = h; 1 })\n.or_insert(1);"),
            (replaced, "o", "*o.entry({ o = h; 1 })\n.or_insert(1) += 1;"),
        ];
        for (construct, name, body) in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ n: u8 }} impl S {{ fn p(&mut self) -> &mut u8 {{ &mut self.n }} fn q(&mut self) {{}} }}
                #[derive(Clone)] enum E {{ A(u8), B }} struct T; impl T {{ fn entry(&self, a: u8) -> T {{ T }} fn and_modify(&self, a: u8) -> T {{ T }} fn or_insert(&self, a: u8) {{}} fn get_mut(&self, a: u8) -> Option<T> {{ None }} }}
                fn r(a: &u8) {{}} fn u(a: &mut u8) {{}} fn l(a: &mut u8) -> &mut u8 {{ a }} fn mm(a: &mut HashMap<u8, u8>) -> &mut HashMap<u8, u8> {{ a }}
                fn f<'a>(mut m: HashMap<u8, u8>, b: &'a mut Box<HashMap<u8, u8>>, mut w: Vec<HashMap<u8, u8>>, mut s: HashMap<u8, S>, mut e: HashMap<u8, E>, mut v: HashMap<u8, Vec<u8>>, t: T, mut o: &'a mut HashMap<u8, u8>, h: &'a mut HashMap<u8, u8>, mut a: bool, mut y: Vec<u8>) {{ {body} }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 5, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_value_lent_with_value_of_another_type_then_returns_its_line() {
        let cases = [
            "m.entry(\n\"a\").or_insert(1);",
            "m.entry(1).or_insert(\n\"a\");",
            "m.entry(1).or_insert_with(\n|| \"a\");",
            "m.entry(1).or_insert_with(\n1);",
            "m.get_mut(\n&\"a\").unwrap();",
            "m.get_mut(&1).expect(\n1);",
            "*m.entry(1).or_insert(1) =\ntrue;",
            "m.entry(1).and_modify(\n1).or_insert(1);",
            "m.entry(1).and_modify(|c|\n*c = true).or_insert(1);",
            "m.entry(1).and_modify(|c| *c += 1).and_modify(\n1).or_insert(1);",
            "m.entry(1).and_modify(\n1);",
            "m.entry(1).and_modify(\n1).and_modify(u);",
            "m.entry(\n\"a\").and_modify(u);",
            "m.entry(\n\"a\").and_modify(\n1);",
            "m.entry(1).and_modify(\n1).and_modify(\n1);",
            "m.entry(1).and_modify(\n1).or_insert(\n\"a\");",
        ];
        for body in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ n: u8 }} impl S {{ fn p(&mut self) -> &mut u8 {{ &mut self.n }} fn q(&mut self) {{}} }}
                #[derive(Clone)] enum E {{ A(u8), B }} struct T; impl T {{ fn entry(&self, a: u8) -> T {{ T }} fn or_insert(&self, a: u8) {{}} fn get_mut(&self, a: u8) -> Option<T> {{ None }} }}
                fn r(a: &u8) {{}} fn u(a: &mut u8) {{}} fn l(a: &mut u8) -> &mut u8 {{ a }} fn mm(a: &mut HashMap<u8, u8>) -> &mut HashMap<u8, u8> {{ a }}
                fn f<'a>(mut m: HashMap<u8, u8>, b: &'a mut Box<HashMap<u8, u8>>, mut w: Vec<HashMap<u8, u8>>, mut s: HashMap<u8, S>, mut e: HashMap<u8, E>, mut v: HashMap<u8, Vec<u8>>, t: T, mut o: &'a mut HashMap<u8, u8>, h: &'a mut HashMap<u8, u8>, mut a: bool, mut y: Vec<u8>) {{ {body} }}"
            );
            let reason = Reason::Types;
            let expected = Err(Error { line: 5, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_another_type_with_and_modify_then_returns_each_local_once() {
        let cases = [
            "{ let a = T; a }.entry(1).and_modify(2).or_insert(3);",
            "{ let a = T; a }.entry(1).and_modify(2).and_modify(3);",
        ];
        for body in cases {
            let source = format!(
                "struct T; impl T {{ fn entry(&self, b: u8) -> T {{ T }} fn and_modify(&self, b: u8) -> T {{ T }} fn or_insert(&self, b: u8) {{}} }}
                fn f() {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let locals = program.functions.iter().flat_map(|found| &found.locals);
            let found = locals.filter(|local| local.name == "a").count();
            assert_eq!(found, 1, "{body}");
        }
    }

    #[test]
    fn when_method_of_map_with_retain_then_returns_its_line_only_for_another_function() {
        let cases = [
            ("m.retain(|k, v| { *v += *k; *v > 1 });", true),
            ("m.retain(|&k, v| k > 1);", true),
            ("m.retain(|_, v| { *v = 1; true });", true),
            ("m.retain(kept);", true),
            ("s.retain(|b| *b > 1);", true),
            ("s.retain(|&b| b > 1);", true),
            ("s.retain(is_kept);", true),
            ("m.retain(\n|k, v| *v);", false),
            ("m.retain(|k, v| {\n*k += 1; true });", false),
            ("s.retain(\n|b| *b);", false),
            ("s.retain(\n1);", false),
            ("w[\n\"a\"].retain(\n1);", false),
        ];
        for (body, is_valid) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}};
                fn kept(k: &u8, v: &mut u8) -> bool {{ *v += *k; *v > 1 }} fn is_kept(b: &u8) -> bool {{ *b > 1 }}
                fn f(mut m: HashMap<u8, u8>, mut s: HashSet<u8>, mut w: Vec<HashMap<u8, u8>>) {{ {body} }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let expected = (!is_valid).then_some(4);
            assert_eq!(found.err().map(|error| error.line), expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_map_with_iter_of_a_set_then_returns_references_to_its_members_from_its_start()
    {
        let cases = [
            ("let c: Vec<&u8> = s.iter().collect();", true),
            ("let c: Option<&u8> = r.iter().max();", true),
            ("let c: Vec<&str> = t.iter().collect();", false),
            ("let c: Vec<&str> = t.iter().copied().collect();", true),
            (
                "for (i, c) in s.iter().enumerate() { let d: (usize, &u8) = (i, c); }",
                true,
            ),
            ("let c: Vec<u8> = s.iter().collect();", false),
            ("s.iter().next_back();", false),
            ("s.iter().rev();", false),
            ("s.iter().enumerate().rev();", false),
        ];
        for (body, is_valid) in cases {
            let source = format!(
                "use std::collections::HashSet; fn f(s: HashSet<u8>, r: &HashSet<u8>, t: HashSet<&str>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_valid, "{body}: {program:?}");
        }
    }

    #[test]
    fn when_method_of_map_with_another_set_then_returns_references_or_an_answer() {
        let cases = [
            ("let c: Vec<&u8> = s.union(r).collect();", true),
            ("let c: Vec<&u8> = r.intersection(&s).collect();", true),
            ("let c: Vec<&u8> = b.difference(b).collect();", true),
            (
                "let c: Vec<&u8> = m.symmetric_difference(m).collect();",
                true,
            ),
            (
                "let c: Vec<&u8> = s.union(&Box::new(r.clone())).collect();",
                true,
            ),
            ("let c: bool = s.is_subset(r);", true),
            ("let c: bool = r.is_superset(&s);", true),
            ("let c: bool = r.is_disjoint(m);", true),
            (
                "let c: usize = s.union(w.entry(1).or_default()).count();",
                true,
            ),
            ("let c: bool = s.is_subset(w.get_mut(&1).unwrap());", true),
            (
                "let c: bool = s.is_subset(&mut *w.entry(1).or_default());",
                true,
            ),
            ("let c: Vec<u8> = s.union(r).collect();", false),
            ("s.union(s);", false),
            ("s.union(&t);", false),
            ("s.is_subset(&t);", false),
            ("s.is_subset(&vec![1u8]);", false),
            ("s.union(r).rev();", false),
            ("s.intersection(r).next_back();", false),
            (
                "let mut c = HashSet::new(); let d: Vec<&u8> = c.union(r).collect();",
                true,
            ),
            (
                "let mut c = HashSet::new(); let d: Vec<&u8> = r.union(&c).collect();",
                true,
            ),
            (
                "let c = HashSet::new(); let d: Vec<&char> = c.union(&HashSet::new()).collect();",
                true,
            ),
        ];
        for (body, is_valid) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}};
                fn f(s: HashSet<u8>, r: &HashSet<u8>, m: &mut HashSet<u8>, b: &Box<HashSet<u8>>, t: HashSet<&str>, mut w: HashMap<u8, HashSet<u8>>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_valid, "{body}: {program:?}");
        }
    }

    #[test]
    fn when_method_of_map_with_extend_then_returns_its_line_only_for_items_of_another_type() {
        let cases = [
            ("m.extend(n);", true),
            ("m.extend(&n);", true),
            ("m.extend(n.into_iter());", true),
            ("m.extend(p);", true),
            ("m.extend(p.iter().copied());", true),
            ("m.extend(p.iter().map(|(a, b)| (a, b)));", true),
            ("m.extend(s.iter().map(|a| (*a, 1)));", true),
            ("m.extend(t);", true),
            ("s.extend(q);", true),
            ("s.extend(&q);", true),
            ("s.extend(q.iter());", true),
            ("s.extend(v);", true),
            ("s.extend(&v);", true),
            ("s.extend(r);", true),
            ("s.extend(w);", true),
            ("s.extend(v.into_iter().filter(|a| *a > 1));", true),
            ("s.extend(1..5);", true),
            ("s.extend(&mut v.into_iter());", true),
            ("r.extend(&v);", true),
            ("r.extend(v.iter());", true),
            ("r.extend(r.clone());", true),
            ("r.extend(&s);", true),
            ("k.extend(&n);", true),
            ("m.extend(k);", true),
            ("k.extend(&k.clone());", true),
            ("l[0].extend(v);", true),
            ("m.extend(\nv);", false),
            ("m.extend(\nl);", false),
            ("m.extend(\n&t);", false),
            ("m.extend(\nHashMap::<u8, bool>::new());", false),
            ("m.extend(\nHashMap::<bool, u8>::new());", false),
            ("m.extend(\np.iter());", false),
            ("m.extend(\np.iter().map(|(a, b)| (a, *b)));", false),
            ("m.extend(\np.iter().map(|(a, b)| (*a, b)));", false),
            ("m.extend(\n1);", false),
            ("m.extend(\nr.iter().map(|a| (a, a, a)));", false),
            ("s.extend(\np);", false),
            ("m.extend(\n&mut n.clone());", false),
            ("s.extend(\n&mut q.clone());", false),
            ("s.extend(\n&r);", false),
            ("w[\n\"a\"].extend(v);", false),
            ("m.insert(\ntrue, 1);", false),
        ];
        for (body, is_valid) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}};
                fn f<'a>(mut m: HashMap<u8, u8>, n: HashMap<u8, u8>, p: Vec<(u8, u8)>, t: HashSet<(u8, u8)>, mut s: HashSet<u8>, q: HashSet<u8>,
                    v: Vec<u8>, w: &'a [u8], mut r: HashSet<&'a u8>, mut k: HashMap<&'a u8, &'a u8>, mut l: Vec<HashSet<u8>>) {{\n{body} }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let expected = (!is_valid).then_some(5);
            assert_eq!(found.err().map(|error| error.line), expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_map_with_extend_of_an_open_type_then_returns_the_type_of_its_entries() {
        let cases = [
            ("a.extend(v); a", "HashSet<u8>"),
            ("a.extend(v.iter()); a.insert(2); a", "HashSet<u8>"),
            ("a.extend(v.iter()); a.insert(&2); a", "HashSet<&'a u8>"),
            ("a.extend(t.split_whitespace()); a", "HashSet<&'a str>"),
            ("a.extend(vec![w]); a", "HashSet<&'a String>"),
            ("a.extend(t.chars()); a", "HashSet<char>"),
            ("a.extend(vec![1]); a", "HashSet<u64>"),
            ("b.extend(vec![(1, 'a')]); b", "HashMap<u64, char>"),
            (
                "b.extend(v.iter().map(|x| (x, 1))); b",
                "HashMap<&'a u8, i32>",
            ),
            (
                "b.extend(v.iter().map(|x| (1, x))); b",
                "HashMap<i32, &'a u8>",
            ),
            (
                "b.extend(v.iter().map(|x| (x, x))); b.insert(1, 2); b",
                "HashMap<u8, u8>",
            ),
            (
                "b.extend(v.iter().map(|x| (x, x))); b.insert(&1, &2); b",
                "HashMap<&'a u8, &'a u8>",
            ),
            (
                "b.insert(1, 'a'); let c = Vec::new(); b.extend(c.iter().zip(&vec!['a'])); b",
                "HashMap<u8, char>",
            ),
            ("b.extend(m); b", "HashMap<u8, char>"),
            ("b.extend(m); b.insert(1, 'a'); b", "HashMap<u8, char>"),
        ];
        for (body, ty) in cases {
            let (name, new) = match body.starts_with("a.") {
                true => ("a", "HashSet::new()"),
                false => ("b", "HashMap::new()"),
            };
            for (written, is_resolved) in [(ty, true), ("HashSet<bool>", false)] {
                let source = format!(
                    "use std::collections::{{HashMap, HashSet}};
                    fn f<'a>(v: &'a [u8], t: &'a str, w: &'a String, m: &'a HashMap<u8, char>) -> {written} {{
                    let mut {name} = {new}; {body} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(
                    program.is_ok(),
                    is_resolved,
                    "{body} as {written}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_method_of_map_with_unsupported_extension_then_returns_its_name_with_its_line() {
        let over = "iterator over";
        let twice = "zip or map_while that is asked at its end twice by";
        let zipped = "v.iter().filter_map(o).zip(v).flat_map(p).skip(1)";
        let cases = [
            ("s.extend(\nm);", over, "HashMap"),
            ("s.extend(\n&m);", over, "HashMap"),
            ("m.extend(\nSome((1, 2)));", over, "Option"),
            ("s.extend(\n&Some(1));", over, "Option"),
            ("s.extend(\n1..);", "range without an end before", "extend"),
            ("s.extend(\nZ);", twice, "extend"),
            ("m.extend(\nZ.map(|x| (x, x)));", twice, "extend"),
            (
                "\ns.extend(v.iter().map(|x| { *r += x; *r }).take({ r = &mut a; 2 }));",
                "replacement before the last use of a closure that changes",
                "r",
            ),
            ("\nh().extend(v.iter());", "target of the method", "extend"),
        ];
        for (body, construct, name) in cases {
            let body = body.replace('Z', zipped);
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn h() -> HashSet<u8> {{ HashSet::new() }}
                fn o(x: &u8) -> Option<u8> {{ None }} fn p(x: (u8, &u8)) -> Vec<u8> {{ vec![] }}
                fn f(mut m: HashMap<u8, u8>, mut s: HashSet<u8>, v: &[u8], mut a: u8, mut b: u8) {{ let mut r = &mut b; {body} }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 4, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_map_with_extend_by_a_chain_of_an_owned_vector_then_returns_program() {
        let source = "use std::collections::HashSet; fn f(v: Vec<u8>, mut s: HashSet<u8>) { s.extend(v.into_iter().map(|x| x + 1).skip(1)); }";
        let program = resolve(&parse(0, source).unwrap().items.into());
        assert!(program.is_ok(), "{program:?}");
    }

    #[test]
    fn when_method_of_map_with_items_of_a_map_then_returns_references_to_them_from_their_start() {
        let cases = [
            ("let c: Vec<&u8> = m.keys().collect();", true),
            ("let c: Vec<&char> = m.values().collect();", true),
            ("let c: Vec<(&u8, &char)> = m.iter().collect();", true),
            ("let c: Vec<&u8> = b.keys().collect();", true),
            ("let c: Vec<(&u8, &char)> = b.iter().collect();", true),
            ("let c: Vec<&char> = m.keys().collect();", false),
            ("let c: Vec<&u8> = m.values().collect();", false),
            ("let c: Vec<(&char, &u8)> = m.iter().collect();", false),
            ("let c: Vec<u8> = m.keys().collect();", false),
            ("let c: Vec<char> = m.values().collect();", false),
            ("let c: Vec<(u8, char)> = m.iter().collect();", false),
            (
                "let c: Option<(&u8, &char)> = m.iter().max_by_key(|(_, c)| **c);",
                true,
            ),
            ("let c = m.iter().find(|&(&k, _)| k > 1);", true),
            ("let c = m.iter().any(|e| *e.0 > 1);", true),
            (
                "let c: Vec<(&u8, &char)> = m.keys().zip(m.values()).collect();",
                true,
            ),
            (
                "let mut c = HashMap::new(); let d = c.keys().count(); c.insert(1u8, 'a');",
                true,
            ),
            (
                "let mut c = HashMap::new(); let d: Vec<&u8> = c.values().collect(); c.insert('a', 1);",
                true,
            ),
            (
                "let mut c = HashMap::new(); let d: Vec<&u8> = c.values().collect(); c.insert('a', 'b');",
                false,
            ),
            ("m.keys().rev();", false),
            ("m.values().next_back();", false),
            ("m.iter().rev();", false),
            ("m.iter().enumerate().rev();", false),
        ];
        for (body, is_valid) in cases {
            let source = format!(
                "use std::collections::HashMap; fn f(m: HashMap<u8, char>, b: &Box<HashMap<u8, char>>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_valid, "{body}: {program:?}");
        }
    }

    #[test]
    fn when_method_of_map_with_unsupported_method_of_a_map_then_returns_its_name_with_its_line() {
        let cases = [
            ("m", "iter_mut", ""),
            ("m", "values_mut", ""),
            ("m", "keys", "1"),
            ("m", "into_keys", "1"),
            ("m", "drain", "1"),
            ("r", "into_iter", ""),
        ];
        for (map, method, argument) in cases {
            let source = format!(
                "use std::collections::HashMap; fn f(mut m: HashMap<u8, u8>, r: &mut HashMap<u8, u8>) {{ {map}\n.{method}({argument}); }}"
            );
            let construct = "method of a HashMap";
            let name = method.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{map}.{method}({argument})");
        }
    }

    #[test]
    fn when_method_of_map_with_owned_entries_then_returns_references_only_from_a_reference() {
        let cases = [
            ("let c: Vec<u8> = m.into_keys().collect();", true),
            ("let c: Vec<char> = m.into_values().collect();", true),
            ("let c: Vec<(u8, char)> = m.into_iter().collect();", true),
            ("let c: Vec<(u8, char)> = m.drain().collect();", true),
            ("let c: Vec<(u8, char)> = r.drain().collect();", true),
            ("let c: Vec<(u8, char)> = b.into_iter().collect();", true),
            ("let c: Vec<(&u8, &char)> = l.into_iter().collect();", true),
            ("let c: Vec<&u8> = m.into_keys().collect();", false),
            ("let c: Vec<&char> = m.into_values().collect();", false),
            ("let c: Vec<(&u8, &char)> = m.into_iter().collect();", false),
            ("let c: Vec<(&u8, &char)> = m.drain().collect();", false),
            ("let c: Vec<(u8, char)> = l.into_iter().collect();", false),
            (
                "for (c, d) in m.into_iter() { let e: (u8, char) = (c, d); }",
                true,
            ),
            (
                "for (c, d) in m.drain() { let e: (u8, char) = (c, d); }",
                true,
            ),
            (
                "for (c, d) in l.into_iter() { let e: (&u8, &char) = (c, d); }",
                true,
            ),
            (
                "for (c, d) in l.into_iter() { let e: (u8, char) = (c, d); }",
                false,
            ),
            ("m.into_keys().rev();", false),
            ("m.clone().drain();", false),
            ("l.drain();", false),
        ];
        for (body, is_valid) in cases {
            let source = format!(
                "use std::collections::HashMap; fn f(mut m: HashMap<u8, char>, r: &mut HashMap<u8, char>, b: Box<HashMap<u8, char>>, l: &HashMap<u8, char>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_valid, "{body}: {program:?}");
        }
    }

    #[test]
    fn when_method_of_map_with_unsupported_method_of_a_set_then_returns_its_name_with_its_line() {
        let cases = [
            ("into_iter", ""),
            ("drain", ""),
            ("get", "&1"),
            ("take", "&1"),
            ("replace", "1"),
            ("union", ""),
            ("is_subset", "&s, &s"),
            ("reserve", "1"),
            ("capacity", ""),
        ];
        for (name, arguments) in cases {
            let source = format!(
                "use std::collections::HashSet; fn f(s: HashSet<u8>, mut t: HashSet<u8>) {{ t\n.{name}({arguments}); }}"
            );
            let construct = "method of a HashSet";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{source}");
        }
    }
}
