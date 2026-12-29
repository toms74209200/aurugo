use crate::error::{Error, Reason};
use crate::program::{Expr, Kind, Type};
use crate::resolve::generics::Context;
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Mismatch, Origin, SlotOf, Value};
use crate::syntax;

impl Inference<'_> {
    pub(super) fn parsed(
        &mut self,
        method: &syntax::Segment,
        text: OpenExpr,
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let line = method.name.line;
        let unsupported = |construct| {
            let name = method.name.text.clone();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let [] = arguments else {
            return Err(unsupported("number of arguments for"));
        };
        let origin = Origin {
            line,
            of: SlotOf::BuiltIn("parse"),
        };
        let slots @ (into, error) = self.unknowns.result(origin, expected);
        match method.arguments.as_slice() {
            [] => {}
            [written] => {
                let written = self.written_type(written)?;
                self.same(line, written, Inferred::Value(Value::Open(into)))?;
            }
            _ => return Err(unsupported("number of type arguments for")),
        }
        let parsed = self.unknowns.parse(line, slots);
        let id = parsed.map_err(|Mismatch| Error {
            line,
            reason: Reason::Types,
        })?;
        if let Some(refused) = self.unknowns.refused_parse(id) {
            return Err(parse_into(self.context(), line, &refused));
        }
        let ty = Inferred::Value(Value::Result(into, error));
        let text = Box::new(text);
        let kind = Kind::Parsed { text, into: id };
        Ok(Expr { ty, kind })
    }
}

