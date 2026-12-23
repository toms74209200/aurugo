use std::collections::HashSet;
use std::rc::Rc;

use crate::at_least_one::AtLeastOne;
use crate::library::{Constructor, LibraryType};
use crate::names::ExportedName;
use crate::primitive::{Arithmetic, Integer, Limit, Operator, Sign};

#[derive(Debug, PartialEq)]
pub(crate) struct Program {
    pub(crate) definitions: Vec<Definition>,
    pub(crate) functions: Vec<Function>,
}

impl Program {
    pub(crate) fn library(&self) -> Vec<LibraryType> {
        let used = LibraryType::ALL.into_iter().filter(|library| {
            let has = |ty: &Type| ty.has(*library);
            let mut contents = self
                .definitions
                .iter()
                .map(|definition| &definition.content);
            match library {
                LibraryType::Box => contents.any(Content::has_box),
                LibraryType::Option | LibraryType::Result => {
                    contents.any(|content| content.any(&has))
                        || self.functions.iter().any(|function| function.any(&has))
                }
            }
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
    Struct(Vec<(StoredField, Type)>),
    Units(Vec<ExportedName>),
    Variants(Vec<(ExportedName, Vec<(ExportedName, Type)>)>),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StoredField {
    pub(crate) name: ExportedName,
    pub(crate) storage: Storage,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Storage {
    Direct,
    Boxed,
}

impl Content {
    fn any(&self, holds: &impl Fn(&Type) -> bool) -> bool {
        match self {
            Content::Struct(fields) => fields.iter().any(|(_, ty)| holds(ty)),
            Content::Units(_) => false,
            Content::Variants(variants) => {
                let mut fields = variants.iter().flat_map(|(_, fields)| fields);
                fields.any(|(_, ty)| holds(ty))
            }
        }
    }

    fn has_box(&self) -> bool {
        match self {
            Content::Struct(fields) => {
                let mut fields = fields.iter();
                fields.any(|(field, _)| field.storage == Storage::Boxed)
            }
            Content::Units(_) | Content::Variants(_) => false,
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct Function {
    pub(crate) name: ExportedName,
    pub(crate) parameters: Vec<LocalId>,
    pub(crate) locals: Vec<Local<Type>>,
    pub(crate) result: Option<Type>,
    pub(crate) body: Block<Type>,
}

impl Function {
    fn any(&self, holds: &impl Fn(&Type) -> bool) -> bool {
        let locals = self.locals.iter().map(|local| &local.ty);
        let mut declared = locals.chain(&self.result);
        declared.any(holds) || self.body.any(holds)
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

#[derive(Debug, Clone, PartialEq)]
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
    pub(crate) statements: Vec<Statement<T, I>>,
    pub(crate) value: Option<Box<Expr<T, I>>>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Statement<T, I = Integer> {
    Let(Let<T, I>),
    Evaluate(Expr<T, I>),
    Call {
        function: ExportedName,
        arguments: Vec<Expr<T, I>>,
    },
    Control(Control<T, I>),
    Return(Option<Expr<T, I>>),
    Assign {
        place: Place<T>,
        value: Expr<T, I>,
    },
    Calculate {
        place: Place<T>,
        operator: Arithmetic,
        value: Expr<T, I>,
    },
    Break {
        target: LoopId,
        value: Option<Expr<T, I>>,
    },
    Continue(LoopId),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LoopId(pub(crate) usize);

#[derive(Debug, PartialEq)]
pub(crate) struct Place<T> {
    pub(crate) local: LocalId,
    pub(crate) fields: Vec<(StoredField, T)>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Let<T, I = Integer> {
    pub(crate) local: LocalId,
    pub(crate) init: Option<Expr<T, I>>,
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
        fields: Vec<(StoredField, Expr<T, I>)>,
    },
    Constructed(Constructed<Box<Expr<T, I>>, T>),
    StrMethod {
        method: StrMethod,
        receiver: Box<Expr<T, I>>,
    },
    Field {
        receiver: Box<Expr<T, I>>,
        field: StoredField,
    },
    Try {
        operand: Box<Expr<T, I>>,
        failure: Failure<T>,
    },
    Control(Control<T, I>),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Control<T, I = Integer> {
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
    Loop {
        label: Option<String>,
        form: LoopForm<T, I>,
        body: Vec<Statement<T, I>>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum LoopForm<T, I = Integer> {
    Endless,
    While(Box<Expr<T, I>>),
    For {
        variable: Option<LocalId>,
        start: Box<Expr<T, I>>,
        limit: Limit,
        end: Box<Expr<T, I>>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum Failure<T> {
    None(T),
    Err(T),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Constructed<P, M> {
    Some(P),
    None(M),
    Ok(P, M),
    Err(P, M),
}

impl<P, M> Constructed<P, M> {
    pub(crate) fn constructor(&self) -> Constructor {
        match self {
            Constructed::Some(_) => Constructor::Some,
            Constructed::None(_) => Constructor::None,
            Constructed::Ok(..) => Constructor::Ok,
            Constructed::Err(..) => Constructor::Err,
        }
    }

    pub(crate) fn payload(&self) -> Option<&P> {
        match self {
            Constructed::Some(payload)
            | Constructed::Ok(payload, _)
            | Constructed::Err(payload, _) => Some(payload),
            Constructed::None(_) => None,
        }
    }

    pub(crate) fn missing(&self) -> Option<&M> {
        match self {
            Constructed::Some(_) => None,
            Constructed::None(missing)
            | Constructed::Ok(_, missing)
            | Constructed::Err(_, missing) => Some(missing),
        }
    }

    pub(crate) fn map<Q, N>(
        self,
        change: impl FnOnce(P) -> Q,
        missing: impl FnOnce(M) -> N,
    ) -> Constructed<Q, N> {
        match self {
            Constructed::Some(payload) => Constructed::Some(change(payload)),
            Constructed::None(ty) => Constructed::None(missing(ty)),
            Constructed::Ok(payload, ty) => Constructed::Ok(change(payload), missing(ty)),
            Constructed::Err(payload, ty) => Constructed::Err(change(payload), missing(ty)),
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct Arm<T, I = Integer> {
    pub(crate) cases: AtLeastOne<Case>,
    pub(crate) body: Block<T, I>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Otherwise<T, I = Integer> {
    pub(crate) binding: Option<LocalId>,
    pub(crate) body: Block<T, I>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Constant {
    Bool(bool),
    Integer { sign: Sign, magnitude: u128 },
    Text(String),
    Unit(ExportedName),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Case {
    Constant(Constant),
    Constructed(Constructed<Box<Pattern>, ()>),
    Variant {
        name: ExportedName,
        bindings: Vec<(ExportedName, LocalId)>,
        inside: Vec<(ExportedName, AtLeastOne<Case>)>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum Pattern {
    Anything(Option<LocalId>),
    Cases(AtLeastOne<Case>),
}

impl Case {
    fn with_only(self, read: &HashSet<LocalId>) -> Self {
        match self {
            Case::Constant(value) => Case::Constant(value),
            Case::Constructed(constructed) => {
                let payload = |payload: Box<Pattern>| {
                    Box::new(match *payload {
                        Pattern::Anything(binding) => {
                            Pattern::Anything(binding.filter(|local| read.contains(local)))
                        }
                        Pattern::Cases(cases) => {
                            Pattern::Cases(cases.map(|case| case.with_only(read)))
                        }
                    })
                };
                Case::Constructed(constructed.map(payload, |()| ()))
            }
            Case::Variant {
                name,
                bindings,
                inside,
            } => {
                let bindings = bindings.into_iter();
                let bindings = bindings.filter(|(_, local)| read.contains(local));
                let inside = inside.into_iter();
                let inside =
                    inside.map(|(name, cases)| (name, cases.map(|case| case.with_only(read))));
                Case::Variant {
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
        let mut statements = self.statements.iter();
        statements.any(|statement| statement.any(holds))
            || self.value.iter().any(|value| value.any(holds))
    }

    pub(crate) fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Block<U, J> {
        let statements = self.statements.into_iter();
        let statements = statements.map(|statement| statement.map(ty, integer, read));
        let value = self.value.map(|value| value.map(ty, integer, read));
        Block {
            statements: statements.collect(),
            value: value.map(Box::new),
        }
    }
}

impl<T, I> Statement<T, I> {
    fn any(&self, holds: &impl Fn(&T) -> bool) -> bool {
        match self {
            Statement::Let(Let { init, .. }) => init.iter().any(|value| value.any(holds)),
            Statement::Evaluate(value) => value.any(holds),
            Statement::Call { arguments, .. } => arguments.iter().any(|value| value.any(holds)),
            Statement::Control(control) => control.any(holds),
            Statement::Return(value) | Statement::Break { value, .. } => {
                value.iter().any(|value| value.any(holds))
            }
            Statement::Continue(_) => false,
            Statement::Assign { value, .. } | Statement::Calculate { value, .. } => {
                value.any(holds)
            }
        }
    }

    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Statement<U, J> {
        match self {
            Statement::Let(Let { local, init }) => {
                let init = init.map(|init| init.map(ty, integer, read));
                Statement::Let(Let { local, init })
            }
            Statement::Evaluate(value) => Statement::Evaluate(value.map(ty, integer, read)),
            Statement::Call {
                function,
                arguments,
            } => {
                let arguments = arguments.into_iter();
                let arguments = arguments.map(|argument| argument.map(ty, integer, read));
                Statement::Call {
                    function,
                    arguments: arguments.collect(),
                }
            }
            Statement::Control(control) => Statement::Control(control.map(ty, integer, read)),
            Statement::Return(value) => {
                Statement::Return(value.map(|value| value.map(ty, integer, read)))
            }
            Statement::Break { target, value } => {
                let value = value.map(|value| value.map(ty, integer, read));
                Statement::Break { target, value }
            }
            Statement::Continue(target) => Statement::Continue(target),
            Statement::Assign { place, value } => Statement::Assign {
                place: place.map(ty),
                value: value.map(ty, integer, read),
            },
            Statement::Calculate {
                place,
                operator,
                value,
            } => Statement::Calculate {
                place: place.map(ty),
                operator,
                value: value.map(ty, integer, read),
            },
        }
    }
}

impl<T> Place<T> {
    fn map<U>(self, ty: &impl Fn(T) -> U) -> Place<U> {
        let fields = self.fields.into_iter();
        let fields = fields.map(|(field, found)| (field, ty(found)));
        Place {
            local: self.local,
            fields: fields.collect(),
        }
    }
}

impl<T, I> Control<T, I> {
    fn any(&self, holds: &impl Fn(&T) -> bool) -> bool {
        match self {
            Control::If {
                condition,
                then,
                otherwise,
            } => condition.any(holds) || then.any(holds) || otherwise.any(holds),
            Control::Match {
                subject,
                arms,
                otherwise,
            } => {
                let otherwise = otherwise.iter().map(|otherwise| &otherwise.body);
                let mut bodies = arms.iter().map(|arm| &arm.body).chain(otherwise);
                subject.any(holds) || bodies.any(|body| body.any(holds))
            }
            Control::Block(block) => block.any(holds),
            Control::Loop { form, body, .. } => {
                form.any(holds) || body.iter().any(|statement| statement.any(holds))
            }
        }
    }

    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Control<U, J> {
        match self {
            Control::If {
                condition,
                then,
                otherwise,
            } => Control::If {
                condition: Box::new(condition.map(ty, integer, read)),
                then: then.map(ty, integer, read),
                otherwise: otherwise.map(ty, integer, read),
            },
            Control::Match {
                subject,
                arms,
                otherwise,
            } => {
                let arms = arms.map(|Arm { cases, body }| Arm {
                    cases: cases.map(|case| case.with_only(read)),
                    body: body.map(ty, integer, read),
                });
                Control::Match {
                    subject: Box::new(subject.map(ty, integer, read)),
                    arms: Box::new(arms),
                    otherwise: otherwise.map(|Otherwise { binding, body }| Otherwise {
                        binding: binding.filter(|local| read.contains(local)),
                        body: body.map(ty, integer, read),
                    }),
                }
            }
            Control::Block(block) => Control::Block(block.map(ty, integer, read)),
            Control::Loop { label, form, body } => {
                let body = body.into_iter();
                let body = body.map(|statement| statement.map(ty, integer, read));
                Control::Loop {
                    label,
                    form: form.map(ty, integer, read),
                    body: body.collect(),
                }
            }
        }
    }
}

impl<T, I> LoopForm<T, I> {
    fn any(&self, holds: &impl Fn(&T) -> bool) -> bool {
        match self {
            LoopForm::Endless => false,
            LoopForm::While(condition) => condition.any(holds),
            LoopForm::For { start, end, .. } => start.any(holds) || end.any(holds),
        }
    }

    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> LoopForm<U, J> {
        match self {
            LoopForm::Endless => LoopForm::Endless,
            LoopForm::While(condition) => {
                LoopForm::While(Box::new(condition.map(ty, integer, read)))
            }
            LoopForm::For {
                variable,
                start,
                limit,
                end,
            } => LoopForm::For {
                variable,
                start: Box::new(start.map(ty, integer, read)),
                limit,
                end: Box::new(end.map(ty, integer, read)),
            },
        }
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
            Kind::Constructed(constructed) => {
                let payload = constructed.payload();
                payload.is_some_and(|payload| payload.any(holds))
            }
            Kind::Control(control) => control.any(holds),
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
                    .map(|(field, value)| (field, value.map(ty, integer, read)))
                    .collect(),
            },
            Kind::Constructed(constructed) => Kind::Constructed(
                constructed.map(|payload| Box::new(payload.map(ty, integer, read)), ty),
            ),
            Kind::StrMethod { method, receiver } => Kind::StrMethod {
                method,
                receiver: Box::new(receiver.map(ty, integer, read)),
            },
            Kind::Field { receiver, field } => Kind::Field {
                receiver: Box::new(receiver.map(ty, integer, read)),
                field,
            },
            Kind::Try { operand, failure } => Kind::Try {
                operand: Box::new(operand.map(ty, integer, read)),
                failure: match failure {
                    Failure::None(value) => Failure::None(ty(value)),
                    Failure::Err(value) => Failure::Err(ty(value)),
                },
            },
            Kind::Control(control) => Kind::Control(control.map(ty, integer, read)),
        };
        Expr {
            ty: ty(self.ty),
            kind,
        }
    }
}
