use std::collections::HashMap;

use crate::error::{Error, Reason};
use crate::primitive::{Operator, Sign, Type};
use crate::program::{Block, Expr, Function, Kind, Let, Local, LocalId, Tail, Usage};
use crate::resolve::unknowns::{Inferred, Literal, Mismatch, Unknowns, Unsolved};
use crate::resolve::{Signature, integer, ty};
use crate::syntax;

struct Inference<'a> {
    callable: &'a HashMap<&'a str, &'a Signature>,
    locals: Vec<Local<Inferred>>,
    visible: Vec<LocalId>,
    unknowns: Unknowns,
}

pub(crate) fn function(
    callable: &HashMap<&str, &Signature>,
    signature: &Signature,
    source: &syntax::Function,
) -> Result<Function, Error> {
    let locals: Vec<Local<Inferred>> = source
        .parameters
        .iter()
        .zip(&signature.parameters)
        .map(|(parameter, ty)| Local {
            name: parameter.name.text.clone(),
            ty: Inferred::Known(*ty),
            usage: Usage::NeverRead,
        })
        .collect();
    let parameters: Vec<LocalId> = (0..locals.len()).map(LocalId).collect();

    let mut inference = Inference {
        callable,
        locals,
        visible: parameters.clone(),
        unknowns: Unknowns::default(),
    };
    let body = inference.block(&source.body, Inferred::Known(signature.result))?;

    let solution = inference
        .unknowns
        .solve()
        .map_err(|Unsolved(literal)| Error {
            line: literal.line,
            reason: Reason::Meaning {
                construct: "type of the integer",
                name: literal.magnitude.to_string(),
            },
        })?;
    let locals = inference
        .locals
        .into_iter()
        .map(|Local { name, ty, usage }| Local {
            name,
            ty: solution.ty(ty),
            usage,
        })
        .collect();
    Ok(Function {
        name: signature.name.clone(),
        parameters,
        locals,
        result: signature.result,
        body: body.map(&|ty| solution.ty(ty)),
    })
}

