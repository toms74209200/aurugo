mod combinator;
mod grammar;
mod lexer;
mod token;

use crate::error::{Error, Reason};
use crate::syntax::Function;
use combinator::{Failure, Input, many};

pub(crate) fn parse(source: &str) -> Result<Vec<Function>, Error> {
    let tokens = lexer::lex(source);
    let parsed = many(grammar::function)(Input::new(&tokens));
    let failure = match parsed {
        Ok((functions, rest)) if rest.tokens.is_empty() => return Ok(functions),
        Ok((_, rest)) => Failure {
            unread: rest.tokens.len(),
            expected: "a function",
        },
        Err(failure) => failure,
    };

    let found = tokens.get(tokens.len() - failure.unread);
    let line = found.or(tokens.last()).map_or(1, |token| token.line);
    let found = found.map_or("end of file", |token| token.text).to_string();
    let expected = failure.expected;
    Err(Error {
        line,
        reason: Reason::Syntax { found, expected },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitive::{Equality, Operator};
    use crate::syntax::{Block, Expr, Kind, Let, Name, Parameter, Tail};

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
        let one = Kind::Integer {
            magnitude: 1,
            suffix: None,
        };
        let expected = Function {
            name: name(1, "f"),
            parameters: vec![Parameter {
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
            ("#[inline] fn f() -> bool { true }", "#", "a function"),
            ("const fn f() -> bool { true }", "const", "a function"),
            ("pub(in a) fn f() -> bool { true }", "in", "self"),
            ("fn f<T>() -> bool { true }", "<", "("),
            ("fn f(&self) -> bool { true }", "&", ")"),
            ("fn f(mut a: u8) -> u8 { a }", "mut", ")"),
            ("fn f(a: &u8) -> bool { true }", "&", "a name"),
            ("fn f() {}", "{", "->"),
            ("fn f() -> bool { }", "}", "an expression"),
            ("fn f() -> bool { let a; true }", ";", "="),
            ("fn f() -> bool { let (a, b) = c; true }", "(", "a name"),
            ("fn f() -> bool { 'a' }", "'", "an expression"),
            ("fn f() -> bool { a & b }", "&", "}"),
            ("fn f() -> bool { a == 1.0 }", ".", "}"),
            ("fn f() -> bool { a == | b }", "|", "an expression"),
            ("fn f() -> bool { loop {} }", "loop", "an expression"),
            ("fn f() -> bool { if a { true } }", "}", "else"),
            ("fn f() -> bool { a", "end of file", "}"),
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
