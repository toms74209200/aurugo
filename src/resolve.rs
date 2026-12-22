use std::collections::{HashMap, HashSet};

use crate::error::{Error, Reason};
use crate::names::ItemName;
use crate::primitive::{Integer, Operator, Sign, Type};
use crate::program::{Block, Expr, Function, Let, Local, LocalId, Program, Tail, Usage};
use crate::syntax::{self, Kind};

struct Signature {
    name: ItemName,
    parameters: Vec<Type>,
    result: Type,
}

pub(crate) fn resolve(source: &[syntax::Function]) -> Result<Program, Error> {
    let mut names = HashSet::new();
    let signatures = source
        .iter()
        .map(|function| {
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
            Ok(Signature {
                name,
                parameters: parameters
                    .map(|parameter| ty(&parameter.ty))
                    .collect::<Result<_, _>>()?,
                result: ty(&function.result)?,
            })
        })
        .collect::<Result<Vec<Signature>, Error>>()?;

    let rust_names = source.iter().map(|function| function.name.text.as_str());
    let callable = rust_names.zip(&signatures).collect();

    let functions = source
        .iter()
        .zip(&signatures)
        .map(|(source, signature)| function(&callable, signature, source))
        .collect::<Result<_, _>>()?;
    Ok(Program { functions })
}

fn ty(name: &syntax::Name) -> Result<Type, Error> {
    match name.text.as_str() {
        "bool" => Ok(Type::Bool),
        text => match integer(text) {
            Some(integer) => Ok(Type::Integer(integer)),
            None => Err(Error {
                line: name.line,
                reason: Reason::Meaning {
                    construct: "type",
                    name: text.to_string(),
                },
            }),
        },
    }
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

fn is_untyped_integer(source: &syntax::Expr) -> bool {
    match &source.kind {
        Kind::Integer { suffix, .. } => suffix.is_none(),
        Kind::Negative(operand) => is_untyped_integer(operand),
        _ => false,
    }
}

struct Scope<'a> {
    signatures: &'a HashMap<&'a str, &'a Signature>,
    locals: Vec<Local>,
    visible: Vec<LocalId>,
}

fn function(
    signatures: &HashMap<&str, &Signature>,
    signature: &Signature,
    source: &syntax::Function,
) -> Result<Function, Error> {
    let mut scope = Scope {
        signatures,
        locals: Vec::new(),
        visible: Vec::new(),
    };
    let parameters = source
        .parameters
        .iter()
        .zip(&signature.parameters)
        .map(|(parameter, ty)| scope.declare(&parameter.name, *ty))
        .collect();
    let body = scope.block(&source.body, signature.result)?;
    Ok(Function {
        name: signature.name.clone(),
        parameters,
        locals: scope.locals,
        result: signature.result,
        body,
    })
}

