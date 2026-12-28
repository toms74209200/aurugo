use crate::at_least_one::AtLeastOne;
use crate::decimal::Decimal;
use crate::primitive::{
    Arithmetic, Ending, Extent, Operator, Padding, Presentation, Range, Sign, Stream,
};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Name {
    pub(crate) line: usize,
    pub(crate) text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct QualifiedName {
    pub(crate) line: usize,
    pub(crate) qualifier: Vec<String>,
    pub(crate) name: String,
}

impl QualifiedName {
    pub(crate) fn is_own(&self) -> bool {
        self.segments() == ["Self"]
    }

    pub(crate) fn segments(&self) -> Vec<&str> {
        let segments = self.qualifier.iter().chain([&self.name]);
        segments.map(String::as_str).collect()
    }
}

impl std::fmt::Display for QualifiedName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.segments().join("::"))
    }
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct File {
    pub(crate) modules: Vec<Visible<Module>>,
    pub(crate) items: ModuleItems,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Module {
    pub(crate) name: Name,
    pub(crate) body: ModuleBody,
}

#[derive(Debug, PartialEq)]
pub(crate) enum ModuleBody {
    Here(File),
    Elsewhere,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Use {
    pub(crate) path: QualifiedName,
    pub(crate) imported: Imported,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Imported {
    Named(String),
    Nothing,
    Everything,
}

impl std::fmt::Display for Use {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.path.fmt(f)?;
        match self.imported {
            Imported::Named(_) | Imported::Nothing => Ok(()),
            Imported::Everything => f.write_str("::*"),
        }
    }
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct ModuleItems {
    pub(crate) uses: Vec<Visible<Use>>,
    pub(crate) constants: Vec<Visible<Constant>>,
    pub(crate) definitions: Vec<Visible<Definition>>,
    pub(crate) traits: Vec<Visible<Trait>>,
    pub(crate) implementations: Vec<Implementation>,
    pub(crate) functions: Vec<Visible<Function>>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Visible<T> {
    pub(crate) visibility: Visibility,
    pub(crate) item: T,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Visibility {
    Module,
    Parent,
    Crate,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Constant {
    pub(crate) name: Name,
    pub(crate) ty: Type,
    pub(crate) value: Expr,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Definition {
    pub(crate) derives: Vec<Vec<QualifiedName>>,
    pub(crate) representation: Vec<Name>,
    pub(crate) name: Name,
    pub(crate) generics: Generics,
    pub(crate) content: Content,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Content {
    Struct(Fields<Type, Field>),
    Enum(Vec<Variant>),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Variant {
    pub(crate) name: Name,
    pub(crate) form: VariantForm,
}

#[derive(Debug, PartialEq)]
pub(crate) enum VariantForm {
    Fields(Fields<Type, Field>),
    Discriminant(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Fields<Positional, Named> {
    Unit,
    Tuple(Vec<Positional>),
    Named(Vec<Named>),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Field {
    pub(crate) name: Name,
    pub(crate) ty: Type,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Function {
    pub(crate) signature: Signature,
    pub(crate) body: Block,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Signature {
    pub(crate) name: Name,
    pub(crate) generics: Generics,
    pub(crate) parameters: Vec<Parameter>,
    pub(crate) result: Option<Type>,
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Generics {
    pub(crate) parameters: Vec<Bounded>,
    pub(crate) conditions: Vec<Bounded>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Bounded {
    pub(crate) name: Name,
    pub(crate) bounds: Vec<Bound>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Bound {
    pub(crate) name: QualifiedName,
    pub(crate) arguments: BoundArguments,
}

#[derive(Debug, PartialEq)]
pub(crate) enum BoundArguments {
    Listed(Vec<BoundArgument>),
    Function(FunctionType),
}

#[derive(Debug, PartialEq)]
pub(crate) struct FunctionType {
    pub(crate) parameters: Vec<Type>,
    pub(crate) result: Option<Type>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum BoundArgument {
    Type(Type),
    Assigned(Name, Type),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Trait {
    pub(crate) name: Name,
    pub(crate) generics: Generics,
    pub(crate) supertraits: Vec<Bound>,
    pub(crate) functions: Vec<AssociatedFunction<Option<Block>>>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Implementation {
    pub(crate) generics: Generics,
    pub(crate) of: NamedType,
    pub(crate) implemented: Option<NamedType>,
    pub(crate) constants: Vec<Constant>,
    pub(crate) functions: Vec<Visible<AssociatedFunction>>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct AssociatedFunction<Body = Block> {
    pub(crate) receiver: Option<Receiver>,
    pub(crate) signature: Signature,
    pub(crate) body: Body,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Receiver {
    Value,
    Reference,
    Changing,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Parameter {
    pub(crate) pattern: Pattern,
    pub(crate) ty: ParameterType,
}

#[derive(Debug, PartialEq)]
pub(crate) enum ParameterType {
    Type(Type),
    Implementor(Vec<Bound>),
    ReferenceToImplementor(Vec<Bound>),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Type {
    Value(Box<NamedType>),
    Reference(Box<NamedType>),
    Slice {
        line: usize,
        element: Box<Type>,
    },
    Object(Box<Object>),
    ReferenceToObject(Box<Object>),
    Unit {
        line: usize,
    },
    ReferenceToUnit {
        line: usize,
    },
    Tuple {
        line: usize,
        parts: Box<AtLeastOne<Type>>,
    },
    ReferenceToTuple {
        line: usize,
        parts: Box<AtLeastOne<Type>>,
    },
    MutableReference {
        line: usize,
        to: Box<Type>,
    },
    MutableReferenceToSlice {
        line: usize,
        element: Box<Type>,
    },
    Omitted {
        line: usize,
    },
    ReferenceToOmitted {
        line: usize,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Object {
    pub(crate) of: NamedType,
    pub(crate) more: Vec<NamedType>,
}

impl Type {
    pub(crate) fn line(&self) -> usize {
        match self {
            Type::Value(named) | Type::Reference(named) => named.name.line,
            Type::Slice { line, .. }
            | Type::Unit { line }
            | Type::ReferenceToUnit { line }
            | Type::Tuple { line, .. }
            | Type::ReferenceToTuple { line, .. }
            | Type::MutableReference { line, .. }
            | Type::MutableReferenceToSlice { line, .. }
            | Type::Omitted { line }
            | Type::ReferenceToOmitted { line } => *line,
            Type::Object(object) | Type::ReferenceToObject(object) => object.of.name.line,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NamedType {
    pub(crate) name: QualifiedName,
    pub(crate) arguments: Vec<Type>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Segment {
    pub(crate) name: Name,
    pub(crate) arguments: Vec<Type>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Block {
    pub(crate) uses: Vec<Use>,
    pub(crate) constants: Vec<Constant>,
    pub(crate) statements: Vec<Statement>,
    pub(crate) value: Option<Box<Expr>>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Statement {
    Let(Let),
    Expression(Expr),
    Unit(Expr),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Let {
    pub(crate) pattern: Box<Pattern>,
    pub(crate) ty: Option<Type>,
    pub(crate) init: Option<Init>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Init {
    pub(crate) value: Expr,
    pub(crate) otherwise: Option<Block>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Expr {
    pub(crate) line: usize,
    pub(crate) kind: Kind,
}

impl Expr {
    pub(crate) fn is_inside_a_local(&self) -> bool {
        match &self.kind {
            Kind::Local(_) => true,
            Kind::Field { receiver, .. }
            | Kind::Index { receiver, .. }
            | Kind::Part { receiver, .. }
            | Kind::Dereference(receiver) => receiver.is_inside_a_local(),
            Kind::Bool(..)
            | Kind::Integer { .. }
            | Kind::Float { .. }
            | Kind::Character(..)
            | Kind::Byte(..)
            | Kind::Text(..)
            | Kind::Unit
            | Kind::Tuple(..)
            | Kind::Borrow(..)
            | Kind::MutableBorrow(..)
            | Kind::Not(..)
            | Kind::Negative(..)
            | Kind::Cast { .. }
            | Kind::Arithmetic { .. }
            | Kind::Binary { .. }
            | Kind::Range(..)
            | Kind::Path { .. }
            | Kind::Update { .. }
            | Kind::Macro(..)
            | Kind::Method { .. }
            | Kind::Try { .. }
            | Kind::If { .. }
            | Kind::Match { .. }
            | Kind::Block(..)
            | Kind::Return(..)
            | Kind::Assign { .. }
            | Kind::Calculate { .. }
            | Kind::Loop { .. }
            | Kind::Break { .. }
            | Kind::Continue { .. }
            | Kind::Closure(..)
            | Kind::Call { .. } => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Path {
    pub(crate) of: Option<PathOwner>,
    pub(crate) last: Segment,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PathOwner {
    Named(NamedType),
    Implementor {
        ty: Box<Type>,
        implemented: NamedType,
    },
}

impl Path {
    pub(crate) fn qualifier(&self) -> Vec<&str> {
        match &self.of {
            None => Vec::new(),
            Some(PathOwner::Named(of)) => of.name.segments(),
            Some(PathOwner::Implementor { implemented, .. }) => implemented.name.segments(),
        }
    }

    pub(crate) fn segments(&self) -> Vec<&str> {
        let of = self.qualifier().into_iter();
        of.chain([self.last.name.text.as_str()]).collect()
    }
}

impl std::fmt::Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.segments().join("::"))
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Kind {
    Bool(bool),
    Integer {
        magnitude: u128,
        suffix: Option<String>,
    },
    Float {
        value: Decimal,
        suffix: Option<String>,
    },
    Character(char),
    Byte(u8),
    Text(String),
    Unit,
    Tuple(Box<AtLeastOne<Expr>>),
    Local(String),
    Borrow(Box<Expr>),
    MutableBorrow(Box<Expr>),
    Dereference(Box<Expr>),
    Not(Box<Expr>),
    Negative(Box<Expr>),
    Cast {
        operand: Box<Expr>,
        target: Type,
    },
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
    Range(Extent<Box<Expr>>),
    Path {
        path: Path,
        fields: Fields<Expr, (Name, Expr)>,
    },
    Update {
        path: Path,
        fields: Vec<(Name, Expr)>,
        base: Box<Expr>,
    },
    Macro(Macro),
    Method {
        receiver: Box<Expr>,
        method: Segment,
        arguments: Vec<Expr>,
    },
    Index {
        receiver: Box<Expr>,
        index: Box<Expr>,
    },
    Part {
        receiver: Box<Expr>,
        extent: Extent<Box<Expr>>,
    },
    Field {
        receiver: Box<Expr>,
        field: Name,
    },
    Try {
        operand: Box<Expr>,
        line: usize,
    },
    If {
        conditions: Box<AtLeastOne<Condition>>,
        then: Block,
        otherwise: Block,
    },
    Match {
        subject: Box<Expr>,
        arms: Vec<Arm>,
    },
    Block(Block),
    Return(Option<Box<Expr>>),
    Assign {
        place: Box<Expr>,
        value: Box<Expr>,
    },
    Calculate {
        place: Box<Expr>,
        operator: Arithmetic,
        value: Box<Expr>,
    },
    Loop {
        label: Option<Name>,
        form: LoopForm,
        body: Block,
    },
    Break {
        label: Option<Name>,
        value: Option<Box<Expr>>,
    },
    Continue {
        label: Option<Name>,
    },
    Closure(Closure),
    Call {
        callee: Box<Expr>,
        arguments: Vec<Expr>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) struct Closure {
    pub(crate) capturing: Capturing,
    pub(crate) parameters: Vec<ClosureParameter>,
    pub(crate) result: Option<Type>,
    pub(crate) body: Box<Expr>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Capturing {
    AsUsed,
    ByMove,
}

#[derive(Debug, PartialEq)]
pub(crate) struct ClosureParameter {
    pub(crate) pattern: Pattern,
    pub(crate) ty: Option<Type>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Condition {
    Holds(Expr),
    Matches(Box<Matched>),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Matched {
    pub(crate) alternatives: AtLeastOne<Pattern>,
    pub(crate) value: Expr,
}

#[derive(Debug, PartialEq)]
pub(crate) enum LoopForm {
    Endless,
    While(Box<AtLeastOne<Condition>>),
    For {
        pattern: Box<AtLeastOne<Pattern>>,
        over: Box<Expr>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) enum Macro {
    Vec(Elements),
    Format(Message),
    Print {
        stream: Stream,
        ending: Ending,
        message: Message,
    },
    Panic(Message),
    Matches {
        matched: Box<Matched>,
        guard: Option<Box<Expr>>,
    },
    Other(String),
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Message {
    pub(crate) pieces: Vec<Piece>,
    pub(crate) arguments: Vec<Argument>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Piece {
    Text(String),
    Placeholder(Placeholder),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Placeholder {
    pub(crate) line: usize,
    pub(crate) argument: Reference,
    pub(crate) form: PlaceholderForm,
}

#[derive(Debug, PartialEq)]
pub(crate) enum PlaceholderForm {
    Supported {
        presentation: Presentation,
        padding: Option<Padding<Reference>>,
        precision: Option<u16>,
    },
    Unsupported(String),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Reference {
    At(u16),
    Named(String),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Argument {
    pub(crate) name: Option<String>,
    pub(crate) value: Expr,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Elements {
    Listed(Vec<Expr>),
    Repeated { value: Box<Expr>, count: Box<Expr> },
}

#[derive(Debug, PartialEq)]
pub(crate) struct Arm {
    pub(crate) alternatives: AtLeastOne<Pattern>,
    pub(crate) guard: Option<Expr>,
    pub(crate) value: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Pattern {
    pub(crate) line: usize,
    pub(crate) form: PatternForm,
}

impl Pattern {
    pub(crate) fn name(&self) -> Option<&str> {
        match &self.form {
            PatternForm::Binding(name) | PatternForm::Captured { name, .. } => Some(name),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PatternForm {
    Wildcard,
    Binding(String),
    Captured {
        capture: Capture,
        name: String,
        inside: Box<Pattern>,
    },
    Reference(Box<Pattern>),
    MutableReference(Box<Pattern>),
    Grouped(Box<AtLeastOne<Pattern>>),
    Tuple(Vec<Listed<AtLeastOne<Pattern>>>),
    Bool(bool),
    Literal(Literal),
    Range(Range<RangeEnd>),
    Text(String),
    Path {
        path: Path,
        fields: FieldPatterns,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Capture {
    Itself,
    Value,
    Reference,
    MutableReference,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Literal {
    Integer(Number),
    Float(Float),
    Character(char),
    Byte(u8),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum RangeEnd {
    Literal(Literal),
    Path(Path),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Float {
    pub(crate) written: String,
    pub(crate) value: Decimal,
    pub(crate) suffix: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Number {
    pub(crate) sign: Sign,
    pub(crate) magnitude: u128,
    pub(crate) suffix: Option<String>,
}

pub(crate) type FieldPatterns =
    Fields<Listed<AtLeastOne<Pattern>>, Listed<(Name, AtLeastOne<Pattern>)>>;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Listed<T> {
    Field(T),
    Rest,
}
