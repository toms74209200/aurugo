use std::collections::{HashMap, HashSet};

use crate::error::{Error, Reason};
use crate::names::ItemName;
use crate::primitive::{Integer, Operator, Sign, Type};
use crate::program::{Block, Depth, Expr, Function, Let, Local, Program, Tail};
use crate::syntax::{self, Kind, Name};

struct Signature {
    name: ItemName,
    params: Vec<Local>,
    result: Type,
}

struct Scope<'a> {
    signatures: &'a HashMap<&'a str, &'a Signature>,
    locals: Vec<Local>,
}

fn unsupported(construct: &'static str, line: usize, name: &str) -> Error {
    let name = name.to_string();
    Error {
        line,
        reason: Reason::Meaning { construct, name },
    }
}

pub(crate) fn resolve(source: &[syntax::Function]) -> Result<Program, Error> {
    let mut names = HashSet::new();
    let signatures = source
        .iter()
        .map(|function| {
            let name = ItemName::from(function.name.text.as_str());
            if !names.insert(name.clone()) {
                let line = function.name.line;
                let construct = "second function named in Go";
                return Err(unsupported(construct, line, &name.to_string()));
            }
            let params = function
                .parameters
                .iter()
                .map(|param| {
                    let name = param.name.text.clone();
                    let ty = written_type(&param.ty)?;
                    Ok(Local { name, ty })
                })
                .collect::<Result<_, Error>>()?;
            let result = written_type(&function.result)?;
            Ok(Signature {
                name,
                params,
                result,
            })
        })
        .collect::<Result<Vec<Signature>, Error>>()?;

    let rust_names = source.iter().map(|function| function.name.text.as_str());
    let callable = rust_names.zip(&signatures).collect();

    let functions = source
        .iter()
        .zip(&signatures)
        .map(|(function, signature)| {
            let scope = Scope {
                signatures: &callable,
                locals: signature.params.clone(),
            };
            Ok(Function {
                name: signature.name.clone(),
                params: signature.params.clone(),
                result: signature.result,
                body: scope.block(&function.body, signature.result)?,
            })
        })
        .collect::<Result<_, Error>>()?;
    Ok(Program { functions })
}

fn written_type(name: &Name) -> Result<Type, Error> {
    match name.text.as_str() {
        "bool" => Ok(Type::Bool),
        other => integer(other)
            .map(Type::Integer)
            .ok_or_else(|| unsupported("type", name.line, other)),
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

impl Scope<'_> {
    fn block(&self, source: &syntax::Block, expected: Type) -> Result<Block, Error> {
        let start = Scope {
            signatures: self.signatures,
            locals: self.locals.clone(),
        };
        let (scope, lets) = source.lets.iter().try_fold(
            (start, Vec::new()),
            |(scope, lets), binding| -> Result<_, Error> {
                let written = binding.ty.as_ref().map(written_type).transpose()?;
                let (init, ty) = scope.expr(&binding.init, written)?;
                let name = binding.name.text.clone();
                let local = Local { name, ty };
                let inner = Scope {
                    signatures: scope.signatures,
                    locals: [scope.locals, vec![local.clone()]].concat(),
                };
                let lets = lets.into_iter().chain([Let { local, init }]).collect();
                Ok((inner, lets))
            },
        )?;
        let tail = match &source.tail {
            syntax::Tail::Value(value) => Tail::Value(scope.expr(value, Some(expected))?.0),
            syntax::Tail::If {
                condition,
                then,
                otherwise,
            } => {
                let (condition, _) = scope.expr(condition, Some(Type::Bool))?;
                let then = Box::new(scope.block(then, expected)?);
                let otherwise = Box::new(scope.block(otherwise, expected)?);
                Tail::If {
                    condition,
                    then,
                    otherwise,
                }
            }
        };
        Ok(Block { lets, tail })
    }

    fn expr(&self, source: &syntax::Expr, expected: Option<Type>) -> Result<(Expr, Type), Error> {
        let line = source.line;
        match &source.kind {
            Kind::Bool(value) => Ok((Expr::Bool(*value), Type::Bool)),
            Kind::Integer { magnitude, suffix } => {
                let ty = match suffix {
                    None => expected,
                    Some(suffix) => match integer(suffix) {
                        Some(integer) => Some(Type::Integer(integer)),
                        None => return Err(unsupported("type", line, suffix)),
                    },
                };
                match ty {
                    Some(ty) => {
                        let (sign, magnitude) = (Sign::Positive, *magnitude);
                        Ok((Expr::Integer { sign, magnitude }, ty))
                    }
                    None => {
                        let digits = magnitude.to_string();
                        Err(unsupported("type of the integer", line, &digits))
                    }
                }
            }
            Kind::Local(name) => {
                let mut locals = self.locals.iter().enumerate();
                match locals.rfind(|(_, local)| &local.name == name) {
                    Some((depth, local)) => Ok((Expr::Local(Depth(depth)), local.ty)),
                    None => Err(unsupported("name", line, name)),
                }
            }
            Kind::Not(operand) => match self.expr(operand, expected)? {
                (operand, Type::Bool) => Ok((Expr::Not(Box::new(operand)), Type::Bool)),
                (_, Type::Integer(_)) => Err(unsupported("operator on an integer", line, "!")),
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
                _ => Err(unsupported("operator on a value", line, "-")),
            },
            Kind::Binary {
                operator,
                left,
                right,
            } => self.binary(*operator, left, right),
            Kind::Call {
                function,
                arguments,
            } => {
                let Some(signature) = self.signatures.get(function.as_str()) else {
                    return Err(unsupported("function", line, function));
                };
                let args = arguments
                    .iter()
                    .zip(&signature.params)
                    .map(|(arg, param)| Ok(self.expr(arg, Some(param.ty))?.0))
                    .collect::<Result<_, Error>>()?;
                let function = signature.name.clone();
                Ok((Expr::Call { function, args }, signature.result))
            }
        }
    }

    fn binary(
        &self,
        operator: Operator,
        left: &syntax::Expr,
        right: &syntax::Expr,
    ) -> Result<(Expr, Type), Error> {
        let line = left.line;
        let (left, right, operands) = if is_untyped_integer(left) {
            let (right, ty) = self.expr(right, None)?;
            (self.expr(left, Some(ty))?.0, right, ty)
        } else {
            let (left, ty) = self.expr(left, None)?;
            (left, self.expr(right, Some(ty))?.0, ty)
        };
        if let (Operator::Ordering(_), Type::Bool) = (operator, operands) {
            return Err(unsupported("ordering of", line, "bool"));
        }
        let (left, right) = (Box::new(left), Box::new(right));
        let binary = Expr::Binary {
            operator,
            left,
            right,
        };
        Ok((binary, Type::Bool))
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
                params: vec![Local {
                    name: "a".to_string(),
                    ty,
                }],
                result: ty,
                body: Block {
                    lets: Vec::new(),
                    tail: Tail::Value(Expr::Local(Depth(0))),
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
    fn when_resolve_with_shadowed_local_then_returns_innermost() {
        let source = parse("fn f(a: u8) -> u8 { let a: u8 = a; a }").unwrap();
        let body = &resolve(&source).unwrap().functions[0].body;
        assert_eq!(body.lets[0].init, Expr::Local(Depth(0)));
        assert_eq!(body.tail, Tail::Value(Expr::Local(Depth(1))));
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