pub(super) fn parse_into(context: Context<'_>, line: usize, into: &Type) -> Error {
    let construct = "parse into";
    let name = context.name(into);
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_resolve_with_parse_without_type_then_returns_the_same_as_with_the_type() {
        let cases = [
            "let n: i16 = s.parse@().unwrap(); n",
            "let r: Result<i16, _> = s.parse@(); r.unwrap()",
            "let r: Result<i16, ParseIntError> = s.parse@(); r.unwrap()",
            "s.parse@().unwrap_or(0)",
            "s.parse@().ok().unwrap()",
            "let n = s.parse@().unwrap(); same(n)",
            "let r = s.parse@(); shown(&r); r.unwrap()",
            "same(s.parse@().unwrap())",
            "match s.parse@() { Ok(n) => n, Err(_) => 0 }",
            "match s.parse@() { Ok(n) => same(n), Err(e) => { let k = e.kind(); 0 } }",
            "if let Ok(n) = s.parse@() { n } else { 0 }",
            "let Ok(n) = s.parse@() else { return 0 }; n",
            "let v: Vec<i16> = s.lines().filter_map(|l| l.parse@().ok()).collect(); 0",
            "let v: Vec<i16> = s.lines().map(|l| l.parse@().unwrap()).collect(); 0",
            "let r: Result<i16, E> = s.parse@().map_err(E::A); 0",
            "let c = |t: &str| -> Result<i16, E> { Ok(t.parse@()?) }; 0",
            "let c = |t: &str| -> Result<i16, E> { let n: i16 = t.parse@()?; Ok(n) }; 0",
            "let c = |t: &str| -> Result<i16, E> { Ok(same(t.parse@()?)) }; 0",
            "let c = |t: &str| -> Result<i16, E> { let q: Result<_, _>; let r = t.parse@(); q = r; let n: i16 = q?; Ok(n) }; 0",
            "let c = |t: &str| -> Result<i16, E> { let r = t.parse@(); let q: Result<_, _> = r; let n: i16 = q?; Ok(n) }; 0",
            "let c = |t: &str| -> Result<i16, ParseIntError> { let n = t.parse@()?; Ok(n) }; 0",
            "let c = |t: &str| -> Result<i16, O> { let n = t.parse@()?; Ok(same(n)) }; 0",
        ];
        for body in cases {
            let with = |written: &str| {
                let body = body.replace('@', written);
                let source = format!(
                    "use std::num::ParseIntError; enum E {{ A(ParseIntError), B(String) }} struct O;
                    impl From<ParseIntError> for E {{ fn from(e: ParseIntError) -> E {{ E::A(e) }} }}
                    impl From<String> for E {{ fn from(e: String) -> E {{ E::B(e) }} }}
                    impl From<ParseIntError> for O {{ fn from(e: ParseIntError) -> O {{ O }} }}
                    fn same(n: i16) -> i16 {{ n }} fn shown(r: &Result<i16, ParseIntError>) {{}}
                    fn f(s: &str) -> i16 {{ {body} }}"
                );
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            };
            assert_eq!(with(""), with("::<i16>"), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_parse_of_a_number_of_any_type_then_returns_the_same_as_with_the_fallback()
    {
        let cases = [("3", "i32"), ("2.5", "f64")];
        for (number, fallback) in cases {
            let with = |written: &str| {
                let source =
                    format!("fn f(s: &str) {{ let n = s.parse{written}().unwrap_or({number}); }}");
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            };
            assert_eq!(with(""), with(&format!("::<{fallback}>")), "{number}");
        }
    }

    #[test]
    fn when_resolve_with_question_mark_on_no_open_parse_then_returns_what_later_code_says() {
        let cases = [
            "let t: &str = lent(s)?;",
            "let mut v = Vec::new(); let n: i16 = v.pop().unwrap_or(Ok(1))?; v.push(Err(E::B(String::new())));",
        ];
        for body in cases {
            let source = format!(
                "enum E {{ A(std::num::ParseIntError), B(String) }}
                impl From<std::num::ParseIntError> for E {{ fn from(e: std::num::ParseIntError) -> E {{ E::A(e) }} }}
                impl From<String> for E {{ fn from(e: String) -> E {{ E::B(e) }} }}
                fn lent(a: &String) -> Result<&String, E> {{ Ok(a) }}
                fn f(s: &String) -> Result<(), E> {{ {body} Ok(()) }}"
            );
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert!(resolved.is_ok(), "{body}: {resolved:?}");
        }
    }

    #[test]
    fn when_resolve_with_parse_of_a_known_type_then_returns_the_error_of_the_type() {
        let cases = [
            ("let n: u8", "ParseIntError"),
            ("let n: isize", "ParseIntError"),
            ("let n: f32", "ParseFloatError"),
            ("let n: f64", "ParseFloatError"),
            ("let n: bool", "ParseBoolError"),
        ];
        for (known, error) in cases {
            let source = format!(
                "use std::{{num::{{ParseFloatError, ParseIntError}}, str::ParseBoolError}};
                fn f(s: &str) -> Option<{error}> {{
                    let r = s.parse();
                    if r.is_ok() {{ {known} = r.unwrap(); return None; }}
                    r.err()
                }}"
            );
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert!(resolved.is_ok(), "{known}: {resolved:?}");
        }
    }

    #[test]
    fn when_resolve_with_parse_without_known_or_supported_type_then_returns_its_line() {
        let cases = [
            ("let r = s\n.parse();", "type argument of", "parse"),
            ("let r = s\n.parse::<char>();", "parse into", "char"),
            ("let r = s\n.parse::<String>();", "parse into", "String"),
            ("let c: char = s\n.parse().unwrap();", "parse into", "char"),
            (
                "let r = s\n.parse(); given(r.unwrap());",
                "parse into",
                "char",
            ),
            (
                "let r = s\n.parse::<char>().map_err(|e| e.to_string());",
                "parse into",
                "char",
            ),
            (
                "let c = |t: &str| -> Result<u8, E> { let n = t.parse()\n?; Ok(n + 1u8) };",
                "conversion of the error by",
                "?",
            ),
            ("s\n.parse::<u8>(1);", "number of arguments for", "parse"),
            (
                "s\n.parse::<u8, u8>();",
                "number of type arguments for",
                "parse",
            ),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "enum E {{ A(std::num::ParseIntError), B(String) }} fn given(c: char) {{}}
                impl From<std::num::ParseIntError> for E {{ fn from(e: std::num::ParseIntError) -> E {{ E::A(e) }} }}
                impl From<String> for E {{ fn from(e: String) -> E {{ E::B(e) }} }}
                fn f(s: &str) {{ {body} }}"
            );
            let name = name.to_string();
            let expected = Error {
                line: 5,
                reason: Reason::Meaning { construct, name },
            };
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(resolved, Err(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_parse_into_another_error_than_its_own_then_returns_types() {
        let cases = [
            "let r: Result<u8, char> = s\n.parse();",
            "let r: Result<_, char> = s.parse();\nlet n: u8 = r.unwrap();",
            "let r: Result<u8, _> = s\n.parse::<u16>();",
        ];
        for body in cases {
            let source = format!("fn f(s: &str) {{ {body} }}");
            let expected = Error {
                line: 2,
                reason: Reason::Types,
            };
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(resolved, Err(expected), "{body}");
        }
    }
}
