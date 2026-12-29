use crate::error::{Error, Reason};
use crate::library::Constructor;
use crate::primitive::Derived;
use crate::program::{Extraction, ExtractionWith, Kind, Side};
use crate::resolve::inference::methods::Returned;
use crate::resolve::inference::{Inference, Obligation, OpenExpr};
use crate::resolve::unknowns::{Inferred, Origin, Slot, SlotOf, Unknown, Value};
use crate::syntax;

impl<'a> Inference<'a> {
    fn extracted_by(
        &mut self,
        (extraction, receiver): (ExtractionWith, Box<OpenExpr>),
        function: &syntax::Expr,
        (parameter, result): (Option<Inferred>, Value),
    ) -> Result<Kind<Inferred, Unknown>, Error> {
        let parameters = parameter.into_iter().collect();
        let result = Some(Inferred::Value(result));
        let slots = self.unknowns.function(function.line, parameters, result);
        let expected = Inferred::Value(Value::Function(slots));
        Ok(Kind::ExtractedWith {
            extraction,
            receiver,
            argument: Box::new(self.typed(function, expected)?),
        })
    }

    fn unwrapped(
        &mut self,
        line: usize,
        receiver: Box<OpenExpr>,
        (side, shown): (Side, Value),
        message: Option<&syntax::Expr>,
    ) -> Result<Kind<Inferred, Unknown>, Error> {
        let (derived, shown) = (Derived::Debug, Inferred::Value(shown));
        self.obligations.push(Obligation {
            line,
            derived,
            ty: shown,
        });
        let text = self.unknowns.reference(line, Inferred::Value(Value::Str));
        let message = message.map(|message| self.typed(message, text));
        Ok(Kind::Unwrapped {
            side,
            shown,
            receiver,
            message: message.transpose()?.map(Box::new),
        })
    }

