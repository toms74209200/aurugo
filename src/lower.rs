use std::collections::HashMap;

use crate::go;
use crate::names::{LocalName, PackageName};
use crate::program::{Block, Expr, Function, Let, Local, LocalId, Program, Tail, Usage};

pub(crate) fn lower(package: &PackageName, program: &Program) -> go::File {
    go::File {
        package: package.clone(),
        functions: program.functions.iter().map(function).collect(),
    }
}

fn function(source: &Function) -> go::Function {
    let mut lowering = Lowering {
        locals: &source.locals,
        names: HashMap::new(),
        visible: Vec::new(),
    };
    let parameters = source
        .parameters
        .iter()
        .map(|parameter| (lowering.declare(*parameter), source.locals[parameter.0].ty))
        .collect();
    go::Function {
        name: source.name.clone(),
        parameters,
        result: source.result,
        body: lowering.block(&source.body),
    }
}

struct Lowering<'a> {
    locals: &'a [Local],
    names: HashMap<LocalId, LocalName>,
    visible: Vec<LocalName>,
}

impl Lowering<'_> {
    fn declare(&mut self, local: LocalId) -> LocalName {
        let name = LocalName::new(&self.locals[local.0].name, &self.visible);
        self.visible.push(name.clone());
        self.names.insert(local, name.clone());
        name
    }

    fn block(&mut self, source: &Block) -> Vec<go::Statement> {
        let outside = self.visible.len();
        let lets: Vec<go::Statement> = source
            .lets
            .iter()
            .flat_map(|Let { local, init }| {
                let init = self.expr(init);
                let name = self.declare(*local);
                let Local { ty, usage, .. } = &self.locals[local.0];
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

    fn expr(&self, source: &Expr) -> go::Expr {
        match source {
            Expr::Bool(value) => go::Expr::Bool(*value),
            Expr::Integer { sign, magnitude } => go::Expr::Integer {
                sign: *sign,
                magnitude: *magnitude,
            },
            Expr::Local(local) => go::Expr::Local(self.names[local].clone()),
            Expr::Not(operand) => go::Expr::Not(Box::new(self.expr(operand))),
            Expr::Binary {
                operator,
                left,
                right,
            } => go::Expr::Binary {
                operator: *operator,
                left: Box::new(self.expr(left)),
                right: Box::new(self.expr(right)),
            },
            Expr::Call {
                function,
                arguments,
            } => go::Expr::Call {
                function: function.clone(),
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
    use crate::primitive::{Equality, Integer, Operator, Sign, Type};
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
                    tail: Tail::Value(Expr::Bool(true)),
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
        };
        assert_eq!(lower(&package, &program), expected);
    }

    #[test]
    fn when_lower_with_expressions_then_returns_the_same_in_go() {
        let cases = [
            (Expr::Bool(false), go::Expr::Bool(false)),
            (
                Expr::Integer {
                    sign: Sign::Negative,
                    magnitude: 128,
                },
                go::Expr::Integer {
                    sign: Sign::Negative,
                    magnitude: 128,
                },
            ),
            (
                Expr::Local(LocalId(0)),
                go::Expr::Local(LocalName::new("a", &[])),
            ),
            (
                Expr::Not(Box::new(Expr::Bool(true))),
                go::Expr::Not(Box::new(go::Expr::Bool(true))),
            ),
            (
                Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: Box::new(Expr::Bool(true)),
                    right: Box::new(Expr::Bool(false)),
                },
                go::Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: Box::new(go::Expr::Bool(true)),
                    right: Box::new(go::Expr::Bool(false)),
                },
            ),
            (
                Expr::Call {
                    function: ItemName::from("g"),
                    arguments: vec![Expr::Bool(true), Expr::Bool(false)],
                },
                go::Expr::Call {
                    function: ItemName::from("g"),
                    arguments: vec![go::Expr::Bool(true), go::Expr::Bool(false)],
                },
            ),
        ];
        for (value, expected) in cases {
            let lowered = function(&Function {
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
                    tail: Tail::Value(value),
                },
            });
            assert_eq!(lowered.body, [go::Statement::Return(expected)]);
        }
    }

    #[test]
    fn when_lower_with_let_that_is_never_read_then_returns_discard_after_it() {
        for (usage, discards) in [
            (Usage::Read, vec![]),
            (
                Usage::NeverRead,
                vec![go::Statement::Discard(LocalName::new("a", &[]))],
            ),
        ] {
            let lowered = function(&Function {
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
                        init: Expr::Bool(false),
                    }],
                    tail: Tail::Value(Expr::Bool(true)),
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
        let outer = LocalName::new("a", &[]);
        let inner = LocalName::new("a", std::slice::from_ref(&outer));
        let [first, second, third] = [0, 1, 2].map(LocalId);
        let branch = |local| {
            Box::new(Block {
                lets: vec![Let {
                    local,
                    init: Expr::Local(first),
                }],
                tail: Tail::Value(Expr::Local(local)),
            })
        };
        let lowered = function(&Function {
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
                    condition: Expr::Local(first),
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
}
