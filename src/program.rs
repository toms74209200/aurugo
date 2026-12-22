use crate::names::ExportedName;
use crate::primitive::{Arithmetic, Integer, Operator, Sign};

#[derive(Debug, PartialEq)]
pub(crate) struct Program {
    pub(crate) definitions: Vec<Definition>,
    pub(crate) functions: Vec<Function>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Definition {
    pub(crate) name: ExportedName,
    pub(crate) content: Content,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Content {
    Struct(Vec<(ExportedName, Type)>),
    Units(Vec<ExportedName>),
    Variants(Vec<(ExportedName, Vec<(ExportedName, Type)>)>),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Function {
    pub(crate) name: ExportedName,
    pub(crate) parameters: Vec<LocalId>,
    pub(crate) locals: Vec<Local<Type>>,
    pub(crate) result: Type,
    pub(crate) body: Block<Type>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Type {
    Bool,
    Integer(Integer),
    String,
    Defined(TypeId),
    Reference(Referent),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Referent {
    Str,
    String,
    Defined(TypeId),
}

impl Referent {
    pub(crate) fn ty(self) -> Option<Type> {
        match self {
            Referent::Str => None,
            Referent::String => Some(Type::String),
            Referent::Defined(id) => Some(Type::Defined(id)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct TypeId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum StrMethod {
    Len,
    IsEmpty,
    ToString,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct LocalId(pub(crate) usize);

#[derive(Debug, PartialEq)]
pub(crate) struct Local<T> {
    pub(crate) name: String,
    pub(crate) ty: T,
    pub(crate) usage: Usage,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Usage {
    Read,
    NeverRead,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Block<T, I = Integer> {
    pub(crate) lets: Vec<Let<T, I>>,
    pub(crate) value: Box<Expr<T, I>>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Let<T, I = Integer> {
    pub(crate) local: LocalId,
    pub(crate) init: Expr<T, I>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Expr<T, I = Integer> {
    pub(crate) ty: T,
    pub(crate) kind: Kind<T, I>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Kind<T, I = Integer> {
    Bool(bool),
    Integer {
        ty: I,
        sign: Sign,
        magnitude: u128,
    },
    Text(String),
    Local(LocalId),
    Borrow(Box<Expr<T, I>>),
    Dereference(Box<Expr<T, I>>),
    Not(Box<Expr<T, I>>),
    Negative(Box<Expr<T, I>>),
    Arithmetic {
        operator: Arithmetic,
        left: Box<Expr<T, I>>,
        right: Box<Expr<T, I>>,
    },
    Binary {
        operator: Operator,
        left: Box<Expr<T, I>>,
        right: Box<Expr<T, I>>,
    },
    Call {
        function: ExportedName,
        arguments: Vec<Expr<T, I>>,
    },
    Unit(ExportedName),
    Struct {
        name: ExportedName,
        fields: Vec<(ExportedName, Expr<T, I>)>,
    },
    StrMethod {
        method: StrMethod,
        receiver: Box<Expr<T, I>>,
    },
    Field {
        receiver: Box<Expr<T, I>>,
        field: ExportedName,
    },
    If {
        condition: Box<Expr<T, I>>,
        then: Block<T, I>,
        otherwise: Block<T, I>,
    },
    Block(Block<T, I>),
}

impl<T, I> Block<T, I> {
    pub(crate) fn map<U, J>(self, ty: &impl Fn(T) -> U, integer: &impl Fn(I) -> J) -> Block<U, J> {
        let lets = self
            .lets
            .into_iter()
            .map(|Let { local, init }| Let {
                local,
                init: init.map(ty, integer),
            })
            .collect();
        let value = Box::new(self.value.map(ty, integer));
        Block { lets, value }
    }
}

impl<T, I> Expr<T, I> {
    fn map<U, J>(self, ty: &impl Fn(T) -> U, integer: &impl Fn(I) -> J) -> Expr<U, J> {
        let kind = match self.kind {
            Kind::Bool(value) => Kind::Bool(value),
            Kind::Integer {
                ty,
                sign,
                magnitude,
            } => Kind::Integer {
                ty: integer(ty),
                sign,
                magnitude,
            },
            Kind::Text(value) => Kind::Text(value),
            Kind::Local(local) => Kind::Local(local),
            Kind::Borrow(operand) => Kind::Borrow(Box::new(operand.map(ty, integer))),
            Kind::Dereference(operand) => Kind::Dereference(Box::new(operand.map(ty, integer))),
            Kind::Not(operand) => Kind::Not(Box::new(operand.map(ty, integer))),
            Kind::Negative(operand) => Kind::Negative(Box::new(operand.map(ty, integer))),
            Kind::Arithmetic {
                operator,
                left,
                right,
            } => Kind::Arithmetic {
                operator,
                left: Box::new(left.map(ty, integer)),
                right: Box::new(right.map(ty, integer)),
            },
            Kind::Binary {
                operator,
                left,
                right,
            } => Kind::Binary {
                operator,
                left: Box::new(left.map(ty, integer)),
                right: Box::new(right.map(ty, integer)),
            },
            Kind::Call {
                function,
                arguments,
            } => Kind::Call {
                function,
                arguments: arguments
                    .into_iter()
                    .map(|argument| argument.map(ty, integer))
                    .collect(),
            },
            Kind::Unit(name) => Kind::Unit(name),
            Kind::Struct { name, fields } => Kind::Struct {
                name,
                fields: fields
                    .into_iter()
                    .map(|(name, value)| (name, value.map(ty, integer)))
                    .collect(),
            },
            Kind::StrMethod { method, receiver } => Kind::StrMethod {
                method,
                receiver: Box::new(receiver.map(ty, integer)),
            },
            Kind::Field { receiver, field } => Kind::Field {
                receiver: Box::new(receiver.map(ty, integer)),
                field,
            },
            Kind::If {
                condition,
                then,
                otherwise,
            } => Kind::If {
                condition: Box::new(condition.map(ty, integer)),
                then: then.map(ty, integer),
                otherwise: otherwise.map(ty, integer),
            },
            Kind::Block(block) => Kind::Block(block.map(ty, integer)),
        };
        Expr {
            ty: ty(self.ty),
            kind,
        }
    }
}
