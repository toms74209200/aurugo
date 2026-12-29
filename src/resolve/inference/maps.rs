use crate::collections::Called;
use crate::error::{Error, Reason};
use crate::maps::{self, Parameter, Receiver, Returned};
use crate::program::{
    Access, Block, Change, Closure, Expr, Kind, Lent, Place, Root, Statement, Step, Taking,
};
use crate::resolve::inference::matching::Matched;
use crate::resolve::inference::references::{Holding, last_values};
use crate::resolve::inference::statements::Evaluated;
use crate::resolve::inference::unsettled::Unsettled;
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Origin, Slot, Value};
use crate::syntax;

#[derive(Clone, Copy)]
enum Lending {
    Entry,
    GetMut,
}

pub(super) struct Entry<'s> {
    lending: Lending,
    pub(super) of: &'s syntax::Expr,
    pub(super) method: &'s syntax::Segment,
    pub(super) arguments: &'s [syntax::Expr],
    key: &'s syntax::Expr,
}

fn unsupported(construct: &'static str, name: &syntax::Name) -> Error {
    let line = name.line;
    let name = name.text.clone();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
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
            lending,
            of,
            method,
            arguments,
            key,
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
        let called = maps::method(&name.text, of);
        let called = called.and_then(|called| called.given(arguments));
        let called = called.ok_or_else(|| {
            let construct = match of {
                Receiver::MapTo(_) => "method of a HashMap",
                Receiver::Set => "method of a HashSet",
            };
            unsupported(construct, name)
        })?;
        let changed = |inference: &mut Self, receiver| {
            let place = inference.changed_inside(receiver);
            place.ok_or_else(|| unsupported("target of the method", name))
        };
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
            let origin = Origin { line, of: "Option" };
            Value::Option(inference.unknowns.slot(origin, Some(inside)))
        };
        let ty = Inferred::Value(match returned {
            Returned::Usize => Value::USIZE,
            Returned::Bool => Value::Bool,
            Returned::OptionOfValue(value) => option(self, Inferred::Value(Value::Open(value))),
            Returned::OptionOfReference(value) => option(self, Inferred::Reference(value)),
        });
        Ok(Expr { ty, kind }.into())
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
            Ok(
                match (entry.lending, method.arguments.as_slice(), name, arguments) {
                    (Lending::Entry, [], "or_insert", [value]) => {
                        Access::OrInserted(inference.typed(value, ty)?)
                    }
                    (Lending::Entry, [], "or_insert_with", [function]) => {
                        let slots =
                            inference
                                .unknowns
                                .function(function.line, Vec::new(), Some(ty));
                        let expected = Inferred::Value(Value::Function(slots));
                        Access::OrInsertedBy(inference.typed(function, expected)?)
                    }
                    (Lending::Entry, [], "or_default", []) => {
                        let slots = inference.unknowns.function(line, Vec::new(), Some(ty));
                        let default = inference.default(line, ty);
                        Access::OrInsertedBy(Expr {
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
                    (Lending::GetMut, [], "unwrap", []) => Access::Unwrapped(None),
                    (Lending::GetMut, [], "expect", [message]) => {
                        let text = inference
                            .unknowns
                            .reference(line, Inferred::Value(Value::Str));
                        Access::Unwrapped(Some(inference.typed(message, text)?))
                    }
                    (Lending::Entry, ..) => {
                        return Err(unsupported("method of an entry of a HashMap", &method.name));
                    }
                    (Lending::GetMut, ..) => {
                        return Err(unsupported("method of a HashMap", &entry.method.name));
                    }
                },
            )
        })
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
                    let found = self.unknowns.slot(Origin { line, of: "call" }, reference);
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

    fn reached_in_map(
        &mut self,
        (map, [key, _]): (Unsettled, [Slot; 2]),
        entry: &Entry<'_>,
        (line, ty): (usize, Inferred),
        access: impl FnOnce(&mut Self) -> Result<Access<OpenExpr>, Error>,
    ) -> Result<OpenExpr, Error> {
        let map = self.innermost(map.itself());
        let Some(Place { root, mut steps }) = self.changed_inside(map) else {
            return Err(unsupported("target of the method", &entry.method.name));
        };
        let changes_before = self.changes.len();
        let key = match entry.lending {
            Lending::Entry => self.typed(entry.key, Inferred::Value(Value::Open(key)))?,
            Lending::GetMut => self.key(entry.key, key)?,
        };
        let access = access(self)?;
        if let Root::Behind(local) = root {
            let construct = "argument that replaces the reference";
            self.still_behind((line, construct), local, changes_before)?;
        }
        steps.push(Step::Value {
            key: Box::new(key),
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
        ];
        for body in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ n: u8 }} impl S {{ fn p(&mut self) -> &mut u8 {{ &mut self.n }} fn q(&mut self) {{}} }}
                #[derive(Clone)] enum E {{ A(u8), B }} struct T; impl T {{ fn entry(&self, a: u8) -> T {{ T }} fn or_insert(&self, a: u8) {{}} fn get_mut(&self, a: u8) -> Option<T> {{ None }} }}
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
                "m.entry(1)\n.and_modify(|a| *a += 1).or_insert(2);",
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
                #[derive(Clone)] enum E {{ A(u8), B }} struct T; impl T {{ fn entry(&self, a: u8) -> T {{ T }} fn or_insert(&self, a: u8) {{}} fn get_mut(&self, a: u8) -> Option<T> {{ None }} }}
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
        ];
        for (body, is_valid) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}};
                fn kept(k: &u8, v: &mut u8) -> bool {{ *v += *k; *v > 1 }} fn is_kept(b: &u8) -> bool {{ *b > 1 }}
                fn f(mut m: HashMap<u8, u8>, mut s: HashSet<u8>) {{ {body} }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let expected = (!is_valid).then_some(4);
            assert_eq!(found.err().map(|error| error.line), expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_map_with_unsupported_method_of_a_set_then_returns_its_name_with_its_line() {
        let cases = [
            ("extend", "s.clone()"),
            ("iter", ""),
            ("drain", ""),
            ("get", "&1"),
            ("take", "&1"),
            ("replace", "1"),
            ("union", "&s"),
            ("intersection", "&s"),
            ("difference", "&s"),
            ("symmetric_difference", "&s"),
            ("is_subset", "&s"),
            ("is_superset", "&s"),
            ("is_disjoint", "&s"),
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
