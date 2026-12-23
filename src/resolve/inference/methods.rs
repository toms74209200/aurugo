use crate::error::{Error, Reason};
use crate::primitive::Derived;
use crate::program::{Change, Expr, Kind, Lookup, Place, Size, Statement, Taking};
use crate::resolve::Inside;
use crate::resolve::inference::statements::{End, Evaluated};
use crate::resolve::inference::{Inference, Obligation, OpenExpr, str_method};
use crate::resolve::unknowns::{Inferred, Origin, Slot, Unknown, Value};
use crate::syntax;

#[derive(Clone)]
struct Call<'a> {
    method: &'a syntax::Name,
    arguments: &'a [syntax::Expr],
}

impl Call<'_> {
    fn unsupported(&self, construct: &'static str) -> Error {
        let name = self.method.text.clone();
        let reason = Reason::Meaning { construct, name };
        let line = self.method.line;
        Error { line, reason }
    }
}

impl From<OpenExpr> for Evaluated {
    fn from(value: OpenExpr) -> Self {
        Evaluated {
            statements: Vec::new(),
            end: End::Value(value),
        }
    }
}

fn open(slot: Slot) -> Inferred {
    Inferred::Value(Value::Open(slot))
}

impl Inference<'_> {
    pub(super) fn method(
        &mut self,
        receiver: &syntax::Expr,
        method: &syntax::Name,
        arguments: &[syntax::Expr],
    ) -> Result<Evaluated, Error> {
        let call = Call { method, arguments };
        let read_before = self.reads.len();
        let receiver = self.expr(receiver, None)?;
        let construct = match self.unknowns.behind(receiver.ty).1 {
            Value::Open(_) => "method of a value without a known type",
            _ if let ("clone", []) = (method.text.as_str(), arguments) => {
                return Ok(self.cloned(method.line, receiver).into());
            }
            Value::Str | Value::String => {
                let Some((method, result)) = str_method(&method.text) else {
                    return Err(call.unsupported("method of a string"));
                };
                if !arguments.is_empty() {
                    return Err(call.unsupported("number of arguments for"));
                }
                let receiver = Box::new(receiver);
                let kind = Kind::StrMethod { method, receiver };
                let ty = Inferred::Value(result);
                return Ok(Expr { ty, kind }.into());
            }
            Value::Vec(element) => match (method.text.as_str(), arguments) {
                ("push", [value]) => {
                    let place = self.changed(&call, receiver)?;
                    let value = self.typed(value, open(element))?;
                    let change = Change::Push(value);
                    return Ok(Statement::Change { place, change }.into());
                }
                ("pop", []) => {
                    let place = self.changed(&call, receiver)?;
                    return Ok(self.taken(method, element, place, Taking::Last).into());
                }
                ("clear", []) => {
                    return self.cleared(&call, read_before, receiver, Kind::List(Vec::new()));
                }
                _ => match self.of_elements(&call, receiver, element)? {
                    Some(value) => return Ok(value.into()),
                    None => "method of a Vec",
                },
            },
            Value::Slice(element) => match self.of_elements(&call, receiver, element)? {
                Some(value) => return Ok(value.into()),
                None => "method of a slice",
            },
            Value::Defined(id) => match self.items.declarations[id.0].inside {
                Inside::Struct(_) => "method of a struct",
                Inside::Units(_) | Inside::Variants(_) => "method of an enum",
            },
            Value::Bool => "method of a bool",
            Value::Integer(_) | Value::OpenInteger(_) => "method of an integer",
            Value::Option(_) => "method of an Option",
            Value::Result(..) => "method of a Result",
        };
        Err(call.unsupported(construct))
    }

    fn cloned(&mut self, line: usize, receiver: OpenExpr) -> OpenExpr {
        let ty = match self.unknowns.found(receiver.ty) {
            Inferred::Reference(to) => open(to),
            ty @ Inferred::Value(_) => ty,
        };
        self.obligations.push(Obligation {
            line,
            derived: Derived::Clone,
            ty,
        });
        let kind = Kind::Clone(Box::new(receiver));
        Expr { ty, kind }
    }

    fn changed(
        &self,
        call: &Call<'_>,
        receiver: OpenExpr,
    ) -> Result<Place<Inferred, Unknown>, Error> {
        let place = Place::new(receiver);
        place.ok_or_else(|| call.unsupported("target of the method"))
    }

    fn cleared(
        &mut self,
        call: &Call<'_>,
        read_before: usize,
        receiver: OpenExpr,
        empty: Kind<Inferred, Unknown>,
    ) -> Result<Evaluated, Error> {
        let ty = receiver.ty;
        let place = self.changed(call, receiver)?;
        self.assigned(&place, read_before);
        let value = Expr { ty, kind: empty };
        Ok(Statement::Assign { place, value }.into())
    }

    fn taken(
        &mut self,
        method: &syntax::Name,
        value: Slot,
        place: Place<Inferred, Unknown>,
        taking: Taking,
    ) -> OpenExpr {
        let kind = Kind::Taking { place, taking };
        let line = method.line;
        let origin = Origin { line, of: "Option" };
        let value = self.unknowns.slot(origin, Some(open(value)));
        let ty = Inferred::Value(Value::Option(value));
        Expr { ty, kind }
    }

    fn of_elements(
        &mut self,
        call: &Call<'_>,
        receiver: OpenExpr,
        element: Slot,
    ) -> Result<Option<OpenExpr>, Error> {
        let receiver = Box::new(receiver);
        let (value, kind) = match (call.method.text.as_str(), call.arguments) {
            ("len", []) => {
                let size = Size::Len;
                (Value::USIZE, Kind::Size { size, receiver })
            }
            ("is_empty", []) => {
                let size = Size::IsEmpty;
                (Value::Bool, Kind::Size { size, receiver })
            }
            ("get", [index]) => {
                let sought = Box::new(self.typed(index, Inferred::Value(Value::USIZE))?);
                let kind = Kind::Lookup {
                    lookup: Lookup::ElementIfAny,
                    receiver,
                    sought,
                };
                (self.found_in(call, element), kind)
            }
            _ => return Ok(None),
        };
        let ty = Inferred::Value(value);
        Ok(Some(Expr { ty, kind }))
    }

    fn found_in(&mut self, call: &Call<'_>, element: Slot) -> Value {
        let line = call.method.line;
        let origin = Origin { line, of: "Option" };
        let reference = Inferred::Reference(element);
        Value::Option(self.unknowns.slot(origin, Some(reference)))
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_method_with_collections_then_returns_a_value_of_its_type() {
        let cases = [
            ("v.len()", "usize"),
            ("v.is_empty()", "bool"),
            ("v.get(1)", "Option<&String>"),
            ("v.pop()", "Option<String>"),
            ("v.clone()", "Vec<String>"),
            ("s.len()", "usize"),
            ("s.is_empty()", "bool"),
            ("s.get(1)", "Option<&String>"),
            ("s.clone()", "&[String]"),
            ("k.clone()", "String"),
            ("1u8.clone()", "u8"),
        ];
        for (value, ty) in cases {
            for (written, is_resolved) in [(ty, true), ("Option<Vec<bool>>", false)] {
                let source = format!(
                    "fn f(v: Vec<String>, s: &[String], k: &String) -> {written} {{ {value} }}"
                );
                let program = resolve(&parse(&source).unwrap());
                assert_eq!(
                    program.is_ok(),
                    is_resolved,
                    "{value} as {written}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_method_with_changes_then_returns_nothing() {
        let cases = ["v.push(1)", "v.clear()", "w[0].push(1)", "w[0].clear()"];
        for value in cases {
            let source = format!("fn f(v: Vec<u8>, w: Vec<Vec<u8>>) {{ {value} }}");
            let program = resolve(&parse(&source).unwrap());
            assert!(program.is_ok(), "{value}: {program:?}");
        }
    }

    #[test]
    fn when_method_with_types_known_later_then_returns_program() {
        let cases = [
            "let mut a = Vec::new(); a.push(k); let b: &str = a[0]; b",
            "let mut a = Vec::new(); a.push(Vec::new()); a[0].push(k); a[0][0]",
            "let a = Vec::new(); a",
            "let a = vec![None, Some(k)]; k",
        ];
        for body in cases {
            let result = match body.ends_with(" a") {
                true => "Vec<bool>",
                false => "&str",
            };
            let source = format!("fn f(k: &str) -> {result} {{ {body} }}");
            let program = resolve(&parse(&source).unwrap());
            assert!(program.is_ok(), "{body}: {program:?}");
        }
    }

    #[test]
    fn when_method_with_other_types_then_returns_the_line_of_the_argument() {
        let cases = ["v.push(\ntrue);", "v.get(\ntrue);"];
        for body in cases {
            let source = format!("fn f(v: Vec<u8>) {{ {body} }}");
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            assert_eq!(resolve(&parse(&source).unwrap()), expected, "{body}");
        }
    }

    #[test]
    fn when_changed_with_value_that_is_no_place_then_returns_the_method() {
        let cases = [
            ("v.clone().push(1);", "push"),
            ("v.clone().pop();", "pop"),
            ("v.clone().clear();", "clear"),
        ];
        for (body, name) in cases {
            let source = format!("fn f(v: Vec<u8>) {{ {body} }}");
            let construct = "target of the method";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 1, reason });
            assert_eq!(resolve(&parse(&source).unwrap()), expected, "{body}");
        }
    }
}