    pub(super) fn method_of_option(
        &mut self,
        method: &syntax::Name,
        receiver: OpenExpr,
        inside: Slot,
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<(Returned, Kind<Inferred, Unknown>), Error> {
        let line = method.line;
        let open = |slot| Inferred::Value(Value::Open(slot));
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
                let text = self.unknowns.reference(line, Inferred::Value(Value::Str));
                let kind = Kind::ExtractedWith {
                    extraction: ExtractionWith::ExpectOption,
                    receiver,
                    argument: Box::new(self.typed(message, text)?),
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
                let failed = match expected.map(|ty| self.unknowns.found(ty)) {
                    Some(Inferred::Value(Value::Result(_, failed))) => failed,
                    _ => self.unknowns.slot(
                        Origin {
                            line,
                            of: SlotOf::BuiltIn("Result"),
                        },
                        None,
                    ),
                };
                let argument = Box::new(self.typed(error, open(failed))?);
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
                let returned =
                    Returned::OptionOf(self.unknowns.reference(line, Inferred::Value(Value::Str)));
                (returned, Kind::Borrow(receiver))
            }
            ("as_deref", [], Inferred::Value(Value::Vec(element))) => {
                let slice = Inferred::Value(Value::Slice(element));
                let returned = Returned::OptionOf(self.unknowns.reference(line, slice));
                (returned, Kind::Borrow(receiver))
            }
            ("copied", [], Inferred::Reference(to)) => {
                let ty = Inferred::Value(Value::Open(to));
                (Returned::OptionOf(ty), Kind::Dereference(receiver))
            }
            ("cloned", [], Inferred::Reference(to)) => {
                let (derived, ty) = (Derived::Clone, Inferred::Value(Value::Open(to)));
                self.obligations.push(Obligation { line, derived, ty });
                (Returned::OptionOf(ty), Kind::Clone(receiver))
            }
            ("map", [change], _) => {
                let changed = self.unknowns.slot(
                    Origin {
                        line,
                        of: SlotOf::BuiltIn("Option"),
                    },
                    None,
                );
                let with = (ExtractionWith::MapOption, receiver);
                let types = (Some(open(inside)), Value::Open(changed));
                let kind = self.extracted_by(with, change, types)?;
                (Returned::OptionOf(open(changed)), kind)
            }
            ("and_then", [next], _) => {
                let found = self.unknowns.slot(
                    Origin {
                        line,
                        of: SlotOf::BuiltIn("Option"),
                    },
                    None,
                );
                let with = (ExtractionWith::AndThenOption, receiver);
                let types = (Some(open(inside)), Value::Option(found));
                let kind = self.extracted_by(with, next, types)?;
                (Returned::Value(Value::Option(found)), kind)
            }
            ("filter", [holds], _) => {
                let with = (ExtractionWith::FilterOption, receiver);
                let types = (Some(Inferred::Reference(inside)), Value::Bool);
                let kind = self.extracted_by(with, holds, types)?;
                (Returned::Value(Value::Option(inside)), kind)
            }
            ("is_some_and", [holds], _) => {
                let with = (ExtractionWith::IsSomeAnd, receiver);
                let types = (Some(open(inside)), Value::Bool);
                let kind = self.extracted_by(with, holds, types)?;
                (Returned::Value(Value::Bool), kind)
            }
            ("unwrap_or_else", [other], _) => {
                let with = (ExtractionWith::UnwrapOptionOrElse, receiver);
                let types = (None, value);
                let kind = self.extracted_by(with, other, types)?;
                (Returned::Value(value), kind)
            }
            ("or_else", [other], _) => {
                let with = (ExtractionWith::OrElseOption, receiver);
                let types = (None, Value::Option(inside));
                let kind = self.extracted_by(with, other, types)?;
                (Returned::Value(Value::Option(inside)), kind)
            }
            ("ok_or_else", [error], _) => {
                let failed = self.unknowns.slot(
                    Origin {
                        line,
                        of: SlotOf::BuiltIn("Result"),
                    },
                    None,
                );
                let with = (ExtractionWith::OkOrElse, receiver);
                let types = (None, Value::Open(failed));
                let kind = self.extracted_by(with, error, types)?;
                (Returned::Value(Value::Result(inside, failed)), kind)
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
        let open = |slot| Inferred::Value(Value::Open(slot));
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
                let sides = (Side::Ok, error);
                let kind = self.unwrapped(line, receiver, sides, None)?;
                (Returned::Value(value), kind)
            }
            ("unwrap_err", []) => {
                let sides = (Side::Err, value);
                let kind = self.unwrapped(line, receiver, sides, None)?;
                (Returned::Value(error), kind)
            }
            ("expect", [message]) => {
                let sides = (Side::Ok, error);
                let kind = self.unwrapped(line, receiver, sides, Some(message))?;
                (Returned::Value(value), kind)
            }
            ("expect_err", [message]) => {
                let sides = (Side::Err, value);
                let kind = self.unwrapped(line, receiver, sides, Some(message))?;
                (Returned::Value(error), kind)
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
                    let origin = Origin {
                        line,
                        of: SlotOf::BuiltIn("Result"),
                    };
                    let reference = Inferred::Reference(to);
                    self.unknowns.slot(origin, Some(reference))
                });
                let returned = Returned::Value(Value::Result(done, failed));
                (returned, Kind::Borrow(receiver))
            }
            ("map", [change]) => {
                let changed = self.unknowns.slot(
                    Origin {
                        line,
                        of: SlotOf::BuiltIn("Result"),
                    },
                    None,
                );
                let with = (ExtractionWith::MapResult, receiver);
                let types = (Some(open(done)), Value::Open(changed));
                let kind = self.extracted_by(with, change, types)?;
                (Returned::Value(Value::Result(changed, failed)), kind)
            }
            ("map_err", [change]) => {
                let changed = self.unknowns.slot(
                    Origin {
                        line,
                        of: SlotOf::BuiltIn("Result"),
                    },
                    None,
                );
                let with = (ExtractionWith::MapErr, receiver);
                let types = (Some(open(failed)), Value::Open(changed));
                let kind = self.extracted_by(with, change, types)?;
                (Returned::Value(Value::Result(done, changed)), kind)
            }
            ("and_then", [next]) => {
                let found = self.unknowns.slot(
                    Origin {
                        line,
                        of: SlotOf::BuiltIn("Result"),
                    },
                    None,
                );
                let with = (ExtractionWith::AndThenResult, receiver);
                let types = (Some(open(done)), Value::Result(found, failed));
                let kind = self.extracted_by(with, next, types)?;
                (Returned::Value(Value::Result(found, failed)), kind)
            }
            ("is_ok_and", [holds]) => {
                let with = (ExtractionWith::IsOkAnd, receiver);
                let types = (Some(open(done)), Value::Bool);
                let kind = self.extracted_by(with, holds, types)?;
                (Returned::Value(Value::Bool), kind)
            }
            ("unwrap_or_else", [other]) => {
                let with = (ExtractionWith::UnwrapResultOrElse, receiver);
                let types = (Some(open(failed)), value);
                let kind = self.extracted_by(with, other, types)?;
                (Returned::Value(value), kind)
            }
            ("or_else", [other]) => {
                let changed = self.unknowns.slot(
                    Origin {
                        line,
                        of: SlotOf::BuiltIn("Result"),
                    },
                    None,
                );
                let with = (ExtractionWith::OrElseResult, receiver);
                let types = (Some(open(failed)), Value::Result(done, changed));
                let kind = self.extracted_by(with, other, types)?;
                (Returned::Value(Value::Result(done, changed)), kind)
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
            ("a.map(|b| b.len())", "Option<usize>"),
            ("a.and_then(|b| Some(b.len()))", "Option<usize>"),
            ("a.filter(|b| b.is_empty())", "Option<String>"),
            ("a.is_some_and(|b| b.is_empty())", "bool"),
            ("a.unwrap_or_else(|| s)", "String"),
            ("a.or_else(|| Some(s))", "Option<String>"),
            ("a.ok_or_else(|| s.len())", "Result<String, usize>"),
            ("r.map(|b| b.len())", "Result<usize, i8>"),
            ("r.map_err(|b| b > 0)", "Result<String, bool>"),
            ("r.and_then(|b| Ok(b.len()))", "Result<usize, i8>"),
            ("r.is_ok_and(|b| b.is_empty())", "bool"),
            ("r.unwrap_or_else(|b| b.to_string())", "String"),
            ("r.or_else(|b| Err(b > 0))", "Result<String, bool>"),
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
            "a.filter(|b|\n1);",
            "a.unwrap_or_else(||\ntrue);",
            "r.and_then(|b|\nSome(b));",
            "r.map(\n1);",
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
            ("method of an Option", "a", "filter()"),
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
    fn when_unwrap_with_value_to_show_then_returns_program_only_with_its_debug_text() {
        let cases = [
            ("&String", None),
            ("()", None),
            ("char", None),
            ("f64", None),
            ("D", None),
            ("&Option<(D, Vec<D>)>", None),
            ("S", Some("S")),
            ("Box<S>", Some("S")),
            ("Vec<Option<S>>", Some("S")),
            ("HashMap<S, u8>", Some("S")),
            ("Box<dyn T>", Some("dyn")),
        ];
        for (shown, refused) in cases {
            for (of, call) in [
                (format!("u8, {shown}"), "unwrap()"),
                (format!("u8, {shown}"), "expect(\"b\")"),
                (format!("{shown}, u8"), "unwrap_err()"),
                (format!("{shown}, u8"), "expect_err(\"b\")"),
            ] {
                let source = format!(
                    "use std::collections::HashMap; trait T {{}} struct S {{}} #[derive(Debug)] enum D {{ A(u8) }} fn f(r: Result<{of}>) {{ r\n.{call}; }}"
                );
                let found = resolve(&parse(0, &source).unwrap().items.into());
                let refused = refused.map(|name| {
                    let construct = "Debug text of";
                    let name = name.to_string();
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 2, reason }
                });
                assert_eq!(found.err(), refused, "{of} {call}");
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