impl Scope<'_> {
    fn declare(&mut self, name: &syntax::Name, ty: Type) -> LocalId {
        let local = LocalId(self.locals.len());
        self.locals.push(Local {
            name: name.text.clone(),
            ty,
            usage: Usage::NeverRead,
        });
        self.visible.push(local);
        local
    }

    fn block(&mut self, source: &syntax::Block, result: Type) -> Result<Block, Error> {
        let outside = self.visible.len();
        let lets = source
            .lets
            .iter()
            .map(|binding| {
                let written = binding.ty.as_ref().map(ty).transpose()?;
                let (init, ty) = self.expr(&binding.init, written)?;
                let local = self.declare(&binding.name, ty);
                Ok(Let { local, init })
            })
            .collect::<Result<_, Error>>()?;
        let tail = match &source.tail {
            syntax::Tail::Value(value) => Tail::Value(self.expr(value, Some(result))?.0),
            syntax::Tail::If {
                condition,
                then,
                otherwise,
            } => Tail::If {
                condition: self.expr(condition, Some(Type::Bool))?.0,
                then: Box::new(self.block(then, result)?),
                otherwise: Box::new(self.block(otherwise, result)?),
            },
        };
        self.visible.truncate(outside);
        Ok(Block { lets, tail })
    }

    fn expr(
        &mut self,
        source: &syntax::Expr,
        expected: Option<Type>,
    ) -> Result<(Expr, Type), Error> {
        let line = source.line;
        let unsupported = |construct, name: &str| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        };
        match &source.kind {
            Kind::Bool(value) => Ok((Expr::Bool(*value), Type::Bool)),
            Kind::Integer { magnitude, suffix } => {
                let ty = match suffix {
                    None => expected,
                    Some(suffix) => match integer(suffix) {
                        Some(integer) => Some(Type::Integer(integer)),
                        None => return unsupported("type", suffix),
                    },
                };
                match ty {
                    Some(ty) => {
                        let (sign, magnitude) = (Sign::Positive, *magnitude);
                        Ok((Expr::Integer { sign, magnitude }, ty))
                    }
                    None => unsupported("type of the integer", &magnitude.to_string()),
                }
            }
            Kind::Local(name) => {
                let mut visible = self.visible.iter().rev();
                let Some(id) = visible.find(|id| &self.locals[id.0].name == name) else {
                    return unsupported("name", name);
                };
                let local = &mut self.locals[id.0];
                local.usage = Usage::Read;
                Ok((Expr::Local(*id), local.ty))
            }
            Kind::Not(operand) => match self.expr(operand, expected)? {
                (operand, Type::Bool) => Ok((Expr::Not(Box::new(operand)), Type::Bool)),
                (_, Type::Integer(_)) => unsupported("operator on an integer", "!"),
            },
            Kind::Negative(operand) => match self.expr(operand, expected)? {
                (
                    Expr::Integer {
                        sign: Sign::Positive,
                        magnitude,
                    },
                    ty,
                ) => {
                    let sign = Sign::Negative;
                    Ok((Expr::Integer { sign, magnitude }, ty))
                }
                _ => unsupported("operator on a value", "-"),
            },
            Kind::Binary {
                operator,
                left,
                right,
            } => {
                let (left, right, operands) = if is_untyped_integer(left) {
                    let (right, ty) = self.expr(right, None)?;
                    (self.expr(left, Some(ty))?.0, right, ty)
                } else {
                    let (left, ty) = self.expr(left, None)?;
                    (left, self.expr(right, Some(ty))?.0, ty)
                };
                if let (Operator::Ordering(_), Type::Bool) = (operator, operands) {
                    return unsupported("ordering of", "bool");
                }
                let binary = Expr::Binary {
                    operator: *operator,
                    left: Box::new(left),
                    right: Box::new(right),
                };
                Ok((binary, Type::Bool))
            }
            Kind::Call {
                function,
                arguments,
            } => {
                let Some(signature) = self.signatures.get(function.as_str()) else {
                    return unsupported("function", function);
                };
                let arguments = arguments
                    .iter()
                    .zip(&signature.parameters)
                    .map(|(argument, ty)| Ok(self.expr(argument, Some(*ty))?.0))
                    .collect::<Result<_, Error>>()?;
                let function = signature.name.clone();
                let call = Expr::Call {
                    function,
                    arguments,
                };
                Ok((call, signature.result))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;
    use crate::primitive::{Equality, Logical, Ordering};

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
                body: Block {
                    lets: Vec::new(),
                    tail: Tail::Value(Expr::Local(LocalId(0))),
                },
            };
            let program = resolve(&parse(&source).unwrap());
            assert_eq!(
                program,
                Ok(Program {
                    functions: vec![expected]
                })
            );
        }
    }

    #[test]
    fn when_resolve_with_each_operator_then_returns_typed_operands() {
        let cases = [
            ("true && false", Operator::Logical(Logical::And)),
            ("true || false", Operator::Logical(Logical::Or)),
            ("true == false", Operator::Equality(Equality::Equal)),
            ("true != false", Operator::Equality(Equality::NotEqual)),
        ];
        for (body, operator) in cases {
            let source = format!("fn f() -> bool {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let expected = Tail::Value(Expr::Binary {
                operator,
                left: Box::new(Expr::Bool(true)),
                right: Box::new(Expr::Bool(false)),
            });
            assert_eq!(program.functions[0].body.tail, expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_integer_literals_then_returns_sign_with_magnitude() {
        let (positive, negative) = (Sign::Positive, Sign::Negative);
        let cases = [
            ("1u8 < 2", Ordering::Less, (positive, 1), (positive, 2)),
            (
                "1 <= 2u8",
                Ordering::LessEqual,
                (positive, 1),
                (positive, 2),
            ),
            (
                "(-1) > 2i8",
                Ordering::Greater,
                (negative, 1),
                (positive, 2),
            ),
            (
                "0x10u8 >= 1_0",
                Ordering::GreaterEqual,
                (positive, 16),
                (positive, 10),
            ),
        ];
        for (body, ordering, left, right) in cases {
            let source = format!("fn f() -> bool {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let [left, right] =
                [left, right].map(|(sign, magnitude)| Box::new(Expr::Integer { sign, magnitude }));
            let expected = Tail::Value(Expr::Binary {
                operator: Operator::Ordering(ordering),
                left,
                right,
            });
            assert_eq!(program.functions[0].body.tail, expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_call_then_returns_go_name_with_typed_arguments() {
        let source = "fn is_low(a: u8, b: bool) -> bool { !is_low(1, b) }";
        let functions = resolve(&parse(source).unwrap()).unwrap().functions;
        let one = Expr::Integer {
            sign: Sign::Positive,
            magnitude: 1,
        };
        let call = Expr::Call {
            function: ItemName::from("is_low"),
            arguments: vec![one, Expr::Local(LocalId(1))],
        };
        let expected = Tail::Value(Expr::Not(Box::new(call)));
        assert_eq!(functions[0].body.tail, expected);
    }

    #[test]
    fn when_resolve_with_shadowed_local_then_returns_innermost() {
        let source =
            "fn f(a: u8, b: bool) -> u8 { let a: u8 = a; if b { let a: u8 = 1; a } else { a } }";
        let functions = resolve(&parse(source).unwrap()).unwrap().functions;
        let body = &functions[0].body;
        let one = Expr::Integer {
            sign: Sign::Positive,
            magnitude: 1,
        };
        let expected = Block {
            lets: vec![Let {
                local: LocalId(2),
                init: Expr::Local(LocalId(0)),
            }],
            tail: Tail::If {
                condition: Expr::Local(LocalId(1)),
                then: Box::new(Block {
                    lets: vec![Let {
                        local: LocalId(3),
                        init: one,
                    }],
                    tail: Tail::Value(Expr::Local(LocalId(3))),
                }),
                otherwise: Box::new(Block {
                    lets: vec![],
                    tail: Tail::Value(Expr::Local(LocalId(2))),
                }),
            },
        };
        assert_eq!(body, &expected);
    }

    #[test]
    fn when_resolve_with_locals_then_returns_whether_each_is_read() {
        let source = "fn f(a: u8, b: u8) -> bool { let c = a; let d = c; let c = d; true }";
        let functions = resolve(&parse(source).unwrap()).unwrap().functions;
        let locals = functions[0].locals.iter();
        let usages: Vec<_> = locals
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
    fn when_resolve_with_unsupported_meaning_then_returns_construct() {
        let cases = [
            (
                "fn a_b() -> bool { true } fn aB() -> bool { true }",
                "second function named in Go",
                "AB",
            ),
            ("fn f(a: f64) -> bool { true }", "type", "f64"),
            ("fn f() -> f64 { a }", "type", "f64"),
            ("fn f() -> bool { let a: char = b; true }", "type", "char"),
            (
                "fn f() -> bool { let a = 1; true }",
                "type of the integer",
                "1",
            ),
            ("fn f() -> bool { 1 < 2 }", "type of the integer", "2"),
            ("fn f() -> bool { 1u128 == 2 }", "type", "u128"),
            ("fn f() -> bool { b }", "name", "b"),
            ("fn f(a: u8) -> u8 { !a }", "operator on an integer", "!"),
            ("fn f(a: i8) -> i8 { -a }", "operator on a value", "-"),
            ("fn f() -> i8 { -(-1) }", "operator on a value", "-"),
            ("fn f() -> bool { !b }", "name", "b"),
            ("fn f() -> i8 { -b }", "name", "b"),
            ("fn f() -> bool { true < false }", "ordering of", "bool"),
            ("fn f() -> bool { b && true }", "name", "b"),
            ("fn f() -> bool { true && b }", "name", "b"),
            ("fn f() -> bool { 1 < b }", "name", "b"),
            ("fn f() -> bool { g() }", "function", "g"),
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
                "fn f() -> bool { if true { true } else if b { true } else { true } }",
                "name",
                "b",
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
}
