use std::collections::{BTreeSet, HashMap};

use crate::go;
use crate::names::{HelperName, LocalName, PackageName};
use crate::primitive::{Arithmetic, Division, Type};
use crate::program::{Block, Expr, Function, Kind, Let, Local, LocalId, Program, Tail, Usage};

pub(crate) fn lower(package: &PackageName, program: &Program) -> go::File {
    let lowered = program.functions.iter().map(function);
    let (functions, helpers): (_, Vec<_>) = lowered.unzip();
    go::File {
        package: package.clone(),
        functions,
        helpers: helpers.into_iter().flatten().collect(),
    }
}

fn function(source: &Function) -> (go::Function, BTreeSet<HelperName>) {
    let visible = source
        .parameters
        .iter()
        .fold(Vec::new(), |mut visible, parameter| {
            visible.push(LocalName::new(&source.locals[parameter.0].name, &visible));
            visible
        });
    let types = source.parameters.iter().map(|id| source.locals[id.0].ty);
    let parameters = visible.iter().cloned().zip(types).collect();

    let mut lowering = Lowering {
        locals: &source.locals,
        names: source
            .parameters
            .iter()
            .copied()
            .zip(visible.clone())
            .collect(),
        visible,
        helpers: BTreeSet::new(),
    };
    let function = go::Function {
        name: source.name.clone(),
        parameters,
        result: source.result,
        body: lowering.block(&source.body),
    };
    (function, lowering.helpers)
}

struct Lowering<'a> {
    locals: &'a [Local<Type>],
    names: HashMap<LocalId, LocalName>,
    visible: Vec<LocalName>,
    helpers: BTreeSet<HelperName>,
}

