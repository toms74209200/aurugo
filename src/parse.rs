mod combinator;
mod format;
mod grammar;
mod lexer;
mod quoted;
mod token;

use crate::error::Error;
use crate::syntax::File;
use combinator::Input;
use lexer::Token;

pub(crate) fn parse(lines_before: usize, source: &str) -> Result<File, Error> {
    let source = source.replace("\r\n", "\n");
    let tokens = lexer::lex(&source).into_iter().map(|token| {
        let line = lines_before + token.line;
        Token { line, ..token }
    });
    let tokens: Vec<Token<'_>> = tokens.collect();
    let parsed = grammar::file(Input::new(&tokens));
    let line = tokens.last().map_or(lines_before + 1, |token| token.line);
    let end = (line, "end of file");
    parsed
        .map(|(file, _)| file)
        .map_err(|failure| failure.among(&tokens, end))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::at_least_one::AtLeastOne;
    use crate::decimal::Decimal;
    use crate::error::Reason;
    use crate::primitive::{
        Arithmetic, Bitwise, Direction, Division, Ending, Equality, Extent, Limit, Logical,
        Operator, Ordering, Range, Sign, Stream,
    };
    use crate::syntax::{
        Argument, Arm, Block, Bound, BoundArgument, BoundArguments, Bounded, Capture, Capturing,
        Closure, ClosureParameter, Condition, Constant, Content, Definition, Elements, Expr, Field,
        Fields, Float, Function, FunctionType, Generics, Imported, Init, Kind, Let, Listed,
        Literal, LoopForm, Macro, Matched, Message, Module, ModuleBody, ModuleItems, Name,
        NamedType, Number, Object, Parameter, ParameterType, Path, PathOwner, Pattern, PatternForm,
        Piece, QualifiedName, RangeEnd, Receiver, Segment, Signature, Statement, Type, Use,
        Variant, VariantForm, Visibility, Visible,
    };
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_parse_with_function_then_returns_its_tree() {
        let source = "pub(crate) fn f(a: u8,) -> bool {\n    let b: u8 = 1;\n    !(a == b)\n}";
        let name = |line, text: &str| Name {
            line,
            text: text.to_string(),
        };
        let named = |line, text: &str| NamedType {
            name: (name(line, text), vec![]).into(),
            arguments: Vec::new(),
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
            signature: Signature {
                name: name(1, "f"),
                generics: Generics::default(),
                parameters: vec![Parameter {
                    pattern: Pattern {
                        line: 1,
                        form: PatternForm::Binding("a".to_string()),
                    },
                    ty: ParameterType::Type(Type::Value(Box::new(named(1, "u8")))),
                }],
                result: Some(Type::Value(Box::new(named(1, "bool")))),
            },
            body: Block {
                constants: Vec::new(),
                uses: vec![],
                statements: vec![Statement::Let(Let {
                    pattern: Box::new(Pattern {
                        line: 2,
                        form: PatternForm::Binding("b".to_string()),
                    }),
                    ty: Some(Type::Value(Box::new(named(2, "u8")))),
                    init: Some(Init {
                        value: Expr { line: 2, kind: one },
                        otherwise: None,
                    }),
                })],
                value: Some(Box::new(Expr { line: 3, kind: not })),
            },
        };
        let visibility = Visibility::Crate;
        let expected = Visible {
            visibility,
            item: expected,
        };
        assert_eq!(parse(0, source).unwrap().items.functions, [expected]);
    }

    #[test]
    fn when_parse_with_impl_block_then_returns_the_receiver_of_each_function() {
        let cases = [
            ("()", None, 0),
            ("(a: u8, mut b: u8)", None, 2),
            ("(mut a: u8)", None, 1),
            ("(self)", Some(Receiver::Value), 0),
            ("(mut self, a: u8,)", Some(Receiver::Value), 1),
            ("(&self,)", Some(Receiver::Reference), 0),
            ("(&'a self, a: u8, b: u8)", Some(Receiver::Reference), 2),
            ("(&mut self)", Some(Receiver::Changing), 0),
            ("(&'a mut self, a: u8)", Some(Receiver::Changing), 1),
        ];
        for (parameters, receiver, others) in cases {
            let source = format!("impl S {{ pub fn f{parameters} {{}} }}");
            let file = parse(0, &source).unwrap();
            let implementations = file.items.implementations.iter();
            let functions = implementations.flat_map(|block| &block.functions);
            let found =
                functions.map(|found| (found.item.receiver, found.item.signature.parameters.len()));
            let found: Vec<_> = found.collect();
            assert_eq!(found, [(receiver, others)], "{source}");
        }
    }

    #[test]
    fn when_parse_with_dyn_then_returns_the_names_of_its_traits() {
        let name = |qualifier: &[&str], name: &str| QualifiedName {
            line: 2,
            qualifier: qualifier.iter().map(|module| module.to_string()).collect(),
            name: name.to_string(),
        };
        let named = |name| {
            let arguments = vec![];
            NamedType { name, arguments }
        };
        let object = |name, more| {
            let of = named(name);
            Box::new(Object { of, more })
        };
        let boxed = |object| {
            let name = name(&[], "Box");
            let arguments = vec![object];
            Type::Value(Box::new(NamedType { name, arguments }))
        };
        let cases = [
            (
                "&dyn T",
                Type::ReferenceToObject(object(name(&[], "T"), vec![])),
            ),
            (
                "&'a dyn m::T",
                Type::ReferenceToObject(object(name(&["m"], "T"), vec![])),
            ),
            (
                "Box<dyn T>",
                boxed(Type::Object(object(name(&[], "T"), vec![]))),
            ),
            (
                "Box<dyn T + 'a + m::U + V>",
                boxed(Type::Object(object(
                    name(&[], "T"),
                    vec![named(name(&["m"], "U")), named(name(&[], "V"))],
                ))),
            ),
            (
                "Box<&dyn T>",
                boxed(Type::ReferenceToObject(object(name(&[], "T"), vec![]))),
            ),
        ];
        for (written, expected) in cases {
            let source = format!("fn f() ->\n{written} {{}}");
            let result = parse(0, &source)
                .unwrap()
                .items
                .functions
                .pop()
                .unwrap()
                .item
                .signature
                .result;
            let result = result.unwrap();
            assert_eq!(result.line(), 2, "{written}");
            assert_eq!(result, expected, "{written}");
        }
    }

    #[test]
    fn when_line_with_type_in_brackets_or_parentheses_then_returns_that_of_its_start() {
        for written in [
            "&[\nu8]",
            "()",
            "&()",
            "(\nu8,)",
            "&(\nu8,)",
            "&mut\nu8",
            "&mut\n[u8]",
        ] {
            let source = format!("fn f() ->\n{written} {{}}");
            let items = parse(0, &source).unwrap().items;
            let result = items.functions[0].item.signature.result.as_ref();
            assert_eq!(result.map(Type::line), Some(2), "{written}");
        }
    }

    #[test]
    fn when_parse_with_trait_then_returns_which_functions_have_a_body() {
        let source = "pub trait A: b::B + C { fn f(&self); fn g(&mut self, a: u8) -> u8 { a } }
            impl A for S { type T = u8; fn f(&self) {} }";
        let ModuleItems {
            traits,
            implementations,
            ..
        } = parse(0, source).unwrap().items;
        let found = &traits[0].item;
        let supertraits = found.supertraits.iter();
        let supertraits = supertraits.map(|supertrait| supertrait.name.to_string());
        assert_eq!(supertraits.collect::<Vec<_>>(), ["b::B", "C"]);
        let functions = found.functions.iter();
        let functions = functions.map(|function| (function.receiver, function.body.is_some()));
        let expected = [
            (Some(Receiver::Reference), false),
            (Some(Receiver::Changing), true),
        ];
        assert_eq!(functions.collect::<Vec<_>>(), expected);
        let implemented = implementations.iter().map(|found| {
            let implemented = found.implemented.as_ref();
            let implemented = implemented.map(|named| named.name.to_string());
            (
                implemented,
                found.of.name.to_string(),
                found.functions.len(),
            )
        });
        assert_eq!(
            implemented.collect::<Vec<_>>(),
            [(Some("A".to_string()), "S".to_string(), 1)]
        );
    }

    #[test]
    fn when_parse_with_unsupported_syntax_then_returns_what_it_found() {
        let cases = [
            (
                "fn f() {} #![allow(a)]",
                "#!",
                "a function, a constant, a struct, an enum, a trait, an impl block or a module",
            ),
            (
                "#[inline] #![allow(a)] fn f() {}",
                "#!",
                "a function, a constant, a struct, an enum, a trait, an impl block or a module",
            ),
            ("fn f() { a; #![allow(a)] }", "#!", "an expression"),
            ("#![allow(a)", "end of file", "]"),
            ("#[]", "]", "a name"),
            ("struct S { #[allow(a)] }", "}", "a name"),
            ("fn f() { #[allow(a)] }", "}", "an expression"),
            ("fn f() { #[cfg(test)] }", "}", "an expression"),
            ("fn f() { a(#[allow(a)]) }", ")", "an expression"),
            ("fn f() { (#[cfg(test)] a, b) }", "#", "an expression"),
            ("fn f() { a + #[cfg(test)] b }", "#", "an expression"),
            (
                "#[allow(a)] mod a { #[allow(a)] }",
                "}",
                "a function, a constant, a struct, an enum, a trait, an impl block or a module",
            ),
            ("#[derive(a::1)] struct S {}", "1", "a name"),
            ("#[derive] struct S {}", "]", "("),
            ("#[repr = 1] struct S {}", "=", "("),
            ("#[repr(1)] struct S {}", "1", ")"),
            (
                "mod a { fn f() {} 1 }",
                "1",
                "a function, a constant, a struct, an enum, a trait, an impl block or a module",
            ),
            ("trait S { const A: u8; }", "const", "a function"),
            ("impl S { struct A; }", "struct", "a function or a constant"),
            ("const _: u8 = 1;", "_", "a name"),
            ("trait A { type T; }", "type", "a function"),
            ("trait A { fn f(&self) }", "}", "{"),
            ("impl A for &S {}", "&", "a name"),
            ("impl S { fn f(self: S) {} }", ":", ")"),
            ("impl S { fn f(a: u8, self) {} }", ")", ":"),
            ("struct S", "end of file", "fields or ;"),
            ("struct S(u8) {}", "{", ";"),
            ("struct S(a: u8);", ":", ")"),
            ("struct S<T> where T: A (T;", ";", ")"),
            ("struct S { a }", "}", ":"),
            ("struct S { a: T<u8 }", "}", ">"),
            ("fn f() -> T<u8>::A { a }", "::", "{"),
            ("enum E { A = }", "}", "an expression"),
            ("enum E { A(T<u8) }", ")", ">"),
            ("enum E { A { a } }", "}", ":"),
            ("fn f() -> E { E:: }", "}", "a name"),
            ("fn f() -> u8 { >> 1 }", ">>", "an expression"),
            ("fn f(a: Vec<u8> >= 1) {}", ">=", ")"),
            ("fn f(a: Vec<Vec<u8>>>= 1) {}", ">=", ")"),
            (
                "fn f() -> u8 { if E::A { a: 1 } { 1 } else { 2 } }",
                ":",
                "}",
            ),
            ("#[cfg(unix)] mod a {}", "unix", "test or not(test)"),
            ("#[cfg(not(unix))] mod a {}", "unix", "test"),
            ("#[cfg(all(test))] mod a {}", "all", "test or not(test)"),
            ("#[cfg(test, a)] mod a {}", ",", ")"),
            ("#[cfg(test)]", "end of file", "{"),
            ("#[cfg(test)] fn f()", "end of file", "{"),
            ("#[cfg(test)] const A: u8 = { 1 }", "end of file", ";"),
            ("#[cfg(test)] mod a { ( }", "}", ")"),
            (
                "#[cfg(test)] mod a { } }",
                "}",
                "a function, a constant, a struct, an enum, a trait, an impl block or a module",
            ),
            (
                "unsafe fn f() {}",
                "unsafe",
                "a function, a constant, a struct, an enum, a trait, an impl block or a module",
            ),
            (
                "pub(in a) fn f() -> bool { true }",
                "in",
                "crate, super or self",
            ),
            ("fn f<T = u8>() {}", "=", ">"),
            ("fn f<const N: usize>() {}", "const", ">"),
            ("fn f<T: ?Sized>(a: &T) {}", "?", ">"),
            ("fn f<T: Fn(u8>(a: T) {}", ">", ")"),
            ("fn f<T: Fn() -> >(a: T) {}", ">", "a name"),
            ("fn f() { |a| -> u8 a }", "a", "{"),
            ("fn f() { |a: | a }", "|", "a name"),
            ("fn f() { |a a| a }", "a", "|"),
            ("fn f() { move a }", "a", "|"),
            ("fn f() { (a)(1; }", ";", ")"),
            ("fn f<T>() where Vec<T>: Clone {}", "<", "{"),
            ("fn f(&self) -> bool { true }", ")", ":"),
            ("fn f(mut mut a: u8) -> u8 { a }", "mut", "a name"),
            ("fn f(a: &mut [u8; 1]) -> bool { true }", ";", "]"),
            ("fn f(a: &mut) -> bool { true }", ")", "a name"),
            ("fn f(a: &[u8; 1]) -> bool { true }", ";", "]"),
            ("fn f(a: [u8]) -> bool { true }", "[", "a name"),
            ("use {a b};", "b", "}"),
            ("use {*};", "*", "}"),
            ("use ::;", ";", "a name"),
            ("use a::{b c};", "c", "}"),
            ("use *;", "*", "a name"),
            ("use a as self;", "self", "_"),
            ("fn f() { a! b }", "b", "{"),
            ("fn f() { println!(b) }", "b", "a format string"),
            ("fn f() { format!() }", ")", "a format string"),
            ("fn f() { format!(b) }", "b", "a format string"),
            ("fn f() { format!(\"{b\") }", "end of format string", "}"),
            ("fn f() { a[] }", "]", "an expression"),
            ("fn f() { if a { b } else { c } [0] }", "[", "an expression"),
            ("fn f() -> { a }", "{", "a name"),
            ("fn f() -> bool { let a true }", "true", ";"),
            ("fn f() { a = ; }", ";", "an expression"),
            ("fn f() { _ = a; }", "_", "an expression"),
            ("fn f() -> bool { b\"a\" }", "b\"a\"", "an expression"),
            ("fn f() -> bool { a == 0b2 }", "0b2", "an expression"),
            ("fn f() -> bool { a == = b }", "=", "an expression"),
            ("fn f() -> bool { loop }", "}", "{"),
            ("fn f() { 'a: {} }", "{", "a loop"),
            ("fn f() { 'a loop {} }", "loop", ":"),
            ("fn f() { while {} }", "}", "{"),
            ("fn f() { for [a] in a..b {} }", "[", "a pattern"),
            ("fn f() { for a b {} }", "b", "in"),
            ("fn f() { for (a b) in b {} }", "b", ")"),
            ("fn f() { for a in b as {} }", "{", "a type"),
            ("fn f() { for a in b..; {} }", ";", "{"),
            ("fn f() { for a in b..= {} }", "{", "the end of the range"),
            ("fn f() { for a in (b..=) {} }", ")", "the end of the range"),
            ("fn f() { match a..= {} }", "{", "the end of the range"),
            ("fn f() { let a = b..=; }", ";", "the end of the range"),
            ("fn f() { a..b..c }", "..", "}"),
            ("fn f() { for a in S { a: 1 }..b {} }", ":", "}"),
            ("fn f() -> bool { if a { true } else }", "}", "{"),
            ("fn f() -> bool { a", "end of file", "}"),
            (
                "fn f() -> i8 { if a { 1 } else { 2 } + 1 }",
                "+",
                "an expression",
            ),
            ("fn f() -> usize { { a }.len() - 1 }", "-", "}"),
            ("fn f() -> bool { a == b\"a\" }", "b\"a\"", "an expression"),
            ("fn f() { a.; }", ";", "a name"),
            ("fn f() { a.0(b; }", ";", ")"),
            ("fn f() { S { 0 } }", "}", ":"),
            ("fn f() { S { ..a, } }", ",", "}"),
            ("fn f() { S { a ..b } }", "..", "}"),
            ("fn f() -> bool { a.b { c } }", "{", "}"),
            ("fn f() -> S { S { a = 1 } }", "=", "}"),
            ("fn f() -> S { S { a: } }", "}", "an expression"),
            (
                "fn f() -> u8 { if S { a: 1 }.b { 1 } else { 2 } }",
                ":",
                "}",
            ),
            ("fn f() -> u8 { match S { a: 1 } { _ => 1 } }", ":", "=>"),
            ("fn f() -> u8 { match a { , } }", ",", "a pattern"),
            (
                "fn f() -> u8 { match a { b if => 1 } }",
                "=>",
                "an expression",
            ),
            ("fn f() -> u8 { match a { b if c, => 1 } }", ",", "=>"),
            (
                "fn f() -> u8 { match a { 1..=_ => 1 } }",
                "_",
                "a literal or a constant",
            ),
            (
                "fn f() -> u8 { match a { b..=_ => 1 } }",
                "_",
                "a literal or a constant",
            ),
            (
                "fn f() -> u8 { match a { 1..= => 1 } }",
                "=>",
                "a literal or a constant",
            ),
            (
                "fn f() -> u8 { match a { .. => 1 } }",
                "=>",
                "a literal or a constant",
            ),
            ("fn f() -> u8 { match a { S(..2 b) => 1 } }", "b", ")"),
            ("fn f() -> u8 { match a { b @ => 1 } }", "=>", "a pattern"),
            ("fn f() -> u8 { match a { b::C @ 1 => 1 } }", "@", "=>"),
            ("fn f() -> u8 { match a { ref mut 1 => 1 } }", "1", "a name"),
            ("fn f() -> u8 { match a { &mut => 1 } }", "=>", "a pattern"),
            (
                "fn f() -> u8 { match a { mut ref b => 1 } }",
                "ref",
                "a name",
            ),
            ("fn f() -> u8 { match a { [b] => 1 } }", "[", "a pattern"),
            (
                "fn f() -> u8 { match a { b\"b\" => 1 } }",
                "b\"b\"",
                "a pattern",
            ),
            ("fn f() -> u8 { match a { S(b => 1 } }", "=>", ")"),
            ("fn f() -> u8 { match a { S { 0 } => 1 } }", "}", ":"),
            ("fn f() -> u8 { a b }", "b", "}"),
            ("fn f() -> u8 { return a b }", "b", "}"),
            (
                "fn f() -> u8 { match a { E::<u8>::A => 1 } }",
                "<",
                "a name",
            ),
            ("fn f() -> u8 { a.b::<u8> }", "}", "("),
            ("fn f() -> impl A { a }", "impl", "a name"),
            ("fn f(a: Vec<impl A>) {}", "impl", ">"),
            ("fn f(a: impl ?Sized) {}", "?", ")"),
            ("fn f() -> u8 { match a { b | => 1 } }", "=>", "a pattern"),
            ("fn f() -> u8 { match a { b 1 } }", "1", "=>"),
            ("fn f() -> u8 { match a { b => { 1 } + 1 } }", "+", "}"),
            (
                "fn f() -> u8 { match a { b => 1 } + 1 }",
                "+",
                "an expression",
            ),
            ("fn f() -> u8 { let E::A { .. b } = a; 1 }", "b", "}"),
            (
                "fn f() -> u8 { if a == S {} { 1 } else { 2 } }",
                "else",
                "an expression",
            ),
        ];
        for (source, found, expected) in cases {
            let found = found.to_string();
            let expected = Error {
                line: 1,
                reason: Reason::Syntax { found, expected },
            };
            assert_eq!(parse(0, source), Err(expected), "{source}");
        }
    }

    #[test]
    fn when_parse_with_statements_then_returns_whether_each_ends_with_a_semicolon() {
        let local = |text: &str| Expr {
            line: 1,
            kind: Kind::Local(text.to_string()),
        };
        let block = |text| Expr {
            line: 1,
            kind: Kind::Block(Block {
                constants: Vec::new(),
                uses: vec![],
                statements: vec![],
                value: Some(Box::new(local(text))),
            }),
        };
        let field = Expr {
            line: 1,
            kind: Kind::Field {
                receiver: Box::new(block("a")),
                field: Name {
                    line: 1,
                    text: "b".to_string(),
                },
            },
        };
        let cases = [
            ("a;", vec![Statement::Expression(local("a"))], None),
            ("{ a };", vec![Statement::Expression(block("a"))], None),
            ("{ a }.b;", vec![Statement::Expression(field)], None),
            (
                "{ a } b",
                vec![Statement::Unit(block("a"))],
                Some(local("b")),
            ),
            ("{ a }", vec![], Some(block("a"))),
            ("", vec![], None),
        ];
        for (body, statements, value) in cases {
            let file = parse(0, &format!("fn f() {{ {body} }}")).unwrap();
            let value = value.map(Box::new);
            let expected = Block {
                constants: Vec::new(),
                uses: vec![],
                statements,
                value,
            };
            assert_eq!(file.items.functions[0].item.body, expected, "{body}");
        }
    }

    #[test]
    fn when_parse_with_macro_at_the_start_of_a_statement_then_returns_where_braces_end_it() {
        let expr = |kind| Expr { line: 1, kind };
        let local = |text: &str| expr(Kind::Local(text.to_string()));
        let elements = |text: &str| Macro::Vec(Elements::Listed(vec![local(text)]));
        let vec = |text: &str| expr(Kind::Macro(elements(text)));
        let field = |receiver| {
            let receiver = Box::new(receiver);
            let line = 1;
            let text = "b".to_string();
            let field = Name { line, text };
            expr(Kind::Field { receiver, field })
        };
        let question = |operand| {
            let operand = Box::new(operand);
            expr(Kind::Try { operand, line: 1 })
        };
        let less = |left: Expr, right: Expr| {
            let [left, right] = [left, right].map(Box::new);
            let operator = Arithmetic::Subtract;
            expr(Kind::Arithmetic {
                operator,
                left,
                right,
            })
        };
        let index = |receiver: Expr, index: Expr| {
            let [receiver, index] = [receiver, index].map(Box::new);
            expr(Kind::Index { receiver, index })
        };
        let negative = |operand| expr(Kind::Negative(Box::new(operand)));
        let other = |text: &str| expr(Kind::Macro(Macro::Other(text.to_string())));
        let unit = Statement::Unit;
        let whole = Statement::Expression;
        let cases = [
            ("vec!{a}", vec![], Some(vec("a"))),
            ("vec!{a};", vec![whole(vec("a"))], None),
            ("vec!{a} b", vec![unit(vec("a"))], Some(local("b"))),
            ("vec!{a} (b)", vec![unit(vec("a"))], Some(local("b"))),
            (
                "vec!{a} -b",
                vec![unit(vec("a"))],
                Some(negative(local("b"))),
            ),
            ("vec!{a} vec!{b}", vec![unit(vec("a"))], Some(vec("b"))),
            ("c!{a => ;} b", vec![unit(other("c"))], Some(local("b"))),
            ("vec!{a}.b", vec![], Some(field(vec("a")))),
            ("vec!{a}.b;", vec![whole(field(vec("a")))], None),
            (
                "vec!{a}? - b",
                vec![],
                Some(less(question(vec("a")), local("b"))),
            ),
            (
                "vec!{a}.b[b]",
                vec![],
                Some(index(field(vec("a")), local("b"))),
            ),
            ("vec!(a) - b", vec![], Some(less(vec("a"), local("b")))),
            (
                "vec![a][b];",
                vec![whole(index(vec("a"), local("b")))],
                None,
            ),
            (
                "b - vec!{a}[b]",
                vec![],
                Some(less(local("b"), index(vec("a"), local("b")))),
            ),
        ];
        for (body, statements, value) in cases {
            let file = parse(0, &format!("fn f() {{ {body} }}")).unwrap();
            let expected = Block {
                constants: Vec::new(),
                uses: vec![],
                statements,
                value: value.map(Box::new),
            };
            assert_eq!(file.items.functions[0].item.body, expected, "{body}");
        }
    }

    #[test]
    fn when_parse_with_operator_after_a_macro_in_braces_then_returns_error() {
        let cases = [
            ("a!{} + b", "+", "an expression"),
            ("a!{}.b c", "c", "}"),
            ("a!() b", "b", "}"),
        ];
        for (body, found, expected) in cases {
            let error = parse(0, &format!("fn f() {{ {body} }}")).unwrap_err();
            let found = found.to_string();
            let reason = Reason::Syntax { found, expected };
            assert_eq!(error, Error { line: 1, reason }, "{body}");
        }
    }

    #[test]
    fn when_parse_with_many_statements_from_a_name_then_returns_each_of_them() {
        let count = 2000;
        let file = parse(0, &format!("fn f() {{ {} }}", "a.b();".repeat(count))).unwrap();
        assert_eq!(file.items.functions[0].item.body.statements.len(), count);
    }

    #[test]
    fn when_parse_with_return_then_returns_all_after_it_as_its_value() {
        let expr = |kind| Expr { line: 1, kind };
        let local = |text: &str| Box::new(expr(Kind::Local(text.to_string())));
        let equal = |left, right| {
            let operator = Operator::Equality(Equality::Equal);
            let kind = Kind::Binary {
                operator,
                left,
                right,
            };
            Box::new(expr(kind))
        };
        let not = Kind::Not(Box::new(expr(Kind::Return(Some(local("a"))))));
        let cases = [
            ("return", Kind::Return(None)),
            (
                "return a == b",
                Kind::Return(Some(equal(local("a"), local("b")))),
            ),
            ("!return a", not),
        ];
        for (text, kind) in cases {
            let file = parse(0, &format!("fn f() {{ {text} }}")).unwrap();
            let expected = Some(Box::new(expr(kind)));
            assert_eq!(file.items.functions[0].item.body.value, expected, "{text}");
        }
    }

    #[test]
    fn when_parse_with_assignment_then_returns_place_with_all_after_the_sign() {
        let expr = |kind| Box::new(Expr { line: 1, kind });
        let local = |text: &str| expr(Kind::Local(text.to_string()));
        let assign = |place, value| expr(Kind::Assign { place, value });
        let field = Name {
            line: 1,
            text: "b".to_string(),
        };
        let field = expr(Kind::Field {
            receiver: local("a"),
            field,
        });
        let returned = expr(Kind::Return(Some(assign(local("a"), local("b")))));
        let cases = [
            ("a = b", assign(local("a"), local("b"))),
            ("a.b = c", assign(field, local("c"))),
            (
                "a = b = c",
                assign(local("a"), assign(local("b"), local("c"))),
            ),
            ("return a = b", returned),
        ];
        for (text, expected) in cases {
            let file = parse(0, &format!("fn f() {{ {text} }}")).unwrap();
            assert_eq!(
                file.items.functions[0].item.body.value,
                Some(expected),
                "{text}"
            );
        }
    }

    #[test]
    fn when_parse_with_compound_assignment_then_returns_its_operator() {
        let cases = [
            ("+=", Arithmetic::Add),
            ("-=", Arithmetic::Subtract),
            ("*=", Arithmetic::Multiply),
            ("/=", Arithmetic::Divide(Division::Quotient)),
            ("%=", Arithmetic::Divide(Division::Remainder)),
            ("&=", Arithmetic::Bitwise(Bitwise::And)),
            ("|=", Arithmetic::Bitwise(Bitwise::Or)),
            ("^=", Arithmetic::Bitwise(Bitwise::ExclusiveOr)),
            ("<<=", Arithmetic::Shift(Direction::Left)),
            (">>=", Arithmetic::Shift(Direction::Right)),
        ];
        for (symbol, operator) in cases {
            let file = parse(0, &format!("fn f() {{ a {symbol} b }}")).unwrap();
            let [place, value] = ["a", "b"].map(|text| {
                let kind = Kind::Local(text.to_string());
                Box::new(Expr { line: 1, kind })
            });
            let kind = Kind::Calculate {
                place,
                operator,
                value,
            };
            let expected = Some(Box::new(Expr { line: 1, kind }));
            assert_eq!(
                file.items.functions[0].item.body.value, expected,
                "{symbol}"
            );
        }
    }

    #[test]
    fn when_parse_with_loops_then_returns_the_form_of_each() {
        let condition = Box::new(Expr {
            line: 1,
            kind: Kind::Local("a".to_string()),
        });
        let label = Name {
            line: 1,
            text: "b".to_string(),
        };
        let cases = [
            ("loop {}", None, LoopForm::Endless),
            ("'b: loop {}", Some(label), LoopForm::Endless),
            (
                "while a {}",
                None,
                LoopForm::While(Box::new(AtLeastOne {
                    first: Condition::Holds(*condition),
                    more: vec![],
                })),
            ),
        ];
        for (text, label, form) in cases {
            let file = parse(0, &format!("fn f() {{ {text} }}")).unwrap();
            let body = Block {
                constants: Vec::new(),
                uses: vec![],
                statements: vec![],
                value: None,
            };
            let kind = Kind::Loop { label, form, body };
            let expected = Some(Box::new(Expr { line: 1, kind }));
            assert_eq!(file.items.functions[0].item.body.value, expected, "{text}");
        }
    }

    #[test]
    fn when_parse_with_range_without_an_end_then_returns_its_start() {
        for text in [
            "{ a.. }",
            "{ (a..) }",
            "{ let c = a..; c }",
            "{ return a..; }",
            "{ c = a..; }",
            "{ c(a.., 1) }",
            "{ (1, a..) }",
            "{ S { c: a.. } }",
            "{ vec![a..] }",
            "{ (a..).c() }",
            "{ |c| a.. }",
            "{ for c in a.. {} }",
            "{ match a.. {} }",
            "{ match c { _ => a.. } }",
            "{ match c { _ => a.., } }",
        ] {
            let file = parse(0, &format!("fn f() {text}")).unwrap();
            let found = format!("{:?}", file.items.functions[0].item.body);
            let kind = Kind::Local("a".to_string());
            let start = Box::new(Expr { line: 1, kind });
            let expected = format!("{:?}", Kind::Range(Extent::Within(Range::From(start))));
            assert!(found.contains(&expected), "{text}: {found}");
        }
    }

    #[test]
    fn when_parse_with_range_without_a_start_then_returns_its_end() {
        let end = || {
            let kind = Kind::Local("a".to_string());
            Box::new(Expr { line: 1, kind })
        };
        let to = |limit| {
            let start = None;
            let end = end();
            Extent::Within(Range::To { start, limit, end })
        };
        for (range, extent) in [
            ("..", Extent::Whole),
            ("..a", to(Limit::Excluded)),
            ("..=a", to(Limit::Included)),
        ] {
            let expected = format!("{:?}", Kind::Range(extent));
            for text in [
                "{ @ }",
                "{ (@) }",
                "{ let c = @; c }",
                "{ return @; }",
                "{ c(@, 1) }",
                "{ c.d(@) }",
                "{ (1, @) }",
                "{ S { c: @ } }",
                "{ vec![@] }",
                "{ (@).c() }",
                "{ |c| @ }",
                "{ match (@) {} }",
                "{ match c { _ => @ } }",
                "{ match c { _ => @, } }",
            ] {
                let text = text.replace('@', range);
                let file = parse(0, &format!("fn f() {text}")).unwrap();
                let found = format!("{:?}", file.items.functions[0].item.body);
                assert!(found.contains(&expected), "{text}: {found}");
            }
        }
    }

    #[test]
    fn when_parse_with_block_after_a_range_then_returns_the_end_only_outside_a_head() {
        for (text, of_parentheses) in [
            ("a..{ 1 }", "a..({ 1 })"),
            ("match a..({ 1 }) {}", "match (a..{ 1 }) {}"),
            ("for c in a.. { 1 }", "for c in (a..) { 1 }"),
            ("match a.. {}", "match (a..) {}"),
        ] {
            let [found, expected] = [text, of_parentheses]
                .map(|text| parse(0, &format!("fn f() {{ {text} }}")).unwrap().items);
            assert_eq!(found, expected, "{text}");
        }
    }

    #[test]
    fn when_parse_with_for_then_returns_its_variable_with_its_range() {
        let name = PatternForm::Binding("a".to_string());
        let line = 1;
        let form = PatternForm::Wildcard;
        let changing = PatternForm::Captured {
            capture: Capture::Value,
            name: "a".to_string(),
            inside: Box::new(Pattern { line, form }),
        };
        let cases = [
            ("for a in b..c {}", name, Limit::Excluded),
            ("for _ in b..=c {}", PatternForm::Wildcard, Limit::Included),
            ("for mut a in b..c {}", changing, Limit::Excluded),
        ];
        for (text, form, limit) in cases {
            let first = Pattern { line: 1, form };
            let more = vec![];
            let pattern = Box::new(AtLeastOne { first, more });
            let file = parse(0, &format!("fn f() {{ {text} }}")).unwrap();
            let bound = |name: &str| {
                let kind = Kind::Local(name.to_string());
                Box::new(Expr { line: 1, kind })
            };
            let form = LoopForm::For {
                pattern,
                over: Box::new(Expr {
                    line: 1,
                    kind: Kind::Range(Extent::Within(Range::To {
                        start: Some(bound("b")),
                        limit,
                        end: bound("c"),
                    })),
                }),
            };
            let body = Block {
                constants: Vec::new(),
                uses: vec![],
                statements: vec![],
                value: None,
            };
            let label = None;
            let kind = Kind::Loop { label, form, body };
            let expected = Some(Box::new(Expr { line: 1, kind }));
            assert_eq!(file.items.functions[0].item.body.value, expected, "{text}");
        }
    }

    #[test]
    fn when_parse_with_range_as_value_then_returns_it_as_with_parentheses() {
        let cases = [
            ("let a = b..c;", "let a = (b..c);"),
            ("let a = b + 1..=c - 1;", "let a = ((b + 1)..=(c - 1));"),
            ("a = b || c..d || e;", "a = ((b || c)..(d || e));"),
            ("a..{ b }", "a..({ b })"),
            ("{ a } b..c", "{ a } (b..c)"),
            ("return a..b", "return (a..b)"),
            ("|a| a..b", "|a| (a..b)"),
            ("a(b..c, d)", "a((b..c), d)"),
            ("S { a: b..c }", "S { a: (b..c) }"),
            ("match a..b { _ => c..d }", "match (a..b) { _ => (c..d) }"),
            ("for a in b..c {}", "for a in (b..c) {}"),
            ("for a in b..=c {}", "for a in ((((b))..=((c)))) {}"),
            (
                "for a in ( b /* the start */ .. c ).rev() {}",
                "for a in ((b..c).rev()) {}",
            ),
        ];
        for (written, grouped) in cases {
            let [written, grouped] =
                [written, grouped].map(|text| parse(0, &format!("fn f() {{ {text} }}")).unwrap());
            assert_eq!(written, grouped);
        }
    }

    #[test]
    fn when_parse_with_break_or_continue_then_returns_its_label_with_its_value() {
        let label = || {
            Some(Name {
                line: 1,
                text: "a".to_string(),
            })
        };
        let value = || {
            let kind = Kind::Local("b".to_string());
            Some(Box::new(Expr { line: 1, kind }))
        };
        let left = |label, value| Kind::Break { label, value };
        let cases = [
            ("break", left(None, None)),
            ("break 'a", left(label(), None)),
            ("break b", left(None, value())),
            ("break 'a b", left(label(), value())),
            ("continue", Kind::Continue { label: None }),
            ("continue 'a", Kind::Continue { label: label() }),
        ];
        for (text, kind) in cases {
            let file = parse(0, &format!("fn f() {{ {text} }}")).unwrap();
            let expected = Some(Box::new(Expr { line: 1, kind }));
            assert_eq!(file.items.functions[0].item.body.value, expected, "{text}");
        }
    }

    #[test]
    fn when_parse_with_lifetimes_then_returns_the_same_as_without() {
        let cases = [
            ("fn f<'a>(a: &'a A) {}", "fn f(a: &A) {}"),
            ("fn f<'a, 'b: 'a + 'a,>() {}", "fn f() {}"),
            ("struct S<'a> { a: T<'a> }", "struct S { a: T }"),
            ("enum E<'a> { A(T<'a, 'a, u8>) }", "enum E { A(T<u8>) }"),
            ("impl<'a> S<'a> {}", "impl S {}"),
            ("impl T<'_> for S<'_> {}", "impl T for S {}"),
            ("trait T<'a> {}", "trait T {}"),
            ("fn f(a: B<dyn T<'_> + 'static>) {}", "fn f(a: B<dyn T>) {}"),
            ("fn f(a: B<dyn 'a + 'b + T>) {}", "fn f(a: B<dyn T>) {}"),
            ("fn f(a: &dyn for<'a> T<'a>) {}", "fn f(a: &dyn T) {}"),
            (
                "fn f(a: &dyn T + for<'a> U<'a, u8>) {}",
                "fn f(a: &dyn T + U<u8>) {}",
            ),
            ("fn f<'a, T: A<'a>>() {}", "fn f<T: A>() {}"),
            (
                "fn f<T: 'a + A<'a, 'static, u8, B = C<'a>> + D<'a,>>() {}",
                "fn f<T: A<u8, B = C> + D>() {}",
            ),
            (
                "fn f<T: for<> A + for<'a, 'b,> B<'a, 'b>>() {}",
                "fn f<T: A + B>() {}",
            ),
            (
                "fn f<T>() where T: 'a + A<'a>, for<'b> T: B<'b> {}",
                "fn f<T>() where T: A, T: B {}",
            ),
            (
                "fn f(a: impl A<'_> + 'a, b: &'a impl A<'a>) {}",
                "fn f(a: impl A, b: &impl A) {}",
            ),
            (
                "fn f(a: impl for<'a> Fn(&'a A<'a>) -> &'a A<'a>) {}",
                "fn f(a: impl Fn(&A) -> &A) {}",
            ),
            ("struct S<'a, T: A<'a>>(T);", "struct S<T: A>(T);"),
            ("enum E<T> where T: A<'a> {}", "enum E<T> where T: A {}"),
            (
                "impl<T: A<'a>> B<'a> for S<T> {}",
                "impl<T: A> B for S<T> {}",
            ),
            ("trait T<'a>: 'a + 'static {}", "trait T {}"),
            ("trait T: {}", "trait T {}"),
            ("trait T<'a>: A<'a> + for<'b> B<'b> {}", "trait T: A + B {}"),
            (
                "fn f() { A::<'a>::g::<'a, u8>(b.h::<'a, 'b>()) }",
                "fn f() { A::g::<u8>(b.h()) }",
            ),
            (
                "fn f() { <S<'a> as A<'a>>::g() }",
                "fn f() { <S as A>::g() }",
            ),
        ];
        for (with, without) in cases {
            assert_eq!(parse(0, with), parse(0, without), "{with}");
        }
    }

    #[test]
    fn when_parse_with_lifetime_out_of_place_then_returns_what_fits_there() {
        let cases = [
            ("fn f<T: A<u8, 'a>>() {}", "'a", ">"),
            ("fn f<T: A<B = u8, 'a>>() {}", "'a", ">"),
            ("fn f<T: for 'a>() {}", "'a", "<"),
            ("fn f<T: for<u8> A>() {}", "u8", ">"),
            ("fn f<T: for<'a> 'a>() {}", "'a", "a name"),
            ("fn f(a: &dyn 'a) {}", ")", "+"),
        ];
        for (source, found, expected) in cases {
            let found = found.to_string();
            let reason = Reason::Syntax { found, expected };
            let expected = Err(Error { line: 1, reason });
            assert_eq!(parse(0, source), expected, "{source}");
        }
    }

    #[test]
    fn when_parse_with_type_parameters_then_returns_their_bounds() {
        let name = |text: &str| Name {
            line: 1,
            text: text.to_string(),
        };
        let source = "fn f<'a, T: 'a + a::B + C<u8, D = E, &G>, U>() where T: F, 'a: 'a {}";
        let bound = |text: &str, arguments| Bound {
            name: (name(text), vec![]).into(),
            arguments,
        };
        let value = |text: &str| {
            Type::Value(Box::new(NamedType {
                name: (name(text), vec![]).into(),
                arguments: vec![],
            }))
        };
        let of_module = Bound {
            name: (name("a"), vec![name("B")]).into(),
            arguments: BoundArguments::Listed(vec![]),
        };
        let bounded = |text: &str, bounds| Bounded {
            name: name(text),
            bounds,
        };
        let arguments = BoundArguments::Listed(vec![
            BoundArgument::Type(value("u8")),
            BoundArgument::Assigned(name("D"), value("E")),
            BoundArgument::Type(Type::Reference(Box::new(NamedType {
                name: (name("G"), vec![]).into(),
                arguments: vec![],
            }))),
        ]);
        let none = BoundArguments::Listed(vec![]);
        let expected = Generics {
            parameters: vec![
                bounded("T", vec![of_module, bound("C", arguments)]),
                bounded("U", vec![]),
            ],
            conditions: vec![bounded("T", vec![bound("F", none)])],
        };
        let functions = parse(0, source).unwrap().items.functions;
        assert_eq!(functions[0].item.signature.generics, expected);
    }

    #[test]
    fn when_parse_with_let_without_value_then_returns_its_type_alone() {
        let named = NamedType {
            name: QualifiedName {
                line: 1,
                qualifier: vec![],
                name: "u8".to_string(),
            },
            arguments: vec![],
        };
        for (written, ty) in [("", None), (": u8", Some(Type::Value(Box::new(named))))] {
            let file = parse(0, &format!("fn f() {{ let a{written}; }}")).unwrap();
            let form = PatternForm::Binding("a".to_string());
            let pattern = Box::new(Pattern { line: 1, form });
            let init = None;
            let expected = [Statement::Let(Let { pattern, ty, init })];
            assert_eq!(
                file.items.functions[0].item.body.statements, expected,
                "{written}"
            );
        }
    }

    #[test]
    fn when_parse_with_if_without_else_then_returns_an_empty_block_for_it() {
        let file = parse(0, "fn f() { if a {} }").unwrap();
        let empty = || Block {
            constants: Vec::new(),
            uses: vec![],
            statements: vec![],
            value: None,
        };
        let condition = Box::new(Expr {
            line: 1,
            kind: Kind::Local("a".to_string()),
        });
        let expected = Expr {
            line: 1,
            kind: Kind::If {
                conditions: Box::new(AtLeastOne {
                    first: Condition::Holds(*condition),
                    more: vec![],
                }),
                then: empty(),
                otherwise: empty(),
            },
        };
        assert_eq!(
            file.items.functions[0].item.body.value,
            Some(Box::new(expected))
        );
    }

    #[test]
    fn when_parse_with_literal_on_many_lines_then_returns_error_with_its_first_line() {
        let expected = Error {
            line: 2,
            reason: Reason::Syntax {
                found: "b\"a".to_string(),
                expected: "an expression",
            },
        };
        assert_eq!(parse(0, "fn f() -> bool {\nb\"a\nb\" }"), Err(expected));
    }

    #[test]
    fn when_parse_with_name_that_go_does_not_allow_then_returns_error_with_its_line() {
        for name in ["की", "r#की", "'की"] {
            let expected = Error {
                line: 2,
                reason: Reason::Syntax {
                    found: name.to_string(),
                    expected: "a name of letters and digits that Go allows",
                },
            };
            let source = format!("fn f() {{\n{name} }}");
            assert_eq!(parse(0, &source), Err(expected));
        }
    }

    #[test]
    fn when_parse_with_such_a_name_where_none_fits_then_returns_what_fits_there() {
        let cases = [
            ("fn f() { a की }", "की", "}"),
            ("fn f(a: u8 की) {}", "की", ")"),
            ("fn f() { a 'की }", "'की", "}"),
        ];
        for (source, found, expected) in cases {
            let found = found.to_string();
            let reason = Reason::Syntax { found, expected };
            let expected = Err(Error { line: 1, reason });
            assert_eq!(parse(0, source), expected, "{source}");
        }
    }

    #[test]
    fn when_parse_with_characters_beside_lifetimes_then_returns_each_as_a_value() {
        let source = "fn f<'a>(a: &'a str) -> char { 'a: loop { break 'a 'b'; } }";
        let functions = parse(0, source).unwrap().items.functions;
        let value = functions[0].item.body.value.as_ref().unwrap();
        let expected = Statement::Expression(Expr {
            line: 1,
            kind: Kind::Break {
                label: Some(Name {
                    line: 1,
                    text: "a".to_string(),
                }),
                value: Some(Box::new(Expr {
                    line: 1,
                    kind: Kind::Character('b'),
                })),
            },
        });
        assert!(
            matches!(&value.kind, Kind::Loop { body, .. } if body.statements == [expected]),
            "{value:?}"
        );
    }

    #[test]
    fn when_parse_with_carriage_returns_then_returns_text_with_newlines_alone() {
        for literal in ["\"a\r\nb\"", "r\"a\r\nb\"", "\"a\\\r\n  \\nb\""] {
            let source = format!("fn f() -> String {{\r\n{literal} }}");
            let expected = Box::new(Expr {
                line: 2,
                kind: Kind::Text("a\nb".to_string()),
            });
            let functions = parse(0, &source).unwrap().items.functions;
            assert_eq!(functions[0].item.body.value, Some(expected), "{source:?}");
        }
    }

    #[test]
    fn when_parse_with_types_then_returns_references_apart_from_values() {
        let named = |text: &str| NamedType {
            name: QualifiedName {
                line: 1,
                qualifier: vec![],
                name: text.to_string(),
            },
            arguments: Vec::new(),
        };
        let byte = || Type::Value(Box::new(named("u8")));
        let mutable = |to| Type::MutableReference {
            line: 1,
            to: Box::new(to),
        };
        let cases = [
            ("String", Type::Value(Box::new(named("String")))),
            ("&str", Type::Reference(Box::new(named("str")))),
            ("&'static str", Type::Reference(Box::new(named("str")))),
            ("&'_ String", Type::Reference(Box::new(named("String")))),
            ("()", Type::Unit { line: 1 }),
            ("(u8)", byte()),
            (
                "(u8,)",
                Type::Tuple {
                    line: 1,
                    parts: Box::new(AtLeastOne {
                        first: byte(),
                        more: vec![],
                    }),
                },
            ),
            (
                "(u8, (u8,),)",
                Type::Tuple {
                    line: 1,
                    parts: Box::new(AtLeastOne {
                        first: byte(),
                        more: vec![Type::Tuple {
                            line: 1,
                            parts: Box::new(AtLeastOne {
                                first: byte(),
                                more: vec![],
                            }),
                        }],
                    }),
                },
            ),
            (
                "&(u8, u8)",
                Type::ReferenceToTuple {
                    line: 1,
                    parts: Box::new(AtLeastOne {
                        first: byte(),
                        more: vec![byte()],
                    }),
                },
            ),
            ("&()", Type::ReferenceToUnit { line: 1 }),
            ("_", Type::Omitted { line: 1 }),
            ("&_", Type::ReferenceToOmitted { line: 1 }),
            ("&mut u8", mutable(byte())),
            ("&'static mut u8", mutable(byte())),
            ("&mut ()", mutable(Type::Unit { line: 1 })),
            ("&mut &u8", mutable(Type::Reference(Box::new(named("u8"))))),
        ];
        for (written, expected) in cases {
            let functions = parse(0, &format!("fn f() -> {written} {{ a }}"))
                .unwrap()
                .items
                .functions;
            assert_eq!(
                functions[0].item.signature.result,
                Some(expected),
                "{written}"
            );
        }
    }

    #[test]
    fn when_parse_with_type_arguments_then_returns_them_inside_the_type() {
        let named = |text: &str, arguments| NamedType {
            name: QualifiedName {
                line: 1,
                qualifier: vec![],
                name: text.to_string(),
            },
            arguments,
        };
        let byte = || Type::Value(Box::new(named("u8", vec![])));
        let inner = || Type::Value(Box::new(named("T", vec![byte()])));
        let cases = [
            ("T<>", Type::Value(Box::new(named("T", vec![])))),
            (
                "&T<u8>",
                Type::Reference(Box::new(named("T", vec![byte()]))),
            ),
            ("T<T<u8>>", Type::Value(Box::new(named("T", vec![inner()])))),
            (
                "U<T<u8>, &'a u8,>",
                Type::Value(Box::new(named(
                    "U",
                    vec![inner(), Type::Reference(Box::new(named("u8", vec![])))],
                ))),
            ),
        ];
        for (written, expected) in cases {
            let source = format!("fn f() -> bool {{ let a: {written}= b; c }}");
            let functions = parse(0, &source).unwrap().items.functions;
            let found = &functions[0].item.body.statements[0];
            let is_expected =
                matches!(found, Statement::Let(Let { ty: Some(ty), .. }) if *ty == expected);
            assert!(is_expected, "{written}");
        }
    }

    #[test]
    fn when_parse_with_methods_then_returns_each_with_the_value_before_it() {
        let expr = |kind| Box::new(Expr { line: 1, kind });
        let local = |name: &str| expr(Kind::Local(name.to_string()));
        let method = |receiver, name: &str, arguments| {
            let text = name.to_string();
            expr(Kind::Method {
                receiver,
                method: Name { line: 1, text }.into(),
                arguments,
            })
        };
        let block = expr(Kind::Block(Block {
            constants: Vec::new(),
            uses: vec![],
            statements: vec![],
            value: Some(local("a")),
        }));
        let equal = expr(Kind::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: method(local("a"), "b", vec![]),
            right: method(local("c"), "d", vec![]),
        });
        let cases = [
            ("a.b(c, d)", {
                method(local("a"), "b", vec![*local("c"), *local("d")])
            }),
            ("a.b().c()", {
                method(method(local("a"), "b", vec![]), "c", vec![])
            }),
            ("!a.b()", expr(Kind::Not(method(local("a"), "b", vec![])))),
            ("-a.b()", {
                expr(Kind::Negative(method(local("a"), "b", vec![])))
            }),
            ("&a.b()", {
                expr(Kind::Borrow(method(local("a"), "b", vec![])))
            }),
            ("(&a).b()", {
                method(expr(Kind::Borrow(local("a"))), "b", vec![])
            }),
            ("a.b() == c.d()", equal),
            ("{ a }.b()", method(block, "b", vec![])),
        ];
        for (text, expected) in cases {
            let functions = parse(0, &format!("fn f() -> bool {{ {text} }}"))
                .unwrap()
                .items
                .functions;
            assert_eq!(functions[0].item.body.value, Some(expected), "{text}");
        }
    }

    #[test]
    fn when_parse_with_question_marks_then_returns_each_with_its_line_after_its_operand() {
        let expr = |kind| Box::new(Expr { line: 1, kind });
        let local = |name: &str| expr(Kind::Local(name.to_string()));
        let tried = |operand, line| expr(Kind::Try { operand, line });
        let field = |receiver, line| {
            let text = "b".to_string();
            let field = Name { line, text };
            expr(Kind::Field { receiver, field })
        };
        let block = expr(Kind::Block(Block {
            constants: Vec::new(),
            uses: vec![],
            statements: vec![],
            value: Some(local("a")),
        }));
        let equal = expr(Kind::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: tried(local("a"), 1),
            right: tried(local("b"), 1),
        });
        let cases = [
            ("a?", tried(local("a"), 1)),
            ("a\n?", tried(local("a"), 2)),
            ("a??", tried(tried(local("a"), 1), 1)),
            ("a?\n.b?", tried(field(tried(local("a"), 1), 2), 2)),
            ("-a?", expr(Kind::Negative(tried(local("a"), 1)))),
            ("(-a)?", tried(expr(Kind::Negative(local("a"))), 1)),
            ("a? == b?", equal),
            ("{ a }?", tried(block, 1)),
        ];
        for (text, expected) in cases {
            let file = parse(0, &format!("fn f() -> bool {{ {text} }}")).unwrap();
            assert_eq!(
                file.items.functions[0].item.body.value,
                Some(expected),
                "{text}"
            );
        }
    }

    #[test]
    fn when_parse_with_fields_then_returns_each_with_the_value_before_it() {
        let expr = |kind| Box::new(Expr { line: 1, kind });
        let name = |text: &str| Name {
            line: 1,
            text: text.to_string(),
        };
        let local = |name: &str| expr(Kind::Local(name.to_string()));
        let field = |receiver, field: &str| {
            let field = name(field);
            expr(Kind::Field { receiver, field })
        };
        let method = |receiver, method: &str| {
            expr(Kind::Method {
                receiver,
                method: name(method).into(),
                arguments: vec![],
            })
        };
        let call = expr(Kind::Path {
            path: Path {
                of: None,
                last: name("a").into(),
            },
            fields: Fields::Tuple(vec![]),
        });
        let block = expr(Kind::Block(Block {
            constants: Vec::new(),
            uses: vec![],
            statements: vec![],
            value: Some(local("a")),
        }));
        let cases = [
            ("a.b", field(local("a"), "b")),
            ("a.b.c", field(field(local("a"), "b"), "c")),
            ("a.b.c()", method(field(local("a"), "b"), "c")),
            ("a.b().c", field(method(local("a"), "b"), "c")),
            ("a().b", field(call, "b")),
            ("{ a }.b", field(block, "b")),
            ("&a.b", expr(Kind::Borrow(field(local("a"), "b")))),
            ("(&a).b", field(expr(Kind::Borrow(local("a"))), "b")),
            ("!a.b", expr(Kind::Not(field(local("a"), "b")))),
            ("-a.b", expr(Kind::Negative(field(local("a"), "b")))),
        ];
        for (text, expected) in cases {
            let file = parse(0, &format!("fn f() -> bool {{ {text} }}")).unwrap();
            assert_eq!(
                file.items.functions[0].item.body.value,
                Some(expected),
                "{text}"
            );
        }
    }

    #[test]
    fn when_parse_with_parentheses_then_returns_a_tuple_unless_one_value_is_alone() {
        let expr = |kind| Expr { line: 1, kind };
        let local = |name: &str| expr(Kind::Local(name.to_string()));
        let tuple = |first, more| expr(Kind::Tuple(Box::new(AtLeastOne { first, more })));
        let cases = [
            ("(b)", local("b")),
            ("()", expr(Kind::Unit)),
            ("(b,)", tuple(local("b"), vec![])),
            ("((b, c), b,)", {
                let inside = tuple(local("b"), vec![local("c")]);
                tuple(inside, vec![local("b")])
            }),
        ];
        for (body, expected) in cases {
            let source = format!("fn f() -> u8 {{ {body} }}");
            let functions = parse(0, &source).unwrap().items.functions;
            let value = functions[0].item.body.value.as_deref();
            assert_eq!(value, Some(&expected), "{body}");
        }
    }

    #[test]
    fn when_parse_with_type_in_parentheses_behind_a_reference_then_returns_error_with_its_line() {
        let expected = Error {
            line: 2,
            reason: Reason::Meaning {
                construct: "type in parentheses after",
                name: "&".to_string(),
            },
        };
        assert_eq!(parse(0, "fn f(\na: &(u8)) {}"), Err(expected));
    }

    #[test]
    fn when_parse_with_struct_literal_then_returns_its_fields_in_the_order_written() {
        let name = |text: &str| Name {
            line: 1,
            text: text.to_string(),
        };
        let expr = |kind| Expr { line: 1, kind };
        let local = |name: &str| expr(Kind::Local(name.to_string()));
        let literal = |fields| {
            let last = name("S").into();
            let path = Path { of: None, last };
            let fields = Fields::Named(fields);
            expr(Kind::Path { path, fields })
        };
        let field = Kind::Field {
            receiver: Box::new(literal(vec![])),
            field: name("a"),
        };
        let cases = [
            ("S {}", literal(vec![])),
            ("S { b: c, a: d }", {
                literal(vec![(name("b"), local("c")), (name("a"), local("d"))])
            }),
            ("S { b, r#type, }", {
                literal(vec![(name("b"), local("b")), (name("type"), local("type"))])
            }),
            ("S { a: S {} }", literal(vec![(name("a"), literal(vec![]))])),
            ("&S {}", expr(Kind::Borrow(Box::new(literal(vec![]))))),
            ("S {}.a", expr(field)),
        ];
        for (text, expected) in cases {
            let file = parse(0, &format!("fn f() -> bool {{ {text} }}")).unwrap();
            assert_eq!(
                file.items.functions[0].item.body.value,
                Some(Box::new(expected)),
                "{text}"
            );
        }
    }

    #[test]
    fn when_parse_with_struct_literal_on_many_lines_then_returns_the_line_of_each_field() {
        let file = parse(0, "fn f() -> bool {\nS {\na: 1,\nb } }").unwrap();
        let name = |line, text: &str| Name {
            line,
            text: text.to_string(),
        };
        let one = Kind::Integer {
            magnitude: 1,
            suffix: None,
        };
        let one = Expr { line: 3, kind: one };
        let kind = Kind::Local("b".to_string());
        let local = Expr { line: 4, kind };
        let expected = Kind::Path {
            path: Path {
                of: None,
                last: name(2, "S").into(),
            },
            fields: Fields::Named(vec![(name(3, "a"), one), (name(4, "b"), local)]),
        };
        assert_eq!(
            file.items.functions[0]
                .item
                .body
                .value
                .as_ref()
                .unwrap()
                .kind,
            expected
        );
    }

    #[test]
    fn when_parse_with_name_before_the_block_of_if_then_returns_it_as_local() {
        let local = |name: &str| {
            Box::new(Expr {
                line: 1,
                kind: Kind::Local(name.to_string()),
            })
        };
        let equal = Kind::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: local("a"),
            right: local("b"),
        };
        let field = Kind::Field {
            receiver: local("a"),
            field: Name {
                line: 1,
                text: "b".to_string(),
            },
        };
        let cases = [
            ("a", Kind::Local("a".to_string())),
            ("!a", Kind::Not(local("a"))),
            ("a == b", equal),
            ("a.b", field),
        ];
        for (text, kind) in cases {
            let file = parse(
                0,
                &format!("fn f() -> u8 {{ if {text} {{ c }} else {{ d }} }}"),
            );
            let expected = Kind::If {
                conditions: Box::new(AtLeastOne {
                    first: Condition::Holds(Expr { line: 1, kind }),
                    more: vec![],
                }),
                then: Block {
                    constants: Vec::new(),
                    uses: vec![],
                    statements: vec![],
                    value: Some(local("c")),
                },
                otherwise: Block {
                    constants: Vec::new(),
                    uses: vec![],
                    statements: vec![],
                    value: Some(local("d")),
                },
            };
            let value = &file.unwrap().items.functions[0].item.body.value;
            assert_eq!(value.as_ref().unwrap().kind, expected, "{text}");
        }
    }

    #[test]
    fn when_parse_with_struct_literal_in_brackets_before_a_block_then_returns_it_as_condition() {
        let path = |text: &str| {
            let text = text.to_string();
            let last = Segment::from(Name { line: 1, text });
            Path { of: None, last }
        };
        let literal = || {
            Box::new(Expr {
                line: 1,
                kind: Kind::Path {
                    path: path("S"),
                    fields: Fields::Named(vec![]),
                },
            })
        };
        let call = Kind::Path {
            path: path("g"),
            fields: Fields::Tuple(vec![*literal()]),
        };
        let block = Kind::Block(Block {
            constants: Vec::new(),
            uses: vec![],
            statements: vec![],
            value: Some(literal()),
        });
        let branch = |value| Block {
            constants: Vec::new(),
            uses: vec![],
            statements: vec![],
            value: Some(Box::new(Expr {
                line: 1,
                kind: Kind::Bool(value),
            })),
        };
        for (text, kind) in [
            ("(S {})", literal().kind),
            ("g(S {})", call),
            ("{ S {} }", block),
        ] {
            let source = format!("fn f() -> u8 {{ if {text} {{ true }} else {{ false }} }}");
            let expected = Kind::If {
                conditions: Box::new(AtLeastOne {
                    first: Condition::Holds(Expr { line: 1, kind }),
                    more: vec![],
                }),
                then: branch(true),
                otherwise: branch(false),
            };
            let file = parse(0, &source).unwrap();
            assert_eq!(
                file.items.functions[0]
                    .item
                    .body
                    .value
                    .as_ref()
                    .unwrap()
                    .kind,
                expected,
                "{text}"
            );
        }
    }

    #[test]
    fn when_parse_with_method_on_its_own_line_then_returns_the_line_of_its_name() {
        let functions = parse(0, "fn f() -> bool {\na\n.b() }")
            .unwrap()
            .items
            .functions;
        let expected = Box::new(Expr {
            line: 2,
            kind: Kind::Method {
                receiver: Box::new(Expr {
                    line: 2,
                    kind: Kind::Local("a".to_string()),
                }),
                method: Segment::from(Name {
                    line: 3,
                    text: "b".to_string(),
                }),
                arguments: vec![],
            },
        });
        assert_eq!(functions[0].item.body.value, Some(expected));
    }

    #[test]
    fn when_parse_with_operators_then_returns_the_tighter_ones_inside() {
        let local = |name: &str| {
            Box::new(Expr {
                line: 1,
                kind: Kind::Local(name.to_string()),
            })
        };
        let binary = |operator, left, right| {
            Box::new(Expr {
                line: 1,
                kind: Kind::Binary {
                    operator,
                    left,
                    right,
                },
            })
        };
        let or = Operator::Logical(Logical::Or);
        let and = Operator::Logical(Logical::And);
        let less = Operator::Ordering(Ordering::Less);
        let not = Box::new(Expr {
            line: 1,
            kind: Kind::Not(local("a")),
        });
        let cases = [
            (
                "a || b && c < d",
                binary(
                    or,
                    local("a"),
                    binary(and, local("b"), binary(less, local("c"), local("d"))),
                ),
            ),
            (
                "a && b && c || d",
                binary(
                    or,
                    binary(and, binary(and, local("a"), local("b")), local("c")),
                    local("d"),
                ),
            ),
            (
                "a && (b || c)",
                binary(and, local("a"), binary(or, local("b"), local("c"))),
            ),
            ("!a < b", binary(less, not, local("b"))),
        ];
        for (text, expected) in cases {
            let functions = parse(0, &format!("fn f() -> bool {{ {text} }}"))
                .unwrap()
                .items
                .functions;
            assert_eq!(functions[0].item.body.value, Some(expected), "{text}");
        }
    }

    #[test]
    fn when_parse_with_each_operand_then_returns_its_kind() {
        let nine = || Expr {
            line: 1,
            kind: Kind::Integer {
                magnitude: 9,
                suffix: Some("i8".to_string()),
            },
        };
        let block = || Block {
            constants: Vec::new(),
            uses: vec![],
            statements: vec![],
            value: Some(Box::new(nine())),
        };
        let call = |arguments| Kind::Path {
            path: Path {
                of: None,
                last: Segment::from(Name {
                    line: 1,
                    text: "g".to_string(),
                }),
            },
            fields: Fields::Tuple(arguments),
        };
        let cases = [
            ("true", Kind::Bool(true)),
            ("false", Kind::Bool(false)),
            ("g", Kind::Local("g".to_string())),
            ("g()", call(vec![])),
            ("g(9i8, 9i8)", call(vec![nine(), nine()])),
            ("-9i8", Kind::Negative(Box::new(nine()))),
            ("*9i8", Kind::Dereference(Box::new(nine()))),
            ("&9i8", Kind::Borrow(Box::new(nine()))),
            ("&mut 9i8", Kind::MutableBorrow(Box::new(nine()))),
            ("{ 9i8 }", Kind::Block(block())),
            ("({ 9i8 })", Kind::Block(block())),
            ("!{ 9i8 }", {
                let kind = Kind::Block(block());
                Kind::Not(Box::new(Expr { line: 1, kind }))
            }),
            (
                "if 9i8 { 9i8 } else { 9i8 }",
                Kind::If {
                    conditions: Box::new(AtLeastOne {
                        first: Condition::Holds(nine()),
                        more: vec![],
                    }),
                    then: block(),
                    otherwise: block(),
                },
            ),
            ("g({ 9i8 })", {
                let kind = Kind::Block(block());
                call(vec![Expr { line: 1, kind }])
            }),
        ];
        for (text, kind) in cases {
            let functions = parse(0, &format!("fn f() -> bool {{ {text} }}"))
                .unwrap()
                .items
                .functions;
            let expected = Box::new(Expr { line: 1, kind });
            assert_eq!(functions[0].item.body.value, Some(expected), "{text}");
        }
    }

    #[test]
    fn when_parse_with_else_if_then_returns_the_second_condition_in_a_block() {
        let value = |kind| Box::new(Expr { line: 1, kind });
        let block = |kind| Block {
            constants: Vec::new(),
            uses: vec![],
            statements: Vec::new(),
            value: Some(value(kind)),
        };
        let inner = Kind::If {
            conditions: Box::new(AtLeastOne {
                first: Condition::Holds(*value(Kind::Bool(false))),
                more: vec![],
            }),
            then: block(Kind::Bool(true)),
            otherwise: block(Kind::Bool(false)),
        };
        let outer = Kind::If {
            conditions: Box::new(AtLeastOne {
                first: Condition::Holds(*value(Kind::Bool(true))),
                more: vec![],
            }),
            then: block(Kind::Bool(false)),
            otherwise: block(inner),
        };
        let source = "fn f() -> bool { if true { false } else if false { true } else { false } }";
        assert_eq!(
            parse(0, source).unwrap().items.functions[0].item.body.value,
            Some(value(outer))
        );
    }

    #[test]
    fn when_parse_with_struct_then_returns_its_fields_in_order() {
        let source = "pub struct S {\n    pub b: u8,\n    pub(crate) r#type: String,\n    a: S,\n}";
        let field = |line, name: &str, ty: &str| {
            let [name, ty] = [name, ty].map(|text| Name {
                line,
                text: text.to_string(),
            });
            let arguments = Vec::new();
            let ty = Type::Value(Box::new(NamedType {
                name: (ty, vec![]).into(),
                arguments,
            }));
            Field { name, ty }
        };
        let expected = Definition {
            generics: Generics::default(),
            derives: vec![],
            representation: vec![],
            name: Name {
                line: 1,
                text: "S".to_string(),
            },
            content: Content::Struct(Fields::Named(vec![
                field(2, "b", "u8"),
                field(3, "type", "String"),
                field(4, "a", "S"),
            ])),
        };
        let definitions = parse(0, source).unwrap().items.definitions;
        assert_eq!(definitions[0].item, expected);
    }

    #[test]
    fn when_parse_with_derives_then_returns_those_of_each_attribute_in_order() {
        let name = |line, qualifier: &[&str], name: &str| QualifiedName {
            line,
            qualifier: qualifier.iter().map(|module| module.to_string()).collect(),
            name: name.to_string(),
        };
        let [a, b] = ["A", "B"].map(|text| name(1, &[], text));
        let c = name(2, &["", "a"], "C");
        let cases = [
            ("#[derive()] struct S {}", vec![vec![]]),
            (
                "#[derive(A, B,)]\n#[derive(::a::C)] pub struct S {}",
                vec![vec![a, b], vec![c]],
            ),
        ];
        for (source, expected) in cases {
            let file = parse(0, source).unwrap();
            assert_eq!(file.items.definitions[0].item.derives, expected, "{source}");
        }
    }

    #[test]
    fn when_parse_with_attributes_without_effect_then_returns_the_same_as_without_them() {
        let attributes = [
            "#[allow(unused, clippy::all)]",
            "#[automatically_derived]",
            "#[cold]",
            "#[deny(unused)]",
            "#[deprecated(since = \"1\", note = \"}\")]",
            "#[doc = \"a\"]",
            "#[expect(unused, reason = \"[\")]",
            "#[forbid(unsafe_code)]",
            "#[ignore = \"a\"]",
            "#[inline]",
            "#[inline(always)]",
            "#[must_use = \"a\"]",
            "#[non_exhaustive]",
            "#[recursion_limit = \"256\"]",
            "#[should_panic(expected = \"a\")]",
            "#[type_length_limit = \"256\"]",
            "#[warn(unused)]",
            "#[clippy::too_many_lines]",
            "#[diagnostic::on_unimplemented(message = \"a\")]",
            "#[miri::a]",
            "#[rust_analyzer::skip]",
            "#[rustfmt::skip]",
            "#[cfg(not(test))]",
            "#[allow(a)] #[inline] #[cfg(not(test))]",
        ];
        for attribute in attributes {
            let source = format!("{attribute} fn f() {{}}");
            let expected = parse(0, "fn f() {}").unwrap();
            assert_eq!(parse(0, &source), Ok(expected), "{attribute}");
        }
        let cases = [
            "# mod a {}",
            "# pub mod a { # fn f() {} }",
            "# use a::b;",
            "# struct S { # a: u8, # pub b: u8 }",
            "# struct S(# u8, # pub u8);",
            "# enum E { # A, # B(# u8), # C { # a: u8 }, # D }",
            "# trait A { # fn f(# &self, # a: u8); # fn g() {} }",
            "# impl<# 'a, # T> A for S<T> { # type B = u8; # pub fn f(# self) {} # fn g(# a: u8) {} }",
            "# fn f<# T>(# a: T, # b: u8) {}",
            "fn f() { # use a::b; # let c = 1; # c(# d, # e); # c; # if c {} # c.d() }",
            "fn f() { # a { # b: c, # d, ..e } }",
            "fn f() { # a { # b, } }",
            "fn f() { # { # return a; } }",
            "fn f() { match a { # b => { # c }, # d => e } }",
            "fn f() { match a { b { # c, # d: e, .. } => f, } }",
            "fn f() { (vec![# b, # c], vec![c, # d], vec![# e]) }",
            "fn f() { let a = |# b, # c: u8| d; }",
        ];
        for case in cases {
            let sources = ["#[inline] #[expect(a)]", ""].map(|used| case.replace('#', used));
            let [found, expected] = sources.map(|source| parse(0, &source));
            assert!(expected.is_ok(), "{case}: {expected:?}");
            assert_eq!(found, expected, "{case}");
        }
    }

    #[test]
    fn when_parse_with_inner_attributes_then_returns_the_same_as_without_them() {
        let cases = [
            "# mod a { # fn f() { # a; b } }",
            "# trait A { # fn f(); }",
            "# impl S { # fn f() { # } }",
        ];
        for case in cases {
            let sources = ["#![allow(a)] # /* a */ ! [doc = \"a\"]", ""];
            let sources = sources.map(|used| case.replace('#', used));
            let [found, expected] = sources.map(|source| parse(0, &source));
            assert!(expected.is_ok(), "{case}: {expected:?}");
            assert_eq!(found, expected, "{case}");
        }
    }

    #[test]
    fn when_parse_with_parts_for_tests_then_returns_the_same_as_without_them() {
        let cases = [
            ("@fn f() {} fn g() {}", "fn g() {}"),
            (
                "@pub(crate) const unsafe fn f<T>(a: [u8; { 1 }]) -> T where T: A {} fn g() {}",
                "fn g() {}",
            ),
            (
                "@async fn f() {} @unsafe fn f() {} @extern \"C\" fn f() {}",
                "",
            ),
            ("@const fn f() {} @const async fn f() {}", ""),
            ("@fn f() -> [u8; { 1 }] { [1] }", ""),
            ("@pub(crate) const A: u8 = { 1 }; struct S;", "struct S;"),
            ("@pub use a::{b, c}; @use a; struct S;", "struct S;"),
            (
                "@const A: S = S { a: 1 }; @const _: () = { a }; struct S;",
                "struct S;",
            ),
            (
                "@pub static mut A: [u8; 2] = [{ 1 }, 2]; struct S;",
                "struct S;",
            ),
            ("@type A = B<{ 1 }>; struct S;", "struct S;"),
            (
                "@struct S; @struct S(u8); @struct S { a: u8 } struct S;",
                "struct S;",
            ),
            (
                "@pub enum S { A } @union S { a: u8 } struct S;",
                "struct S;",
            ),
            (
                "@trait A { fn f(); } @unsafe impl<T> A for (T, [T]) {} struct S;",
                "struct S;",
            ),
            (
                "@mod a; @mod a { ; } @extern crate a; @extern \"C\" { } struct S;",
                "struct S;",
            ),
            (
                "@macro_rules! a { () => {} } @a!(;); @a! { ; } struct S;",
                "struct S;",
            ),
            (
                "struct S { @a: u8, b: u8, @pub a: S }",
                "struct S { b: u8 }",
            ),
            ("struct S(@pub u8, u16, @u8);", "struct S(u16);"),
            (
                "enum E { @A = 1, B, @A(u8), C { @a: u8, } }",
                "enum E { B, C {} }",
            ),
            (
                "trait A { @const B: u8 = 1; @type T; @fn f(); fn g(); }",
                "trait A { fn g(); }",
            ),
            (
                "impl S { @const A: u8 = 1; @pub fn f() {} fn g() {} }",
                "impl S { fn g() {} }",
            ),
            (
                "impl S { fn f(@&self, a: u8, @b: u8) {} }",
                "impl S { fn f(a: u8) {} }",
            ),
            ("impl S { fn f(@&self) {} }", "impl S { fn f() {} }"),
            ("fn f<@T, U>(a: u8, @b: T) {}", "fn f<U>(a: u8) {}"),
            (
                "fn f() { @use a; @let b = 1; @c(); d; @e }",
                "fn f() { d; }",
            ),
            (
                "fn f() { @if a { b } else { c } @for a in b {} @{ e } d }",
                "fn f() { d }",
            ),
            (
                "fn f() { @fn g() {} @const A: u8 = 1; @struct S; a }",
                "fn f() { a }",
            ),
            (
                "fn f() { @const { a } @unsafe { a } @static A: u8 = { 1 }; b }",
                "fn f() { b }",
            ),
            (
                "fn f() { @pub mod a {} @mod a {} @enum E {} @trait A {} @impl S {} b }",
                "fn f() { b }",
            ),
            (
                "fn f() { @type A = u8; @async fn g() {} @extern fn g() {} b }",
                "fn f() { b }",
            ),
            ("fn f() { { 1 } @{ 2 } }", "fn f() { { 1 } }"),
            ("fn f() { { 1 } @a(); @b }", "fn f() { { 1 } }"),
            ("fn f() { a; { 1 } @use b; }", "fn f() { a; { 1 } }"),
            ("fn f() { { 1 } @use b; c }", "fn f() { { 1 } c }"),
            ("fn f() { a; @{ 2 } }", "fn f() { a; }"),
            (
                "fn f() { match a { @b => c, d => e, @f => {} } }",
                "fn f() { match a { d => e } }",
            ),
            ("fn f() { match a { @b => c } }", "fn f() { match a { } }"),
            (
                "fn f() { match a { b { @c, d, @e: f, .. } => g } }",
                "fn f() { match a { b { d, .. } => g } }",
            ),
            ("fn f() { a { @b: c, d, @e, } }", "fn f() { a { d } }"),
            ("fn f() { a { @b: c, ..d } }", "fn f() { a { ..d } }"),
            ("fn f() { a(@b, c, @d) }", "fn f() { a(c) }"),
            ("fn f() { a.b(@b, c) }", "fn f() { a.b(c) }"),
            (
                "fn f() { (vec![@b, c, @d], vec![b, @c], vec![@a]) }",
                "fn f() { (vec![c], vec![b], vec![]) }",
            ),
            (
                "fn f() { let a = |@b, c, @d: u8| e; }",
                "fn f() { let a = |c| e; }",
            ),
        ];
        for (written, expected) in cases {
            let expected = parse(0, expected);
            assert!(expected.is_ok(), "{written}: {expected:?}");
            for attribute in ["#[cfg(test)]", "#[inline] #[test] #[path = \"a\"]"] {
                let source = written.replace('@', attribute);
                assert_eq!(parse(0, &source), expected, "{source}");
            }
        }
    }

    #[test]
    fn when_parse_with_unsupported_attribute_then_returns_its_name_with_its_line() {
        let cases = [
            ("#[path = \"a\"] mod a;", "path"),
            ("#[inline] #[macro_use] mod a {}", "macro_use"),
            ("#[cfg_attr(test, a)] fn f() {}", "cfg_attr"),
            ("#[track_caller] fn f() {}", "track_caller"),
            ("#[no_mangle] #[a] fn f() {}", "no_mangle"),
            ("#[global_allocator] fn f() {}", "global_allocator"),
            ("#[clippy] fn f() {}", "clippy"),
            ("#[a::inline] fn f() {}", "a::inline"),
            ("#[derive(A)] fn f() {}", "derive"),
            ("#[derive()] use a;", "derive"),
            ("#[repr(u8)] fn f() {}", "repr"),
            ("enum E { #[repr(u8)] A }", "repr"),
            ("#[derive(A)] #[a] struct S;", "a"),
            ("struct S(#[derive(A)] u8);", "derive"),
            ("enum E { #[default] A }", "default"),
            ("impl S { #[derive(A)] fn f() {} }", "derive"),
            ("fn f() { #[a] b; }", "a"),
            ("fn f() { #[a] b }", "a"),
            ("fn f(#[a] b: u8) {}", "a"),
            ("#![no_std]", "no_std"),
            ("#![cfg(test)]", "cfg"),
            ("#![derive(A)]", "derive"),
            ("mod a { #![path = \"a\"] }", "path"),
        ];
        for (source, name) in cases {
            let source = format!(
                "
{source}
"
            );
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "attribute",
                    name: name.to_string(),
                },
            };
            assert_eq!(parse(0, &source), Err(expected), "{source}");
        }
    }

    #[test]
    fn when_parse_with_representations_then_returns_their_hints_in_order() {
        let cases = [
            ("#[repr()] enum E {}", vec![]),
            ("#[repr(u8)] pub enum E {}", vec!["u8"]),
            ("#[repr(C, align(8),)] struct S;", vec!["C", "align"]),
            (
                "#[repr(u8)] #[derive(A)] #[repr(C)] enum E {}",
                vec!["u8", "C"],
            ),
        ];
        for (source, expected) in cases {
            let definitions = parse(0, source).unwrap().items.definitions;
            let hints = definitions[0].item.representation.iter();
            let hints: Vec<&str> = hints.map(|hint| hint.text.as_str()).collect();
            assert_eq!(hints, expected, "{source}");
        }
    }

    #[test]
    fn when_parse_with_struct_without_fields_then_returns_no_fields() {
        let file = parse(0, "struct S {}").unwrap();
        assert_eq!(
            file.items.definitions[0].item.content,
            Content::Struct(Fields::Named(vec![]))
        );
    }

    #[test]
    fn when_parse_with_struct_with_unnamed_fields_then_returns_their_types_in_order() {
        let cases = [
            ("struct S();", vec![]),
            ("struct S(a, pub b);", vec!["a", "b"]),
            ("struct S(pub(crate) b, a,);", vec!["b", "a"]),
            ("struct S<T>(T) where T: A;", vec!["T"]),
        ];
        for (source, types) in cases {
            let types = types.into_iter().map(|text| {
                let line = 1;
                let text = text.to_string();
                Type::Value(Box::new(NamedType {
                    name: (Name { line, text }, vec![]).into(),
                    arguments: vec![],
                }))
            });
            let definitions = parse(0, source).unwrap().items.definitions;
            let expected = Content::Struct(Fields::Tuple(types.collect()));
            assert_eq!(definitions[0].item.content, expected, "{source}");
        }
    }

    #[test]
    fn when_parse_with_parentheses_after_pub_then_returns_the_type_of_the_field() {
        let named = |line, text: &str| {
            let name = (
                Name {
                    line,
                    text: text.to_string(),
                },
                vec![],
            )
                .into();
            Type::Value(Box::new(NamedType {
                name,
                arguments: vec![],
            }))
        };
        let cases = [
            ("(a)", named(1, "a")),
            ("(crate) a", named(1, "a")),
            (
                "(self) (a,)",
                Type::Tuple {
                    line: 1,
                    parts: Box::new(AtLeastOne {
                        first: named(1, "a"),
                        more: vec![],
                    }),
                },
            ),
            (
                "(\na, b)",
                Type::Tuple {
                    line: 1,
                    parts: Box::new(AtLeastOne {
                        first: named(2, "a"),
                        more: vec![named(2, "b")],
                    }),
                },
            ),
            ("()", Type::Unit { line: 1 }),
        ];
        for (written, expected) in cases {
            let source = format!("struct S(pub {written});");
            let definitions = parse(0, &source).unwrap().items.definitions;
            let expected = Content::Struct(Fields::Tuple(vec![expected]));
            assert_eq!(definitions[0].item.content, expected, "{source}");
        }
    }

    #[test]
    fn when_parse_with_unit_struct_then_returns_that_it_has_no_fields() {
        let definitions = parse(0, "struct S;").unwrap().items.definitions;
        assert_eq!(definitions[0].item.content, Content::Struct(Fields::Unit));
    }

    #[test]
    fn when_parse_with_position_after_a_dot_then_returns_a_field_for_each() {
        let cases = [
            ("a.0", vec!["0"]),
            ("a.0.1", vec!["0", "1"]),
            ("a.1 .0.12", vec!["1", "0", "12"]),
        ];
        for (text, positions) in cases {
            let local = Expr {
                line: 1,
                kind: Kind::Local("a".to_string()),
            };
            let positions = positions.into_iter();
            let expected = positions.fold(local, |receiver, position| Expr {
                line: 1,
                kind: Kind::Field {
                    receiver: Box::new(receiver),
                    field: Name {
                        line: 1,
                        text: position.to_string(),
                    },
                },
            });
            let file = parse(0, &format!("fn f() -> u8 {{ {text} }}")).unwrap();
            let value = file.items.functions[0].item.body.value.as_deref();
            assert_eq!(value, Some(&expected), "{text}");
        }
    }

    #[test]
    fn when_parse_with_base_then_returns_it_apart_from_the_fields() {
        let expr = |name: &str| Expr {
            line: 1,
            kind: Kind::Local(name.to_string()),
        };
        let name = |text: &str| Name {
            line: 1,
            text: text.to_string(),
        };
        let cases = [
            ("S { ..a }", vec![]),
            ("S { b: c, ..a }", vec![(name("b"), expr("c"))]),
            ("S { b, 0: c, ..a }", {
                vec![(name("b"), expr("b")), (name("0"), expr("c"))]
            }),
        ];
        for (text, fields) in cases {
            let file = parse(0, &format!("fn f() -> S {{ {text} }}")).unwrap();
            let expected = Kind::Update {
                path: name("S").into(),
                fields,
                base: Box::new(expr("a")),
            };
            let value = file.items.functions[0].item.body.value.as_ref();
            assert_eq!(value.unwrap().kind, expected, "{text}");
        }
    }

    #[test]
    fn when_parse_with_enum_then_returns_its_variants_with_their_fields() {
        let source = "#[derive(C)] pub enum E {\nA,\nB(u8, &str),\nC { a: u8 },\nD(), F {}\n}";
        let name = |line, text: &str| Name {
            line,
            text: text.to_string(),
        };
        let named = |line, text: &str| NamedType {
            name: (name(line, text), vec![]).into(),
            arguments: Vec::new(),
        };
        let byte = |line| Type::Value(Box::new(named(line, "u8")));
        let field = Field {
            name: name(4, "a"),
            ty: byte(4),
        };
        let with_fields = [
            (2, "A", Fields::Unit),
            (3, "B", {
                Fields::Tuple(vec![byte(3), Type::Reference(Box::new(named(3, "str")))])
            }),
            (4, "C", Fields::Named(vec![field])),
            (5, "D", Fields::Tuple(vec![])),
            (5, "F", Fields::Named(vec![])),
        ];
        let variants = with_fields.map(|(line, text, fields)| Variant {
            name: name(line, text),
            form: VariantForm::Fields(fields),
        });
        let expected = Definition {
            generics: Generics::default(),
            derives: vec![vec![(name(1, "C"), vec![]).into()]],
            representation: vec![],
            name: name(1, "E"),
            content: Content::Enum(variants.into()),
        };
        let definitions = parse(0, source).unwrap().items.definitions;
        assert_eq!(definitions[0].item, expected);
    }

    #[test]
    fn when_parse_with_discriminant_then_returns_its_expression() {
        let expr = |kind| Expr { line: 1, kind };
        let number = |magnitude, suffix: Option<&str>| {
            let suffix = suffix.map(str::to_string);
            expr(Kind::Integer { magnitude, suffix })
        };
        let cases = [
            ("0xffisize", number(255, Some("isize"))),
            ("-1", expr(Kind::Negative(Box::new(number(1, None))))),
            ("C", expr(Kind::Local("C".to_string()))),
        ];
        for (text, expected) in cases {
            let file = parse(0, &format!("enum E {{ A, B = {text} }}")).unwrap();
            let content = &file.items.definitions[0].item.content;
            let is_expected = matches!(content, Content::Enum(variants)
                if variants[1].form == VariantForm::Discriminant(expected));
            assert!(is_expected, "{text}: {content:?}");
        }
    }

    #[test]
    fn when_parse_with_constant_then_returns_it() {
        let constant = |name: &str| Constant {
            name: Name {
                line: 1,
                text: name.to_string(),
            },
            ty: Type::Value(Box::new(NamedType {
                name: QualifiedName {
                    line: 1,
                    qualifier: vec![],
                    name: "u8".to_string(),
                },
                arguments: vec![],
            })),
            value: Expr {
                line: 1,
                kind: Kind::Integer {
                    magnitude: 1,
                    suffix: None,
                },
            },
        };
        let source = "const A: u8 = 1; pub static B: u8 = 1; \
                      impl S { pub const C: u8 = 1; const fn f() {} } const fn g() { const D: u8 = 1; }";
        let items = parse(0, source).unwrap().items;
        let constants = items.constants.iter();
        let constants = constants.map(|declared| (declared.visibility, &declared.item));
        let expected = [
            (Visibility::Module, &constant("A")),
            (Visibility::Crate, &constant("B")),
        ];
        assert_eq!(constants.collect::<Vec<_>>(), expected);
        assert_eq!(items.implementations[0].constants, [constant("C")]);
        assert_eq!(items.implementations[0].functions.len(), 1);
        assert_eq!(items.functions[0].item.body.constants, [constant("D")]);
    }

    #[test]
    fn when_parse_with_path_then_returns_variant_with_its_values() {
        let expr = |kind| Expr { line: 1, kind };
        let name = |text: &str| Name {
            line: 1,
            text: text.to_string(),
        };
        let local = |name: &str| expr(Kind::Local(name.to_string()));
        let named = |text, arguments| NamedType {
            name: (name(text), vec![]).into(),
            arguments,
        };
        let value = |text, arguments| Type::Value(Box::new(named(text, arguments)));
        let of_owner = |of, fields| {
            let path = Path {
                of: Some(of),
                last: name("A").into(),
            };
            expr(Kind::Path { path, fields })
        };
        let variant = |fields| of_owner(PathOwner::Named(named("E", vec![])), fields);
        let of_implementor = |ty, fields| {
            let (ty, implemented) = (Box::new(ty), named("E", vec![]));
            of_owner(PathOwner::Implementor { ty, implemented }, fields)
        };
        let cases = [
            ("E::A", variant(Fields::Unit)),
            ("E::A(b, c)", {
                variant(Fields::Tuple(vec![local("b"), local("c")]))
            }),
            ("E::A { b: c }", {
                variant(Fields::Named(vec![(name("b"), local("c"))]))
            }),
            ("E::A { 0: c }", {
                variant(Fields::Named(vec![(name("0"), local("c"))]))
            }),
            ("&E::A", expr(Kind::Borrow(Box::new(variant(Fields::Unit))))),
            ("<S as E>::A", {
                of_implementor(value("S", vec![]), Fields::Unit)
            }),
            ("<S<T> as E>::A(b, c)", {
                let ty = value("S", vec![value("T", vec![])]);
                let fields = Fields::Tuple(vec![local("b"), local("c")]);
                of_implementor(ty, fields)
            }),
        ];
        for (text, expected) in cases {
            let file = parse(0, &format!("fn f() -> bool {{ {text} }}")).unwrap();
            assert_eq!(
                file.items.functions[0].item.body.value,
                Some(Box::new(expected)),
                "{text}"
            );
        }
    }

    #[test]
    fn when_parse_with_path_before_the_block_of_if_then_returns_it_without_fields() {
        let file = parse(0, "fn f() -> u8 { if E::A { b } else { c } }").unwrap();
        let value = &file.items.functions[0]
            .item
            .body
            .value
            .as_ref()
            .unwrap()
            .kind;
        let name = |text: &str| Name {
            line: 1,
            text: text.to_string(),
        };
        let path = Path {
            of: Some(PathOwner::Named(NamedType {
                name: (name("E"), vec![]).into(),
                arguments: vec![],
            })),
            last: name("A").into(),
        };
        let kind = Kind::Path {
            path,
            fields: Fields::Unit,
        };
        let branch = |name: &str| Block {
            constants: Vec::new(),
            uses: vec![],
            statements: vec![],
            value: Some(Box::new(Expr {
                line: 1,
                kind: Kind::Local(name.to_string()),
            })),
        };
        let expected = Kind::If {
            conditions: Box::new(AtLeastOne {
                first: Condition::Holds(Expr { line: 1, kind }),
                more: vec![],
            }),
            then: branch("b"),
            otherwise: branch("c"),
        };
        assert_eq!(*value, expected);
    }

    #[test]
    fn when_parse_with_each_pattern_then_returns_its_form() {
        let name = |text: &str| Name {
            line: 1,
            text: text.to_string(),
        };
        let pattern = |form| Pattern { line: 1, form };
        let either = |form, more| AtLeastOne {
            first: pattern(form),
            more,
        };
        let binding = |name: &str| PatternForm::Binding(name.to_string());
        let boxed = |form| Box::new(pattern(form));
        let captured = |capture, inside| PatternForm::Captured {
            capture,
            name: "a".to_string(),
            inside: boxed(inside),
        };
        let number = |sign, magnitude, suffix: Option<&str>| {
            Literal::Integer(Number {
                sign,
                magnitude,
                suffix: suffix.map(str::to_string),
            })
        };
        let one = || number(Sign::Positive, 1, None);
        let to = |start, limit, end| PatternForm::Range(Range::To { start, limit, end });
        let variant = |fields| PatternForm::Path {
            path: Path {
                of: Some(PathOwner::Named(NamedType {
                    name: (name("E"), vec![]).into(),
                    arguments: vec![],
                })),
                last: name("A").into(),
            },
            fields,
        };
        let float = |written: &str, value, suffix: Option<&str>| {
            Literal::Float(Float {
                written: written.to_string(),
                value,
                suffix: suffix.map(str::to_string),
            })
        };
        let end_of = RangeEnd::Literal;
        let decimal = |digits| Decimal::try_from(digits).unwrap();
        let cases = [
            ("_", PatternForm::Wildcard),
            ("a", binding("a")),
            ("true", PatternForm::Bool(true)),
            ("false", PatternForm::Bool(false)),
            ("1", PatternForm::Literal(one())),
            ("-1i8", {
                PatternForm::Literal(number(Sign::Negative, 1, Some("i8")))
            }),
            ("1..=2u8", {
                let end = number(Sign::Positive, 2, Some("u8"));
                to(Some(end_of(one())), Limit::Included, end_of(end))
            }),
            ("-3..1", {
                let start = number(Sign::Negative, 3, None);
                to(Some(end_of(start)), Limit::Excluded, end_of(one()))
            }),
            ("1..", PatternForm::Range(Range::From(end_of(one())))),
            ("..=-3", {
                to(
                    None,
                    Limit::Included,
                    end_of(number(Sign::Negative, 3, None)),
                )
            }),
            ("a::B..=C", {
                let start = Path {
                    of: Some(PathOwner::Named(NamedType {
                        name: QualifiedName {
                            line: 1,
                            qualifier: vec![],
                            name: "a".to_string(),
                        },
                        arguments: vec![],
                    })),
                    last: Segment {
                        name: name("B"),
                        arguments: vec![],
                    },
                };
                let end = RangeEnd::Path(Path::from(name("C")));
                to(Some(RangeEnd::Path(start)), Limit::Included, end)
            }),
            ("..C", {
                to(None, Limit::Excluded, RangeEnd::Path(Path::from(name("C"))))
            }),
            ("C..", {
                PatternForm::Range(Range::From(RangeEnd::Path(Path::from(name("C")))))
            }),
            ("..1", to(None, Limit::Excluded, end_of(one()))),
            ("1.5f32", {
                PatternForm::Literal(float("1.5f32", decimal("1.5"), Some("f32")))
            }),
            ("-1.5", {
                PatternForm::Literal(float("-1.5", decimal("1.5").compared_below_zero(), None))
            }),
            ("-1e-46", {
                PatternForm::Literal(float(
                    "-1e-46",
                    decimal("1e-46").compared_below_zero(),
                    None,
                ))
            }),
            ("-1e-50..=1.0", {
                let start = float("-1e-50", decimal("1e-50").compared_below_zero(), None);
                let end = float("1.0", decimal("1.0"), None);
                to(Some(end_of(start)), Limit::Included, end_of(end))
            }),
            ("-0.0", {
                PatternForm::Literal(float("-0.0", decimal("0.0"), None))
            }),
            ("1.5..", {
                PatternForm::Range(Range::From(end_of(float("1.5", decimal("1.5"), None))))
            }),
            ("'a'", PatternForm::Literal(Literal::Character('a'))),
            ("'a'..='z'", {
                let start = Some(end_of(Literal::Character('a')));
                to(start, Limit::Included, end_of(Literal::Character('z')))
            }),
            ("\"a\"", PatternForm::Text("a".to_string())),
            ("(a | b)", {
                let inside = either(binding("a"), vec![pattern(binding("b"))]);
                PatternForm::Grouped(Box::new(inside))
            }),
            ("&a", PatternForm::Reference(boxed(binding("a")))),
            ("&&1", {
                let one = PatternForm::Literal(one());
                PatternForm::Reference(boxed(PatternForm::Reference(boxed(one))))
            }),
            ("a @ 1", {
                captured(Capture::Itself, PatternForm::Literal(one()))
            }),
            ("a @ (b)", {
                let inside = Box::new(either(binding("b"), vec![]));
                captured(Capture::Itself, PatternForm::Grouped(inside))
            }),
            ("mut a", captured(Capture::Value, PatternForm::Wildcard)),
            ("ref a", {
                captured(Capture::Reference, PatternForm::Wildcard)
            }),
            ("ref a @ mut a", {
                let inside = captured(Capture::Value, PatternForm::Wildcard);
                captured(Capture::Reference, inside)
            }),
            ("A(a, ..)", {
                let first = Listed::Field(either(binding("a"), vec![]));
                let last = name("A").into();
                PatternForm::Path {
                    path: Path { of: None, last },
                    fields: Fields::Tuple(vec![first, Listed::Rest]),
                }
            }),
            ("E::A", variant(Fields::Unit)),
            ("a::E::A", {
                let of = Some(PathOwner::Named(NamedType {
                    name: (name("a"), vec![name("E")]).into(),
                    arguments: vec![],
                }));
                let last = name("A").into();
                PatternForm::Path {
                    path: Path { of, last },
                    fields: Fields::Unit,
                }
            }),
            ("E::A()", variant(Fields::Tuple(vec![]))),
            ("E::A(a, .., _ | b,)", {
                variant(Fields::Tuple(vec![
                    Listed::Field(either(binding("a"), vec![])),
                    Listed::Rest,
                    Listed::Field(either(PatternForm::Wildcard, vec![pattern(binding("b"))])),
                ]))
            }),
            ("E::A(..1 | a, 1.., ..=1, ..)", {
                let below = to(None, Limit::Excluded, end_of(one()));
                let up_to = to(None, Limit::Included, end_of(one()));
                variant(Fields::Tuple(vec![
                    Listed::Field(either(below, vec![pattern(binding("a"))])),
                    Listed::Field(either(
                        PatternForm::Range(Range::From(end_of(one()))),
                        vec![],
                    )),
                    Listed::Field(either(up_to, vec![])),
                    Listed::Rest,
                ]))
            }),
            ("E::A { 0: a, }", {
                variant(Fields::Named(vec![Listed::Field((
                    name("0"),
                    either(binding("a"), vec![]),
                ))]))
            }),
            ("E::A { a, b: | _, .. }", {
                variant(Fields::Named(vec![
                    Listed::Field((name("a"), either(binding("a"), vec![]))),
                    Listed::Field((name("b"), either(PatternForm::Wildcard, vec![]))),
                    Listed::Rest,
                ]))
            }),
            ("()", PatternForm::Tuple(vec![])),
            ("(..)", PatternForm::Tuple(vec![Listed::Rest])),
            (
                "(a)",
                PatternForm::Grouped(Box::new(either(binding("a"), vec![]))),
            ),
            (
                "(a,)",
                PatternForm::Tuple(vec![Listed::Field(either(binding("a"), vec![]))]),
            ),
            ("(.., a | b, (_,),)", {
                let alternatives = Listed::Field(either(binding("a"), vec![pattern(binding("b"))]));
                let wildcard = Listed::Field(either(PatternForm::Wildcard, vec![]));
                let inside = Listed::Field(either(PatternForm::Tuple(vec![wildcard]), vec![]));
                PatternForm::Tuple(vec![Listed::Rest, alternatives, inside])
            }),
            ("&mut a", {
                PatternForm::MutableReference(boxed(binding("a")))
            }),
            ("ref mut a", {
                captured(Capture::MutableReference, PatternForm::Wildcard)
            }),
            ("(..1)", {
                let below = to(None, Limit::Excluded, end_of(one()));
                PatternForm::Grouped(Box::new(either(below, vec![])))
            }),
        ];
        for (text, form) in cases {
            let file = parse(0, &format!("fn f() -> u8 {{ match c {{ {text} => d }} }}")).unwrap();
            let local = |name: &str| Expr {
                line: 1,
                kind: Kind::Local(name.to_string()),
            };
            let expected = Kind::Match {
                subject: Box::new(local("c")),
                arms: vec![Arm {
                    alternatives: either(form, vec![]),
                    guard: None,
                    value: local("d"),
                }],
            };
            assert_eq!(
                file.items.functions[0]
                    .item
                    .body
                    .value
                    .as_ref()
                    .unwrap()
                    .kind,
                expected,
                "{text}"
            );
        }
    }

    #[test]
    fn when_parse_with_match_without_arms_then_returns_none() {
        let file = parse(0, "fn f() { match a {} }").unwrap();
        let kind = Kind::Local("a".to_string());
        let subject = Box::new(Expr { line: 1, kind });
        let arms = vec![];
        let kind = Kind::Match { subject, arms };
        let expected = Some(Box::new(Expr { line: 1, kind }));
        assert_eq!(file.items.functions[0].item.body.value, expected);
    }

    #[test]
    fn when_parse_with_arms_then_returns_each_with_its_alternatives_and_lines() {
        let source = "fn f() -> u8 { match a\n{ | 1\n| b => { c }\nd if i => { e }.f, g => h } }";
        let local = |line, name: &str| Expr {
            line,
            kind: Kind::Local(name.to_string()),
        };
        let binding = |line, name: &str| Pattern {
            line,
            form: PatternForm::Binding(name.to_string()),
        };
        let one = Pattern {
            line: 2,
            form: PatternForm::Literal(Literal::Integer(Number {
                sign: Sign::Positive,
                magnitude: 1,
                suffix: None,
            })),
        };
        let block = |line, name| Expr {
            line,
            kind: Kind::Block(Block {
                constants: Vec::new(),
                uses: vec![],
                statements: vec![],
                value: Some(Box::new(local(line, name))),
            }),
        };
        let field = Expr {
            line: 4,
            kind: Kind::Field {
                receiver: Box::new(block(4, "e")),
                field: Name {
                    line: 4,
                    text: "f".to_string(),
                },
            },
        };
        let arm = |first, more, guard, value| Arm {
            alternatives: AtLeastOne { first, more },
            guard,
            value,
        };
        let expected = Kind::Match {
            subject: Box::new(local(1, "a")),
            arms: vec![
                arm(one, vec![binding(3, "b")], None, block(3, "c")),
                arm(binding(4, "d"), vec![], Some(local(4, "i")), field),
                arm(binding(4, "g"), vec![], None, local(4, "h")),
            ],
        };
        let file = parse(0, source).unwrap();
        assert_eq!(
            file.items.functions[0]
                .item
                .body
                .value
                .as_ref()
                .unwrap()
                .kind,
            expected
        );
    }

    #[test]
    fn when_parse_with_structs_between_functions_then_returns_each_kind_in_order() {
        let source = "struct A {} fn b() -> bool { true } struct C {} fn d() -> bool { true }";
        let items = parse(0, source).unwrap().items;
        let definitions = items.definitions.iter();
        let definitions = definitions.map(|definition| &definition.item.name);
        let functions = items.functions.iter();
        let functions = functions.map(|function| &function.item.signature.name);
        let names: Vec<_> = definitions
            .chain(functions)
            .map(|name| &name.text)
            .collect();
        assert_eq!(names, ["A", "C", "b", "d"]);
    }

    #[test]
    fn when_parse_with_visibility_then_returns_how_far_it_reaches() {
        let cases = [
            ("", Visibility::Module),
            ("pub", Visibility::Crate),
            ("pub(crate)", Visibility::Crate),
            ("pub(super)", Visibility::Parent),
            ("pub(self)", Visibility::Module),
        ];
        for (written, expected) in cases {
            let items = [
                "fn f() {}",
                "struct S {}",
                "trait T {}",
                "use a;",
                "mod a {}",
            ];
            let items = items.map(|item| format!("{written} {item}"));
            let File { modules, items } = parse(0, &items.join("\n")).unwrap();
            let found = [
                items.functions[0].visibility,
                items.definitions[0].visibility,
                items.traits[0].visibility,
                items.uses[0].visibility,
                modules[0].visibility,
            ];
            assert_eq!(found, [expected; 5], "{written}");
        }
    }

    #[test]
    fn when_parse_with_visibility_before_derived_struct_then_returns_it() {
        let items = parse(0, "#[derive(Clone)] pub struct S {}").unwrap().items;
        assert_eq!(items.definitions[0].visibility, Visibility::Crate);
    }

    #[test]
    fn when_parse_with_modules_then_returns_the_items_inside_each() {
        let source = "fn f() {}\nmod a {\nfn g() {}\nmod b { fn h() {} } }\nmod c;";
        let file = |functions: &[(usize, &str)], modules| {
            let functions = functions.iter().map(|&(line, name)| {
                let signature = Signature {
                    name: Name {
                        line,
                        text: name.to_string(),
                    },
                    generics: Generics::default(),
                    parameters: vec![],
                    result: None,
                };
                let body = Block {
                    constants: Vec::new(),
                    uses: vec![],
                    statements: vec![],
                    value: None,
                };
                Visible {
                    visibility: Visibility::Module,
                    item: Function { signature, body },
                }
            });
            let items = ModuleItems {
                functions: functions.collect(),
                ..ModuleItems::default()
            };
            File { modules, items }
        };
        let module = |line, name: &str, body| Visible {
            visibility: Visibility::Module,
            item: Module {
                name: Name {
                    line,
                    text: name.to_string(),
                },
                body,
            },
        };
        let b = module(4, "b", ModuleBody::Here(file(&[(4, "h")], vec![])));
        let a = module(2, "a", ModuleBody::Here(file(&[(3, "g")], vec![b])));
        let c = module(5, "c", ModuleBody::Elsewhere);
        assert_eq!(parse(0, source), Ok(file(&[(1, "f")], vec![a, c])));
    }

    #[test]
    fn when_parse_with_module_of_tests_then_returns_the_items_around_it() {
        let cases = [
            "mod tests;",
            "pub(crate) mod tests {}",
            "mod tests { use super::*; #[test] fn g() { assert!(a[0] == \"}\", '{', 1.5); } }",
            "mod tests { @ $ ` <'a> unsafe { [({})] } }",
        ];
        for module in cases {
            let source = format!("fn f() {{}} #[cfg(test)] {module} struct S {{}}");
            let file = parse(0, &source).unwrap();
            assert_eq!(file, parse(0, "fn f() {} struct S {}").unwrap(), "{module}");
        }
    }

    #[test]
    fn when_parse_with_lines_before_then_returns_lines_after_them() {
        let lines_before = RandomState::new().hash_one("lines") as u32 as usize;
        let functions = parse(lines_before, "\nfn f() {}").unwrap().items.functions;
        assert_eq!(functions[0].item.signature.name.line, lines_before + 2);
    }

    #[test]
    fn when_parse_with_error_after_lines_then_returns_its_line_after_them() {
        let lines_before = RandomState::new().hash_one("lines") as u32 as usize;
        for (source, line) in [("1", 1), ("\n1", 2), ("fn\n", 1)] {
            let error = parse(lines_before, source).unwrap_err();
            assert_eq!(error.line, lines_before + line, "{source}");
        }
    }

    #[test]
    fn when_parse_with_many_functions_then_returns_all_of_them() {
        let functions = parse(0, &"fn f() -> bool { true }\n".repeat(10_000))
            .unwrap()
            .items
            .functions;
        let lines = functions
            .iter()
            .map(|function| function.item.signature.name.line);
        assert!(lines.eq(1..=10_000));
    }

    #[test]
    fn when_parse_with_arithmetic_then_returns_the_grouping_of_rust() {
        let local = |name: &str| {
            Box::new(Expr {
                line: 1,
                kind: Kind::Local(name.to_string()),
            })
        };
        let calculated = |operator, left, right| {
            Box::new(Expr {
                line: 1,
                kind: Kind::Arithmetic {
                    operator,
                    left,
                    right,
                },
            })
        };
        let [a, b, c] = ["a", "b", "c"].map(|name| move || local(name));
        let negative = Box::new(Expr {
            line: 1,
            kind: Kind::Negative(a()),
        });
        let less = Box::new(Expr {
            line: 1,
            kind: Kind::Binary {
                operator: Operator::Ordering(Ordering::Less),
                left: calculated(Arithmetic::Add, a(), b()),
                right: calculated(Arithmetic::Subtract, b(), c()),
            },
        });
        let quotient = Arithmetic::Divide(Division::Quotient);
        let remainder = Arithmetic::Divide(Division::Remainder);
        let cases = [
            (
                "a - b + c",
                calculated(
                    Arithmetic::Add,
                    calculated(Arithmetic::Subtract, a(), b()),
                    c(),
                ),
            ),
            (
                "a - (b - c)",
                calculated(
                    Arithmetic::Subtract,
                    a(),
                    calculated(Arithmetic::Subtract, b(), c()),
                ),
            ),
            (
                "a + b * c",
                calculated(
                    Arithmetic::Add,
                    a(),
                    calculated(Arithmetic::Multiply, b(), c()),
                ),
            ),
            (
                "a / b % c",
                calculated(remainder, calculated(quotient, a(), b()), c()),
            ),
            ("-a * b", calculated(Arithmetic::Multiply, negative, b())),
            ("a + b < b - c", less),
        ];
        for (text, expected) in cases {
            let functions = parse(0, &format!("fn f() -> i8 {{ {text} }}"))
                .unwrap()
                .items
                .functions;
            assert_eq!(functions[0].item.body.value, Some(expected), "{text}");
        }
    }

    #[test]
    fn when_parse_with_bitwise_operators_then_returns_the_grouping_of_rust() {
        let expr = |kind| Box::new(Expr { line: 1, kind });
        let [a, b, c] = ["a", "b", "c"].map(|name| move || expr(Kind::Local(name.to_string())));
        let calculated = |operator, left, right| {
            expr(Kind::Arithmetic {
                operator,
                left,
                right,
            })
        };
        let and = |left, right| calculated(Arithmetic::Bitwise(Bitwise::And), left, right);
        let or = |left, right| calculated(Arithmetic::Bitwise(Bitwise::Or), left, right);
        let different =
            |left, right| calculated(Arithmetic::Bitwise(Bitwise::ExclusiveOr), left, right);
        let left = |value, count| calculated(Arithmetic::Shift(Direction::Left), value, count);
        let right = |value, count| calculated(Arithmetic::Shift(Direction::Right), value, count);
        let sum = || calculated(Arithmetic::Add, b(), c());
        let as_other = |operand| {
            let target = Type::Omitted { line: 1 };
            expr(Kind::Cast { operand, target })
        };
        let equal = expr(Kind::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: or(a(), b()),
            right: and(b(), c()),
        });
        let cases = [
            ("a & b + c", and(a(), sum())),
            ("a << b + c", left(a(), sum())),
            ("a >> b << c", left(right(a(), b()), c())),
            ("a & b >> c", and(a(), right(b(), c()))),
            ("a << b & c", and(left(a(), b()), c())),
            ("a >>b", right(a(), b())),
            ("a ^ b & c", different(a(), and(b(), c()))),
            ("a & b ^ c", different(and(a(), b()), c())),
            ("a | b ^ c", or(a(), different(b(), c()))),
            ("a ^ b | c", or(different(a(), b()), c())),
            ("(a | b) & c", and(or(a(), b()), c())),
            ("a | b == b & c", equal),
            ("a & &b", and(a(), expr(Kind::Borrow(b())))),
            ("!a & b", and(expr(Kind::Not(a())), b())),
            ("a & b as _", and(a(), as_other(b()))),
            ("(a as _) << b as _", left(as_other(a()), as_other(b()))),
        ];
        for (text, expected) in cases {
            let functions = parse(0, &format!("fn f() -> i8 {{ {text} }}"))
                .unwrap()
                .items
                .functions;
            assert_eq!(functions[0].item.body.value, Some(expected), "{text}");
        }
    }

    #[test]
    fn when_parse_with_cast_then_returns_it_around_the_operators_before_a_value() {
        let expr = |kind| Expr { line: 1, kind };
        let a = || Box::new(expr(Kind::Local("a".to_string())));
        let cast = |operand, name: Option<&str>| {
            let target = name.map_or(Type::Omitted { line: 1 }, |name| {
                Type::Value(Box::new(NamedType {
                    name: QualifiedName {
                        line: 1,
                        qualifier: vec![],
                        name: name.to_string(),
                    },
                    arguments: vec![],
                }))
            });
            Box::new(expr(Kind::Cast { operand, target }))
        };
        let product = Kind::Arithmetic {
            operator: Arithmetic::Multiply,
            left: cast(a(), Some("u8")),
            right: cast(a(), None),
        };
        let cases = [
            ("a as u8", cast(a(), Some("u8"))),
            ("a as u8 as _", cast(cast(a(), Some("u8")), None)),
            (
                "-a as u8",
                cast(Box::new(expr(Kind::Negative(a()))), Some("u8")),
            ),
            ("!a as _", cast(Box::new(expr(Kind::Not(a()))), None)),
            (
                "-(a as u8)",
                Box::new(expr(Kind::Negative(cast(a(), Some("u8"))))),
            ),
            ("a as u8 * a as _", Box::new(expr(product))),
        ];
        for (text, expected) in cases {
            let functions = parse(0, &format!("fn f() -> i8 {{ {text} }}"))
                .unwrap()
                .items
                .functions;
            assert_eq!(functions[0].item.body.value, Some(expected), "{text}");
        }
    }

    #[test]
    fn when_parse_with_operator_after_block_in_let_then_returns_block_as_operand() {
        let one = || {
            let kind = Kind::Integer {
                magnitude: 1,
                suffix: None,
            };
            Box::new(Expr { line: 1, kind })
        };
        let left = Kind::Block(Block {
            constants: Vec::new(),
            uses: vec![],
            statements: vec![],
            value: Some(one()),
        });
        let difference = Expr {
            line: 1,
            kind: Kind::Arithmetic {
                operator: Arithmetic::Subtract,
                left: Box::new(Expr {
                    line: 1,
                    kind: left,
                }),
                right: one(),
            },
        };
        let file = parse(0, "fn f() -> i8 { let a = { 1 } - 1; a }").unwrap();
        let found = &file.items.functions[0].item.body.statements[0];
        let is_expected = matches!(found, Statement::Let(Let { init: Some(init), .. }) if init.value == difference);
        assert!(is_expected, "{found:?}");
    }

    #[test]
    fn when_parse_with_operator_after_block_in_parentheses_then_returns_block_as_operand() {
        let one = || {
            let kind = Kind::Integer {
                magnitude: 1,
                suffix: None,
            };
            Box::new(Expr { line: 1, kind })
        };
        let left = Kind::Block(Block {
            constants: Vec::new(),
            uses: vec![],
            statements: vec![],
            value: Some(one()),
        });
        let difference = Expr {
            line: 1,
            kind: Kind::Arithmetic {
                operator: Arithmetic::Subtract,
                left: Box::new(Expr {
                    line: 1,
                    kind: left,
                }),
                right: one(),
            },
        };
        let functions = parse(0, "fn f() -> i8 { ({ 1 } - 1) }")
            .unwrap()
            .items
            .functions;
        assert_eq!(functions[0].item.body.value, Some(Box::new(difference)));
    }

    #[test]
    fn when_parse_with_use_then_returns_its_path_with_its_line() {
        let cases = [
            ("use a;", &[][..], "a", 1),
            (
                "\nuse std::collections::HashMap;",
                &["std", "collections"],
                "HashMap",
                2,
            ),
            ("pub use a::b;", &["a"], "b", 1),
            ("use crate::b;", &["crate"], "b", 1),
            ("use super::super::b;", &["super", "super"], "b", 1),
        ];
        for (source, qualifier, name, line) in cases {
            let expected = Use {
                path: QualifiedName {
                    line,
                    qualifier: qualifier.iter().map(|module| module.to_string()).collect(),
                    name: name.to_string(),
                },
                imported: Imported::Named(name.to_string()),
            };
            let file = parse(0, &format!("{source} struct S {{}}")).unwrap();
            assert_eq!(file.items.uses[0].item, expected, "{source}");
        }
    }

    #[test]
    fn when_parse_with_each_form_of_use_then_returns_what_it_imports() {
        let named = |name: &str| Imported::Named(name.to_string());
        let cases = [
            ("a::*", vec![("a::*", Imported::Everything)]),
            ("a as b", vec![("a", named("b"))]),
            ("a::b as _", vec![("a::b", Imported::Nothing)]),
            ("a::{}", vec![]),
            ("{}", vec![]),
            ("{a, b as c}", vec![("a", named("a")), ("b", named("c"))]),
            ("::a", vec![("::a", named("a"))]),
            (
                "::{a::b, c::*}",
                vec![("::a::b", named("b")), ("::c::*", Imported::Everything)],
            ),
            ("a::{self}", vec![("a::self", named("a"))]),
            ("crate::{self as b}", vec![("crate::self", named("b"))]),
            (
                "a::{b::{c, self}, d as e, *,}",
                vec![
                    ("a::b::c", named("c")),
                    ("a::b::self", named("b")),
                    ("a::d", named("e")),
                    ("a::*", Imported::Everything),
                ],
            ),
        ];
        for (written, expected) in cases {
            let uses = parse(0, &format!("use {written};")).unwrap().items.uses;
            let uses = uses.into_iter().map(|used| used.item);
            let uses: Vec<_> = uses.map(|used| (used.to_string(), used.imported)).collect();
            let expected = expected.into_iter();
            let expected: Vec<_> = expected
                .map(|(path, imported)| (path.to_string(), imported))
                .collect();
            assert_eq!(uses, expected, "{written}");
        }
    }

    #[test]
    fn when_parse_with_use_on_many_lines_then_returns_the_line_of_each_last_name() {
        let uses = parse(0, "use a::{\nb,\nc::d,\n*};").unwrap().items.uses;
        let lines = uses.iter().map(|used| used.item.path.line);
        assert_eq!(lines.collect::<Vec<_>>(), [2, 3, 4]);
    }

    #[test]
    fn when_parse_with_uses_in_a_block_then_returns_them_beside_its_statements() {
        let source = "fn f() { a; use b::c; { use d; } use {e as g, h::*}; i }";
        let file = parse(0, source).unwrap();
        let body = &file.items.functions[0].item.body;
        let uses: Vec<String> = body.uses.iter().map(Use::to_string).collect();
        assert_eq!(uses, ["b::c", "e", "h::*"]);
        let expected = parse(0, "fn f() { a; { use d; } i }").unwrap();
        let expected = &expected.items.functions[0].item.body;
        assert_eq!(body.statements, expected.statements);
        assert_eq!(body.value, expected.value);
    }

    #[test]
    fn when_parse_with_slice_then_returns_the_type_of_its_elements() {
        let byte = || {
            let name = QualifiedName {
                line: 2,
                qualifier: vec![],
                name: "u8".to_string(),
            };
            let arguments = vec![];
            Box::new(Type::Value(Box::new(NamedType { name, arguments })))
        };
        let slice = |line, element| Type::Slice { line, element };
        let mutable = |line, element| Type::MutableReferenceToSlice { line, element };
        let cases = [
            ("&[\nu8]", slice(1, byte())),
            ("&'a [\nu8]", slice(1, byte())),
            ("&[&[\nu8]]", slice(1, Box::new(slice(1, byte())))),
            ("&mut [\nu8]", mutable(1, byte())),
            ("&'a mut [&[\nu8]]", mutable(1, Box::new(slice(1, byte())))),
        ];
        for (written, expected) in cases {
            let file = parse(0, &format!("fn f() -> {written} {{ a }}")).unwrap();
            assert_eq!(
                file.items.functions[0].item.signature.result,
                Some(expected),
                "{written}"
            );
        }
    }

    #[test]
    fn when_parse_with_type_after_a_path_then_returns_all_of_it_as_the_name() {
        let cases = [
            ("a::T", &["a"][..], "T"),
            (
                "std::collections::HashMap",
                &["std", "collections"],
                "HashMap",
            ),
            ("::a::T", &["", "a"], "T"),
        ];
        for (text, qualifier, name) in cases {
            let file = parse(0, &format!("fn f() -> {text} {{ a }}")).unwrap();
            let name = QualifiedName {
                line: 1,
                qualifier: qualifier.iter().map(|module| module.to_string()).collect(),
                name: name.to_string(),
            };
            let arguments = vec![];
            let expected = Type::Value(Box::new(NamedType { name, arguments }));
            assert_eq!(
                file.items.functions[0].item.signature.result,
                Some(expected),
                "{text}"
            );
        }
    }

    #[test]
    fn when_parse_with_impl_parameter_then_returns_its_bounds() {
        let bounds = |names: &[(&[&str], &str)]| -> Vec<Bound> {
            let bounds = names.iter().map(|(qualifier, name)| Bound {
                name: QualifiedName {
                    line: 1,
                    qualifier: qualifier.iter().map(|module| module.to_string()).collect(),
                    name: name.to_string(),
                },
                arguments: BoundArguments::Listed(vec![]),
            });
            bounds.collect()
        };
        let cases = [
            (
                "a: impl A + 'static + B",
                ParameterType::Implementor(bounds(&[(&[], "A"), (&[], "B")])),
            ),
            (
                "mut a: impl b::A",
                ParameterType::Implementor(bounds(&[(&["b"], "A")])),
            ),
            (
                "a: &impl A",
                ParameterType::ReferenceToImplementor(bounds(&[(&[], "A")])),
            ),
            (
                "a: &'a impl A",
                ParameterType::ReferenceToImplementor(bounds(&[(&[], "A")])),
            ),
        ];
        for (parameter, expected) in cases {
            let file = parse(0, &format!("fn f({parameter}) {{}}")).unwrap();
            let parameters = &file.items.functions[0].item.signature.parameters;
            assert_eq!(parameters[0].ty, expected, "{parameter}");
        }
    }

    #[test]
    fn when_parse_with_type_arguments_in_expression_then_returns_them_with_their_name() {
        let name = |text: &str| Name {
            line: 1,
            text: text.to_string(),
        };
        let types = |types: &[&str]| -> Vec<Type> {
            let types = types.iter().map(|ty| {
                Type::Value(Box::new(NamedType {
                    name: (name(ty), vec![]).into(),
                    arguments: vec![],
                }))
            });
            types.collect()
        };
        let segment = |text: &str, arguments: &[&str]| Segment {
            name: name(text),
            arguments: types(arguments),
        };
        let path = |of, last, fields| {
            let path = Path { of, last };
            Kind::Path { path, fields }
        };
        let of_module = PathOwner::Named(NamedType {
            name: (name("a"), vec![name("S")]).into(),
            arguments: types(&["u8"]),
        });
        let of = PathOwner::Named(NamedType {
            name: (name("S"), vec![]).into(),
            arguments: vec![],
        });
        let cases = [
            (
                "f::<u8, T>()",
                path(None, segment("f", &["u8", "T"]), Fields::Tuple(vec![])),
            ),
            ("f::<u8>", path(None, segment("f", &["u8"]), Fields::Unit)),
            (
                "S::<u8> {}",
                path(None, segment("S", &["u8"]), Fields::Named(vec![])),
            ),
            (
                "a::S::<u8>::f()",
                path(Some(of_module), segment("f", &[]), Fields::Tuple(vec![])),
            ),
            (
                "S::f::<u8>()",
                path(Some(of), segment("f", &["u8"]), Fields::Tuple(vec![])),
            ),
            (
                "a.f::<u8>()",
                Kind::Method {
                    receiver: Box::new(Expr {
                        line: 1,
                        kind: Kind::Local("a".to_string()),
                    }),
                    method: segment("f", &["u8"]),
                    arguments: vec![],
                },
            ),
        ];
        for (written, expected) in cases {
            let file = parse(0, &format!("fn f() {{ {written} }}")).unwrap();
            let value = file.items.functions[0].item.body.value.as_ref().unwrap();
            assert_eq!(value.kind, expected, "{written}");
        }
    }

    #[test]
    fn when_parse_with_long_path_then_returns_all_but_the_last_name_as_its_definition() {
        let name = |text: &str| Name {
            line: 1,
            text: text.to_string(),
        };
        let cases = [
            ("a::b", (name("a"), vec![]), "b"),
            ("a::b::c::d", (name("a"), vec![name("b"), name("c")]), "d"),
            ("crate::b", (name("crate"), vec![]), "b"),
            ("super::super::b", (name("super"), vec![name("super")]), "b"),
        ];
        for (written, of, last) in cases {
            let file = parse(0, &format!("fn f() {{ {written}() }}")).unwrap();
            let of = NamedType {
                name: of.into(),
                arguments: vec![],
            };
            let path = Path {
                of: Some(PathOwner::Named(of)),
                last: name(last).into(),
            };
            let fields = Fields::Tuple(vec![]);
            let kind = Kind::Path { path, fields };
            let expected = Some(Box::new(Expr { line: 1, kind }));
            assert_eq!(
                file.items.functions[0].item.body.value, expected,
                "{written}"
            );
        }
    }

    #[test]
    fn when_parse_with_vec_then_returns_its_elements() {
        let value = |text: &str| Expr {
            line: 1,
            kind: Kind::Local(text.to_string()),
        };
        let repeated = || Elements::Repeated {
            value: Box::new(value("a")),
            count: Box::new(value("b")),
        };
        let cases = [
            ("vec![]", Elements::Listed(vec![])),
            ("vec![a]", Elements::Listed(vec![value("a")])),
            ("vec![a,]", Elements::Listed(vec![value("a")])),
            (
                "vec![a, b, c]",
                Elements::Listed(vec![value("a"), value("b"), value("c")]),
            ),
            ("vec![a; b]", repeated()),
            ("vec!(a; b)", repeated()),
            ("vec! { a; b }", repeated()),
        ];
        for (written, elements) in cases {
            let file = parse(0, &format!("fn f() {{ {written} }}")).unwrap();
            let kind = Kind::Macro(Macro::Vec(elements));
            let expected = Some(Box::new(Expr { line: 1, kind }));
            assert_eq!(
                file.items.functions[0].item.body.value, expected,
                "{written}"
            );
        }
    }

    #[test]
    fn when_parse_with_print_without_message_then_returns_an_empty_one() {
        let file = parse(0, "fn f() { println!() }").unwrap();
        let kind = Kind::Macro(Macro::Print {
            stream: Stream::Output,
            ending: Ending::Line,
            message: Message::default(),
        });
        let expected = Some(Box::new(Expr { line: 1, kind }));
        assert_eq!(file.items.functions[0].item.body.value, expected);
    }

    #[test]
    fn when_parse_with_panic_without_message_then_returns_the_text_of_rust() {
        let file = parse(0, "fn f() { panic!() }").unwrap();
        let kind = Kind::Macro(Macro::Panic(Message {
            pieces: vec![Piece::Text("explicit panic".to_string())],
            arguments: vec![],
        }));
        let expected = Some(Box::new(Expr { line: 1, kind }));
        assert_eq!(file.items.functions[0].item.body.value, expected);
    }

    #[test]
    fn when_parse_with_arguments_of_a_message_then_returns_the_names_before_equals_signs() {
        let value = |text: &str| Expr {
            line: 1,
            kind: Kind::Local(text.to_string()),
        };
        let file = parse(0, "fn f() { format!(\"\", a, b = c, *d = e,) }").unwrap();
        let assigned = Expr {
            line: 1,
            kind: Kind::Assign {
                place: Box::new(Expr {
                    line: 1,
                    kind: Kind::Dereference(Box::new(value("d"))),
                }),
                value: Box::new(value("e")),
            },
        };
        let arguments = [
            (None, value("a")),
            (Some("b".to_string()), value("c")),
            (None, assigned),
        ];
        let arguments = arguments.map(|(name, value)| Argument { name, value });
        let kind = Kind::Macro(Macro::Format(Message {
            pieces: vec![],
            arguments: arguments.into(),
        }));
        let expected = Some(Box::new(Expr { line: 1, kind }));
        assert_eq!(file.items.functions[0].item.body.value, expected);
    }

    #[test]
    fn when_parse_with_other_macro_then_returns_its_name_whatever_is_inside() {
        let cases = [
            ("a!(b)", "a"),
            ("a!(b => c, _ | d)", "a"),
            ("a::b![{ ; }]", "a::b"),
            ("a! { b => c }", "a"),
        ];
        for (written, name) in cases {
            let file = parse(0, &format!("fn f() {{ {written} }}")).unwrap();
            let kind = Kind::Macro(Macro::Other(name.to_string()));
            let expected = Some(Box::new(Expr { line: 1, kind }));
            assert_eq!(
                file.items.functions[0].item.body.value, expected,
                "{written}"
            );
        }
    }

    #[test]
    fn when_parse_with_index_then_returns_it_with_the_value_before_it() {
        let value = |text: &str| {
            let kind = Kind::Local(text.to_string());
            Box::new(Expr { line: 1, kind })
        };
        let index = |receiver, index| Kind::Index { receiver, index };
        let boxed = |kind| Box::new(Expr { line: 1, kind });
        let field = |receiver| Kind::Field {
            receiver,
            field: Name {
                line: 1,
                text: "c".to_string(),
            },
        };
        let cases = [
            ("a[b]", index(value("a"), value("b"))),
            (
                "a[b][c]",
                index(boxed(index(value("a"), value("b"))), value("c")),
            ),
            ("a.c[b]", index(boxed(field(value("a"))), value("b"))),
            ("a[b].c", field(boxed(index(value("a"), value("b"))))),
            (
                "a[b[c]]",
                index(value("a"), boxed(index(value("b"), value("c")))),
            ),
        ];
        for (written, kind) in cases {
            let file = parse(0, &format!("fn f() {{ {written} }}")).unwrap();
            let expected = Some(boxed(kind));
            assert_eq!(
                file.items.functions[0].item.body.value, expected,
                "{written}"
            );
        }
    }

    #[test]
    fn when_parse_with_range_as_index_then_returns_the_part_it_names() {
        let boxed = |kind| Box::new(Expr { line: 1, kind });
        let value = |text: &str| boxed(Kind::Local(text.to_string()));
        let to = |start, limit, end| Extent::Within(Range::To { start, limit, end });
        let cases = [
            ("a[..]", Extent::Whole),
            ("a[b..]", Extent::Within(Range::From(value("b")))),
            ("a[..c]", to(None, Limit::Excluded, value("c"))),
            ("a[..=c]", to(None, Limit::Included, value("c"))),
            ("a[b..c]", to(Some(value("b")), Limit::Excluded, value("c"))),
            (
                "a[b..=c]",
                to(Some(value("b")), Limit::Included, value("c")),
            ),
        ];
        for (written, extent) in cases {
            let file = parse(0, &format!("fn f() {{ {written} }}")).unwrap();
            let receiver = value("a");
            let expected = Some(boxed(Kind::Part { receiver, extent }));
            assert_eq!(
                file.items.functions[0].item.body.value, expected,
                "{written}"
            );
        }
    }

    #[test]
    fn when_parse_with_operators_in_ends_of_a_range_then_returns_them_as_in_parentheses() {
        let cases = [
            ("a[b + 1..b - 1]", "a[(b + 1)..(b - 1)]"),
            ("a[..n as usize]", "a[..(n as usize)]"),
            ("a[b as usize..]", "a[(b as usize)..]"),
            ("a[f(x)..=g(y)]", "a[(f(x))..=(g(y))]"),
            ("a[b.0..c.1]", "a[(b.0)..(c.1)]"),
            ("a[-b..*c]", "a[(-b)..(*c)]"),
            ("a[b || c..d || e]", "a[(b || c)..(d || e)]"),
            ("a[..if b { c } else { d }]", "a[..(if b { c } else { d })]"),
            ("a[..D { b }.b]", "a[..(D { b }.b)]"),
            ("&a[b..][..c].d", "&(((a[b..])[..c]).d)"),
        ];
        for (written, grouped) in cases {
            let [written, grouped] =
                [written, grouped].map(|text| parse(0, &format!("fn f() {{ {text} }}")).unwrap());
            assert_eq!(written, grouped);
        }
    }

    #[test]
    fn when_parse_with_wrong_end_of_a_range_as_index_then_returns_error_with_its_line() {
        let cases = [
            ("a[..=]", "]", "an expression"),
            ("a[b..=]", "]", "an expression"),
            ("a[b..c..d]", "..", "]"),
            ("a[b..c", "}", "]"),
            ("a[b..,]", ",", "]"),
        ];
        for (written, found, expected) in cases {
            let found = found.to_string();
            let reason = Reason::Syntax { found, expected };
            let error = Error { line: 2, reason };
            let source = format!("fn f() {{\n{written} }}");
            assert_eq!(parse(0, &source), Err(error), "{written}");
        }
    }

    #[test]
    fn when_parse_with_for_over_items_then_returns_the_alternatives_of_its_pattern() {
        let pattern = |form| Pattern { line: 1, form };
        let form = |text: &str| PatternForm::Binding(text.to_string());
        let only = |form| {
            let first = pattern(form);
            let more = vec![];
            Box::new(AtLeastOne { first, more })
        };
        let either = || {
            let first = pattern(form("a"));
            let more = vec![pattern(form("b"))];
            Box::new(AtLeastOne { first, more })
        };
        let reference = || PatternForm::Reference(Box::new(pattern(form("a"))));
        let cases = [
            ("a", only(form("a"))),
            ("_", only(PatternForm::Wildcard)),
            ("&a", only(reference())),
            ("a | b", either()),
        ];
        for (written, pattern) in cases {
            let file = parse(0, &format!("fn f() {{ for {written} in c {{}} }}")).unwrap();
            let kind = Kind::Local("c".to_string());
            let over = Box::new(Expr { line: 1, kind });
            let form = LoopForm::For { pattern, over };
            let body = Block {
                constants: Vec::new(),
                uses: vec![],
                statements: vec![],
                value: None,
            };
            let label = None;
            let kind = Kind::Loop { label, form, body };
            let expected = Some(Box::new(Expr { line: 1, kind }));
            assert_eq!(
                file.items.functions[0].item.body.value, expected,
                "{written}"
            );
        }
    }

    #[test]
    fn when_parse_with_first_parameter_of_a_method_then_returns_its_pattern_with_its_line() {
        let pattern = |form| Pattern { line: 2, form };
        let binding = |name: &str| PatternForm::Binding(name.to_string());
        let changing = |inside| PatternForm::Captured {
            capture: Capture::Value,
            name: "a".to_string(),
            inside: Box::new(pattern(inside)),
        };
        let reference = |inside| PatternForm::Reference(Box::new(pattern(inside)));
        let cases = [
            ("a", binding("a")),
            ("_", PatternForm::Wildcard),
            ("mut a", changing(PatternForm::Wildcard)),
            ("mut a @ b", changing(binding("b"))),
            ("&a", reference(binding("a"))),
            ("&mut a", {
                PatternForm::MutableReference(Box::new(pattern(binding("a"))))
            }),
        ];
        for (written, form) in cases {
            let source = format!("impl S {{ fn f(\n{written}: u8) {{}} }}");
            let found = parse(0, &source).unwrap().items.implementations;
            let parameters = &found[0].functions[0].item.signature.parameters;
            assert_eq!(parameters[0].pattern, pattern(form), "{written}");
        }
    }

    #[test]
    fn when_parse_with_let_then_returns_its_pattern() {
        let pattern = |form| Pattern { line: 1, form };
        let changing = PatternForm::Captured {
            capture: Capture::Value,
            name: "a".to_string(),
            inside: Box::new(pattern(PatternForm::Wildcard)),
        };
        let inside = Box::new(pattern(PatternForm::Binding("a".to_string())));
        let cases = [
            ("_", PatternForm::Wildcard),
            ("mut a", changing),
            ("&a", PatternForm::Reference(inside)),
        ];
        for (written, form) in cases {
            let source = format!("fn f() {{ let {written} = 1; }}");
            let functions = parse(0, &source).unwrap().items.functions;
            let statement = &functions[0].item.body.statements[0];
            let expected = pattern(form);
            let is_expected =
                matches!(statement, Statement::Let(found) if *found.pattern == expected);
            assert!(is_expected, "{written}: {statement:?}");
        }
    }

    #[test]
    fn when_parse_with_name_after_keyword_in_struct_pattern_then_returns_its_field() {
        let cases = [("mut a", Capture::Value), ("ref a", Capture::Reference)];
        for (written, capture) in cases {
            let source = format!("fn f() {{ let S {{ {written} }} = b; }}");
            let functions = parse(0, &source).unwrap().items.functions;
            let statement = &functions[0].item.body.statements[0];
            let line = 1;
            let form = PatternForm::Wildcard;
            let inside = Box::new(Pattern { line, form });
            let name = "a".to_string();
            let form = PatternForm::Captured {
                capture,
                name: name.clone(),
                inside,
            };
            let first = Pattern { line, form };
            let more = vec![];
            let field = Listed::Field((Name { line, text: name }, AtLeastOne { first, more }));
            let is_expected = matches!(
                statement,
                Statement::Let(Let { pattern, .. }) if matches!(
                    &pattern.form,
                    PatternForm::Path { fields: Fields::Named(found), .. } if found[..] == [field]
                )
            );
            assert!(is_expected, "{written}: {statement:?}");
        }
    }

    #[test]
    fn when_parse_with_let_in_a_condition_then_returns_each_part_of_it() {
        let local = |name: &str| Expr {
            line: 1,
            kind: Kind::Local(name.to_string()),
        };
        let binary = |operator, left, right| Expr {
            line: 1,
            kind: Kind::Binary {
                operator,
                left: Box::new(local(left)),
                right: Box::new(local(right)),
            },
        };
        let pattern = |name: &str| Pattern {
            line: 1,
            form: PatternForm::Binding(name.to_string()),
        };
        let matches = |names: [&str; 2], value| {
            let [first, second] = names.map(pattern);
            let alternatives = AtLeastOne {
                first,
                more: vec![second],
            };
            Condition::Matches(Box::new(Matched {
                alternatives,
                value,
            }))
        };
        let less = Operator::Ordering(Ordering::Less);
        let and = Operator::Logical(Logical::And);
        let or = Operator::Logical(Logical::Or);
        let cases = [
            ("a && b", vec![Condition::Holds(binary(and, "a", "b"))]),
            ("a || b", vec![Condition::Holds(binary(or, "a", "b"))]),
            ("let a | b = c", vec![matches(["a", "b"], local("c"))]),
            (
                "let a | b = c < d",
                vec![matches(["a", "b"], binary(less, "c", "d"))],
            ),
            (
                "a && let b | c = d && e && let f | g = h",
                vec![
                    Condition::Holds(local("a")),
                    matches(["b", "c"], local("d")),
                    Condition::Holds(local("e")),
                    matches(["f", "g"], local("h")),
                ],
            ),
            (
                "a && b && let c | d = e",
                vec![
                    Condition::Holds(binary(and, "a", "b")),
                    matches(["c", "d"], local("e")),
                ],
            ),
        ];
        for (written, expected) in cases {
            let file = parse(0, &format!("fn f() {{ if {written} {{}} }}")).unwrap();
            let value = file.items.functions[0].item.body.value.as_ref();
            let kind = &value.unwrap().kind;
            let is_expected =
                matches!(kind, Kind::If { conditions, .. } if conditions.iter().eq(&expected));
            assert!(is_expected, "{written}: {kind:?}");
        }
    }

    #[test]
    fn when_parse_with_or_before_a_block_then_returns_the_same_as_with_parentheses() {
        let cases = [
            ("if a || b && c {}", "if a || (b && c) {}"),
            ("for a in b || c {}", "for a in (b || c) {}"),
        ];
        for (written, grouped) in cases {
            let [written, grouped] =
                [written, grouped].map(|text| parse(0, &format!("fn f() {{ {text} }}")).unwrap());
            assert_eq!(written, grouped);
        }
    }

    #[test]
    fn when_parse_with_or_beside_let_in_a_condition_then_returns_error_with_its_line() {
        let cases = [
            ("if let a = b\n|| c {}", 2),
            ("while let a = b || c\n|| d {}", 1),
            ("if a && let b = c && d\n\n|| e {}", 3),
        ];
        for (written, line) in cases {
            let construct = "operator beside a condition with let";
            let name = "||".to_string();
            let reason = Reason::Meaning { construct, name };
            let source = format!("fn f() {{ {written} }}");
            assert_eq!(parse(0, &source), Err(Error { line, reason }), "{written}");
        }
    }

    #[test]
    fn when_parse_with_let_else_then_returns_the_block_apart_from_the_value() {
        let local = |name: &str| Expr {
            line: 1,
            kind: Kind::Local(name.to_string()),
        };
        let file = parse(0, "fn f() { let a = b else { c }; }").unwrap();
        let expected = Statement::Let(Let {
            pattern: Box::new(Pattern {
                line: 1,
                form: PatternForm::Binding("a".to_string()),
            }),
            ty: None,
            init: Some(Init {
                value: local("b"),
                otherwise: Some(Block {
                    constants: Vec::new(),
                    uses: vec![],
                    statements: vec![],
                    value: Some(Box::new(local("c"))),
                }),
            }),
        });
        assert_eq!(file.items.functions[0].item.body.statements, [expected]);
    }

    #[test]
    fn when_parse_with_matches_then_returns_its_pattern_with_its_guard() {
        let local = |name: &str| Expr {
            line: 1,
            kind: Kind::Local(name.to_string()),
        };
        let pattern = |name: &str| Pattern {
            line: 1,
            form: PatternForm::Binding(name.to_string()),
        };
        let cases = [
            ("matches!(a, b)", vec![], None),
            ("matches!(a, b,)", vec![], None),
            ("matches![a, b | c]", vec![pattern("c")], None),
            ("matches! { a, b if d }", vec![], Some(local("d"))),
            (
                "matches!(a, b | c if d,)",
                vec![pattern("c")],
                Some(local("d")),
            ),
        ];
        for (written, more, guard) in cases {
            let file = parse(0, &format!("fn f() {{ ({written}) }}")).unwrap();
            let first = pattern("b");
            let matched = Matched {
                alternatives: AtLeastOne { first, more },
                value: local("a"),
            };
            let kind = Kind::Macro(Macro::Matches {
                matched: Box::new(matched),
                guard: guard.map(Box::new),
            });
            let expected = Some(Box::new(Expr { line: 1, kind }));
            let found = &file.items.functions[0].item.body.value;
            assert_eq!(*found, expected, "{written}");
        }
    }

    #[test]
    fn when_parse_with_closure_then_returns_its_parts() {
        let ty = |text: &str| {
            Type::Value(Box::new(NamedType {
                name: QualifiedName {
                    line: 1,
                    qualifier: vec![],
                    name: text.to_string(),
                },
                arguments: vec![],
            }))
        };
        let local = |text: &str| Expr {
            line: 1,
            kind: Kind::Local(text.to_string()),
        };
        let block = |value: Expr| Expr {
            line: 1,
            kind: Kind::Block(Block {
                constants: Vec::new(),
                uses: vec![],
                statements: vec![],
                value: Some(Box::new(value)),
            }),
        };
        let parameter = |text: &str, ty| ClosureParameter {
            pattern: Pattern {
                line: 1,
                form: PatternForm::Binding(text.to_string()),
            },
            ty,
        };
        let sum = Expr {
            line: 1,
            kind: Kind::Arithmetic {
                operator: Arithmetic::Add,
                left: Box::new(local("a")),
                right: Box::new(local("b")),
            },
        };
        let cases = [
            ("|| a", Capturing::AsUsed, vec![], None, local("a")),
            ("move || a", Capturing::ByMove, vec![], None, local("a")),
            (
                "|a, b,| a + b",
                Capturing::AsUsed,
                vec![parameter("a", None), parameter("b", None)],
                None,
                sum,
            ),
            (
                "move |a: u8| -> T { a }",
                Capturing::ByMove,
                vec![parameter("a", Some(ty("u8")))],
                Some(ty("T")),
                block(local("a")),
            ),
            (
                "|a| { a }",
                Capturing::AsUsed,
                vec![parameter("a", None)],
                None,
                block(local("a")),
            ),
        ];
        for (written, capturing, parameters, result, body) in cases {
            let file = parse(0, &format!("fn f() {{ {written} }}")).unwrap();
            let expected = Kind::Closure(Closure {
                capturing,
                parameters,
                result,
                body: Box::new(body),
            });
            let value = file.items.functions[0].item.body.value.as_ref();
            assert_eq!(value.unwrap().kind, expected, "{written}");
        }
    }

    #[test]
    fn when_parse_with_call_of_a_value_then_returns_it_with_the_arguments() {
        let local = |text: &str| Expr {
            line: 1,
            kind: Kind::Local(text.to_string()),
        };
        let call = |callee, arguments| Expr {
            line: 1,
            kind: Kind::Call {
                callee: Box::new(callee),
                arguments,
            },
        };
        let field = Expr {
            line: 1,
            kind: Kind::Field {
                receiver: Box::new(local("a")),
                field: Name {
                    line: 1,
                    text: "b".to_string(),
                },
            },
        };
        let index = Expr {
            line: 1,
            kind: Kind::Index {
                receiver: Box::new(local("a")),
                index: Box::new(local("b")),
            },
        };
        let cases = [
            ("(a)()", call(local("a"), vec![])),
            ("(a.b)(a, b)", call(field, vec![local("a"), local("b")])),
            ("a[b](a)", call(index, vec![local("a")])),
            ("(a)()(b)", call(call(local("a"), vec![]), vec![local("b")])),
        ];
        for (written, expected) in cases {
            let file = parse(0, &format!("fn f() {{ {written} }}")).unwrap();
            let value = file.items.functions[0].item.body.value.as_deref();
            assert_eq!(value, Some(&expected), "{written}");
        }
    }

    #[test]
    fn when_parse_with_bound_of_a_function_then_returns_its_types() {
        let name = |text: &str| Name {
            line: 1,
            text: text.to_string(),
        };
        let ty = |text: &str| {
            Type::Value(Box::new(NamedType {
                name: (name(text), vec![]).into(),
                arguments: vec![],
            }))
        };
        let cases = [
            ("Fn()", "Fn", vec![], None),
            ("FnMut(u8, A,)", "FnMut", vec![ty("u8"), ty("A")], None),
            ("FnOnce(A) -> u8", "FnOnce", vec![ty("A")], Some(ty("u8"))),
        ];
        for (written, of, parameters, result) in cases {
            let file = parse(0, &format!("fn f<T: {written}>() {{}}")).unwrap();
            let signature = FunctionType { parameters, result };
            let expected = Bound {
                name: (name(of), vec![]).into(),
                arguments: BoundArguments::Function(signature),
            };
            let generics = &file.items.functions[0].item.signature.generics;
            assert_eq!(generics.parameters[0].bounds, [expected], "{written}");
        }
    }

    #[test]
    fn when_parse_with_static_that_can_change_then_returns_its_name_and_line() {
        for source in [
            "static\nmut A: u8 = 1;",
            "fn f() { static\nmut A: u8 = 1; }",
        ] {
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "static that can change",
                    name: "A".to_string(),
                },
            };
            assert_eq!(parse(0, source), Err(expected), "{source}");
        }
    }
}
