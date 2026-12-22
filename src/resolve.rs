mod inference;
mod library;
mod unknowns;

use std::collections::HashSet;

use crate::error::{Error, Reason};
use crate::names::ItemName;
use crate::primitive::Integer;
use crate::program::{Program, Referent, Type};
use crate::syntax;

struct Signature {
    name: ItemName,
    parameters: Vec<Type>,
    result: Type,
}

pub(crate) fn resolve(source: &[syntax::Function]) -> Result<Program, Error> {
    let (_, signatures) = source.iter().try_fold(
        (HashSet::new(), Vec::new()),
        |(mut names, mut signatures), function| {
            let name = ItemName::from(function.name.text.as_str());
            if !names.insert(name.clone()) {
                return Err(Error {
                    line: function.name.line,
                    reason: Reason::Meaning {
                        construct: "second function named in Go",
                        name: name.to_string(),
                    },
                });
            }
            let parameters = function.parameters.iter();
            signatures.push(Signature {
                name,
                parameters: parameters
                    .map(|parameter| ty(&parameter.ty))
                    .collect::<Result<_, _>>()?,
                result: ty(&function.result)?,
            });
            Ok((names, signatures))
        },
    )?;

    let rust_names = source.iter().map(|function| function.name.text.as_str());
    let callable = rust_names.zip(&signatures).collect();

    let functions = source
        .iter()
        .zip(&signatures)
        .map(|(function, signature)| inference::function(&callable, signature, function))
        .collect::<Result<_, _>>()?;
    Ok(Program { functions })
}

fn ty(written: &syntax::Type) -> Result<Type, Error> {
    let (found, construct, name) = match written {
        syntax::Type::Value(name) => {
            let found = match name.text.as_str() {
                "bool" => Some(Type::Bool),
                "String" => Some(Type::String),
                text => integer(text).map(Type::Integer),
            };
            (found, "type", name)
        }
        syntax::Type::Reference(name) => {
            let referent = match name.text.as_str() {
                "str" => Some(Referent::Str),
                "String" => Some(Referent::String),
                _ => None,
            };
            (referent.map(Type::Reference), "reference to", name)
        }
    };
    found.ok_or_else(|| Error {
        line: name.line,
        reason: Reason::Meaning {
            construct,
            name: name.text.clone(),
        },
    })
}

