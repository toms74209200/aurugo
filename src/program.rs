#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Integer {
    I8,
    I16,
    I32,
    I64,
    Isize,
    U8,
    U16,
    U32,
    U64,
    Usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Type {
    Bool,
    Integer(Integer),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Program {
    pub(crate) functions: Vec<Function>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Function {
    pub(crate) name: String,
    pub(crate) params: Vec<Local>,
    pub(crate) result: Type,
    pub(crate) body: Block,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Local {
    pub(crate) name: String,
    pub(crate) ty: Type,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Block {
    pub(crate) lets: Vec<Let>,
    pub(crate) tail: Tail,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Let {
    pub(crate) local: Local,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Depth(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operator {
    And,
    Or,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Expr {
    Bool(bool),
    Integer(String),
    Local(Depth),
    Not(Box<Expr>),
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
