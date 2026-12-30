use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use crate::at_least_one::AtLeastOne;
use crate::chars::CharFunction;
use crate::collections::{self, Changing, Reading};
use crate::decimal::Decimal;
use crate::floats::{FloatConstant, FloatMethod};
use crate::integers::{IntegerConstant, IntegerMethod};
use crate::library::{Constructor, LastBy, LibraryType, TupleSize};
use crate::method::Method;
use crate::modules::ModuleId;
use crate::names::ExportedName;
use crate::parsed::{ParseError, Parsed};
use crate::primitive::{
    Ability, Arithmetic, Counting, Cut, Derived, Ending, Extreme, Float, Integer, Limit, Operator,
    Padding, PartOf, Presentation, Range, RangeKind, Sign, Stream, Units, Width,
};

#[derive(Debug, PartialEq)]
pub(crate) struct Program {
    pub(crate) main: Option<FunctionId>,
    pub(crate) definitions: Vec<Definition>,
    pub(crate) traits: Vec<Interface>,
    pub(crate) constants: Vec<NamedConstant>,
    pub(crate) functions: Vec<Function>,
    pub(crate) holders: Vec<Holder>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Held {
    pub(crate) ty: TypeId,
    pub(crate) by: TraitId,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Holder {
    pub(crate) held: Held,
    pub(crate) name: ExportedName,
    pub(crate) value: ExportedName,
    pub(crate) methods: Vec<(ExportedName, FunctionId)>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct NamedConstant {
    pub(crate) ty: Type,
    pub(crate) initializer: Function,
    pub(crate) value: Option<Constant>,
}

impl Function {
    pub(crate) fn of(&self) -> Option<(TypeId, Vec<ParameterId>)> {
        let Receiver { local, position } = self.receiver?;
        let ty = match &self.locals[local.0].ty {
            Type::Reference(to) | Type::MutableReference(to) => to,
            ty => ty,
        };
        match (position, ty) {
            (Position::BeforeName, Type::Defined(id, _)) => Some((*id, ty.mentioned())),
            _ => None,
        }
    }
}

impl Program {
    fn every_function(&self) -> impl Iterator<Item = &Function> {
        let constants = self.constants.iter();
        let initializers = constants.map(|constant| &constant.initializer);
        initializers.chain(&self.functions)
    }

    pub(crate) fn names(&self) -> HashSet<ExportedName> {
        let definitions = self.definitions.iter().flat_map(|definition| {
            let inside: Vec<&ExportedName> = match &definition.content {
                Content::Struct { .. } => Vec::new(),
                Content::Units(units) => units.names(),
                Content::Variants { variants, .. } => {
                    variants.iter().map(|(name, _)| name).collect()
                }
            };
            inside.into_iter().chain([&definition.name])
        });
        let traits = self.traits.iter().map(|defined| &defined.name);
        let functions = self.every_function().map(|function| &function.name);
        let holders = self.holders.iter().map(|holder| &holder.name);
        let library = LibraryType::WITH_CONSTRUCTORS.into_iter();
        let library = library.chain(self.library());
        let library = library.flat_map(LibraryType::names);
        let written = definitions.chain(traits).chain(functions);
        let written = written.chain(holders).cloned();
        written.chain(library).collect()
    }

    pub(crate) fn library(&self) -> BTreeSet<LibraryType> {
        let contents = self
            .definitions
            .iter()
            .map(|definition| &definition.content);
        let boxed = contents.clone().any(Content::has_box);
        let used: BTreeSet<LibraryType> = boxed.then_some(LibraryType::Box).into_iter().collect();
        let add = |used, ty: &Type| ty.with_library(used);
        let used = contents.fold(used, |used, content| content.fold(used, &add));
        let methods = self.traits.iter().flat_map(|defined| &defined.methods);
        let declared = methods.flat_map(|method| method.parameters.iter().chain(&method.result));
        let used = declared.fold(used, add);
        let functions = self.every_function();
        functions.fold(used, |used, function| function.fold(used, &add))
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct Definition {
    pub(crate) module: ModuleId,
    pub(crate) name: ExportedName,
    pub(crate) type_parameters: Vec<TypeParameter>,
    pub(crate) content: Content,
    pub(crate) debugged: Option<Debugged>,
    pub(crate) by_hand: Vec<ByHand>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Debugged {
    Struct(Written),
    Units(Vec<(ExportedName, String)>),
    Variants(Vec<(ExportedName, Written)>),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Written {
    pub(crate) name: String,
    pub(crate) fields: WrittenFields,
}

#[derive(Debug, PartialEq)]
pub(crate) enum WrittenFields {
    Unnamed(Vec<(StoredField, Type)>),
    Named(Vec<(String, StoredField, Type)>),
}

impl Definition {
    pub(crate) fn by_hand(&self, derived: Derived) -> Option<&ByHand> {
        let mut by_hand = self.by_hand.iter();
        by_hand.find(|by_hand| by_hand.derived == derived)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ByHand {
    pub(crate) derived: Derived,
    pub(crate) function: FunctionId,
    pub(crate) position: Position,
    pub(crate) parameters: Vec<ParameterId>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Interface {
    pub(crate) module: ModuleId,
    pub(crate) name: ExportedName,
    pub(crate) methods: Vec<InterfaceMethod>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct InterfaceMethod {
    pub(crate) name: ExportedName,
    pub(crate) parameters: Vec<Type>,
    pub(crate) result: Option<Type>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Content {
    Struct {
        fields: Vec<(StoredField, Type)>,
        methods: Vec<DerivedMethod>,
    },
    Units(Units<ExportedName>),
    Variants {
        variants: Vec<(ExportedName, Vec<(ExportedName, Type)>)>,
        methods: Vec<DerivedMethod>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum DerivedMethod {
    Clone(Needed),
    Equality(Needed),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Needed {
    Always(BTreeSet<ParameterId>),
    WithFunctions {
        first: ParameterId,
        more: BTreeSet<ParameterId>,
    },
}

impl Needed {
    pub(crate) fn functions(&self) -> BTreeSet<ParameterId> {
        match self {
            Needed::Always(functions) => functions.clone(),
            Needed::WithFunctions { first, more } => more.iter().chain([first]).copied().collect(),
        }
    }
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
    pub(crate) fn fold<A>(&self, start: A, add: &impl Fn(A, &Type) -> A) -> A {
        match self {
            Content::Struct { fields, .. } => {
                let fields = fields.iter();
                fields.fold(start, |found, (_, ty)| add(found, ty))
            }
            Content::Units(_) => start,
            Content::Variants { variants, .. } => {
                let fields = variants.iter().flat_map(|(_, fields)| fields);
                fields.fold(start, |found, (_, ty)| add(found, ty))
            }
        }
    }

    fn has_box(&self) -> bool {
        match self {
            Content::Struct { fields, .. } => {
                let mut fields = fields.iter();
                fields.any(|(field, _)| field.storage == Storage::Boxed)
            }
            Content::Units(_) | Content::Variants { .. } => false,
        }
    }

    pub(crate) fn needed(&self, derived: Derived) -> Option<&Needed> {
        let methods = match self {
            Content::Struct { methods, .. } | Content::Variants { methods, .. } => &methods[..],
            Content::Units(_) => &[],
        };
        methods.iter().find_map(|method| match (method, derived) {
            (DerivedMethod::Clone(needed), Derived::Clone)
            | (DerivedMethod::Equality(needed), Derived::Equality) => Some(needed),
            (DerivedMethod::Clone(_), Derived::Equality | Derived::Debug)
            | (DerivedMethod::Equality(_), Derived::Clone | Derived::Debug) => None,
        })
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct Function {
    pub(crate) module: ModuleId,
    pub(crate) name: ExportedName,
    pub(crate) type_parameters: Vec<TypeParameter>,
    pub(crate) receiver: Option<Receiver>,
    pub(crate) parameters: Vec<LocalId>,
    pub(crate) functions: PassedFunctions,
    pub(crate) defaults: Vec<Expr<Type>>,
    pub(crate) parsed: Vec<Parsed>,
    pub(crate) locals: Vec<Local<Type>>,
    pub(crate) result: Option<Type>,
    pub(crate) body: Block<Type>,
}

pub(crate) type PassedFunctions = BTreeSet<(ParameterId, Derived)>;

#[derive(Debug, PartialEq)]
pub(crate) struct TypeParameter {
    pub(crate) name: ParameterName,
    pub(crate) constraint: Constraint,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ParameterName {
    Named(String),
    Implementor { parameter: String, written: String },
}

impl ParameterName {
    pub(crate) fn written(&self) -> &str {
        match self {
            ParameterName::Named(written) | ParameterName::Implementor { written, .. } => written,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Constraint {
    pub(crate) ability: Ability,
    pub(crate) traits: BTreeSet<TraitId>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Receiver {
    pub(crate) local: LocalId,
    pub(crate) position: Position,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Position {
    BeforeName,
    FirstParameter,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Passing {
    Value,
    Pointer,
}

impl Function {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &Type) -> A) -> A {
        let locals = self.locals.iter().map(|local| &local.ty);
        let declared = locals.chain(&self.result);
        self.body.fold(declared.fold(start, add), add)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Type<P = ParameterId> {
    Bool,
    Integer(Integer),
    Float(Float),
    Char,
    ExitCode,
    ParseError(ParseError),
    IntErrorKind,
    Str,
    String,
    Defined(TypeId, Vec<Rc<Type<P>>>),
    Object(TraitId),
    Parameter(P),
    Reference(Rc<Type<P>>),
    MutableReference(Rc<Type<P>>),
    Box(Rc<Type<P>>),
    Option(Rc<Type<P>>),
    Result(Rc<Type<P>>, Rc<Type<P>>),
    Vec(Rc<Type<P>>),
    Slice(Rc<Type<P>>),
    HashMap(Rc<Type<P>>, Rc<Type<P>>),
    HashSet(Rc<Type<P>>),
    Unit,
    Tuple(AtLeastOne<Rc<Type<P>>>),
    Function {
        parameters: Vec<Rc<Type<P>>>,
        result: Option<Rc<Type<P>>>,
        effect: Effect,
    },
    Iterator(Rc<Type<P>>, Effect),
    Range(RangeKind, Rc<Type<P>>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Effect {
    Nothing,
    OnlyItself,
    Outside,
    Behind,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum Need {
    Storage,
    Definition(TypeId),
}

pub(crate) struct TooManyParts;

impl Type {
    pub(crate) const MOST_PARTS: usize = 128;
}

impl<P> Type<P> {
    pub(crate) fn inside(self) -> Result<Rc<Self>, TooManyParts> {
        match self.parts() <= <Type>::MOST_PARTS {
            true => Ok(Rc::new(self)),
            false => Err(TooManyParts),
        }
    }

    pub(crate) fn lends_to_change(&self) -> bool {
        match self {
            Type::MutableReference(_) => true,
            Type::Tuple(parts) => parts.iter().any(|part| part.lends_to_change()),
            Type::Option(inside) => inside.lends_to_change(),
            Type::Result(value, _) => value.lends_to_change(),
            _ => false,
        }
    }

    pub(crate) fn inside_of(&self) -> Vec<&Self> {
        match self {
            Type::Bool
            | Type::Integer(_)
            | Type::Float(_)
            | Type::Char
            | Type::ExitCode
            | Type::ParseError(_)
            | Type::IntErrorKind
            | Type::Str
            | Type::String
            | Type::Object(_)
            | Type::Parameter(_)
            | Type::Unit => Vec::new(),
            Type::Defined(_, inside) => inside.iter().map(Rc::as_ref).collect(),
            Type::Tuple(parts) => parts.iter().map(Rc::as_ref).collect(),
            Type::Function {
                parameters, result, ..
            } => parameters.iter().chain(result).map(Rc::as_ref).collect(),
            Type::Reference(inside)
            | Type::MutableReference(inside)
            | Type::Box(inside)
            | Type::Option(inside)
            | Type::Vec(inside)
            | Type::HashSet(inside)
            | Type::Slice(inside)
            | Type::Iterator(inside, _)
            | Type::Range(_, inside) => vec![inside],
            Type::Result(first, second) | Type::HashMap(first, second) => vec![first, second],
        }
    }

    pub(crate) fn key(&self) -> Option<&Self> {
        match self {
            Type::HashMap(key, _) | Type::HashSet(key) => Some(key),
            Type::Bool
            | Type::Integer(_)
            | Type::Float(_)
            | Type::Char
            | Type::ExitCode
            | Type::ParseError(_)
            | Type::IntErrorKind
            | Type::Str
            | Type::String
            | Type::Defined(..)
            | Type::Object(_)
            | Type::Parameter(_)
            | Type::Reference(_)
            | Type::MutableReference(_)
            | Type::Box(_)
            | Type::Option(_)
            | Type::Result(..)
            | Type::Vec(_)
            | Type::Slice(_)
            | Type::Unit
            | Type::Tuple(_)
            | Type::Function { .. }
            | Type::Iterator(..)
            | Type::Range(..) => None,
        }
    }

    pub(crate) fn given<Q>(&self, argument: &impl Fn(&P) -> Type<Q>) -> Type<Q> {
        let given = |ty: &Rc<Self>| Rc::new(ty.given(argument));
        match self {
            Type::Bool => Type::Bool,
            Type::Integer(integer) => Type::Integer(*integer),
            Type::Float(float) => Type::Float(*float),
            Type::Char => Type::Char,
            Type::ExitCode => Type::ExitCode,
            Type::ParseError(error) => Type::ParseError(*error),
            Type::IntErrorKind => Type::IntErrorKind,
            Type::Str => Type::Str,
            Type::String => Type::String,
            Type::Object(id) => Type::Object(*id),
            Type::Unit => Type::Unit,
            Type::Parameter(parameter) => argument(parameter),
            Type::Defined(id, inside) => Type::Defined(*id, inside.iter().map(given).collect()),
            Type::Tuple(parts) => Type::Tuple(parts.borrowed().map(given)),
            Type::Function {
                parameters,
                result,
                effect,
            } => Type::Function {
                parameters: parameters.iter().map(given).collect(),
                result: result.as_ref().map(given),
                effect: *effect,
            },
            Type::Reference(to) => Type::Reference(given(to)),
            Type::MutableReference(to) => Type::MutableReference(given(to)),
            Type::Box(inside) => Type::Box(given(inside)),
            Type::Option(inside) => Type::Option(given(inside)),
            Type::Vec(element) => Type::Vec(given(element)),
            Type::Slice(element) => Type::Slice(given(element)),
            Type::Result(value, error) => Type::Result(given(value), given(error)),
            Type::HashMap(key, value) => Type::HashMap(given(key), given(value)),
            Type::HashSet(member) => Type::HashSet(given(member)),
            Type::Iterator(item, effect) => Type::Iterator(given(item), *effect),
            Type::Range(kind, end) => Type::Range(*kind, given(end)),
        }
    }

    fn parts(&self) -> usize {
        let itself = match self {
            Type::Str | Type::Slice(_) => 0,
            _ => 1,
        };
        let inside = self.inside_of().into_iter();
        itself + inside.map(Type::parts).sum::<usize>()
    }
}

impl Type {
    pub(crate) fn mentioned(&self) -> Vec<ParameterId> {
        match self {
            Type::Parameter(id) => vec![*id],
            ty => {
                let inside = ty.inside_of().into_iter();
                inside.flat_map(Type::mentioned).collect()
            }
        }
    }

    fn with_library(&self, mut used: BTreeSet<LibraryType>) -> BTreeSet<LibraryType> {
        used.extend(match self {
            Type::Option(_) => vec![LibraryType::Option],
            Type::Result(..) => vec![LibraryType::Result],
            Type::Tuple(parts) => vec![LibraryType::Tuple(TupleSize::of(parts))],
            Type::Iterator(..) => vec![LibraryType::Iterator, LibraryType::Option],
            Type::Range(kind, _) => vec![LibraryType::Range(*kind)],
            Type::ParseError(error @ ParseError::Integer) => {
                vec![LibraryType::ParseError(*error), LibraryType::IntErrorKind]
            }
            Type::ParseError(error @ (ParseError::Float | ParseError::Bool)) => {
                vec![LibraryType::ParseError(*error)]
            }
            Type::IntErrorKind => vec![LibraryType::IntErrorKind],
            _ => Vec::new(),
        });
        let inside = self.inside_of().into_iter();
        inside.fold(used, |used, ty| ty.with_library(used))
    }

    pub(crate) fn needs(&self, derived: Derived) -> Vec<Need> {
        match (self, derived) {
            (Type::Reference(_), Derived::Clone) => Vec::new(),
            (
                Type::Box(_) | Type::Vec(_) | Type::HashMap(..) | Type::HashSet(_) | Type::Slice(_),
                _,
            ) => vec![Need::Storage],
            _ => {
                let own = match self {
                    Type::Defined(id, _) => Some(Need::Definition(*id)),
                    _ => None,
                };
                let inside = self.inside_of().into_iter();
                let inside = inside.flat_map(|ty| ty.needs(derived));
                own.into_iter().chain(inside).collect()
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct TypeId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct TraitId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct FunctionId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ParameterId(pub(crate) usize);

#[derive(Debug, PartialEq)]
pub(crate) enum Lookup {
    Element,
    Entry,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Side {
    Ok,
    Err,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Extraction {
    UnwrapOption,
    Ok,
    Err,
}

#[derive(Debug, PartialEq)]
pub(crate) enum ExtractionWith {
    ExpectOption,
    UnwrapOptionOr,
    UnwrapResultOr,
    OkOr,
    MapOption,
    MapResult,
    MapErr,
    AndThenOption,
    AndThenResult,
    UnwrapOptionOrElse,
    UnwrapResultOrElse,
    FilterOption,
    OkOrElse,
    OrElseOption,
    OrElseResult,
    IsSomeAnd,
    IsOkAnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct LocalId(pub(crate) usize);

#[derive(Debug, PartialEq)]
pub(crate) struct Local<T> {
    pub(crate) name: String,
    pub(crate) ty: T,
    pub(crate) usage: Usage,
    pub(crate) changed_by: ChangedBy,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ChangedBy {
    Nothing,
    Statements,
    Closures,
    AfterANewTarget,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Usage {
    Read,
    OnlyChanged,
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
    Destructure {
        pattern: Pattern<T>,
        value: Expr<T, I>,
    },
    Unless {
        matched: MatchedValue<T, I>,
        otherwise: Block<T, I>,
    },
    Evaluate(Expr<T, I>),
    Call(Call<T, I>),
    Control(Control<T, I>),
    Leaving(Control<T, I>),
    Return(Option<Expr<T, I>>),
    Assign {
        place: Place<T, I>,
        value: Expr<T, I>,
    },
    Calculate {
        place: Place<T, I>,
        ty: T,
        operator: Arithmetic,
        value: Expr<T, I>,
    },
    Change {
        place: Place<T, I>,
        change: Change<T, I>,
    },
    Break {
        target: LoopId,
        value: Option<Expr<T, I>>,
    },
    Continue(LoopId),
    Print {
        stream: Stream,
        ending: Ending,
        message: Message<T, I>,
    },
    Panic(Message<T, I>),
    Exit(Expr<T, I>),
    Impossible,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Message<T, I = Integer> {
    pub(crate) arguments: Vec<Expr<T, I>>,
    pub(crate) pieces: Vec<Piece>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DefaultId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ParsedId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ArgumentId(pub(crate) usize);

#[derive(Debug, PartialEq)]
pub(crate) enum Piece {
    Text(String),
    Argument {
        id: ArgumentId,
        presentation: Presentation,
        padding: Option<Padding<ArgumentId>>,
        precision: Option<u16>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) struct Call<T, I = Integer> {
    pub(crate) callee: Callee<T, I>,
    pub(crate) arguments: Vec<Expr<T, I>>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Callee<T, I = Integer> {
    Main,
    Function(Invoked<T>),
    Method {
        receiver: Box<Expr<T, I>>,
        method: Invoked<T>,
    },
    Value(Box<Expr<T, I>>),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Closure<T, I = Integer> {
    pub(crate) copies: Vec<Copied>,
    pub(crate) parameters: Vec<LocalId>,
    pub(crate) result: Option<T>,
    pub(crate) body: Block<T, I>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Copied {
    pub(crate) of: LocalId,
    pub(crate) to: LocalId,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Invoked<T> {
    Plain(ExportedName),
    Generic {
        function: FunctionId,
        type_arguments: Vec<T>,
    },
}

impl<T> Invoked<T> {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        match self {
            Invoked::Plain(_) => start,
            Invoked::Generic { type_arguments, .. } => type_arguments.iter().fold(start, add),
        }
    }

    fn map<U>(self, ty: &impl Fn(T) -> U) -> Invoked<U> {
        match self {
            Invoked::Plain(name) => Invoked::Plain(name),
            Invoked::Generic {
                function,
                type_arguments,
            } => Invoked::Generic {
                function,
                type_arguments: type_arguments.into_iter().map(ty).collect(),
            },
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct ChangingCall<T, I = Integer> {
    pub(crate) position: Position,
    pub(crate) method: Invoked<T>,
    pub(crate) arguments: Vec<Expr<T, I>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LoopId(pub(crate) usize);

#[derive(Debug, PartialEq)]
pub(crate) struct Place<T, I = Integer> {
    pub(crate) root: Root,
    pub(crate) steps: Vec<Step<T, I>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Root {
    Itself(LocalId),
    Behind(LocalId),
}

impl Root {
    pub(crate) fn local(self) -> LocalId {
        match self {
            Root::Itself(local) | Root::Behind(local) => local,
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Lent<T, I = Integer> {
    Place(Place<T, I>),
    Value(Box<Expr<T, I>>),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Step<T, I = Integer> {
    Field(StoredField, T),
    Element(Expr<T, I>),
    Part(Cut<Box<Expr<T, I>>>),
    Unboxed(T),
    Value {
        key: Box<Expr<T, I>>,
        access: Access<Box<Expr<T, I>>>,
        ty: T,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum Access<A> {
    Entry {
        modified_by: Vec<A>,
        inserted: Inserted<A>,
    },
    Unwrapped(Option<A>),
    IfAny,
    Present,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Inserted<A> {
    Value(A),
    MadeBy(A),
}

impl<A> Access<A> {
    pub(crate) fn arguments(&self) -> impl Iterator<Item = &A> {
        let (modified_by, last) = match self {
            Access::Entry {
                modified_by,
                inserted: Inserted::Value(argument) | Inserted::MadeBy(argument),
            } => (&modified_by[..], Some(argument)),
            Access::Unwrapped(message) => (&[][..], message.as_ref()),
            Access::IfAny | Access::Present => (&[][..], None),
        };
        modified_by.iter().chain(last)
    }

    pub(crate) fn borrowed(&self) -> Access<&A> {
        match self {
            Access::Entry {
                modified_by,
                inserted,
            } => Access::Entry {
                modified_by: modified_by.iter().collect(),
                inserted: match inserted {
                    Inserted::Value(value) => Inserted::Value(value),
                    Inserted::MadeBy(function) => Inserted::MadeBy(function),
                },
            },
            Access::Unwrapped(message) => Access::Unwrapped(message.as_ref()),
            Access::IfAny => Access::IfAny,
            Access::Present => Access::Present,
        }
    }

    pub(crate) fn map<B>(self, mut change: impl FnMut(A) -> B) -> Access<B> {
        match self {
            Access::Entry {
                modified_by,
                inserted,
            } => Access::Entry {
                modified_by: modified_by.into_iter().map(&mut change).collect(),
                inserted: match inserted {
                    Inserted::Value(value) => Inserted::Value(change(value)),
                    Inserted::MadeBy(function) => Inserted::MadeBy(change(function)),
                },
            },
            Access::Unwrapped(message) => Access::Unwrapped(message.map(change)),
            Access::IfAny => Access::IfAny,
            Access::Present => Access::Present,
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Change<T, I = Integer> {
    Library(Changing<Box<Expr<T, I>>>),
    Dedup {
        element: T,
    },
    Call(ChangingCall<T, I>),
    ValueIfAny {
        key: Box<Expr<T, I>>,
        by: AtLeastOne<Expr<T, I>>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum Taking<T, I = Integer> {
    Library(collections::Taking<Box<Expr<T, I>>>),
    Call(ChangingCall<T, I>),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Condition<T, I = Integer> {
    pub(crate) before: Vec<Statement<T, I>>,
    pub(crate) checked: Checked<T, I>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Checked<T, I = Integer> {
    Holds(Expr<T, I>),
    Matches(MatchedValue<T, I>),
}

#[derive(Debug, PartialEq)]
pub(crate) struct MatchedValue<T, I = Integer> {
    pub(crate) value: Expr<T, I>,
    pub(crate) cases: AtLeastOne<Case<T>>,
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
    IntegerConstant {
        constant: IntegerConstant,
        of: Integer,
    },
    FloatConstant {
        constant: FloatConstant,
        of: Float,
    },
    CharFunction {
        first: Box<Expr<T, I>>,
        function: CharFunction<Box<Expr<T, I>>>,
    },
    IntegerMethod {
        of: I,
        receiver: Box<Expr<T, I>>,
        method: IntegerMethod<Box<Expr<T, I>>>,
    },
    FloatMethod {
        of: Float,
        receiver: Box<Expr<T, I>>,
        method: FloatMethod<Box<Expr<T, I>>>,
    },
    FromBits {
        of: Float,
        bits: Box<Expr<T, I>>,
    },
    Float(Decimal),
    Character(char),
    Byte(u8),
    Text(String),
    Local(LocalId),
    Borrow(Box<Expr<T, I>>),
    MutableBorrow(Lent<T, I>),
    Dereference(Box<Expr<T, I>>),
    Boxed(Box<Expr<T, I>>),
    Unboxed(Box<Expr<T, I>>),
    ReadOut(Box<Expr<T, I>>),
    Not(Box<Expr<T, I>>),
    Negative(Box<Expr<T, I>>),
    Cast(Box<Expr<T, I>>),
    ExitCode(Box<Expr<T, I>>),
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
    Call(Call<T, I>),
    Unit(ExportedName),
    Constant(ExportedName),
    Struct {
        name: ExportedName,
        fields: Vec<(StoredField, Expr<T, I>)>,
    },
    Update {
        name: ExportedName,
        fields: Vec<(StoredField, Expr<T, I>)>,
        kept: Vec<StoredField>,
        base: Base<T, I>,
    },
    Constructed(Constructed<Box<Expr<T, I>>, T>),
    Formatted(Message<T, I>),
    Clone(Box<Expr<T, I>>),
    Object {
        passing: Passing,
        value: Box<Expr<T, I>>,
    },
    List(Vec<Expr<T, I>>),
    Tuple(Box<AtLeastOne<Expr<T, I>>>),
    Done(Vec<Statement<T, I>>),
    Reserved(Box<Expr<T, I>>),
    Repeated {
        value: Box<Expr<T, I>>,
        count: Box<Expr<T, I>>,
    },
    EmptyMap,
    Default(DefaultId),
    Parsed {
        text: Box<Expr<T, I>>,
        into: ParsedId,
    },
    Taking {
        place: Place<T, I>,
        taking: Taking<T, I>,
    },
    Read {
        receiver: Box<Expr<T, I>>,
        method: Reading<Box<Expr<T, I>>>,
    },
    Lookup {
        lookup: Lookup,
        receiver: Box<Expr<T, I>>,
        sought: Box<Expr<T, I>>,
    },
    Part {
        of: PartOf,
        receiver: Box<Expr<T, I>>,
        cut: Cut<Box<Expr<T, I>>>,
    },
    Is {
        constructor: Constructor,
        receiver: Box<Expr<T, I>>,
    },
    Extracted {
        extraction: Extraction,
        receiver: Box<Expr<T, I>>,
    },
    ExtractedWith {
        extraction: ExtractionWith,
        receiver: Box<Expr<T, I>>,
        argument: Box<Expr<T, I>>,
    },
    Unwrapped {
        side: Side,
        shown: T,
        receiver: Box<Expr<T, I>>,
        message: Option<Box<Expr<T, I>>>,
    },
    Field {
        receiver: Box<Expr<T, I>>,
        field: StoredField,
    },
    Try {
        operand: Box<Expr<T, I>>,
        failure: Failure<T>,
    },
    Matches {
        matched: Box<MatchedValue<T, I>>,
        guard: Option<Box<Expr<T, I>>>,
    },
    Control(Control<T, I>),
    Closure(Closure<T, I>),
    Arguments,
    Iterated(Walk, Box<Expr<T, I>>),
    Range(Cut<Box<Expr<T, I>>>),
    Ranged(Limit, Box<Expr<T, I>>),
    LentRange(LentRange, Box<Expr<T, I>>),
    Counted {
        of: Counted<I>,
        cut: Cut<Box<Expr<T, I>>>,
    },
    Within {
        range: Range<Box<Expr<T, I>>>,
        value: Box<Expr<T, I>>,
    },
    Adapted {
        iterator: Box<Expr<T, I>>,
        adapter: Adapter<Box<Expr<T, I>>>,
    },
    Consumed {
        iterator: Box<Expr<T, I>>,
        consumer: Consumer<Box<Expr<T, I>>>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Walk {
    Elements(Given),
    Enumerated(Given),
    Chars,
    CharIndices,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Given {
    ByValue,
    ByPointer,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum LentRange {
    Excluded,
    From,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Counted<I> {
    Integers(I),
    Chars,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Adapter<A> {
    Alone(AdapterAlone),
    With(AdapterWith, A),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum AdapterAlone {
    Cloned,
    Enumerate,
    Flatten(InTurn),
    Fuse,
    Rev(LastBy),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum InTurn {
    Iterator,
    Elements,
    Option,
    Range(Limit),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum AdapterWith {
    Map,
    Filter,
    FilterMap,
    SkipWhile,
    TakeWhile,
    MapWhile,
    Inspect,
    Zip,
    ZipIndexed,
    Chain,
    Skip,
    Take,
    StepBy,
}

impl<A> Adapter<A> {
    pub(crate) fn argument(&self) -> Option<&A> {
        match self {
            Adapter::Alone(_) => None,
            Adapter::With(_, argument) => Some(argument),
        }
    }

    fn map<B>(self, change: impl FnOnce(A) -> B) -> Adapter<B> {
        match self {
            Adapter::Alone(adapter) => Adapter::Alone(adapter),
            Adapter::With(adapter, argument) => Adapter::With(adapter, change(argument)),
        }
    }
}

pub(crate) type Consumer<A> = Method<ConsumerAlone, ConsumerWith, ConsumerWithTwo, A>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ConsumerAlone {
    Next,
    NextBack(LastBy),
    Count,
    Len,
    Last,
    Extreme(Extreme),
    Total(Total),
    Collect,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ConsumerWith {
    Nth,
    ForEach,
    ExtremeByKey(Extreme),
    Seeking(Seeking),
    Rposition,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ConsumerWithTwo {
    Fold,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Seeking {
    Any,
    All,
    Find,
    FindMap,
    Position,
}

impl Seeking {
    const ALL: [Self; 5] = [
        Seeking::Any,
        Seeking::All,
        Seeking::Find,
        Seeking::FindMap,
        Seeking::Position,
    ];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Seeking::Any => "any",
            Seeking::All => "all",
            Seeking::Find => "find",
            Seeking::FindMap => "find_map",
            Seeking::Position => "position",
        }
    }

    pub(crate) fn named(name: &str) -> Option<Self> {
        let mut seeking = Seeking::ALL.into_iter();
        seeking.find(|seeking| seeking.name() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Total {
    Sum,
    Product,
}

impl Total {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Total::Sum => "sum",
            Total::Product => "product",
        }
    }

    pub(crate) fn named(name: &str) -> Option<Self> {
        let mut totals = [Total::Sum, Total::Product].into_iter();
        totals.find(|total| total.name() == name)
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct FieldPath {
    pub(crate) local: LocalId,
    pub(crate) fields: Vec<StoredField>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Base<T, I = Integer> {
    Place(FieldPath),
    Value(Box<Expr<T, I>>),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Control<T, I = Integer> {
    If {
        conditions: Box<AtLeastOne<Condition<T, I>>>,
        then: Block<T, I>,
        otherwise: Block<T, I>,
    },
    Match {
        subject: Box<Expr<T, I>>,
        arms: Vec<Arm<T, I>>,
        last: LastArm<T, I>,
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
    While(Box<AtLeastOne<Condition<T, I>>>),
    For {
        variable: Option<LocalId>,
        counting: Counting,
        start: Box<Expr<T, I>>,
        limit: Limit,
        end: Box<Expr<T, I>>,
    },
    Each {
        parts: Parts,
        items: Box<Expr<T, I>>,
    },
    Backward {
        parts: Listed,
        items: Box<Expr<T, I>>,
    },
    Lent {
        counting: Counting,
        parts: Listed,
        items: Box<Expr<T, I>>,
    },
    Values {
        variable: Option<LocalId>,
        iterator: Box<Expr<T, I>>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum Parts {
    Listed(Listed),
    Entry {
        key: Option<LocalId>,
        value: Option<LocalId>,
    },
    Member(Option<LocalId>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Listed {
    Element(Option<LocalId>),
    Indexed {
        index: Option<LocalId>,
        element: Option<LocalId>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum Failure<T> {
    None(T),
    Err(T),
    Converted { missing: T, by: ExportedName },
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
    pub(crate) tried: Tried<T, I>,
    pub(crate) body: Block<T, I>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Tried<T, I = Integer> {
    Cases(AtLeastOne<Case<T>>),
    Guarded {
        tries: AtLeastOne<Pattern<T>>,
        guard: Box<Expr<T, I>>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) struct LastArm<T, I = Integer> {
    pub(crate) pattern: Pattern<T>,
    pub(crate) body: Block<T, I>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Constant {
    Bool(bool),
    Integer(Number),
    Float(Decimal),
    Character(char),
    Text(String),
    Unit(ExportedName),
}

impl Constant {
    pub(crate) fn number(&self) -> Option<i128> {
        match self {
            Constant::Integer(number) => number.signed(),
            Constant::Bool(_)
            | Constant::Float(_)
            | Constant::Character(_)
            | Constant::Text(_)
            | Constant::Unit(_) => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Number {
    Digits { sign: Sign, magnitude: u128 },
    Byte(u8),
}

impl From<i128> for Number {
    fn from(number: i128) -> Self {
        let sign = match number {
            0.. => Sign::Positive,
            _ => Sign::Negative,
        };
        let magnitude = number.unsigned_abs();
        Number::Digits { sign, magnitude }
    }
}

impl Number {
    pub(crate) fn signed(self) -> Option<i128> {
        let (sign, magnitude) = self.value();
        let magnitude = i128::try_from(magnitude).ok()?;
        Some(match sign {
            Sign::Positive => magnitude,
            Sign::Negative => -magnitude,
        })
    }

    pub(crate) fn value(self) -> (Sign, u128) {
        match self {
            Number::Digits { sign, magnitude } => (sign, magnitude),
            Number::Byte(value) => (Sign::Positive, value.into()),
        }
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        self.value() == other.value()
    }
}

impl Eq for Number {}

impl Hash for Number {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value().hash(state);
    }
}

impl Ord for Number {
    fn cmp(&self, other: &Self) -> Ordering {
        let ((sign, magnitude), (sign_of_other, other)) = (self.value(), other.value());
        match (sign, sign_of_other) {
            (Sign::Positive, Sign::Positive) => magnitude.cmp(&other),
            (Sign::Positive, Sign::Negative) => Ordering::Greater,
            (Sign::Negative, Sign::Positive) => Ordering::Less,
            (Sign::Negative, Sign::Negative) => other.cmp(&magnitude),
        }
    }
}

impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Fixed<T> {
    Written(T),
    Named(Box<ExportedName>, T),
}

impl<T> Fixed<T> {
    pub(crate) fn value(&self) -> &T {
        match self {
            Fixed::Written(value) | Fixed::Named(_, value) => value,
        }
    }

    pub(crate) fn try_map<U>(&self, change: impl FnOnce(&T) -> Option<U>) -> Option<Fixed<U>> {
        Some(match self {
            Fixed::Written(value) => Fixed::Written(change(value)?),
            Fixed::Named(name, value) => Fixed::Named(name.clone(), change(value)?),
        })
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Ends {
    Integers(Range<Fixed<Number>>),
    Floats(Range<Fixed<Decimal>>),
    Characters(Range<Fixed<char>>),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Case<T> {
    Constant(Fixed<Constant>),
    Range(Ends),
    Constructed(Constructed<Box<Pattern<T>>, ()>),
    Variant {
        of: T,
        name: ExportedName,
        bindings: Vec<Binding>,
        inside: Vec<Inside<T>>,
    },
    Parts {
        bindings: Vec<Binding>,
        inside: AtLeastOne<Inside<T>>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Inward {
    Field(StoredField),
    Behind,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Binding {
    pub(crate) path: Vec<Inward>,
    pub(crate) local: LocalId,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Inside<T> {
    pub(crate) path: Vec<Inward>,
    pub(crate) cases: Box<AtLeastOne<Case<T>>>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Pattern<T> {
    Anything(Vec<Binding>),
    Cases(AtLeastOne<Case<T>>),
}

fn needed(bindings: Vec<Binding>, read: &HashSet<LocalId>) -> Vec<Binding> {
    let bindings = bindings.into_iter();
    let needed = bindings.filter(|binding| read.contains(&binding.local));
    needed.collect()
}

fn bindings<'a, T: 'a>(
    bindings: &[Binding],
    inside: impl IntoIterator<Item = &'a Inside<T>>,
) -> Vec<LocalId> {
    let cases = inside
        .into_iter()
        .flat_map(|Inside { cases, .. }| cases.iter());
    let bound = bindings.iter().map(|binding| binding.local);
    bound.chain(cases.flat_map(Case::bindings)).collect()
}

impl<T> Inside<T> {
    fn map<U>(self, ty: &impl Fn(T) -> U, read: &HashSet<LocalId>) -> Inside<U> {
        Inside {
            path: self.path,
            cases: Box::new(self.cases.map(|case| case.map(ty, read))),
        }
    }
}

impl<T> Pattern<T> {
    pub(crate) fn bindings(&self) -> Vec<LocalId> {
        match self {
            Pattern::Anything(bindings) => bindings.iter().map(|binding| binding.local).collect(),
            Pattern::Cases(cases) => cases.iter().flat_map(Case::bindings).collect(),
        }
    }

    pub(crate) fn cases(&self) -> Vec<&Case<T>> {
        match self {
            Pattern::Anything(_) => Vec::new(),
            Pattern::Cases(cases) => cases.iter().collect(),
        }
    }

    fn map<U>(self, ty: &impl Fn(T) -> U, read: &HashSet<LocalId>) -> Pattern<U> {
        match self {
            Pattern::Anything(bindings) => Pattern::Anything(needed(bindings, read)),
            Pattern::Cases(cases) => Pattern::Cases(cases.map(|case| case.map(ty, read))),
        }
    }
}

impl<T> Case<T> {
    pub(crate) fn inside(&self) -> Vec<&AtLeastOne<Case<T>>> {
        match self {
            Case::Constant(_) | Case::Range(_) => Vec::new(),
            Case::Constructed(constructed) => match constructed.payload().map(Box::as_ref) {
                None | Some(Pattern::Anything(_)) => Vec::new(),
                Some(Pattern::Cases(cases)) => vec![cases],
            },
            Case::Variant { inside, .. } => inside.iter().map(|inside| &*inside.cases).collect(),
            Case::Parts { inside, .. } => inside.iter().map(|inside| &*inside.cases).collect(),
        }
    }

    pub(crate) fn bindings(&self) -> Vec<LocalId> {
        match self {
            Case::Constant(_) | Case::Range(_) => Vec::new(),
            Case::Constructed(constructed) => {
                let payload = constructed.payload().into_iter();
                payload.flat_map(|payload| payload.bindings()).collect()
            }
            Case::Variant {
                bindings: bound,
                inside,
                ..
            } => bindings(bound, inside),
            Case::Parts {
                bindings: bound,
                inside,
            } => bindings(bound, inside.iter()),
        }
    }

    fn map<U>(self, ty: &impl Fn(T) -> U, read: &HashSet<LocalId>) -> Case<U> {
        match self {
            Case::Constant(value) => Case::Constant(value),
            Case::Range(range) => Case::Range(range),
            Case::Constructed(constructed) => {
                let payload = |payload: Box<Pattern<T>>| Box::new(payload.map(ty, read));
                Case::Constructed(constructed.map(payload, |()| ()))
            }
            Case::Variant {
                of,
                name,
                bindings,
                inside,
            } => {
                let inside = inside.into_iter().map(|inside| inside.map(ty, read));
                Case::Variant {
                    of: ty(of),
                    name,
                    bindings: needed(bindings, read),
                    inside: inside.collect(),
                }
            }
            Case::Parts { bindings, inside } => Case::Parts {
                bindings: needed(bindings, read),
                inside: inside.map(|inside| inside.map(ty, read)),
            },
        }
    }
}

impl<T, I> Block<T, I> {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        let statements = self.statements.iter();
        let found = statements.fold(start, |found, statement| statement.fold(found, add));
        let value = self.value.iter();
        value.fold(found, |found, value| value.fold(found, add))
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
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        match self {
            Statement::Let(Let { init: value, .. })
            | Statement::Return(value)
            | Statement::Break { value, .. } => {
                let value = value.iter();
                value.fold(start, |found, value| value.fold(found, add))
            }
            Statement::Evaluate(value)
            | Statement::Destructure { value, .. }
            | Statement::Exit(value) => value.fold(start, add),
            Statement::Unless { matched, otherwise } => {
                otherwise.fold(matched.value.fold(start, add), add)
            }
            Statement::Call(call) => call.fold(start, add),
            Statement::Control(control) | Statement::Leaving(control) => control.fold(start, add),
            Statement::Continue(_) | Statement::Impossible => start,
            Statement::Print { message, .. } | Statement::Panic(message) => {
                message.fold(start, add)
            }
            Statement::Assign { place, value } | Statement::Calculate { place, value, .. } => {
                value.fold(place.fold(start, add), add)
            }
            Statement::Change { place, change } => {
                let found = place.fold(start, add);
                match change {
                    Change::Library(method) => {
                        let arguments = method.arguments().iter();
                        arguments.fold(found, |found, argument| argument.fold(found, add))
                    }
                    Change::Dedup { .. } => found,
                    Change::Call(call) => call.fold(found, add),
                    Change::ValueIfAny { key, by } => {
                        let by = by.iter();
                        by.fold(key.fold(found, add), |found, by| by.fold(found, add))
                    }
                }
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
            Statement::Destructure { pattern, value } => Statement::Destructure {
                pattern: pattern.map(ty, read),
                value: value.map(ty, integer, read),
            },
            Statement::Unless { matched, otherwise } => Statement::Unless {
                matched: matched.map(ty, integer, read),
                otherwise: otherwise.map(ty, integer, read),
            },
            Statement::Evaluate(value) => Statement::Evaluate(value.map(ty, integer, read)),
            Statement::Call(call) => Statement::Call(call.map(ty, integer, read)),
            Statement::Control(control) => Statement::Control(control.map(ty, integer, read)),
            Statement::Leaving(control) => Statement::Leaving(control.map(ty, integer, read)),
            Statement::Return(value) => {
                Statement::Return(value.map(|value| value.map(ty, integer, read)))
            }
            Statement::Break { target, value } => {
                let value = value.map(|value| value.map(ty, integer, read));
                Statement::Break { target, value }
            }
            Statement::Continue(target) => Statement::Continue(target),
            Statement::Print {
                stream,
                ending,
                message,
            } => Statement::Print {
                stream,
                ending,
                message: message.map(ty, integer, read),
            },
            Statement::Panic(message) => Statement::Panic(message.map(ty, integer, read)),
            Statement::Exit(status) => Statement::Exit(status.map(ty, integer, read)),
            Statement::Impossible => Statement::Impossible,
            Statement::Change { place, change } => Statement::Change {
                place: place.map(ty, integer, read),
                change: match change {
                    Change::Library(method) => Change::Library(
                        method.map(|argument| Box::new(argument.map(ty, integer, read))),
                    ),
                    Change::Dedup { element } => Change::Dedup {
                        element: ty(element),
                    },
                    Change::Call(call) => Change::Call(call.map(ty, integer, read)),
                    Change::ValueIfAny { key, by } => Change::ValueIfAny {
                        key: Box::new(key.map(ty, integer, read)),
                        by: by.map(|by| by.map(ty, integer, read)),
                    },
                },
            },
            Statement::Assign { place, value } => Statement::Assign {
                place: place.map(ty, integer, read),
                value: value.map(ty, integer, read),
            },
            Statement::Calculate {
                place,
                ty: calculated,
                operator,
                value,
            } => Statement::Calculate {
                place: place.map(ty, integer, read),
                ty: ty(calculated),
                operator,
                value: value.map(ty, integer, read),
            },
        }
    }
}

impl Piece {
    pub(crate) fn arguments(&self) -> Vec<ArgumentId> {
        match self {
            Piece::Text(_) => Vec::new(),
            Piece::Argument {
                id,
                padding:
                    Some(Padding {
                        width: Width::Argument(width),
                        ..
                    }),
                ..
            } => vec![*id, *width],
            Piece::Argument { id, .. } => vec![*id],
        }
    }
}

impl<T, I> Message<T, I> {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        let arguments = self.arguments.iter();
        arguments.fold(start, |found, argument| argument.fold(found, add))
    }

    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Message<U, J> {
        let arguments = self.arguments.into_iter();
        let arguments = arguments.map(|argument| argument.map(ty, integer, read));
        Message {
            arguments: arguments.collect(),
            pieces: self.pieces,
        }
    }
}

impl<T, I> Call<T, I> {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        let found = match &self.callee {
            Callee::Function(invoked)
            | Callee::Method {
                method: invoked, ..
            } => invoked.fold(start, add),
            Callee::Main | Callee::Value(_) => start,
        };
        let operands = self.operands().into_iter();
        operands.fold(found, |found, operand| operand.fold(found, add))
    }

    pub(crate) fn operands(&self) -> Vec<&Expr<T, I>> {
        let receiver = match &self.callee {
            Callee::Main | Callee::Function(_) => None,
            Callee::Method { receiver, .. } | Callee::Value(receiver) => Some(&**receiver),
        };
        receiver.into_iter().chain(&self.arguments).collect()
    }

    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Call<U, J> {
        let arguments = self.arguments.into_iter();
        let arguments = arguments.map(|argument| argument.map(ty, integer, read));
        Call {
            callee: match self.callee {
                Callee::Main => Callee::Main,
                Callee::Function(function) => Callee::Function(function.map(ty)),
                Callee::Method { receiver, method } => Callee::Method {
                    receiver: Box::new(receiver.map(ty, integer, read)),
                    method: method.map(ty),
                },
                Callee::Value(value) => Callee::Value(Box::new(value.map(ty, integer, read))),
            },
            arguments: arguments.collect(),
        }
    }
}

impl<T, I> ChangingCall<T, I> {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        let arguments = self.arguments.iter();
        arguments.fold(self.method.fold(start, add), |found, argument| {
            argument.fold(found, add)
        })
    }

    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> ChangingCall<U, J> {
        let arguments = self.arguments.into_iter();
        let arguments = arguments.map(|argument| argument.map(ty, integer, read));
        ChangingCall {
            position: self.position,
            method: self.method.map(ty),
            arguments: arguments.collect(),
        }
    }
}

impl<T, I> Place<T, I> {
    pub(crate) fn is_in_box(&self) -> bool {
        let mut steps = self.steps.iter();
        steps.any(|step| matches!(step, Step::Unboxed(_)))
    }

    pub(crate) fn is_in_map(&self) -> bool {
        let mut steps = self.steps.iter();
        steps.any(|step| matches!(step, Step::Value { .. }))
    }

    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        let steps = self.steps.iter();
        steps.fold(start, |found, step| match step {
            Step::Field(..) | Step::Unboxed(_) => found,
            Step::Element(index) => index.fold(found, add),
            Step::Part(cut) => {
                let ends = cut.ends().iter();
                ends.fold(found, |found, end| end.fold(found, add))
            }
            Step::Value { key, access, .. } => {
                let arguments = access.arguments();
                arguments.fold(key.fold(found, add), |found, argument| {
                    argument.fold(found, add)
                })
            }
        })
    }

    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Place<U, J> {
        let steps = self.steps.into_iter().map(|step| match step {
            Step::Field(field, found) => Step::Field(field, ty(found)),
            Step::Unboxed(inside) => Step::Unboxed(ty(inside)),
            Step::Element(index) => Step::Element(index.map(ty, integer, read)),
            Step::Part(cut) => Step::Part(cut.map(|end| Box::new(end.map(ty, integer, read)))),
            Step::Value {
                key,
                access,
                ty: value,
            } => Step::Value {
                key: Box::new(key.map(ty, integer, read)),
                access: access.map(|argument| Box::new(argument.map(ty, integer, read))),
                ty: ty(value),
            },
        });
        Place {
            root: self.root,
            steps: steps.collect(),
        }
    }
}

impl<T, I> Control<T, I> {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        match self {
            Control::If {
                conditions,
                then,
                otherwise,
            } => {
                let found = then.fold(conditions.fold(start, add), add);
                otherwise.fold(found, add)
            }
            Control::Match {
                subject,
                arms,
                last,
            } => {
                let arms = arms.iter();
                let found = arms.fold(subject.fold(start, add), |found, arm| arm.fold(found, add));
                last.body.fold(found, add)
            }
            Control::Block(block) => block.fold(start, add),
            Control::Loop { form, body, .. } => {
                let body = body.iter();
                body.fold(form.fold(start, add), |found, statement| {
                    statement.fold(found, add)
                })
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
                conditions,
                then,
                otherwise,
            } => Control::If {
                conditions: Box::new(conditions.map(|condition| condition.map(ty, integer, read))),
                then: then.map(ty, integer, read),
                otherwise: otherwise.map(ty, integer, read),
            },
            Control::Match {
                subject,
                arms,
                last: LastArm { pattern, body },
            } => {
                let arms = arms.into_iter();
                Control::Match {
                    subject: Box::new(subject.map(ty, integer, read)),
                    arms: arms.map(|arm| arm.map(ty, integer, read)).collect(),
                    last: LastArm {
                        pattern: pattern.map(ty, read),
                        body: body.map(ty, integer, read),
                    },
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

impl<T, I> AtLeastOne<Condition<T, I>> {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        self.iter().fold(start, |found, condition| {
            let before = condition.before.iter();
            let found = before.fold(found, |found, statement| statement.fold(found, add));
            let (Checked::Holds(value) | Checked::Matches(MatchedValue { value, .. })) =
                &condition.checked;
            value.fold(found, add)
        })
    }
}

impl<T, I> Condition<T, I> {
    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Condition<U, J> {
        let before = self.before.into_iter();
        let before = before.map(|statement| statement.map(ty, integer, read));
        Condition {
            before: before.collect(),
            checked: match self.checked {
                Checked::Holds(value) => Checked::Holds(value.map(ty, integer, read)),
                Checked::Matches(matched) => Checked::Matches(matched.map(ty, integer, read)),
            },
        }
    }
}

impl<T, I> MatchedValue<T, I> {
    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> MatchedValue<U, J> {
        MatchedValue {
            value: self.value.map(ty, integer, read),
            cases: self.cases.map(|case| case.map(ty, read)),
        }
    }
}

impl<T, I> Tried<T, I> {
    pub(crate) fn bindings(&self) -> Vec<LocalId> {
        match self {
            Tried::Cases(cases) => cases.iter().flat_map(Case::bindings).collect(),
            Tried::Guarded { tries, .. } => tries.iter().flat_map(Pattern::bindings).collect(),
        }
    }

    pub(crate) fn cases(&self) -> Vec<&Case<T>> {
        match self {
            Tried::Cases(cases) => cases.iter().collect(),
            Tried::Guarded { tries, .. } => tries.iter().flat_map(Pattern::cases).collect(),
        }
    }
}

impl<T, I> Arm<T, I> {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        let found = match &self.tried {
            Tried::Cases(_) => start,
            Tried::Guarded { guard, .. } => guard.fold(start, add),
        };
        self.body.fold(found, add)
    }

    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Arm<U, J> {
        Arm {
            tried: match self.tried {
                Tried::Cases(cases) => Tried::Cases(cases.map(|case| case.map(ty, read))),
                Tried::Guarded { tries, guard } => Tried::Guarded {
                    tries: tries.map(|pattern| pattern.map(ty, read)),
                    guard: Box::new(guard.map(ty, integer, read)),
                },
            },
            body: self.body.map(ty, integer, read),
        }
    }
}

impl<T, I> From<Expr<T, I>> for Base<T, I> {
    fn from(base: Expr<T, I>) -> Self {
        match base.field_path() {
            Some(path) => Base::Place(path),
            None => Base::Value(Box::new(base)),
        }
    }
}

impl<T, I> Base<T, I> {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        match self {
            Base::Place(_) => start,
            Base::Value(value) => value.fold(start, add),
        }
    }

    fn map<U, J>(
        self,
        ty: &impl Fn(T) -> U,
        integer: &impl Fn(I) -> J,
        read: &HashSet<LocalId>,
    ) -> Base<U, J> {
        match self {
            Base::Place(path) => Base::Place(path),
            Base::Value(value) => Base::Value(Box::new(value.map(ty, integer, read))),
        }
    }
}

impl<T, I> LoopForm<T, I> {
    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        match self {
            LoopForm::Endless => start,
            LoopForm::While(conditions) => conditions.fold(start, add),
            LoopForm::For {
                start: first, end, ..
            } => end.fold(first.fold(start, add), add),
            LoopForm::Each { items, .. }
            | LoopForm::Backward { items, .. }
            | LoopForm::Lent { items, .. } => items.fold(start, add),
            LoopForm::Values { iterator, .. } => iterator.fold(start, add),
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
            LoopForm::While(conditions) => {
                let conditions = conditions.map(|condition| condition.map(ty, integer, read));
                LoopForm::While(Box::new(conditions))
            }
            LoopForm::For {
                variable,
                counting,
                start,
                limit,
                end,
            } => LoopForm::For {
                variable,
                counting,
                start: Box::new(start.map(ty, integer, read)),
                limit,
                end: Box::new(end.map(ty, integer, read)),
            },
            LoopForm::Each { parts, items } => LoopForm::Each {
                parts,
                items: Box::new(items.map(ty, integer, read)),
            },
            LoopForm::Backward { parts, items } => LoopForm::Backward {
                parts,
                items: Box::new(items.map(ty, integer, read)),
            },
            LoopForm::Lent {
                counting,
                parts,
                items,
            } => LoopForm::Lent {
                counting,
                parts,
                items: Box::new(items.map(ty, integer, read)),
            },
            LoopForm::Values { variable, iterator } => LoopForm::Values {
                variable,
                iterator: Box::new(iterator.map(ty, integer, read)),
            },
        }
    }
}

pub(crate) enum Reached<'a, T, I> {
    Local(LocalId),
    Within(&'a Expr<T, I>),
    InElement(&'a Expr<T, I>),
    InPart(&'a Expr<T, I>),
    Value,
}

impl<'a, T, I> Reached<'a, T, I> {
    pub(crate) fn through(self) -> Option<&'a Expr<T, I>> {
        match self {
            Reached::Within(place) | Reached::InElement(place) | Reached::InPart(place) => {
                Some(place)
            }
            Reached::Local(_) | Reached::Value => None,
        }
    }
}

impl<T, I> Expr<T, I> {
    pub(crate) fn reached(&self) -> Reached<'_, T, I> {
        match &self.kind {
            Kind::Local(local) => Reached::Local(*local),
            Kind::Field { receiver, .. }
            | Kind::Dereference(receiver)
            | Kind::Unboxed(receiver)
            | Kind::ReadOut(receiver) => Reached::Within(receiver),
            Kind::Lookup { receiver, .. } => Reached::InElement(receiver),
            Kind::Part { receiver, .. } => Reached::InPart(receiver),
            Kind::Bool(..)
            | Kind::Integer { .. }
            | Kind::IntegerConstant { .. }
            | Kind::FloatConstant { .. }
            | Kind::CharFunction { .. }
            | Kind::IntegerMethod { .. }
            | Kind::FloatMethod { .. }
            | Kind::FromBits { .. }
            | Kind::Float(..)
            | Kind::Character(..)
            | Kind::Byte(..)
            | Kind::Text(..)
            | Kind::Borrow(..)
            | Kind::MutableBorrow(..)
            | Kind::Boxed(..)
            | Kind::Not(..)
            | Kind::Negative(..)
            | Kind::Cast(..)
            | Kind::ExitCode(..)
            | Kind::Arithmetic { .. }
            | Kind::Binary { .. }
            | Kind::Call(..)
            | Kind::Unit(..)
            | Kind::Constant(..)
            | Kind::Struct { .. }
            | Kind::Update { .. }
            | Kind::Constructed(..)
            | Kind::Formatted(..)
            | Kind::Clone(..)
            | Kind::Object { .. }
            | Kind::List(..)
            | Kind::Tuple(..)
            | Kind::Done(..)
            | Kind::Reserved(..)
            | Kind::Repeated { .. }
            | Kind::EmptyMap
            | Kind::Default(..)
            | Kind::Parsed { .. }
            | Kind::Taking { .. }
            | Kind::Read { .. }
            | Kind::Is { .. }
            | Kind::Extracted { .. }
            | Kind::ExtractedWith { .. }
            | Kind::Unwrapped { .. }
            | Kind::Try { .. }
            | Kind::Matches { .. }
            | Kind::Control(..)
            | Kind::Closure(..)
            | Kind::Arguments
            | Kind::Iterated(..)
            | Kind::Range(..)
            | Kind::Ranged(..)
            | Kind::LentRange(..)
            | Kind::Counted { .. }
            | Kind::Within { .. }
            | Kind::Adapted { .. }
            | Kind::Consumed { .. } => Reached::Value,
        }
    }

    pub(crate) fn lent_by_map(&self) -> Option<&Place<T, I>> {
        match &self.kind {
            Kind::MutableBorrow(Lent::Place(place)) if place.is_in_map() => Some(place),
            _ => None,
        }
    }

    pub(crate) fn is_inside_a_local(&self) -> bool {
        match self.reached() {
            Reached::Local(_) => true,
            Reached::Within(place) => place.is_inside_a_local(),
            Reached::InElement(_) | Reached::InPart(_) | Reached::Value => false,
        }
    }

    fn field_path(&self) -> Option<FieldPath> {
        match &self.kind {
            Kind::Local(local) => Some(FieldPath {
                local: *local,
                fields: Vec::new(),
            }),
            Kind::Borrow(operand) | Kind::Dereference(operand) => operand.field_path(),
            Kind::Field { receiver, field } => {
                let mut path = receiver.field_path()?;
                path.fields.push(field.clone());
                Some(path)
            }
            _ => None,
        }
    }

    fn fold<A>(&self, start: A, add: &impl Fn(A, &T) -> A) -> A {
        let found = add(start, &self.ty);
        match &self.kind {
            Kind::Bool(_)
            | Kind::Integer { .. }
            | Kind::IntegerConstant { .. }
            | Kind::FloatConstant { .. }
            | Kind::Float(_)
            | Kind::Character(_)
            | Kind::Byte(_)
            | Kind::Text(_)
            | Kind::Local(_)
            | Kind::Unit(_)
            | Kind::Constant(_)
            | Kind::EmptyMap
            | Kind::Arguments
            | Kind::Default(_) => found,
            Kind::CharFunction { first, function } => {
                let arguments = function.arguments().iter();
                arguments.fold(first.fold(found, add), |found, argument| {
                    argument.fold(found, add)
                })
            }
            Kind::IntegerMethod {
                receiver, method, ..
            } => {
                let arguments = method.arguments().iter();
                arguments.fold(receiver.fold(found, add), |found, argument| {
                    argument.fold(found, add)
                })
            }
            Kind::FloatMethod {
                receiver, method, ..
            } => {
                let arguments = method.arguments().iter();
                arguments.fold(receiver.fold(found, add), |found, argument| {
                    argument.fold(found, add)
                })
            }
            Kind::Read { receiver, method } => {
                let arguments = method.arguments().iter();
                arguments.fold(receiver.fold(found, add), |found, argument| {
                    argument.fold(found, add)
                })
            }
            Kind::Part { receiver, cut, .. } => {
                let ends = cut.ends().iter();
                ends.fold(receiver.fold(found, add), |found, end| end.fold(found, add))
            }
            Kind::MutableBorrow(Lent::Place(place)) => place.fold(found, add),
            Kind::MutableBorrow(Lent::Value(value)) => value.fold(found, add),
            Kind::Taking { place, taking } => {
                let found = place.fold(found, add);
                match taking {
                    Taking::Library(method) => {
                        let arguments = method.arguments().iter();
                        arguments.fold(found, |found, argument| argument.fold(found, add))
                    }
                    Taking::Call(call) => call.fold(found, add),
                }
            }
            Kind::Borrow(operand)
            | Kind::Clone(operand)
            | Kind::Dereference(operand)
            | Kind::Boxed(operand)
            | Kind::Unboxed(operand)
            | Kind::ReadOut(operand)
            | Kind::Not(operand)
            | Kind::Negative(operand)
            | Kind::Cast(operand)
            | Kind::FromBits { bits: operand, .. }
            | Kind::ExitCode(operand)
            | Kind::Reserved(operand)
            | Kind::Object { value: operand, .. }
            | Kind::Is {
                receiver: operand, ..
            }
            | Kind::Extracted {
                receiver: operand, ..
            }
            | Kind::Field {
                receiver: operand, ..
            }
            | Kind::Parsed { text: operand, .. }
            | Kind::Try { operand, .. }
            | Kind::Iterated(_, operand)
            | Kind::Ranged(_, operand)
            | Kind::LentRange(_, operand) => operand.fold(found, add),
            Kind::Consumed { iterator, consumer } => {
                let arguments = consumer.arguments().iter();
                arguments.fold(iterator.fold(found, add), |found, argument| {
                    argument.fold(found, add)
                })
            }
            Kind::Adapted { iterator, adapter } => {
                let argument = adapter.argument().into_iter();
                argument.fold(iterator.fold(found, add), |found, argument| {
                    argument.fold(found, add)
                })
            }
            Kind::Arithmetic { left, right, .. }
            | Kind::Binary { left, right, .. }
            | Kind::Lookup {
                receiver: left,
                sought: right,
                ..
            }
            | Kind::ExtractedWith {
                receiver: left,
                argument: right,
                ..
            }
            | Kind::Repeated {
                value: left,
                count: right,
            } => right.fold(left.fold(found, add), add),
            Kind::Range(cut) | Kind::Counted { cut, .. } => {
                let ends = cut.ends().iter();
                ends.fold(found, |found, end| end.fold(found, add))
            }
            Kind::Within { range, value } => {
                let operands = range.ends().chain([value]);
                operands.fold(found, |found, operand| operand.fold(found, add))
            }
            Kind::Unwrapped {
                receiver, message, ..
            } => {
                let message = message.iter();
                message.fold(receiver.fold(found, add), |found, message| {
                    message.fold(found, add)
                })
            }
            Kind::Call(call) => call.fold(found, add),
            Kind::Formatted(message) => message.fold(found, add),
            Kind::Done(statements) => {
                let statements = statements.iter();
                statements.fold(found, |found, statement| statement.fold(found, add))
            }
            Kind::Tuple(parts) => {
                let parts = parts.iter();
                parts.fold(found, |found, part| part.fold(found, add))
            }
            Kind::List(values) => {
                let values = values.iter();
                values.fold(found, |found, value| value.fold(found, add))
            }
            Kind::Struct { fields, .. } => {
                let fields = fields.iter();
                fields.fold(found, |found, (_, value)| value.fold(found, add))
            }
            Kind::Update { fields, base, .. } => {
                let fields = fields.iter();
                fields.fold(base.fold(found, add), |found, (_, value)| {
                    value.fold(found, add)
                })
            }
            Kind::Constructed(constructed) => {
                let payload = constructed.payload().into_iter();
                payload.fold(found, |found, payload| payload.fold(found, add))
            }
            Kind::Matches { matched, guard } => {
                let found = matched.value.fold(found, add);
                let guard = guard.iter();
                guard.fold(found, |found, guard| guard.fold(found, add))
            }
            Kind::Control(control) => control.fold(found, add),
            Kind::Closure(closure) => closure.body.fold(found, add),
        }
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
            Kind::IntegerConstant { constant, of } => Kind::IntegerConstant { constant, of },
            Kind::FloatConstant { constant, of } => Kind::FloatConstant { constant, of },
            Kind::CharFunction { first, function } => Kind::CharFunction {
                first: Box::new(first.map(ty, integer, read)),
                function: function.map(|argument| Box::new(argument.map(ty, integer, read))),
            },
            Kind::IntegerMethod {
                of,
                receiver,
                method,
            } => Kind::IntegerMethod {
                of: integer(of),
                receiver: Box::new(receiver.map(ty, integer, read)),
                method: method.map(|argument| Box::new(argument.map(ty, integer, read))),
            },
            Kind::FloatMethod {
                of,
                receiver,
                method,
            } => Kind::FloatMethod {
                of,
                receiver: Box::new(receiver.map(ty, integer, read)),
                method: method.map(|argument| Box::new(argument.map(ty, integer, read))),
            },
            Kind::FromBits { of, bits } => Kind::FromBits {
                of,
                bits: Box::new(bits.map(ty, integer, read)),
            },
            Kind::Float(value) => Kind::Float(value),
            Kind::Character(value) => Kind::Character(value),
            Kind::Byte(value) => Kind::Byte(value),
            Kind::Text(value) => Kind::Text(value),
            Kind::Local(local) => Kind::Local(local),
            Kind::Borrow(operand) => Kind::Borrow(Box::new(operand.map(ty, integer, read))),
            Kind::MutableBorrow(lent) => Kind::MutableBorrow(match lent {
                Lent::Place(place) => Lent::Place(place.map(ty, integer, read)),
                Lent::Value(value) => Lent::Value(Box::new(value.map(ty, integer, read))),
            }),
            Kind::Dereference(operand) => {
                Kind::Dereference(Box::new(operand.map(ty, integer, read)))
            }
            Kind::Boxed(operand) => Kind::Boxed(Box::new(operand.map(ty, integer, read))),
            Kind::Unboxed(operand) => Kind::Unboxed(Box::new(operand.map(ty, integer, read))),
            Kind::ReadOut(operand) => Kind::ReadOut(Box::new(operand.map(ty, integer, read))),
            Kind::Not(operand) => Kind::Not(Box::new(operand.map(ty, integer, read))),
            Kind::Negative(operand) => Kind::Negative(Box::new(operand.map(ty, integer, read))),
            Kind::Cast(operand) => Kind::Cast(Box::new(operand.map(ty, integer, read))),
            Kind::ExitCode(operand) => Kind::ExitCode(Box::new(operand.map(ty, integer, read))),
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
            Kind::Call(call) => Kind::Call(call.map(ty, integer, read)),
            Kind::Unit(name) => Kind::Unit(name),
            Kind::Constant(name) => Kind::Constant(name),
            Kind::Struct { name, fields } => Kind::Struct {
                name,
                fields: fields
                    .into_iter()
                    .map(|(field, value)| (field, value.map(ty, integer, read)))
                    .collect(),
            },
            Kind::Update {
                name,
                fields,
                kept,
                base,
            } => Kind::Update {
                name,
                fields: fields
                    .into_iter()
                    .map(|(field, value)| (field, value.map(ty, integer, read)))
                    .collect(),
                kept,
                base: base.map(ty, integer, read),
            },
            Kind::Constructed(constructed) => Kind::Constructed(
                constructed.map(|payload| Box::new(payload.map(ty, integer, read)), ty),
            ),
            Kind::Object { passing, value } => Kind::Object {
                passing,
                value: Box::new(value.map(ty, integer, read)),
            },
            Kind::Formatted(message) => Kind::Formatted(message.map(ty, integer, read)),
            Kind::Clone(operand) => Kind::Clone(Box::new(operand.map(ty, integer, read))),
            Kind::EmptyMap => Kind::EmptyMap,
            Kind::Default(id) => Kind::Default(id),
            Kind::Parsed { text, into } => Kind::Parsed {
                text: Box::new(text.map(ty, integer, read)),
                into,
            },
            Kind::Reserved(count) => Kind::Reserved(Box::new(count.map(ty, integer, read))),
            Kind::Repeated { value, count } => Kind::Repeated {
                value: Box::new(value.map(ty, integer, read)),
                count: Box::new(count.map(ty, integer, read)),
            },
            Kind::Taking { place, taking } => Kind::Taking {
                place: place.map(ty, integer, read),
                taking: match taking {
                    Taking::Library(method) => Taking::Library(
                        method.map(|argument| Box::new(argument.map(ty, integer, read))),
                    ),
                    Taking::Call(call) => Taking::Call(call.map(ty, integer, read)),
                },
            },
            Kind::List(elements) => {
                let elements = elements.into_iter();
                let elements = elements.map(|element| element.map(ty, integer, read));
                Kind::List(elements.collect())
            }
            Kind::Tuple(parts) => {
                let parts = parts.map(|part| part.map(ty, integer, read));
                Kind::Tuple(Box::new(parts))
            }
            Kind::Done(statements) => {
                let statements = statements.into_iter();
                let statements = statements.map(|statement| statement.map(ty, integer, read));
                Kind::Done(statements.collect())
            }
            Kind::Read { receiver, method } => Kind::Read {
                receiver: Box::new(receiver.map(ty, integer, read)),
                method: method.map(|argument| Box::new(argument.map(ty, integer, read))),
            },
            Kind::Lookup {
                lookup,
                receiver,
                sought,
            } => Kind::Lookup {
                lookup,
                receiver: Box::new(receiver.map(ty, integer, read)),
                sought: Box::new(sought.map(ty, integer, read)),
            },
            Kind::Part { of, receiver, cut } => Kind::Part {
                of,
                receiver: Box::new(receiver.map(ty, integer, read)),
                cut: cut.map(|end| Box::new(end.map(ty, integer, read))),
            },
            Kind::Is {
                constructor,
                receiver,
            } => Kind::Is {
                constructor,
                receiver: Box::new(receiver.map(ty, integer, read)),
            },
            Kind::Extracted {
                extraction,
                receiver,
            } => Kind::Extracted {
                extraction,
                receiver: Box::new(receiver.map(ty, integer, read)),
            },
            Kind::ExtractedWith {
                extraction,
                receiver,
                argument,
            } => Kind::ExtractedWith {
                extraction,
                receiver: Box::new(receiver.map(ty, integer, read)),
                argument: Box::new(argument.map(ty, integer, read)),
            },
            Kind::Unwrapped {
                side,
                shown,
                receiver,
                message,
            } => Kind::Unwrapped {
                side,
                shown: ty(shown),
                receiver: Box::new(receiver.map(ty, integer, read)),
                message: message.map(|message| Box::new(message.map(ty, integer, read))),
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
                    Failure::Converted { missing, by } => Failure::Converted {
                        missing: ty(missing),
                        by,
                    },
                },
            },
            Kind::Matches { matched, guard } => {
                let guard = guard.map(|guard| Box::new(guard.map(ty, integer, read)));
                Kind::Matches {
                    matched: Box::new(matched.map(ty, integer, read)),
                    guard,
                }
            }
            Kind::Control(control) => Kind::Control(control.map(ty, integer, read)),
            Kind::Arguments => Kind::Arguments,
            Kind::Iterated(walk, source) => {
                Kind::Iterated(walk, Box::new(source.map(ty, integer, read)))
            }
            Kind::Ranged(limit, range) => {
                Kind::Ranged(limit, Box::new(range.map(ty, integer, read)))
            }
            Kind::LentRange(lent, range) => {
                Kind::LentRange(lent, Box::new(range.map(ty, integer, read)))
            }
            Kind::Range(cut) => Kind::Range(cut.map(|end| Box::new(end.map(ty, integer, read)))),
            Kind::Counted { of, cut } => Kind::Counted {
                of: match of {
                    Counted::Integers(of) => Counted::Integers(integer(of)),
                    Counted::Chars => Counted::Chars,
                },
                cut: cut.map(|end| Box::new(end.map(ty, integer, read))),
            },
            Kind::Within { range, value } => Kind::Within {
                range: range.map(|end| Box::new(end.map(ty, integer, read))),
                value: Box::new(value.map(ty, integer, read)),
            },
            Kind::Adapted { iterator, adapter } => Kind::Adapted {
                iterator: Box::new(iterator.map(ty, integer, read)),
                adapter: adapter.map(|argument| Box::new(argument.map(ty, integer, read))),
            },
            Kind::Consumed { iterator, consumer } => Kind::Consumed {
                iterator: Box::new(iterator.map(ty, integer, read)),
                consumer: consumer.map(|argument| Box::new(argument.map(ty, integer, read))),
            },
            Kind::Closure(Closure {
                copies,
                parameters,
                result,
                body,
            }) => {
                let copies = copies.into_iter();
                let copies = copies.filter(|copied| read.contains(&copied.to));
                Kind::Closure(Closure {
                    copies: copies.collect(),
                    parameters,
                    result: result.map(ty),
                    body: body.map(ty, integer, read),
                })
            }
        };
        Expr {
            ty: ty(self.ty),
            kind,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_given_with_arguments_then_returns_them_in_place_of_the_parameters() {
        let first = || Rc::new(Type::Parameter(ParameterId(0)));
        let second = || Rc::new(Type::Parameter(ParameterId(1)));
        let bool = || Rc::new(Type::Bool);
        let char = || Rc::new(Type::Char);
        let function = |parameter, result| Type::Function {
            parameters: vec![parameter],
            result: Some(result),
            effect: Effect::Nothing,
        };
        let cases = [
            (Type::Bool, Type::Bool),
            (Type::Integer(Integer::U16), Type::Integer(Integer::U16)),
            (Type::Float(Float::F32), Type::Float(Float::F32)),
            (Type::Char, Type::Char),
            (
                Type::ParseError(ParseError::Float),
                Type::ParseError(ParseError::Float),
            ),
            (Type::IntErrorKind, Type::IntErrorKind),
            (Type::Str, Type::Str),
            (Type::String, Type::String),
            (Type::Object(TraitId(3)), Type::Object(TraitId(3))),
            (Type::Unit, Type::Unit),
            (Type::Box(second()), Type::Box(char())),
            (Type::Parameter(ParameterId(0)), Type::Bool),
            (Type::Parameter(ParameterId(1)), Type::Char),
            (
                Type::Defined(TypeId(2), vec![second(), first()]),
                Type::Defined(TypeId(2), vec![char(), bool()]),
            ),
            (function(first(), second()), function(bool(), char())),
            (
                Type::Tuple(AtLeastOne::new(vec![second(), first()]).unwrap()),
                Type::Tuple(AtLeastOne::new(vec![char(), bool()]).unwrap()),
            ),
            (Type::Reference(first()), Type::Reference(bool())),
            (
                Type::MutableReference(first()),
                Type::MutableReference(bool()),
            ),
            (Type::Option(second()), Type::Option(char())),
            (Type::Vec(first()), Type::Vec(bool())),
            (Type::Slice(second()), Type::Slice(char())),
            (
                Type::Range(RangeKind::Included, second()),
                Type::Range(RangeKind::Included, char()),
            ),
            (
                Type::Iterator(first(), Effect::Outside),
                Type::Iterator(bool(), Effect::Outside),
            ),
            (
                Type::Result(second(), first()),
                Type::Result(char(), bool()),
            ),
            (
                Type::HashMap(first(), second()),
                Type::HashMap(bool(), char()),
            ),
            (Type::HashSet(second()), Type::HashSet(char())),
        ];
        for (ty, expected) in cases {
            assert_eq!(
                ty.given(&|id| [Type::Bool, Type::Char][id.0].clone()),
                expected,
                "{ty:?}"
            );
        }
    }
}