impl Inference<'_> {
    fn block(
        &mut self,
        source: &syntax::Block,
        result: Inferred,
    ) -> Result<Block<Inferred>, Error> {
        let outside = self.visible.len();
        let lets = source
            .lets
            .iter()
            .map(|binding| {
                let init = match &binding.ty {
                    Some(name) => self.typed(&binding.init, Inferred::Known(ty(name)?))?,
                    None => self.expr(&binding.init)?,
                };
                let local = LocalId(self.locals.len());
                self.locals.push(Local {
                    name: binding.name.text.clone(),
                    ty: init.ty,
                    usage: Usage::NeverRead,
                });
                self.visible.push(local);
                Ok(Let { local, init })
            })
            .collect::<Result<_, Error>>()?;
        let tail = match &source.tail {
            syntax::Tail::Value(value) => Tail::Value(self.typed(value, result)?),
            syntax::Tail::If {
                condition,
                then,
                otherwise,
            } => Tail::If {
                condition: self.typed(condition, Inferred::Known(Type::Bool))?,
                then: Box::new(self.block(then, result)?),
                otherwise: Box::new(self.block(otherwise, result)?),
            },
        };
        self.visible.truncate(outside);
        Ok(Block { lets, tail })
    }

    fn typed(
        &mut self,
        source: &syntax::Expr,
        expected: Inferred,
    ) -> Result<Expr<Inferred>, Error> {
        let expr = self.expr(source)?;
        match self.unknowns.equate(expr.ty, expected) {
            Ok(()) => Ok(expr),
            Err(Mismatch) => Err(Error {
                line: source.line,
                reason: Reason::Types,
            }),
        }
    }

    fn expr(&mut self, source: &syntax::Expr) -> Result<Expr<Inferred>, Error> {
        let line = source.line;
        let unsupported = |construct, name: &str| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        };
        let mistyped = || {
            let reason = Reason::Types;
            Err(Error { line, reason })
        };
        let bool = Inferred::Known(Type::Bool);
        match &source.kind {
            syntax::Kind::Bool(value) => Ok(Expr {
                ty: bool,
                kind: Kind::Bool(*value),
            }),
            syntax::Kind::Integer { magnitude, suffix } => {
                let magnitude = *magnitude;
                let ty = match suffix {
                    None => self.unknowns.integer(Literal { line, magnitude }),
                    Some(suffix) => match integer(suffix) {
                        Some(integer) => Inferred::Known(Type::Integer(integer)),
                        None => return unsupported("type", suffix),
                    },
                };
                let sign = Sign::Positive;
                let kind = Kind::Integer { sign, magnitude };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Local(name) => {
                let mut visible = self.visible.iter().rev();
                let Some(id) = visible.find(|id| &self.locals[id.0].name == name) else {
                    return unsupported("name", name);
                };
                let local = &mut self.locals[id.0];
                local.usage = Usage::Read;
                Ok(Expr {
                    ty: local.ty,
                    kind: Kind::Local(*id),
                })
            }
            syntax::Kind::Not(operand) => {
                let operand = self.expr(operand)?;
                match operand.ty {
                    Inferred::Known(Type::Bool) => Ok(Expr {
                        ty: bool,
                        kind: Kind::Not(Box::new(operand)),
                    }),
                    Inferred::Known(Type::Integer(_)) | Inferred::Integer(_) => {
                        unsupported("operator on an integer", "!")
                    }
                }
            }
            syntax::Kind::Negative(operand) => match self.expr(operand)? {
                Expr { ty, .. } if ty == bool => mistyped(),
                Expr {
                    ty,
                    kind:
                        Kind::Integer {
                            sign: Sign::Positive,
                            magnitude,
                        },
                } => {
                    let sign = Sign::Negative;
                    let kind = Kind::Integer { sign, magnitude };
                    Ok(Expr { ty, kind })
                }
                operand => Ok(Expr {
                    ty: operand.ty,
                    kind: Kind::Negative(Box::new(operand)),
                }),
            },
            syntax::Kind::Arithmetic {
                operator,
                left,
                right,
            } => {
                let left = self.expr(left)?;
                let right = self.typed(right, left.ty)?;
                let ty = left.ty;
                if ty == bool {
                    return mistyped();
                }
                let kind = Kind::Arithmetic {
                    operator: *operator,
                    left: Box::new(left),
                    right: Box::new(right),
                };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Binary {
                operator,
                left,
                right,
            } => {
                let left = match operator {
                    Operator::Logical(_) => self.typed(left, bool)?,
                    Operator::Equality(_) | Operator::Ordering(_) => self.expr(left)?,
                };
                let right = self.typed(right, left.ty)?;
                let operands = self.unknowns.found(left.ty);
                if let (Operator::Ordering(_), Inferred::Known(Type::Bool)) = (operator, operands) {
                    return unsupported("ordering of", "bool");
                }
                let kind = Kind::Binary {
                    operator: *operator,
                    left: Box::new(left),
                    right: Box::new(right),
                };
                Ok(Expr { ty: bool, kind })
            }
            syntax::Kind::Call {
                function,
                arguments,
            } => {
                let Some(signature) = self.callable.get(function.as_str()) else {
                    return unsupported("function", function);
                };
                if arguments.len() != signature.parameters.len() {
                    return unsupported("number of arguments for", function);
                }
                let arguments = arguments
                    .iter()
                    .zip(&signature.parameters)
                    .map(|(argument, ty)| self.typed(argument, Inferred::Known(*ty)))
                    .collect::<Result<_, _>>()?;
                let function = signature.name.clone();
                Ok(Expr {
                    ty: Inferred::Known(signature.result),
                    kind: Kind::Call {
                        function,
                        arguments,
                    },
                })
            }
        }
    }
}
