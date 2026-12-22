use crate::names::ItemName;
use crate::primitive::{Operator, Sign, Type};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Program {
    pub(crate) functions: Vec<Function>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Function {
    pub(crate) name: ItemName,
    pub(crate) parameters: Vec<LocalId>,
    pub(crate) locals: Vec<Local>,
    pub(crate) result: Type,
    pub(crate) body: Block,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct LocalId(pub(crate) usize);

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Local {
    pub(crate) name: String,
    pub(crate) ty: Type,
    pub(crate) usage: Usage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Usage {
    Read,
    NeverRead,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Block {
    pub(crate) lets: Vec<Let>,
    pub(crate) tail: Tail,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Let {
    pub(crate) local: LocalId,
    pub(crate) init: Expr,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Tail {
    Value(Expr),
    If {
        condition: Expr,
        then: Box<Block>,
        otherwise: Box<Block>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Expr {
    Bool(bool),
    Integer {
        sign: Sign,
        magnitude: u128,
    },
    Local(LocalId),
    Not(Box<Expr>),
    Binary {
        operator: Operator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        function: ItemName,
        arguments: Vec<Expr>,
    },
}
