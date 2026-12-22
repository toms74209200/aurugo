mod combinator;
mod grammar;
mod input;
mod token;

use crate::error::{Error, Reason};
use crate::syntax::Function;
use combinator::{Failure, many};
use input::Input;

pub(crate) fn parse(source: &str) -> Result<Vec<Function>, Error> {
    let (functions, rest) = many(grammar::function)(Input::new(source)).map_err(unexpected)?;
    if rest.text().is_empty() {
        Ok(functions)
    } else {
        Err(unexpected(Failure {
            at: rest,
            expected: "a function",
        }))
    }
}

fn unexpected(failure: Failure<'_>) -> Error {
    let found: String = failure
        .at
        .text()
        .chars()
        .take_while(|c| !c.is_whitespace())
        .take(20)
        .collect();
    Error {
        line: failure.at.line(),
        reason: Reason::Syntax {
            found,
            expected: failure.expected,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitive::{Equality, Operator};
    use crate::syntax::{Block, Expr, Integer, Kind, Let, Name, Param, Tail};

    #[test]
    fn when_parse_with_function_then_returns_its_tree() {
        let source = "pub(crate) fn f(a: u8,) -> bool {\n    let b: u8 = 1;\n    !(a == b)\n}";
        let name = |line, text: &str| Name {
            line,
            text: text.to_string(),
        };
        let local = |text: &str| {
            Box::new(Expr {
                line: 3,
                kind: Kind::Local(text.to_string()),
            })
        };
        let equal = Kind::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: local("a"),
            right: local("b"),
        };
        let not = Kind::Not(Box::new(Expr {
            line: 3,
            kind: equal,
        }));
        let one = Kind::Integer(Integer {
            value: 1,
            suffix: None,
        });
        let expected = Function {
            name: name(1, "f"),
            params: vec![Param {
                name: name(1, "a"),
                ty: name(1, "u8"),
            }],
            result: name(1, "bool"),
            body: Block {
                lets: vec![Let {
                    name: name(2, "b"),
                    ty: Some(name(2, "u8")),
                    init: Expr { line: 2, kind: one },
                }],
                tail: Tail::Value(Expr { line: 3, kind: not }),
            },
        };
        assert_eq!(parse(source), Ok(vec![expected]));
    }

    #[test]
    fn when_parse_with_unsupported_syntax_then_returns_what_it_found() {
        let cases = [
            ("struct S;", "struct", "a function"),
            (
                "#[inline] fn f() -> bool { true }",
                "#[inline]",
                "a function",
            ),
            ("const fn f() -> bool { true }", "const", "a function"),
            ("pub(in a) fn f() -> bool { true }", "in", "self"),
            ("fn f<T>() -> bool { true }", "<T>()", "("),
            ("fn f(&self) -> bool { true }", "&self)", ")"),
            ("fn f(mut a: u8) -> u8 { a }", "mut", ")"),
            ("fn f(a: &u8) -> bool { true }", "&u8)", "a name"),
            ("fn f() {}", "{}", "->"),
            ("fn f() -> bool { }", "}", "an expression"),
            ("fn f() -> bool { let a; true }", ";", "="),
            ("fn f() -> bool { let (a, b) = c; true }", "(a,", "a name"),
            ("fn f() -> bool { 'a' }", "'a'", "an expression"),
            ("fn f() -> bool { a & b }", "&", "}"),
            ("fn f() -> bool { a == 1.0 }", ".0", "}"),
            ("fn f() -> bool { a == | b }", "|", "an expression"),
            ("fn f() -> bool { loop {} }", "loop", "an expression"),
            ("fn f() -> bool { if a { true } }", "}", "else"),
            ("fn f() -> bool { a", "", "}"),
        ];
        for (source, found, expected) in cases {
            let found = found.to_string();
            let expected = Error {
                line: 1,
                reason: Reason::Syntax { found, expected },
            };
            assert_eq!(parse(source), Err(expected), "{source}");
        }
    }
}
