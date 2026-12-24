use crate::error::{Error, Reason};
use crate::library::Constructor;
use crate::primitive::Derived;
use crate::program::{Extraction, ExtractionWith, Kind};
use crate::resolve::inference::methods::Returned;
use crate::resolve::inference::{Inference, Obligation, OpenExpr};
use crate::resolve::unknowns::{Inferred, Origin, Slot, Unknown, Value};
use crate::syntax;

impl Inference<'_> {
    pub(super) fn method_of_option(
        &mut self,
        method: &syntax::Name,
        receiver: OpenExpr,
        inside: Slot,
        arguments: &[syntax::Expr],
    ) -> Result<(Returned, Kind<Inferred, Unknown>), Error> {
        let line = method.line;
        let value = Value::Open(inside);
        let receiver = Box::new(receiver);
        let found = self.unknowns.found(Inferred::Value(value));
        Ok(match (method.text.as_str(), arguments, found) {
            ("is_some", [], _) => {
                let constructor = Constructor::Some;
                let kind = Kind::Is {
                    constructor,
                    receiver,
                };
                (Returned::Value(Value::Bool), kind)
            }
            ("is_none", [], _) => {
                let constructor = Constructor::None;
                let kind = Kind::Is {
                    constructor,
                    receiver,
                };
                (Returned::Value(Value::Bool), kind)
            }
            ("unwrap", [], _) => {
                let extraction = Extraction::UnwrapOption;
                let kind = Kind::Extracted {
                    extraction,
                    receiver,
                };
                (Returned::Value(value), kind)
            }
            ("expect", [message], _) => {
                let kind = Kind::ExtractedWith {
                    extraction: ExtractionWith::ExpectOption,
                    receiver,
                    argument: Box::new(self.typed(message, Inferred::Value(Value::Str))?),
                };
                (Returned::Value(value), kind)
            }
            ("unwrap_or", [other], _) => {
                let kind = Kind::ExtractedWith {
                    extraction: ExtractionWith::UnwrapOptionOr,
                    receiver,
                    argument: Box::new(self.typed(other, Inferred::Value(value))?),
                };
                (Returned::Value(value), kind)
            }
            ("ok_or", [error], _) => {
                let argument = Box::new(self.expr(error, None)?);
                let origin = Origin { line, of: "Result" };
                let failed = self.unknowns.slot(origin, Some(argument.ty));
                let extraction = ExtractionWith::OkOr;
                let kind = Kind::ExtractedWith {
                    extraction,
                    receiver,
                    argument,
                };
                (Returned::Value(Value::Result(inside, failed)), kind)
            }
            ("as_ref", [], _) => {
                let returned = Returned::OptionOf(Inferred::Reference(inside));
                (returned, Kind::Borrow(receiver))
            }
            ("as_deref", [], Inferred::Value(Value::String)) => {
                let returned = Returned::OptionOf(Inferred::Value(Value::Str));
                (returned, Kind::Borrow(receiver))
            }
            ("as_deref", [], Inferred::Value(Value::Vec(element))) => {
                let returned = Returned::OptionOf(Inferred::Value(Value::Slice(element)));
                (returned, Kind::Borrow(receiver))
            }
            ("cloned" | "copied", [], Inferred::Reference(to)) => {
                let (derived, ty) = (Derived::Clone, Inferred::Value(Value::Open(to)));
                self.obligations.push(Obligation { line, derived, ty });
                (Returned::OptionOf(ty), Kind::Clone(receiver))
            }
            _ => {
                let construct = "method of an Option";
                let name = method.text.clone();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
        })
    }

    pub(super) fn method_of_result(
        &mut self,
        method: &syntax::Name,
        receiver: OpenExpr,
        [done, failed]: [Slot; 2],
        arguments: &[syntax::Expr],
    ) -> Result<(Returned, Kind<Inferred, Unknown>), Error> {
        let line = method.line;
        let [value, error] = [done, failed].map(Value::Open);
        let receiver = Box::new(receiver);
        Ok(match (method.text.as_str(), arguments) {
            ("is_ok", []) => {
                let constructor = Constructor::Ok;
                let kind = Kind::Is {
                    constructor,
                    receiver,
                };
                (Returned::Value(Value::Bool), kind)
            }
            ("is_err", []) => {
                let constructor = Constructor::Err;
                let kind = Kind::Is {
                    constructor,
                    receiver,
                };
                (Returned::Value(Value::Bool), kind)
            }
            ("unwrap", []) => {
                self.debugged.push((line, Inferred::Value(error)));
                let extraction = Extraction::UnwrapResult;
                let kind = Kind::Extracted {
                    extraction,
                    receiver,
                };
                (Returned::Value(value), kind)
            }
            ("expect", [message]) => {
                self.debugged.push((line, Inferred::Value(error)));
                let kind = Kind::ExtractedWith {
                    extraction: ExtractionWith::ExpectResult,
                    receiver,
                    argument: Box::new(self.typed(message, Inferred::Value(Value::Str))?),
                };
                (Returned::Value(value), kind)
            }
            ("unwrap_or", [other]) => {
                let kind = Kind::ExtractedWith {
                    extraction: ExtractionWith::UnwrapResultOr,
                    receiver,
                    argument: Box::new(self.typed(other, Inferred::Value(value))?),
                };
                (Returned::Value(value), kind)
            }
            ("ok", []) => {
                let extraction = Extraction::Ok;
                let kind = Kind::Extracted {
                    extraction,
                    receiver,
                };
                (Returned::OptionOf(Inferred::Value(value)), kind)
            }
            ("err", []) => {
                let extraction = Extraction::Err;
                let kind = Kind::Extracted {
                    extraction,
                    receiver,
                };
                (Returned::OptionOf(Inferred::Value(error)), kind)
            }
            ("as_ref", []) => {
                let [done, failed] = [done, failed].map(|to| {
                    let origin = Origin { line, of: "Result" };
                    let reference = Inferred::Reference(to);
                    self.unknowns.slot(origin, Some(reference))
                });
                let returned = Returned::Value(Value::Result(done, failed));
                (returned, Kind::Borrow(receiver))
            }
            _ => {
                let construct = "method of a Result";
                let name = method.text.clone();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_method_with_option_or_result_then_returns_a_value_of_its_type() {
        let cases = [
            ("a.is_some()", "bool"),
            ("(&a).is_none()", "bool"),
            ("a.unwrap()", "String"),
            ("a.expect(\"b\")", "String"),
            ("a.expect(&s)", "String"),
            ("a.unwrap_or(s)", "String"),
            ("a.ok_or(true)", "Result<String, bool>"),
            ("a.as_ref()", "Option<&String>"),
            ("(&a).as_ref().unwrap()", "&String"),
            ("a.as_deref()", "Option<&str>"),
            ("v.as_deref()", "Option<&[u8]>"),
            ("a.as_ref().cloned()", "Option<String>"),
            ("Some(&1u8).copied()", "Option<u8>"),
            ("a.as_ref().as_ref().cloned()", "Option<&String>"),
            ("r.is_ok()", "bool"),
            ("r.is_err()", "bool"),
            ("r.unwrap()", "String"),
            ("r.expect(\"b\")", "String"),
            ("r.unwrap_or(s)", "String"),
            ("r.ok()", "Option<String>"),
            ("r.err()", "Option<i8>"),
            ("r.as_ref()", "Result<&String, &i8>"),
            ("(&r).as_ref().ok()", "Option<&String>"),
        ];
        for (value, ty) in cases {
            for (written, is_resolved) in [(ty, true), ("Option<Vec<bool>>", false)] {
                let source = format!(
                    "fn f(a: Option<String>, v: Option<Vec<u8>>, r: Result<String, i8>, s: String) -> {written} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(
                    program.is_ok(),
                    is_resolved,
                    "{value} {written}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_method_with_wrong_argument_then_returns_error_with_its_line() {
        let cases = [
            "a.expect(\n1);",
            "a.unwrap_or(\ntrue);",
            "r.expect(\n1);",
            "r.unwrap_or(\ntrue);",
        ];
        for statement in cases {
            let source = format!("fn f(a: Option<u8>, r: Result<u8, u8>) {{ {statement} }}");
            let (line, reason) = (2, Reason::Types);
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line, reason }), "{statement}");
        }
    }

    #[test]
    fn when_method_with_other_name_or_type_inside_then_returns_error_with_its_line() {
        let cases = [
            ("method of an Option", "a", "filter(1)"),
            ("method of an Option", "a", "unwrap(1)"),
            ("method of an Option", "a", "cloned()"),
            ("method of an Option", "a", "as_deref()"),
            ("method of a Result", "r", "is_some()"),
            ("method of a Result", "r", "ok(1)"),
            ("method of a Result", "r", "cloned()"),
        ];
        for (construct, of, called) in cases {
            let source =
                format!("fn f(a: Option<u8>, r: Result<u8, u8>) {{ let b = {of}\n.{called}; }}");
            let name = called.split('(').next().unwrap().to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line: 2, reason }), "{called}");
        }
    }

    #[test]
    fn when_unwrap_with_error_then_returns_program_only_for_known_debug_text() {
        let cases = [
            ("bool", None),
            ("i64", None),
            ("&String", None),
            ("String", None),
            ("()", None),
            ("char", Some("char")),
            ("f64", Some("float")),
            ("S", Some("S")),
            ("&Option<u8>", Some("Option")),
        ];
        for (error, refused) in cases {
            for call in ["unwrap()", "expect(\"b\")"] {
                let source =
                    format!("struct S {{}} fn f(r: Result<u8, {error}>) {{ r\n.{call}; }}");
                let found = resolve(&parse(0, &source).unwrap().items.into());
                let refused = refused.map(|name| {
                    let construct = "Debug text of";
                    let name = name.to_string();
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 2, reason }
                });
                assert_eq!(found.err(), refused, "{error} {call}");
            }
        }
    }

    #[test]
    fn when_cloned_with_value_without_clone_then_returns_error_with_its_line() {
        let source = "struct S {} fn f(a: Option<&S>) { a\n.cloned(); }";
        let construct = "clone of";
        let name = "S".to_string();
        let reason = Reason::Meaning { construct, name };
        let found = resolve(&parse(0, source).unwrap().items.into());
        assert_eq!(found, Err(Error { line: 2, reason }));
    }
}