impl Lowering<'_> {
    fn block(&mut self, source: &Block<Type>) -> Vec<go::Statement> {
        let outside = self.visible.len();
        let lets: Vec<go::Statement> = source
            .lets
            .iter()
            .flat_map(|Let { local, init }| {
                let init = self.expr(init);
                let Local { name, ty, usage } = &self.locals[local.0];
                let name = LocalName::new(name, &self.visible);
                self.visible.push(name.clone());
                self.names.insert(*local, name.clone());
                let var = go::Statement::Var {
                    name: name.clone(),
                    ty: *ty,
                    init,
                };
                match usage {
                    Usage::Read => vec![var],
                    Usage::NeverRead => vec![var, go::Statement::Discard(name)],
                }
            })
            .collect();
        let tail = match &source.tail {
            Tail::Value(value) => go::Statement::Return(self.expr(value)),
            Tail::If {
                condition,
                then,
                otherwise,
            } => go::Statement::If {
                condition: self.expr(condition),
                then: self.block(then),
                otherwise: self.block(otherwise),
            },
        };
        self.visible.truncate(outside);
        lets.into_iter().chain([tail]).collect()
    }

    fn expr(&mut self, source: &Expr<Type>) -> go::Expr {
        match &source.kind {
            Kind::Bool(value) => go::Expr::Bool(*value),
            Kind::Integer { sign, magnitude } => go::Expr::Integer {
                sign: *sign,
                magnitude: *magnitude,
            },
            Kind::Local(local) => go::Expr::Local(self.names[local].clone()),
            Kind::Not(operand) => go::Expr::Not(Box::new(self.expr(operand))),
            Kind::Negative(operand) => {
                let type_argument = match operand.kind {
                    Kind::Integer { .. } => Some(source.ty),
                    _ => None,
                };
                let helper = HelperName::Neg;
                self.helpers.insert(helper);
                go::Expr::Call {
                    callee: go::Callee::Helper {
                        helper,
                        type_argument,
                    },
                    arguments: vec![self.expr(operand)],
                }
            }
            Kind::Arithmetic {
                operator,
                left,
                right,
            } => {
                let type_argument = match (operator, &left.kind, &right.kind) {
                    (_, Kind::Integer { .. }, Kind::Integer { .. }) => Some(source.ty),
                    (Arithmetic::Divide(operator), _, Kind::Integer { sign, magnitude }) => {
                        if let Some(divisor) = go::Divisor::new(*sign, *magnitude) {
                            return go::Expr::Division {
                                operator: *operator,
                                dividend: Box::new(self.expr(left)),
                                divisor,
                            };
                        }
                        None
                    }
                    _ => None,
                };
                let helper = match operator {
                    Arithmetic::Add => HelperName::Add,
                    Arithmetic::Subtract => HelperName::Sub,
                    Arithmetic::Multiply => HelperName::Mul,
                    Arithmetic::Divide(Division::Quotient) => HelperName::Div,
                    Arithmetic::Divide(Division::Remainder) => HelperName::Rem,
                };
                self.helpers.insert(helper);
                go::Expr::Call {
                    callee: go::Callee::Helper {
                        helper,
                        type_argument,
                    },
                    arguments: vec![self.expr(left), self.expr(right)],
                }
            }
            Kind::Binary {
                operator,
                left,
                right,
            } => go::Expr::Binary {
                operator: *operator,
                left: Box::new(self.expr(left)),
                right: Box::new(self.expr(right)),
            },
            Kind::Call {
                function,
                arguments,
            } => go::Expr::Call {
                callee: go::Callee::Item(function.clone()),
                arguments: arguments
                    .iter()
                    .map(|argument| self.expr(argument))
                    .collect(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::ItemName;
    use crate::primitive::{Equality, Integer, Operator, Sign};
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_lower_with_signature_then_returns_parameters_with_go_names() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let program = Program {
            functions: vec![Function {
                name: ItemName::from("f"),
                parameters: vec![LocalId(0), LocalId(1)],
                locals: vec![
                    Local {
                        name: "a".to_string(),
                        ty: Type::Bool,
                        usage: Usage::NeverRead,
                    },
                    Local {
                        name: "func".to_string(),
                        ty: Type::Integer(Integer::U8),
                        usage: Usage::NeverRead,
                    },
                ],
                result: Type::Bool,
                body: Block {
                    lets: vec![],
                    tail: Tail::Value(Expr {
                        ty: Type::Bool,
                        kind: Kind::Bool(true),
                    }),
                },
            }],
        };
        let expected = go::File {
            package: package.clone(),
            functions: vec![go::Function {
                name: ItemName::from("f"),
                parameters: vec![
                    (LocalName::new("a", &[]), Type::Bool),
                    (LocalName::new("func", &[]), Type::Integer(Integer::U8)),
                ],
                result: Type::Bool,
                body: vec![go::Statement::Return(go::Expr::Bool(true))],
            }],
            helpers: BTreeSet::new(),
        };
        assert_eq!(lower(&package, &program), expected);
    }

    #[test]
    fn when_lower_with_expressions_then_returns_the_same_in_go() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let cases = [
            (Kind::Bool(false), go::Expr::Bool(false)),
            (
                Kind::Integer {
                    sign: Sign::Negative,
                    magnitude: 128,
                },
                go::Expr::Integer {
                    sign: Sign::Negative,
                    magnitude: 128,
                },
            ),
            (
                Kind::Local(LocalId(0)),
                go::Expr::Local(LocalName::new("a", &[])),
            ),
            (
                Kind::Not(Box::new(bool(Kind::Bool(true)))),
                go::Expr::Not(Box::new(go::Expr::Bool(true))),
            ),
            (
                Kind::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: Box::new(bool(Kind::Bool(true))),
                    right: Box::new(bool(Kind::Bool(false))),
                },
                go::Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: Box::new(go::Expr::Bool(true)),
                    right: Box::new(go::Expr::Bool(false)),
                },
            ),
            (
                Kind::Call {
                    function: ItemName::from("g"),
                    arguments: vec![bool(Kind::Bool(true)), bool(Kind::Bool(false))],
                },
                go::Expr::Call {
                    callee: go::Callee::Item(ItemName::from("g")),
                    arguments: vec![go::Expr::Bool(true), go::Expr::Bool(false)],
                },
            ),
        ];
        for (kind, expected) in cases {
            let (lowered, _) = function(&Function {
                name: ItemName::from("f"),
                parameters: vec![LocalId(0)],
                locals: vec![Local {
                    name: "a".to_string(),
                    ty: Type::Bool,
                    usage: Usage::Read,
                }],
                result: Type::Bool,
                body: Block {
                    lets: vec![],
                    tail: Tail::Value(bool(kind)),
                },
            });
            assert_eq!(lowered.body, [go::Statement::Return(expected)]);
        }
    }

    #[test]
    fn when_lower_with_let_that_is_never_read_then_returns_discard_after_it() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        for (usage, discards) in [
            (Usage::Read, vec![]),
            (
                Usage::NeverRead,
                vec![go::Statement::Discard(LocalName::new("a", &[]))],
            ),
        ] {
            let (lowered, _) = function(&Function {
                name: ItemName::from("f"),
                parameters: vec![],
                locals: vec![Local {
                    name: "a".to_string(),
                    ty: Type::Bool,
                    usage,
                }],
                result: Type::Bool,
                body: Block {
                    lets: vec![Let {
                        local: LocalId(0),
                        init: bool(Kind::Bool(false)),
                    }],
                    tail: Tail::Value(bool(Kind::Bool(true))),
                },
            });
            let var = go::Statement::Var {
                name: LocalName::new("a", &[]),
                ty: Type::Bool,
                init: go::Expr::Bool(false),
            };
            let expected: Vec<_> = std::iter::once(var)
                .chain(discards)
                .chain([go::Statement::Return(go::Expr::Bool(true))])
                .collect();
            assert_eq!(lowered.body, expected);
        }
    }

    #[test]
    fn when_lower_with_same_name_in_nested_blocks_then_returns_it_numbered_by_go_scope() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let outer = LocalName::new("a", &[]);
        let inner = LocalName::new("a", std::slice::from_ref(&outer));
        let [first, second, third] = [0, 1, 2].map(LocalId);
        let branch = |local| {
            Box::new(Block {
                lets: vec![Let {
                    local,
                    init: bool(Kind::Local(first)),
                }],
                tail: Tail::Value(bool(Kind::Local(local))),
            })
        };
        let (lowered, _) = function(&Function {
            name: ItemName::from("f"),
            parameters: vec![first],
            locals: [first, second, third]
                .map(|_| Local {
                    name: "a".to_string(),
                    ty: Type::Bool,
                    usage: Usage::Read,
                })
                .into(),
            result: Type::Bool,
            body: Block {
                lets: vec![],
                tail: Tail::If {
                    condition: bool(Kind::Local(first)),
                    then: branch(second),
                    otherwise: branch(third),
                },
            },
        });
        let [then, otherwise] = [(); 2].map(|()| {
            vec![
                go::Statement::Var {
                    name: inner.clone(),
                    ty: Type::Bool,
                    init: go::Expr::Local(outer.clone()),
                },
                go::Statement::Return(go::Expr::Local(inner.clone())),
            ]
        });
        let expected = go::Statement::If {
            condition: go::Expr::Local(outer),
            then,
            otherwise,
        };
        assert_eq!(lowered.body, [expected]);
    }

    #[test]
    fn when_lower_with_arithmetic_then_returns_operator_only_where_it_cannot_panic() {
        let ty = Type::Integer(Integer::I8);
        let integer = |sign, magnitude| Kind::Integer { sign, magnitude };
        let written = |sign, magnitude| go::Expr::Integer { sign, magnitude };
        let local = || go::Expr::Local(LocalName::new("a", &[]));
        let quotient = Arithmetic::Divide(Division::Quotient);
        let remainder = Arithmetic::Divide(Division::Remainder);
        let called = |helper, type_argument, arguments| {
            let callee = go::Callee::Helper {
                helper,
                type_argument,
            };
            (go::Expr::Call { callee, arguments }, vec![helper])
        };
        let divided = |sign, magnitude| {
            let division = go::Expr::Division {
                operator: Division::Quotient,
                dividend: Box::new(local()),
                divisor: go::Divisor::new(sign, magnitude).unwrap(),
            };
            (division, vec![])
        };
        let [positive, negative] = [Sign::Positive, Sign::Negative];
        let variable = || Kind::Local(LocalId(0));
        let cases = [
            (
                (Arithmetic::Add, variable(), variable()),
                called(HelperName::Add, None, vec![local(), local()]),
            ),
            (
                (Arithmetic::Add, variable(), integer(positive, 2)),
                called(HelperName::Add, None, vec![local(), written(positive, 2)]),
            ),
            (
                (Arithmetic::Subtract, variable(), variable()),
                called(HelperName::Sub, None, vec![local(), local()]),
            ),
            (
                (Arithmetic::Multiply, variable(), variable()),
                called(HelperName::Mul, None, vec![local(), local()]),
            ),
            (
                (remainder, variable(), variable()),
                called(HelperName::Rem, None, vec![local(), local()]),
            ),
            (
                (quotient, variable(), variable()),
                called(HelperName::Div, None, vec![local(), local()]),
            ),
            (
                (quotient, variable(), integer(positive, 0)),
                called(HelperName::Div, None, vec![local(), written(positive, 0)]),
            ),
            (
                (quotient, variable(), integer(negative, 1)),
                called(HelperName::Div, None, vec![local(), written(negative, 1)]),
            ),
            (
                (quotient, variable(), integer(positive, 1)),
                divided(positive, 1),
            ),
            (
                (quotient, variable(), integer(negative, 2)),
                divided(negative, 2),
            ),
            (
                (quotient, integer(positive, 7), integer(positive, 2)),
                called(
                    HelperName::Div,
                    Some(ty),
                    vec![written(positive, 7), written(positive, 2)],
                ),
            ),
        ];
        for ((operator, left, right), (expected, helpers)) in cases {
            let calculation = Expr {
                ty,
                kind: Kind::Arithmetic {
                    operator,
                    left: Box::new(Expr { ty, kind: left }),
                    right: Box::new(Expr { ty, kind: right }),
                },
            };
            let (lowered, used) = function(&Function {
                name: ItemName::from("f"),
                parameters: vec![LocalId(0)],
                locals: vec![Local {
                    name: "a".to_string(),
                    ty,
                    usage: Usage::Read,
                }],
                result: ty,
                body: Block {
                    lets: vec![],
                    tail: Tail::Value(calculation),
                },
            });
            assert_eq!(lowered.body, [go::Statement::Return(expected)]);
            assert_eq!(used, BTreeSet::from_iter(helpers));
        }
    }

    #[test]
    fn when_lower_with_minus_then_returns_type_argument_for_literal() {
        let ty = Type::Integer(Integer::I8);
        let lowest = Kind::Integer {
            sign: Sign::Negative,
            magnitude: 128,
        };
        let written = go::Expr::Integer {
            sign: Sign::Negative,
            magnitude: 128,
        };
        let local = go::Expr::Local(LocalName::new("a", &[]));
        let cases = [
            (lowest, Some(ty), written),
            (Kind::Local(LocalId(0)), None, local),
        ];
        for (operand, type_argument, argument) in cases {
            let operand = Box::new(Expr { ty, kind: operand });
            let (lowered, used) = function(&Function {
                name: ItemName::from("f"),
                parameters: vec![LocalId(0)],
                locals: vec![Local {
                    name: "a".to_string(),
                    ty,
                    usage: Usage::Read,
                }],
                result: ty,
                body: Block {
                    lets: vec![],
                    tail: Tail::Value(Expr {
                        ty,
                        kind: Kind::Negative(operand),
                    }),
                },
            });
            let helper = HelperName::Neg;
            let expected = go::Expr::Call {
                callee: go::Callee::Helper {
                    helper,
                    type_argument,
                },
                arguments: vec![argument],
            };
            assert_eq!(lowered.body, [go::Statement::Return(expected)]);
            assert_eq!(used, BTreeSet::from([helper]));
        }
    }
}