fn integer(name: &str) -> Option<Integer> {
    match name {
        "i8" => Some(Integer::I8),
        "i16" => Some(Integer::I16),
        "i32" => Some(Integer::I32),
        "i64" => Some(Integer::I64),
        "isize" => Some(Integer::Isize),
        "u8" => Some(Integer::U8),
        "u16" => Some(Integer::U16),
        "u32" => Some(Integer::U32),
        "u64" => Some(Integer::U64),
        "usize" => Some(Integer::Usize),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;
    use crate::primitive::{Arithmetic, Equality, Logical, Operator, Ordering, Sign};
    use crate::program::{Block, Expr, Function, Kind, Let, Local, LocalId, StrMethod, Usage};
    use std::collections::BTreeSet;

    #[test]
    fn when_resolve_with_each_type_then_returns_its_type() {
        let cases = [
            ("bool", Type::Bool),
            ("i8", Type::Integer(Integer::I8)),
            ("i16", Type::Integer(Integer::I16)),
            ("i32", Type::Integer(Integer::I32)),
            ("i64", Type::Integer(Integer::I64)),
            ("isize", Type::Integer(Integer::Isize)),
            ("u8", Type::Integer(Integer::U8)),
            ("u16", Type::Integer(Integer::U16)),
            ("u32", Type::Integer(Integer::U32)),
            ("u64", Type::Integer(Integer::U64)),
            ("usize", Type::Integer(Integer::Usize)),
            ("String", Type::String),
            ("&str", Type::Reference(Referent::Str)),
            ("&String", Type::Reference(Referent::String)),
        ];
        for (written, ty) in cases {
            let source = format!("fn f(a: {written}) -> {written} {{ a }}");
            let expected = Function {
                name: ItemName::from("f"),
                parameters: vec![LocalId(0)],
                locals: vec![Local {
                    name: "a".to_string(),
                    ty,
                    usage: Usage::Read,
                }],
                result: ty,
                str_methods: BTreeSet::new(),
                body: Block {
                    lets: vec![],
                    value: Box::new(Expr {
                        ty,
                        kind: Kind::Local(LocalId(0)),
                    }),
                },
            };
            let functions = vec![expected];
            let program = resolve(&parse(&source).unwrap());
            assert_eq!(program, Ok(Program { functions }), "{written}");
        }
    }

    #[test]
    fn when_resolve_with_operators_then_returns_the_operands_they_take() {
        let i8 = Type::Integer(Integer::I8);
        let cases = [
            (
                "true && false",
                Operator::Logical(Logical::And),
                Type::Bool,
                (Kind::Bool(true), Kind::Bool(false)),
            ),
            (
                "false == true",
                Operator::Equality(Equality::Equal),
                Type::Bool,
                (Kind::Bool(false), Kind::Bool(true)),
            ),
            (
                "-1 < 2i8",
                Operator::Ordering(Ordering::Less),
                i8,
                (
                    Kind::Integer {
                        sign: Sign::Negative,
                        magnitude: 1,
                    },
                    Kind::Integer {
                        sign: Sign::Positive,
                        magnitude: 2,
                    },
                ),
            ),
            (
                "0x10i8 != 1_0",
                Operator::Equality(Equality::NotEqual),
                i8,
                (
                    Kind::Integer {
                        sign: Sign::Positive,
                        magnitude: 16,
                    },
                    Kind::Integer {
                        sign: Sign::Positive,
                        magnitude: 10,
                    },
                ),
            ),
        ];
        for (body, operator, ty, (left, right)) in cases {
            let source = format!("fn f() -> bool {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let expected = Box::new(Expr {
                ty: Type::Bool,
                kind: Kind::Binary {
                    operator,
                    left: Box::new(Expr { ty, kind: left }),
                    right: Box::new(Expr { ty, kind: right }),
                },
            });
            assert_eq!(program.functions[0].body.value, expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_let_of_integer_then_returns_type_from_its_later_use() {
        let source = "fn f(a: i64) -> bool { let b = 1; let c = b; a == c }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let locals = program.functions[0].locals.iter();
        let types: Vec<Type> = locals.map(|local| local.ty).collect();
        assert_eq!(types, [Type::Integer(Integer::I64); 3]);
    }

    #[test]
    fn when_resolve_with_literal_in_let_then_returns_it_with_the_type_of_its_later_use() {
        let source = "fn f(a: i64) -> bool { let b = 1; a == b }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let init = Expr {
            ty: Type::Integer(Integer::I64),
            kind: Kind::Integer {
                sign: Sign::Positive,
                magnitude: 1,
            },
        };
        assert_eq!(program.functions[0].body.lets[0].init, init);
    }

    #[test]
    fn when_resolve_with_call_then_returns_go_name_with_typed_arguments() {
        let source = "fn is_low(a: u8, b: bool) -> bool { !is_low(1, b) }";
        let functions = resolve(&parse(source).unwrap()).unwrap().functions;
        let call = Kind::Call {
            function: ItemName::from("is_low"),
            arguments: vec![
                Expr {
                    ty: Type::Integer(Integer::U8),
                    kind: Kind::Integer {
                        sign: Sign::Positive,
                        magnitude: 1,
                    },
                },
                Expr {
                    ty: Type::Bool,
                    kind: Kind::Local(LocalId(1)),
                },
            ],
        };
        let expected = Box::new(Expr {
            ty: Type::Bool,
            kind: Kind::Not(Box::new(Expr {
                ty: Type::Bool,
                kind: call,
            })),
        });
        assert_eq!(functions[0].body.value, expected);
    }

    #[test]
    fn when_resolve_with_shadowed_local_then_returns_innermost() {
        let source = "fn f(a: bool) -> bool { let a = a; if a { let a = false; a } else { a } }";
        let functions = resolve(&parse(source).unwrap()).unwrap().functions;
        let local = |id| Expr {
            ty: Type::Bool,
            kind: Kind::Local(LocalId(id)),
        };
        let then = Block {
            lets: vec![Let {
                local: LocalId(2),
                init: Expr {
                    ty: Type::Bool,
                    kind: Kind::Bool(false),
                },
            }],
            value: Box::new(local(2)),
        };
        let expected = Block {
            lets: vec![Let {
                local: LocalId(1),
                init: local(0),
            }],
            value: Box::new(Expr {
                ty: Type::Bool,
                kind: Kind::If {
                    condition: Box::new(local(1)),
                    then,
                    otherwise: Block {
                        lets: vec![],
                        value: Box::new(local(1)),
                    },
                },
            }),
        };
        assert_eq!(functions[0].body, expected);
    }

    #[test]
    fn when_resolve_with_locals_then_returns_whether_each_is_read() {
        let source = "fn f(a: u8, b: u8) -> bool { let c = a; let d = c; let c = d; true }";
        let functions = resolve(&parse(source).unwrap()).unwrap().functions;
        let usages: Vec<_> = functions[0]
            .locals
            .iter()
            .map(|local| (local.name.as_str(), local.usage))
            .collect();
        let expected = [
            ("a", Usage::Read),
            ("b", Usage::NeverRead),
            ("c", Usage::Read),
            ("d", Usage::Read),
            ("c", Usage::NeverRead),
        ];
        assert_eq!(usages, expected);
    }

    #[test]
    fn when_resolve_with_other_types_than_expected_then_returns_types() {
        let cases = [
            "true",
            "-true",
            "true + true",
            "a + true",
            "a * 1i8",
            "f(true)",
            "f(1i8)",
            "if 1 { 1 } else { 2 }",
            "if true { false } else { 1 }",
            "let b: u8 = 1i8; 1",
            "let b = a && true; 1",
            "let b = true || a; 1",
            "let b = a == true; 1",
            "let b = 1 == true; 1",
            "let b = 1; let c = b == a; let d = b == 1i8; 1",
            "let b = if true { a } else { 1i8 }; 1",
            "let b = { let c = 1i8; c } + a; 1",
        ];
        for body in cases {
            let source = format!("fn f(a: u8) -> u8 {{ {body} }}");
            let expected = Error {
                line: 1,
                reason: Reason::Types,
            };
            assert_eq!(resolve(&parse(&source).unwrap()), Err(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_other_kinds_of_strings_then_returns_types() {
        let cases = [
            "let d: &str = a; true",
            "let d: String = b; true",
            "let d: &String = b; true",
            "let d: String = c; true",
            "let d = if true { a } else { b }; true",
            "let d = if true { c } else { a }; true",
            "g(a)",
            "a == c",
            "c == a",
            "a < b",
            "b < a",
            "c < b",
            "b == 1",
            "1 == b",
            "b && true",
            "!b",
            "-a",
            "-b",
            "b + b",
            "a - b",
            "1 + b",
        ];
        for body in cases {
            let source = format!(
                "fn f(a: String, b: &str, c: &String) -> bool {{ {body} }} fn g(a: &str) -> bool {{ true }}"
            );
            let expected = Error {
                line: 1,
                reason: Reason::Types,
            };
            assert_eq!(resolve(&parse(&source).unwrap()), Err(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_strings_that_rust_compares_then_returns_operands_with_their_own_types() {
        let equal = ("==", Operator::Equality(Equality::Equal));
        let less = ("<", Operator::Ordering(Ordering::Less));
        let string = ("String", Type::String);
        let str = ("&str", Type::Reference(Referent::Str));
        let reference = ("&String", Type::Reference(Referent::String));
        let cases = [
            (equal, string, string),
            (equal, string, str),
            (equal, str, string),
            (equal, str, str),
            (equal, str, reference),
            (equal, reference, str),
            (equal, reference, reference),
            (less, string, string),
            (less, str, str),
            (less, str, reference),
            (less, reference, reference),
        ];
        for ((symbol, operator), (left, left_type), (right, right_type)) in cases {
            let source = format!("fn f(a: {left}, b: {right}) -> bool {{ a {symbol} b }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let local = |id, ty| {
                let kind = Kind::Local(LocalId(id));
                Box::new(Expr { ty, kind })
            };
            let expected = Kind::Binary {
                operator,
                left: local(0, left_type),
                right: local(1, right_type),
            };
            assert_eq!(program.functions[0].body.value.kind, expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_reference_to_string_where_str_is_expected_then_returns_program() {
        let cases = [
            "a",
            "let c: &str = a; c",
            "g(a)",
            "g(&b)",
            "if true { a } else { a }",
        ];
        for body in cases {
            let source = format!(
                "fn f(a: &String, b: String) -> &str {{ {body} }} fn g(a: &str) -> &str {{ a }}"
            );
            assert!(resolve(&parse(&source).unwrap()).is_ok(), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_let_of_strings_then_returns_type_of_the_variable() {
        let [str, string] = [Referent::Str, Referent::String].map(Type::Reference);
        let cases = [
            (r#"let b = "b";"#, str),
            ("let b = a;", string),
            ("let b: &str = a;", str),
            ("let b = &c;", string),
            ("let b = c;", Type::String),
            (r#"let b = if true { "b" } else { a };"#, str),
            (r#"let b = if true { a } else { "b" };"#, str),
            ("let b = if true { a } else { a };", string),
        ];
        for (binding, ty) in cases {
            let source = format!("fn f(a: &String, c: String) -> bool {{ {binding} true }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            assert_eq!(program.functions[0].locals[2].ty, ty, "{binding}");
        }
    }

    #[test]
    fn when_resolve_with_methods_of_strings_then_returns_the_type_of_their_result() {
        let str = Type::Reference(Referent::Str);
        let string = Type::Reference(Referent::String);
        let methods = [
            ("len", StrMethod::Len, Type::Integer(Integer::Usize)),
            ("is_empty", StrMethod::IsEmpty, Type::Bool),
            ("to_string", StrMethod::ToString, Type::String),
        ];
        for (written, of) in [("&str", str), ("String", Type::String), ("&String", string)] {
            for (name, method, ty) in methods {
                let source = format!("fn f(a: {written}) -> bool {{ let b = a.{name}(); true }}");
                let program = resolve(&parse(&source).unwrap()).unwrap();
                let receiver = Box::new(Expr {
                    ty: of,
                    kind: Kind::Local(LocalId(0)),
                });
                let kind = Kind::StrMethod { method, receiver };
                let init = &program.functions[0].body.lets[0].init;
                assert_eq!(*init, Expr { ty, kind }, "{source}");
            }
        }
    }

    #[test]
    fn when_resolve_with_methods_of_strings_then_returns_each_method_the_function_calls() {
        let source =
            "fn f(a: &str) -> bool { a.len() == a.to_string().len() } fn g() -> bool { true }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let methods = program
            .functions
            .into_iter()
            .map(|function| function.str_methods);
        let expected = [
            BTreeSet::from([StrMethod::Len, StrMethod::ToString]),
            BTreeSet::new(),
        ];
        assert!(methods.eq(expected));
    }

    #[test]
    fn when_resolve_with_borrow_then_returns_reference_to_the_string() {
        let program = resolve(&parse("fn f(a: String) -> &String { &a }").unwrap()).unwrap();
        let operand = Box::new(Expr {
            ty: Type::String,
            kind: Kind::Local(LocalId(0)),
        });
        let expected = Box::new(Expr {
            ty: Type::Reference(Referent::String),
            kind: Kind::Borrow(operand),
        });
        assert_eq!(program.functions[0].body.value, expected);
    }

    #[test]
    fn when_resolve_with_unsupported_meaning_then_returns_construct() {
        let cases = [
            (
                "fn a_b() -> bool { true } fn aB() -> bool { true }",
                "second function named in Go",
                "AB",
            ),
            ("fn f(a: f64) -> bool { true }", "type", "f64"),
            ("fn f() -> f64 { a }", "type", "f64"),
            ("fn f(a: str) -> bool { true }", "type", "str"),
            ("fn f(a: &u8) -> bool { true }", "reference to", "u8"),
            (
                "fn f() -> bool { let a: &bool = b; true }",
                "reference to",
                "bool",
            ),
            ("fn f() -> bool { let a: char = b; true }", "type", "char"),
            ("fn f() -> bool { 1u128 == 2 }", "type", "u128"),
            (
                "fn f() -> bool { let a = 1; true }",
                "type of the integer",
                "1",
            ),
            ("fn f() -> bool { 1 < 2 }", "type of the integer", "1"),
            ("fn f() -> bool { b }", "name", "b"),
            ("fn f() -> bool { let b = b; true }", "name", "b"),
            ("fn f() -> bool { !b }", "name", "b"),
            ("fn f() -> i8 { -b }", "name", "b"),
            ("fn f() -> bool { b && true }", "name", "b"),
            ("fn f() -> bool { b == true }", "name", "b"),
            ("fn f() -> bool { 1 < b }", "name", "b"),
            ("fn f(a: u8) -> u8 { f(b) }", "name", "b"),
            (
                "fn f() -> bool { if b { true } else { false } }",
                "name",
                "b",
            ),
            (
                "fn f() -> bool { if true { b } else { false } }",
                "name",
                "b",
            ),
            (
                "fn f() -> bool { if true { let a = true; a } else { a } }",
                "name",
                "a",
            ),
            ("fn f() -> bool { !{ let a = b; a } }", "name", "b"),
            ("fn f() -> bool { !{ let a = true; b } }", "name", "b"),
            ("fn f() -> bool { ({ let a = true; a }) == a }", "name", "a"),
            (
                "fn f() -> bool { ({ 1 } == if true { 2 } else { 3 }) }",
                "type of the integer",
                "1",
            ),
            ("fn f(a: u8) -> u8 { !a }", "operator on an integer", "!"),
            ("fn f() -> u8 { !1 }", "operator on an integer", "!"),
            ("fn f() -> bool { true < false }", "ordering of", "bool"),
            (
                "fn f(a: u8) -> bool { &a == b }",
                "operator on an integer",
                "&",
            ),
            ("fn f() -> bool { &1 == b }", "operator on an integer", "&"),
            ("fn f() -> bool { &true == b }", "operator on a bool", "&"),
            (
                r#"fn f() -> bool { &"a" == b }"#,
                "operator on a reference",
                "&",
            ),
            ("fn f() -> bool { &b == b }", "name", "b"),
            (
                "fn f(a: String) -> String { a + b }",
                "operator on a string",
                "+",
            ),
            (
                "fn f(a: u8) -> u8 { a.pow(b) }",
                "method of an integer",
                "pow",
            ),
            (
                "fn f() -> String { 1.to_string() }",
                "method of an integer",
                "to_string",
            ),
            (
                "fn f(a: bool) -> bool { a.not() }",
                "method of a bool",
                "not",
            ),
            (
                "fn f(a: &str) -> bool { a.trim() }",
                "method of a string",
                "trim",
            ),
            (
                "fn f(a: String) -> bool { a.trim() }",
                "method of a string",
                "trim",
            ),
            (
                "fn f(a: &String) -> bool { a.trim() }",
                "method of a string",
                "trim",
            ),
            ("fn f(a: &str) -> bool { b.len() }", "name", "b"),
            (
                "fn f(a: &str) -> usize { a.len(1) }",
                "number of arguments for",
                "len",
            ),
            ("fn f() -> bool { g() }", "function", "g"),
            ("fn f(a: u8) -> u8 { f() }", "number of arguments for", "f"),
            (
                "fn f(a: u8) -> u8 { f(1, 2) }",
                "number of arguments for",
                "f",
            ),
        ];
        for (source, construct, name) in cases {
            let name = name.to_string();
            let expected = Error {
                line: 1,
                reason: Reason::Meaning { construct, name },
            };
            assert_eq!(resolve(&parse(source).unwrap()), Err(expected), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_arithmetic_then_returns_literal_of_the_other_type() {
        let ty = Type::Integer(Integer::I64);
        let local = || Expr {
            ty,
            kind: Kind::Local(LocalId(0)),
        };
        let three = || Expr {
            ty,
            kind: Kind::Integer {
                sign: Sign::Positive,
                magnitude: 3,
            },
        };
        for (body, left, right) in [("a * 3", local(), three()), ("3 * a", three(), local())] {
            let source = format!("fn f(a: i64) -> bool {{ let b = {body}; b == a }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let expected = Expr {
                ty,
                kind: Kind::Arithmetic {
                    operator: Arithmetic::Multiply,
                    left: Box::new(left),
                    right: Box::new(right),
                },
            };
            assert_eq!(program.functions[0].body.lets[0].init, expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_minus_then_returns_literal_only_for_the_innermost() {
        let ty = Type::Integer(Integer::I8);
        let lowest = Kind::Integer {
            sign: Sign::Negative,
            magnitude: 128,
        };
        let cases = [("-(-128)", lowest), ("-a", Kind::Local(LocalId(0)))];
        for (body, operand) in cases {
            let source = format!("fn f(a: i8) -> i8 {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let operand = Box::new(Expr { ty, kind: operand });
            let kind = Kind::Negative(operand);
            let expected = Box::new(Expr { ty, kind });
            assert_eq!(program.functions[0].body.value, expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_if_of_integers_then_returns_one_type_for_all_branches() {
        let ty = Type::Integer(Integer::I64);
        let integer = |magnitude| {
            let sign = Sign::Positive;
            let kind = Kind::Integer { sign, magnitude };
            Box::new(Expr { ty, kind })
        };
        let block = |magnitude| Block {
            lets: vec![],
            value: integer(magnitude),
        };
        let bool = |value| Expr {
            ty: Type::Bool,
            kind: Kind::Bool(value),
        };
        let source = "fn f(a: i64) -> bool { let b = if true { 1 } else { 2 }; a == b }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let kind = Kind::If {
            condition: Box::new(bool(true)),
            then: block(1),
            otherwise: block(2),
        };
        let expected = Expr { ty, kind };
        assert_eq!(program.functions[0].body.lets[0].init, expected);
    }

    #[test]
    fn when_resolve_with_block_then_returns_its_value_alone_without_lets() {
        let ty = Type::Integer(Integer::U8);
        let one = || Expr {
            ty,
            kind: Kind::Integer {
                sign: Sign::Positive,
                magnitude: 1,
            },
        };
        let local = |id| Expr {
            ty,
            kind: Kind::Local(LocalId(id)),
        };
        let block = Expr {
            ty,
            kind: Kind::Block(Block {
                lets: vec![Let {
                    local: LocalId(0),
                    init: one(),
                }],
                value: Box::new(local(0)),
            }),
        };
        let cases = [("{ { 1 } }", one()), ("{ let a = 1; a }", block)];
        for (body, expected) in cases {
            let source = format!("fn f() -> u8 {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            assert_eq!(*program.functions[0].body.value, expected, "{body}");
        }
    }
}
