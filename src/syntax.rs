use crate::primitive::{Arithmetic, Operator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Name {
    pub(crate) line: usize,
    pub(crate) text: String,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Function {
    pub(crate) name: Name,
    pub(crate) parameters: Vec<Parameter>,
    pub(crate) result: Name,
    pub(crate) body: Block,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Parameter {
    pub(crate) name: Name,
    pub(crate) ty: Name,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Block {
    pub(crate) lets: Vec<Let>,
    pub(crate) tail: Tail,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Let {
    pub(crate) name: Name,
    pub(crate) ty: Option<Name>,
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
pub(crate) struct Expr {
    pub(crate) line: usize,
    pub(crate) kind: Kind,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Bool(bool),
    Integer {
        magnitude: u128,
        suffix: Option<String>,
    },
    Local(String),
    Not(Box<Expr>),
    Negative(Box<Expr>),
    Arithmetic {
        operator: Arithmetic,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Binary {
        operator: Operator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        function: String,
        arguments: Vec<Expr>,
    },
}
