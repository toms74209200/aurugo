use std::collections::HashSet;
use std::rc::Rc;

use crate::at_least_one::AtLeastOne;
use crate::library::LibraryType;
use crate::names::ExportedName;
use crate::primitive::{Arithmetic, Integer, Operator, Sign};

#[derive(Debug, PartialEq)]
pub(crate) struct Program {
    pub(crate) definitions: Vec<Definition>,
    pub(crate) functions: Vec<Function>,
}

impl Program {
    pub(crate) fn library(&self) -> Vec<LibraryType> {
        let used = LibraryType::ALL.into_iter().filter(|library| {
            let has = |ty: &Type| ty.has(*library);
            self.definitions
                .iter()
                .any(|definition| definition.content.any(&has))
                || self.functions.iter().any(|function| function.any(&has))
        });
        used.collect()
    }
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

impl Content {
    fn any(&self, holds: &impl Fn(&Type) -> bool) -> bool {
        let any = |fields: &[(ExportedName, Type)]| fields.iter().any(|(_, ty)| holds(ty));
        match self {
            Content::Struct(fields) => any(fields),
            Content::Units(_) => false,
            Content::Variants(variants) => variants.iter().any(|(_, fields)| any(fields)),
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct Function {
    pub(crate) name: ExportedName,
    pub(crate) parameters: Vec<LocalId>,
    pub(crate) locals: Vec<Local<Type>>,
    pub(crate) result: Type,
    pub(crate) body: Block<Type>,
}

impl Function {
    fn any(&self, holds: &impl Fn(&Type) -> bool) -> bool {
        let parameter = |id: &LocalId| holds(&self.locals[id.0].ty);
        holds(&self.result) || self.parameters.iter().any(parameter) || self.body.any(holds)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Type {
    Bool,
    Integer(Integer),
    Str,
    String,
    Defined(TypeId),
    Reference(Rc<Type>),
    Option(Rc<Type>),
    Result(Rc<Type>, Rc<Type>),
}

#[derive(Debug)]
pub(crate) struct TooManyParts;

impl Type {
    pub(crate) const MOST_PARTS: usize = 128;

    pub(crate) fn inside(self) -> Result<Rc<Type>, TooManyParts> {
        match self.parts() <= Type::MOST_PARTS {
            true => Ok(Rc::new(self)),
            false => Err(TooManyParts),
        }
    }

    fn has(&self, library: LibraryType) -> bool {
        match self {
            Type::Bool | Type::Integer(_) | Type::Str | Type::String | Type::Defined(_) => false,
            Type::Reference(to) => to.has(library),
            Type::Option(inside) => library == LibraryType::Option || inside.has(library),
            Type::Result(value, error) => {
                library == LibraryType::Result || value.has(library) || error.has(library)
            }
        }
    }

    fn parts(&self) -> usize {
        match self {
            Type::Bool | Type::Integer(_) | Type::Str | Type::String | Type::Defined(_) => 1,
            Type::Reference(inside) | Type::Option(inside) => 1 + inside.parts(),
            Type::Result(value, error) => 1 + value.parts() + error.parts(),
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
    Try {
        operand: Box<Expr<T, I>>,
        success: Outcome<ExportedName>,
        failure: Outcome<Option<ExportedName>>,
    },
    If {
        condition: Box<Expr<T, I>>,
        then: Block<T, I>,
        otherwise: Block<T, I>,
    },
    Match {
        subject: Box<Expr<T, I>>,
        arms: Box<AtLeastOne<Arm<T, I>>>,
        otherwise: Option<Otherwise<T, I>>,
    },
    Block(Block<T, I>),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Outcome<F> {
    pub(crate) variant: ExportedName,
    pub(crate) field: F,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Arm<T, I = Integer> {
    pub(crate) cases: AtLeastOne<Case<T>>,
    pub(crate) value: Expr<T, I>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Otherwise<T, I = Integer> {
    pub(crate) binding: Option<LocalId>,
    pub(crate) value: Box<Expr<T, I>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Constant {
    Bool(bool),
    Integer { sign: Sign, magnitude: u128 },
    Text(String),
    Unit(ExportedName),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Case<T> {
    Constant(Constant),
    Variant {
        ty: T,
        name: ExportedName,
        bindings: Vec<(ExportedName, LocalId)>,
        inside: Vec<(ExportedName, AtLeastOne<Case<T>>)>,
    },
}

impl<T> Case<T> {
    fn map<U>(self, change: &impl Fn(T) -> U, read: &HashSet<LocalId>) -> Case<U> {
        match self {
            Case::Constant(value) => Case::Constant(value),
            Case::Variant {
                ty,
                name,
                bindings,
                inside,
            } => {
                let bindings = bindings.into_iter();
                let bindings = bindings.filter(|(_, local)| read.contains(local));
                let inside = inside.into_iter();
                let inside =
                    inside.map(|(name, cases)| (name, cases.map(|case| case.map(change, read))));
                Case::Variant {
                    ty: change(ty),
                    name,
                    bindings: bindings.collect(),
                    inside: inside.collect(),
                }
            }
        }
    }
}

impl<T, I> Block<T, I> {
    fn any(&self, holds: &impl Fn(&T) -> bool) -> bool {
        self.lets.iter().any(|Let { init, .. }| init.any(holds)) || self.value.any(holds)
    }

    pub(crate) fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Block<U, J> {
        let lets = self
            .lets
            .into_iter()
            .map(|Let { local, init }| Let {
                local,
                init: init.map(ty, integer, read),
            })
            .collect();
        let value = Box::new(self.value.map(ty, integer, read));
        Block { lets, value }
    }
}

impl<T, I> Expr<T, I> {
    fn any(&self, holds: &impl Fn(&T) -> bool) -> bool {
        let inside = match &self.kind {
            Kind::Bool(_)
            | Kind::Integer { .. }
            | Kind::Text(_)
            | Kind::Local(_)
            | Kind::Unit(_) => false,
            Kind::Borrow(operand)
            | Kind::Dereference(operand)
            | Kind::Not(operand)
            | Kind::Negative(operand)
            | Kind::StrMethod {
                receiver: operand, ..
            }
            | Kind::Field {
                receiver: operand, ..
            }
            | Kind::Try { operand, .. } => operand.any(holds),
            Kind::Arithmetic { left, right, .. } | Kind::Binary { left, right, .. } => {
                left.any(holds) || right.any(holds)
            }
            Kind::Call { arguments, .. } => arguments.iter().any(|value| value.any(holds)),
            Kind::Struct { fields, .. } => fields.iter().any(|(_, value)| value.any(holds)),
            Kind::If {
                condition,
                then,
                otherwise,
            } => condition.any(holds) || then.any(holds) || otherwise.any(holds),
            Kind::Match {
                subject,
                arms,
                otherwise,
            } => {
                let otherwise = otherwise.iter().map(|otherwise| &*otherwise.value);
                let mut values = arms.iter().map(|arm| &arm.value).chain(otherwise);
                subject.any(holds) || values.any(|value| value.any(holds))
            }
            Kind::Block(block) => block.any(holds),
        };
        inside || holds(&self.ty)
    }

    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Expr<U, J> {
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
            Kind::Borrow(operand) => Kind::Borrow(Box::new(operand.map(ty, integer, read))),
            Kind::Dereference(operand) => {
                Kind::Dereference(Box::new(operand.map(ty, integer, read)))
            }
            Kind::Not(operand) => Kind::Not(Box::new(operand.map(ty, integer, read))),
            Kind::Negative(operand) => Kind::Negative(Box::new(operand.map(ty, integer, read))),
            Kind::Arithmetic {
                operator,
                left,
                right,
            } => Kind::Arithmetic {
                operator,
                left: Box::new(left.map(ty, integer, read)),
                right: Box::new(right.map(ty, integer, read)),
            },
            Kind::Binary {
                operator,
                left,
                right,
            } => Kind::Binary {
                operator,
                left: Box::new(left.map(ty, integer, read)),
                right: Box::new(right.map(ty, integer, read)),
            },
            Kind::Call {
                function,
                arguments,
            } => Kind::Call {
                function,
                arguments: arguments
                    .into_iter()
                    .map(|argument| argument.map(ty, integer, read))
                    .collect(),
            },
            Kind::Unit(name) => Kind::Unit(name),
            Kind::Struct { name, fields } => Kind::Struct {
                name,
                fields: fields
                    .into_iter()
                    .map(|(name, value)| (name, value.map(ty, integer, read)))
                    .collect(),
            },
            Kind::StrMethod { method, receiver } => Kind::StrMethod {
                method,
                receiver: Box::new(receiver.map(ty, integer, read)),
            },
            Kind::Field { receiver, field } => Kind::Field {
                receiver: Box::new(receiver.map(ty, integer, read)),
                field,
            },
            Kind::Try {
                operand,
                success,
                failure,
            } => Kind::Try {
                operand: Box::new(operand.map(ty, integer, read)),
                success,
                failure,
            },
            Kind::If {
                condition,
                then,
                otherwise,
            } => Kind::If {
                condition: Box::new(condition.map(ty, integer, read)),
                then: then.map(ty, integer, read),
                otherwise: otherwise.map(ty, integer, read),
            },
            Kind::Match {
                subject,
                arms,
                otherwise,
            } => {
                let arms = arms.map(|Arm { cases, value }| Arm {
                    cases: cases.map(|case| case.map(ty, read)),
                    value: value.map(ty, integer, read),
                });
                Kind::Match {
                    subject: Box::new(subject.map(ty, integer, read)),
                    arms: Box::new(arms),
                    otherwise: otherwise.map(|Otherwise { binding, value }| Otherwise {
                        binding: binding.filter(|local| read.contains(local)),
                        value: Box::new(value.map(ty, integer, read)),
                    }),
                }
            }
            Kind::Block(block) => Kind::Block(block.map(ty, integer, read)),
        };
        Expr {
            ty: ty(self.ty),
            kind,
        }
    }
}
