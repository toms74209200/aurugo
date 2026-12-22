use crate::names::ExportedName;
use crate::primitive::{Arithmetic, Integer, Operator, Sign};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Program {
    pub(crate) structs: Vec<Struct>,
    pub(crate) functions: Vec<Function>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Struct {
    pub(crate) name: ExportedName,
    pub(crate) fields: Vec<(ExportedName, Type)>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Function {
    pub(crate) name: ExportedName,
    pub(crate) parameters: Vec<LocalId>,
    pub(crate) locals: Vec<Local<Type>>,
    pub(crate) result: Type,
    pub(crate) body: Block<Type>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Type {
    Bool,
    Integer(Integer),
    String,
    Struct(StructId),
    Reference(Referent),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Referent {
    Str,
    String,
    Struct(StructId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct StructId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StrMethod {
    Len,
    IsEmpty,
    ToString,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct LocalId(pub(crate) usize);

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Local<T> {
    pub(crate) name: String,
    pub(crate) ty: T,
    pub(crate) usage: Usage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Usage {
    Read,
    NeverRead,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Block<T> {
    pub(crate) lets: Vec<Let<T>>,
    pub(crate) value: Box<Expr<T>>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Let<T> {
    pub(crate) local: LocalId,
    pub(crate) init: Expr<T>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Expr<T> {
    pub(crate) ty: T,
    pub(crate) kind: Kind<T>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Kind<T> {
    Bool(bool),
    Integer {
        sign: Sign,
        magnitude: u128,
    },
    Text(String),
    Local(LocalId),
    Borrow(Box<Expr<T>>),
    Not(Box<Expr<T>>),
    Negative(Box<Expr<T>>),
    Arithmetic {
        operator: Arithmetic,
        left: Box<Expr<T>>,
        right: Box<Expr<T>>,
    },
    Binary {
        operator: Operator,
        left: Box<Expr<T>>,
        right: Box<Expr<T>>,
    },
    Call {
        function: ExportedName,
        arguments: Vec<Expr<T>>,
    },
    Struct {
        fields: Vec<(ExportedName, Expr<T>)>,
    },
    StrMethod {
        method: StrMethod,
        receiver: Box<Expr<T>>,
    },
    Field {
        receiver: Box<Expr<T>>,
        field: ExportedName,
    },
    If {
        condition: Box<Expr<T>>,
        then: Block<T>,
        otherwise: Block<T>,
    },
    Block(Block<T>),
}

impl<T> Block<T> {
    pub(crate) fn map<U>(self, convert: &impl Fn(T) -> U) -> Block<U> {
        let lets = self
            .lets
            .into_iter()
            .map(|Let { local, init }| Let {
                local,
                init: init.map(convert),
            })
            .collect();
        let value = Box::new(self.value.map(convert));
        Block { lets, value }
    }
}

impl<T> Expr<T> {
    fn map<U>(self, convert: &impl Fn(T) -> U) -> Expr<U> {
        let kind = match self.kind {
            Kind::Bool(value) => Kind::Bool(value),
            Kind::Integer { sign, magnitude } => Kind::Integer { sign, magnitude },
            Kind::Text(value) => Kind::Text(value),
            Kind::Local(local) => Kind::Local(local),
            Kind::Borrow(operand) => Kind::Borrow(Box::new(operand.map(convert))),
            Kind::Not(operand) => Kind::Not(Box::new(operand.map(convert))),
            Kind::Negative(operand) => Kind::Negative(Box::new(operand.map(convert))),
            Kind::Arithmetic {
                operator,
                left,
                right,
            } => Kind::Arithmetic {
                operator,
                left: Box::new(left.map(convert)),
                right: Box::new(right.map(convert)),
            },
            Kind::Binary {
                operator,
                left,
                right,
            } => Kind::Binary {
                operator,
                left: Box::new(left.map(convert)),
                right: Box::new(right.map(convert)),
            },
            Kind::Call {
                function,
                arguments,
            } => Kind::Call {
                function,
                arguments: arguments
                    .into_iter()
                    .map(|argument| argument.map(convert))
                    .collect(),
            },
            Kind::Struct { fields } => Kind::Struct {
                fields: fields
                    .into_iter()
                    .map(|(name, value)| (name, value.map(convert)))
                    .collect(),
            },
            Kind::StrMethod { method, receiver } => Kind::StrMethod {
                method,
                receiver: Box::new(receiver.map(convert)),
            },
            Kind::Field { receiver, field } => Kind::Field {
                receiver: Box::new(receiver.map(convert)),
                field,
            },
            Kind::If {
                condition,
                then,
                otherwise,
            } => Kind::If {
                condition: Box::new(condition.map(convert)),
                then: then.map(convert),
                otherwise: otherwise.map(convert),
            },
            Kind::Block(block) => Kind::Block(block.map(convert)),
        };
        Expr {
            ty: convert(self.ty),
            kind,
        }
    }
}
