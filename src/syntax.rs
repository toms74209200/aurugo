use crate::primitive::Operator;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Name {
    pub(crate) line: usize,
    pub(crate) text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Integer {
    pub(crate) value: u128,
    pub(crate) suffix: Option<&'static str>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Function {
    pub(crate) name: Name,
    pub(crate) params: Vec<Param>,
    pub(crate) result: Name,
    pub(crate) body: Block,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Param {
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
    Integer(Integer),
    Local(String),
    Not(Box<Expr>),
    Negative(Box<Expr>),
    Binary {
        operator: Operator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        function: String,
        args: Vec<Expr>,
    },
}
