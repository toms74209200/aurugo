use std::collections::BTreeSet;

use crate::collections::{Called, Changing, Reading, changing, reading};
use crate::error::{Error, Reason};
use crate::method::Method;
use crate::primitive::{Ability, Derived};
use crate::program::{Change, Constraint, ConsumerAlone, Expr, Kind, Statement, Taking};
use crate::resolve::at_end::Asks;
use crate::resolve::inference::postponed::{Extended, Postponed};
use crate::resolve::inference::statements::Evaluated;
use crate::resolve::inference::{Inference, Obligation, OpenExpr};
use crate::resolve::unknowns::{Demand, Inferred, Origin, Slot, SlotOf, Value};
use crate::syntax;
use crate::vectors::{self, Parameter, Receiver, Returned};

type Combined = (Reading<Box<OpenExpr>>, Inferred);

impl Inference<'_> {
    pub(super) fn method_of_vector(
        &mut self,
        name: &syntax::Name,
        (receiver, of, element): (OpenExpr, Receiver, Slot),
        arguments: &[syntax::Expr],
    ) -> Result<Evaluated, Error> {
        let line = name.line;
        let unsupported = |construct| {
            let name = name.text.clone();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        if let Some((method, ty)) = self.combined(name, element, arguments)? {
            let receiver = Box::new(receiver);
            let kind = Kind::Read { receiver, method };
            return Ok(Expr { ty, kind }.into());
        }
        let changed = |inference: &mut Self, receiver| {
            let place = inference.changed_inside(receiver);
            place.ok_or_else(|| unsupported("target of the method"))
        };
        if let ("dedup", Receiver::Vec, []) = (name.text.as_str(), of, arguments) {
            let place = changed(self, receiver)?;
            let element = Inferred::Value(Value::Open(element));
            self.obligations.push(Obligation {
                line,
                derived: Derived::Equality,
                ty: element,
            });
            let change = Change::Dedup { element };
            return Ok(Statement::Change { place, change }.into());
        }
        let called = vectors::method(&name.text, of);
        let called = called.and_then(|called| called.given(arguments));
        let called = called.ok_or_else(|| {
            unsupported(match of {
                Receiver::Vec => "method of a Vec",
                Receiver::Slice => "method of a slice",
            })
        })?;
        if let Called::Reading(Reading::Alone(reading::Alone::IsSorted), _)
        | Called::Changing(Changing::Alone(changing::Alone::Sort)) = called
        {
            self.unknowns.demands.push(Demand {
                line,
                ty: Inferred::Value(Value::Open(element)),
                constraint: Constraint {
                    ability: Ability::Ordered,
                    traits: BTreeSet::new(),
                },
            });
        }
        let (kind, returned) = match called {
            Called::Reading(method, returned) => {
                let receiver = Box::new(receiver);
                let method = method.map(|given| self.argument_of_vector(element, given));
                let method = method.transposed()?;
                (Kind::Read { receiver, method }, returned)
            }
            Called::Changing(method) => {
                let place = changed(self, receiver)?;
                let method = method.map(|given| self.argument_of_vector(element, given));
                let change = Change::Library(method.transposed()?);
                return Ok(Statement::Change { place, change }.into());
            }
            Called::Taking(method, returned) => {
                let place = changed(self, receiver)?;
                let method = method.map(|given| self.argument_of_vector(element, given));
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
        let open = Value::Open(element);
        let ty = Inferred::Value(match returned {
            Returned::Usize => Value::USIZE,
            Returned::Bool => Value::Bool,
            Returned::Element => open,
            Returned::OptionOfElement => option(self, Inferred::Value(open)),
            Returned::OptionOfReference => option(self, Inferred::Reference(element)),
            Returned::Cloned => self.vec_of_clones(line, element),
        });
        Ok(Expr { ty, kind }.into())
    }

    pub(super) fn vec_of_clones(&mut self, line: usize, element: Slot) -> Value {
        self.obligations.push(Obligation {
            line,
            derived: Derived::Clone,
            ty: Inferred::Value(Value::Open(element)),
        });
        Value::Vec(element)
    }

    fn combined(
        &mut self,
        name: &syntax::Name,
        element: Slot,
        arguments: &[syntax::Expr],
    ) -> Result<Option<Combined>, Error> {
        let line = name.line;
        let (_, parts) = self.unknowns.behind(Inferred::Value(Value::Open(element)));
        let (method, ty) = match (name.text.as_str(), arguments, parts) {
            ("concat", [], Value::Str | Value::String) => {
                (Reading::Alone(reading::Alone::ConcatTexts), Value::String)
            }
            ("join", [separator], Value::Str | Value::String) => {
                let text = self.unknowns.reference(line, Inferred::Value(Value::Str));
                let separator = self.typed(separator, text)?;
                let method = Reading::With(reading::With::JoinTexts, Box::new(separator));
                (method, Value::String)
            }
            ("concat", [], Value::Vec(inside) | Value::Slice(inside)) => (
                Reading::Alone(reading::Alone::ConcatSlices),
                self.vec_of_clones(line, inside),
            ),
            ("join", [separator], Value::Vec(inside) | Value::Slice(inside)) => {
                let separator = self.separator(inside, separator)?;
                let method = Reading::With(reading::With::JoinSlices, Box::new(separator));
                (method, self.vec_of_clones(line, inside))
            }
            ("concat", [], Value::Open(_)) | ("join", [_], Value::Open(_)) => {
                let construct = "method of a value without a known type";
                let name = name.text.clone();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
            _ => return Ok(None),
        };
        Ok(Some((method, Inferred::Value(ty))))
    }

    fn separator(&mut self, inside: Slot, source: &syntax::Expr) -> Result<OpenExpr, Error> {
        let open = Inferred::Value(Value::Open(inside));
        let separator = match &source.kind {
            syntax::Kind::Borrow(separator)
                if self.expects_shared(open)
                    && !matches!(separator.kind, syntax::Kind::Part { .. }) =>
            {
                self.typed(separator, open)?
            }
            _ => {
                let element = Inferred::Reference(inside);
                let separator = self.expr(source, Some(element))?;
                if let (1, Value::Slice(given)) = self.unknowns.behind(separator.ty) {
                    self.same(source.line, Inferred::Value(Value::Open(given)), open)?;
                    return Ok(separator);
                }
                self.coerce(source.line, separator.ty, element)?;
                separator
            }
        };
        let ty = Inferred::Value(Value::Vec(inside));
        let kind = Kind::List(vec![separator]);
        Ok(Expr { ty, kind })
    }

    fn argument_of_vector(
        &mut self,
        element: Slot,
        (parameter, argument): (Parameter, &syntax::Expr),
    ) -> Result<Box<OpenExpr>, Error> {
        let line = argument.line;
        let open = Inferred::Value(Value::Open(element));
        let required = |derived| Obligation {
            line,
            derived,
            ty: open,
        };
        let (argument, expected) = match (parameter, &argument.kind) {
            (Parameter::Index, _) => (argument, Inferred::Value(Value::USIZE)),
            (Parameter::Element, _) => (argument, open),
            (Parameter::Sought, kind) => {
                self.obligations.push(required(Derived::Equality));
                match kind {
                    syntax::Kind::Borrow(sought) if self.expects_shared(open) => (&**sought, open),
                    _ => (argument, Inferred::Reference(element)),
                }
            }
            (Parameter::Extension, _) => return self.extension(element, argument).map(Box::new),
            (Parameter::Cloned, _) => {
                self.obligations.push(required(Derived::Clone));
                let slice = Inferred::Value(Value::Slice(element));
                (argument, self.unknowns.reference(line, slice))
            }
            (Parameter::Emptied, _) => {
                let vec = Inferred::Value(Value::Vec(element));
                let slot = self.unknowns.mutable_reference(line, vec);
                let emptied = self.passed(argument, Inferred::MutableReference(slot))?;
                self.staying(line, &emptied)?;
                return Ok(Box::new(emptied));
            }
            (Parameter::Predicate, _) => {
                let parameters = vec![Inferred::Reference(element)];
                let holds = Some(Inferred::Value(Value::Bool));
                let slots = self.unknowns.function(line, parameters, holds);
                let function = Value::Function(slots);
                (argument, Inferred::Value(function))
            }
        };
        self.typed(argument, expected).map(Box::new)
    }

    fn extension(&mut self, element: Slot, source: &syntax::Expr) -> Result<OpenExpr, Error> {
        let line = source.line;
        let open = |slot| Inferred::Value(Value::Open(slot));
        let argument = self.source(source)?;
        let (item, values) = match self.unknowns.found(argument.ty) {
            Inferred::Value(Value::Vec(item)) => (open(item), argument),
            Inferred::Reference(to)
                if let Inferred::Value(Value::Vec(item) | Value::Slice(item)) =
                    self.unknowns.found(open(to)) =>
            {
                (Inferred::Reference(item), argument)
            }
            Inferred::Value(Value::Iterator(item, running)) => {
                let unasked = self.unasked(&[], running);
                let asking = unasked.by((line, "extend"), Asks::InSteps)?;
                self.kept_in_memory((line, "extend"), &asking)?;
                let iterator = Box::new(argument);
                let consumer = Method::Alone(ConsumerAlone::Collect);
                let kind = Kind::Consumed { iterator, consumer };
                let ty = Inferred::Value(Value::Vec(item));
                (open(item), Expr { ty, kind })
            }
            ty => {
                let construct = match self.unknowns.behind(ty).1 {
                    Value::Open(_) => "method of a value without a known type",
                    _ => "argument of the method",
                };
                let name = "extend".to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
        };
        self.asked(Postponed::Extended(Extended {
            line,
            given: vec![(item, element)],
        }))?;
        Ok(values)
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_method_of_vector_with_each_method_then_returns_a_value_of_its_type() {
        let cases = [
            ("v.insert(1, a)", "()"),
            ("v.truncate(1)", "()"),
            ("v.swap(0, 1)", "()"),
            ("v.reverse()", "()"),
            ("v.sort()", "()"),
            ("m.sort_unstable()", "()"),
            ("t.sort()", "()"),
            ("w[0][1..].sort()", "()"),
            ("w.dedup()", "()"),
            ("m.dedup()", "()"),
            ("s.is_sorted()", "bool"),
            ("q[0].is_sorted()", "bool"),
            ("v.extend(m.clone())", "()"),
            ("v.extend(m.iter().cloned())", "()"),
            ("w[0].extend(&o)", "()"),
            ("w[0].extend(o)", "()"),
            ("w[0].extend(p)", "()"),
            ("w[0].extend(p.iter())", "()"),
            ("t.extend(s)", "()"),
            ("t.extend(&t.clone())", "()"),
            ("v.extend_from_slice(s)", "()"),
            ("v.extend_from_slice(&m.clone())", "()"),
            ("v.append(m)", "()"),
            ("m.append(&mut v)", "()"),
            ("v.retain(|x| x.is_empty())", "()"),
            ("w[0].retain(|x| *x > 1)", "()"),
            ("v.remove(0)", "String"),
            ("v.swap_remove(0)", "String"),
            ("m.insert(m.len(), a)", "()"),
            ("w[0].remove(0)", "u8"),
            ("v.first()", "Option<&String>"),
            ("s.last()", "Option<&String>"),
            ("s.contains(&a)", "bool"),
            ("m.contains(b)", "bool"),
            ("t.contains(&b)", "bool"),
            ("v.join(&a)", "String"),
            ("s.join(\", \")", "String"),
            ("v.concat()", "String"),
            ("w.join(&1)", "Vec<u8>"),
            ("w.join(p)", "Vec<u8>"),
            ("w.join(&w[0][0])", "Vec<u8>"),
            ("w.concat()", "Vec<u8>"),
            ("d.join(&o)", "Vec<Vec<u8>>"),
            ("d.concat().concat()", "Vec<u8>"),
            ("q.join(&b)", "Vec<&String>"),
            ("q.join(&t[1..])", "Vec<&String>"),
            ("q.concat()", "Vec<&String>"),
            ("v.to_vec()", "Vec<String>"),
            ("s.to_vec()", "Vec<String>"),
            ("t.to_vec()", "Vec<&String>"),
            ("Vec::with_capacity(1)", "Vec<String>"),
            ("Vec::<u8>::with_capacity(v.len())", "Vec<u8>"),
        ];
        for (value, ty) in cases {
            for (written, is_resolved) in [(ty, true), ("Option<Vec<bool>>", false)] {
                let source = format!(
                    "fn f<'a>(mut v: Vec<String>, m: &mut Vec<String>, mut w: Vec<Vec<u8>>, a: String, s: &'a [String], b: &String, mut t: Vec<&'a String>, o: Vec<u8>, p: &[u8], d: Vec<Vec<Vec<u8>>>, q: &[Vec<&'a String>]) -> {written} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(
                    program.is_ok(),
                    is_resolved,
                    "{value} as {written}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_method_of_vector_with_argument_of_other_type_then_returns_its_line() {
        let cases = [
            "v.insert(\ntrue, 1);",
            "v.insert(0,\ntrue);",
            "v.truncate(\ntrue);",
            "v.swap(0,\n1u8);",
            "v.remove(\n-1i8);",
            "v.swap_remove(\n&0);",
            "v.extend(\nvec![true]);",
            "v.extend(\n&vec![true]);",
            "v.extend_from_slice(\n&vec![true]);",
            "v.extend_from_slice(\n1);",
            "v.append(\n&mut vec![true]);",
            "v.append(\n1);",
            "v.retain(|x|\n1);",
            "v.contains(\n&true);",
            "vec![vec![1]].join(\n&true);",
            "vec![vec![1]].join(\ns);",
            "vec![\"a\"].join(\n1);",
            "let t: bool =\nvec![\"a\"].concat();",
            "v.contains(\n1);",
            "let w: Vec<bool> =\nv.to_vec();",
            "Vec::<u8>::with_capacity(\ntrue);",
        ];
        for body in cases {
            let source = format!("fn f(mut v: Vec<u8>, s: &[bool]) {{ {body} }}");
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_vector_with_unsupported_form_then_returns_it_with_its_line() {
        let target = "target of the method";
        let of_vec = "method of a Vec";
        let argument = "argument of the method";
        let open = "method of a value without a known type";
        let kept = "reference that stays longer than the enum it changes is open";
        let of_slice = "method of a slice";
        let cases = [
            ("v.clone()\n.insert(0, 1);", target, "insert"),
            ("v.clone()\n.truncate(0);", target, "truncate"),
            ("v.clone()\n.reverse();", target, "reverse"),
            ("v.clone()\n.sort();", target, "sort"),
            ("v.clone()\n.dedup();", target, "dedup"),
            ("v\n.dedup_by_key(|a| *a / 2);", of_vec, "dedup_by_key"),
            ("v\n.sort_by(|a, b| b.cmp(a));", of_vec, "sort_by"),
            ("s\n.is_sorted_by(|a, b| a < b);", of_slice, "is_sorted_by"),
            ("v.clone()\n.swap(0, 1);", target, "swap"),
            ("v.clone()\n.remove(0);", target, "remove"),
            ("v.clone()\n.swap_remove(0);", target, "swap_remove"),
            ("v\n.drain(0);", of_vec, "drain"),
            ("v\n.drain(0..1);", of_vec, "drain"),
            ("v\n.drain(..);", of_vec, "drain"),
            ("v\n.splice(..=1, s);", of_vec, "splice"),
            ("v\n.extend_from_within(..1);", of_vec, "extend_from_within"),
            ("v\n.get_mut(1..);", of_vec, "get_mut"),
            ("v\n.copy_within(1.., 0);", of_vec, "copy_within"),
            ("s\n.get_mut(..1);", of_slice, "get_mut"),
            ("s\n.copy_within(..1, 0);", of_slice, "copy_within"),
            ("v\n.insert(0);", of_vec, "insert"),
            ("v\n.reverse(0);", of_vec, "reverse"),
            ("s\n.insert(0, 1);", of_slice, "insert"),
            ("s\n.truncate(0);", of_slice, "truncate"),
            ("s\n.remove(0);", of_slice, "remove"),
            ("s\n.swap_remove(0);", of_slice, "swap_remove"),
            ("s\n.iter_mut();", of_slice, "iter_mut"),
            ("s\n.first(1);", of_slice, "first"),
            ("s\n.extend(v);", of_slice, "extend"),
            ("s\n.append(&mut v);", of_slice, "append"),
            ("s\n.retain(|x| true);", of_slice, "retain"),
            ("v.clone()\n.extend(&v);", target, "extend"),
            ("v.clone()\n.retain(|x| true);", target, "retain"),
            ("v.extend(\nSome(1));", argument, "extend"),
            ("v.extend(\n&mut s.iter());", argument, "extend"),
            ("v.extend(\n&1);", argument, "extend"),
            (
                "if let E::V(p, q) = e { v.append(\nif true { p } else { q }) }",
                kept,
                "&mut",
            ),
            ("let g = |w| v.extend(\nw); g(s);", open, "extend"),
            (
                "let mut c = Vec::new(); c.extend_from_slice(\na);",
                "clone of",
                "N",
            ),
            ("a.contains(\n&N);", "equality of", "N"),
            ("a\n.to_vec();", "clone of", "N"),
            ("vec![a]\n.concat();", "clone of", "N"),
            ("vec![a]\n.join(a);", "clone of", "N"),
            ("v\n.concat();", of_vec, "concat"),
            ("s\n.join(\", \");", of_slice, "join"),
            ("vec![s]\n.join();", of_vec, "join"),
            ("Vec::new()\n.concat();", open, "concat"),
            ("Vec::new()\n.join(\",\");", open, "join"),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "struct N; enum E {{ V(Vec<u8>, Vec<u8>), W }} fn f(mut v: Vec<u8>, s: &[u8], a: &[N], e: &mut E) {{ {body} }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_vector_with_elements_without_order_then_returns_them_with_its_line() {
        let cases = [
            ("fn f(v: &mut [bool]) { v\n.sort(); }", "bool"),
            ("fn f(v: &mut [bool]) { v\n.sort_unstable(); }", "bool"),
            ("fn f(v: &[bool]) -> bool { v\n.is_sorted() }", "bool"),
            ("fn f(v: &mut [(u8, u8)]) { v\n.sort(); }", "(_, _)"),
            ("fn f(v: &mut [()]) { v\n.sort(); }", "()"),
            ("fn f(v: &mut [Option<u8>]) { v\n.sort(); }", "Option"),
            ("fn f(v: &mut [Vec<u8>]) { v\n.sort(); }", "Vec"),
            ("fn f(v: &mut [&[u8]]) { v\n.sort(); }", "[_]"),
            ("fn f(v: &mut [Box<u8>]) { v\n.sort(); }", "Box"),
            (
                "#[derive(PartialEq, Eq, PartialOrd, Ord)] struct S; fn f(v: &mut [&S]) { v\n.sort(); }",
                "S",
            ),
            (
                "fn f() { let mut v = Vec::new(); v\n.sort(); v.push(true); }",
                "bool",
            ),
        ];
        for (source, name) in cases {
            let construct = "ordering of";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, source).unwrap().items.into());
            assert_eq!(program, expected, "{source}");
        }
    }

    #[test]
    fn when_method_of_vector_with_order_of_a_type_known_later_then_returns_program() {
        let cases = [
            "fn f() { let mut v = Vec::new(); v.sort(); v.push(1u8); }",
            "fn f() -> bool { let mut v = Vec::new(); v.push(1); v.is_sorted() }",
            "fn f<T: Ord>(a: T) { let mut v = Vec::new(); v.sort(); v.push(a); }",
        ];
        for source in cases {
            let program = resolve(&parse(0, source).unwrap().items.into());
            assert!(program.is_ok(), "{source}: {program:?}");
        }
    }

    #[test]
    fn when_extended_with_type_known_later_then_returns_what_the_items_give() {
        let cases = [
            ("a.extend(w); g(&a);", true),
            ("a.extend(&w); g(&a);", true),
            ("a.extend(&w); h(&a);", true),
            ("a.extend(w); h(&a);", false),
            (
                "let mut b = Vec::new(); a.extend(b.clone()); b.push(1u8); g(&a);",
                true,
            ),
            (
                "let mut b = Vec::new(); a.extend(b.clone()); g(&a); b.push(&1);",
                true,
            ),
            ("a.extend(&w);", false),
            ("a.extend(w.iter().map(|x| *x)); g(&a);", true),
        ];
        for (body, is_resolved) in cases {
            let source = format!(
                "fn g(a: &[u8]) {{}} fn h(a: &[&u8]) {{}} fn f(w: Vec<u8>) {{ let mut a = Vec::new(); {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_resolved, "{body}: {program:?}");
        }
    }
}
