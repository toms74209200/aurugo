use crate::collections::Called;
use crate::error::{Error, Reason};
use crate::primitive::Derived;
use crate::program::{Change, Expr, Kind, Statement, Taking};
use crate::resolve::inference::statements::Evaluated;
use crate::resolve::inference::{Inference, Obligation, OpenExpr};
use crate::resolve::unknowns::{Inferred, Origin, Slot, Value};
use crate::syntax;
use crate::vectors::{self, Parameter, Receiver, Returned};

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
        let called = vectors::method(&name.text, of);
        let called = called.and_then(|called| called.given(arguments));
        let called = called.ok_or_else(|| {
            unsupported(match of {
                Receiver::Vec => "method of a Vec",
                Receiver::Slice => "method of a slice",
            })
        })?;
        let changed = |inference: &mut Self, receiver| {
            let place = inference.changed_inside(receiver);
            place.ok_or_else(|| unsupported("target of the method"))
        };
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
        if let Returned::Cloned = returned {
            self.obligations.push(Obligation {
                line,
                derived: Derived::Clone,
                ty: Inferred::Value(Value::Open(element)),
            });
        }
        let mut option = |inside| {
            let origin = Origin { line, of: "Option" };
            Value::Option(self.unknowns.slot(origin, Some(inside)))
        };
        let ty = Inferred::Value(match returned {
            Returned::Usize => Value::USIZE,
            Returned::Bool => Value::Bool,
            Returned::Element => Value::Open(element),
            Returned::OptionOfElement => option(Inferred::Value(Value::Open(element))),
            Returned::OptionOfReference => option(Inferred::Reference(element)),
            Returned::Cloned => Value::Vec(element),
        });
        Ok(Expr { ty, kind }.into())
    }

    fn argument_of_vector(
        &mut self,
        element: Slot,
        (parameter, argument): (Parameter, &syntax::Expr),
    ) -> Result<Box<OpenExpr>, Error> {
        let line = argument.line;
        let open = Inferred::Value(Value::Open(element));
        let (argument, expected) = match (parameter, &argument.kind) {
            (Parameter::Index, _) => (argument, Inferred::Value(Value::USIZE)),
            (Parameter::Element, _) => (argument, open),
            (Parameter::Sought, kind) => {
                self.obligations.push(Obligation {
                    line,
                    derived: Derived::Equality,
                    ty: open,
                });
                match kind {
                    syntax::Kind::Borrow(sought) if self.expects_shared(open) => (&**sought, open),
                    _ => (argument, Inferred::Reference(element)),
                }
            }
        };
        self.typed(argument, expected).map(Box::new)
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
            ("v.remove(0)", "String"),
            ("v.swap_remove(0)", "String"),
            ("m.insert(m.len(), a)", "()"),
            ("w[0].remove(0)", "u8"),
            ("v.first()", "Option<&String>"),
            ("s.last()", "Option<&String>"),
            ("s.contains(&a)", "bool"),
            ("m.contains(b)", "bool"),
            ("t.contains(&\"a\")", "bool"),
            ("v.to_vec()", "Vec<String>"),
            ("s.to_vec()", "Vec<String>"),
            ("t.to_vec()", "Vec<&str>"),
            ("Vec::with_capacity(1)", "Vec<String>"),
            ("Vec::<u8>::with_capacity(v.len())", "Vec<u8>"),
        ];
        for (value, ty) in cases {
            for (written, is_resolved) in [(ty, true), ("Option<Vec<bool>>", false)] {
                let source = format!(
                    "fn f<'a>(mut v: Vec<String>, m: &mut Vec<String>, mut w: Vec<Vec<u8>>, a: String, s: &'a [String], b: &String, t: Vec<&'a str>) -> {written} {{ {value} }}"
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
            "v.contains(\n&true);",
            "v.contains(\n1);",
            "let w: Vec<bool> =\nv.to_vec();",
            "Vec::<u8>::with_capacity(\ntrue);",
        ];
        for body in cases {
            let source = format!("fn f(mut v: Vec<u8>) {{ {body} }}");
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
        let of_slice = "method of a slice";
        let cases = [
            ("v.clone()\n.insert(0, 1);", target, "insert"),
            ("v.clone()\n.truncate(0);", target, "truncate"),
            ("v.clone()\n.reverse();", target, "reverse"),
            ("v.clone()\n.swap(0, 1);", target, "swap"),
            ("v.clone()\n.remove(0);", target, "remove"),
            ("v.clone()\n.swap_remove(0);", target, "swap_remove"),
            ("v\n.drain(0);", of_vec, "drain"),
            ("v\n.insert(0);", of_vec, "insert"),
            ("v\n.reverse(0);", of_vec, "reverse"),
            ("s\n.insert(0, 1);", of_slice, "insert"),
            ("s\n.truncate(0);", of_slice, "truncate"),
            ("s\n.remove(0);", of_slice, "remove"),
            ("s\n.swap_remove(0);", of_slice, "swap_remove"),
            ("s\n.iter_mut();", of_slice, "iter_mut"),
            ("s\n.first(1);", of_slice, "first"),
            ("a.contains(\n&N);", "equality of", "N"),
            ("a\n.to_vec();", "clone of", "N"),
        ];
        for (body, construct, name) in cases {
            let source = format!("struct N; fn f(mut v: Vec<u8>, s: &[u8], a: &[N]) {{ {body} }}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }
}
