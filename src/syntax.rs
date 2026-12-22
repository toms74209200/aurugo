use crate::primitive::{Arithmetic, Operator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Name {
    pub(crate) line: usize,
    pub(crate) text: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct File {
    pub(crate) structs: Vec<Struct>,
    pub(crate) functions: Vec<Function>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Struct {
    pub(crate) derives: Vec<Name>,
    pub(crate) name: Name,
    pub(crate) fields: Vec<Field>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Field {
    pub(crate) name: Name,
    pub(crate) ty: Type,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Function {
    pub(crate) name: Name,
    pub(crate) parameters: Vec<Parameter>,
    pub(crate) result: Type,
    pub(crate) body: Block,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Parameter {
    pub(crate) name: Name,
    pub(crate) ty: Type,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Type {
    Value(Name),
    Reference(Name),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Block {
    pub(crate) lets: Vec<Let>,
    pub(crate) value: Box<Expr>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Let {
    pub(crate) name: Name,
    pub(crate) ty: Option<Type>,
    pub(crate) init: Expr,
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
    Text(String),
    Local(String),
    Borrow(Box<Expr>),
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
    Struct {
        name: String,
        fields: Vec<(Name, Expr)>,
    },
    Method {
        receiver: Box<Expr>,
        method: Name,
        arguments: Vec<Expr>,
    },
    Field {
        receiver: Box<Expr>,
        field: Name,
    },
    If {
        condition: Box<Expr>,
        then: Block,
        otherwise: Block,
    },
    Block(Block),
}
