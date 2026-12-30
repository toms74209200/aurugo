pub(crate) mod mark;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Formatter, Result};

use crate::at_least_one::AtLeastOne;
use crate::characters::{
    ALPHABETIC, ESCAPED, INVISIBLE, LOWERCASE, NUMERIC, UPPERCASE, WHITESPACE,
};
use crate::decimal::Decimal;
use crate::floats::MathConstant;
use crate::library::{
    Back, Constructor, Length, LibraryType, NEW_BOX, Shared, TupleFunction, TupleSize,
};
use crate::modules::ModuleId;
use crate::names::{ExportedName, HelperName, LocalName, Package, PackageName, Predeclared};
use crate::parsed::ParseError;
use crate::primitive::{
    Ability, Bitwise, Counting, Derived, Direction, Division, Ending, Equality, Extreme, Float,
    Integer, Layout, Logical, Operator, Ordering, RangeKind, Sign, Stream, Units, Width,
};

#[derive(Debug, PartialEq)]
pub(crate) struct File {
    pub(crate) package: PackageName,
    pub(crate) definitions: Vec<Definition>,
    pub(crate) constants: Vec<Constant>,
    pub(crate) functions: Vec<Function>,
    pub(crate) main: Option<Vec<Statement>>,
    pub(crate) packages: BTreeSet<Package>,
}

impl From<&PackageName> for File {
    fn from(package: &PackageName) -> Self {
        File {
            package: package.clone(),
            definitions: Vec::new(),
            constants: Vec::new(),
            functions: Vec::new(),
            main: None,
            packages: BTreeSet::new(),
        }
    }
}

pub(crate) enum Part {
    Definition(Definition),
    Constant(Constant),
    Function(Function),
    Main(Vec<Statement>),
}

impl File {
    pub(crate) fn with(mut self, part: Part, packages: BTreeSet<Package>) -> Self {
        self.packages.extend(packages);
        match part {
            Part::Definition(definition) => self.definitions.push(definition),
            Part::Constant(constant) => self.constants.push(constant),
            Part::Function(function) => self.functions.push(function),
            Part::Main(body) => self.main = Some(body),
        }
        self
    }
}

pub(crate) struct Output {
    pub(crate) files: BTreeMap<ModuleId, File>,
    pub(crate) shared: BTreeSet<Shared>,
}

pub(crate) struct SharedFile<'a> {
    pub(crate) package: &'a PackageName,
    pub(crate) shared: Shared,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Definition {
    pub(crate) name: ExportedName,
    pub(crate) type_parameters: Vec<TypeParameter>,
    pub(crate) content: Content,
    pub(crate) derived: Vec<DerivedMethods>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DerivedMethods {
    pub(crate) functions: Vec<(LocalName, Type)>,
    pub(crate) methods: Methods,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Methods {
    Clone(Vec<Method>),
    Equality(Vec<EqualMethod>),
    Debug {
        format: LocalName,
        methods: Vec<Method>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Method {
    pub(crate) of: Instance,
    pub(crate) receiver: LocalName,
    pub(crate) body: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct EqualMethod {
    pub(crate) other: LocalName,
    pub(crate) method: Method,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Content {
    Struct(Vec<(ExportedName, Type)>),
    Constants(Units<ExportedName>),
    Interface(Vec<(ExportedName, Vec<(ExportedName, Type)>)>),
    Methods(Vec<InterfaceMethod>),
}

#[derive(Debug, PartialEq)]
pub(crate) struct InterfaceMethod {
    pub(crate) name: ExportedName,
    pub(crate) parameters: Vec<Type>,
    pub(crate) result: Option<Type>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Constant {
    pub(crate) kept: Kept,
    pub(crate) name: ExportedName,
    pub(crate) ty: Type,
    pub(crate) value: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Kept {
    Constant,
    Variable,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Function {
    pub(crate) name: ExportedName,
    pub(crate) type_parameters: Vec<TypeParameter>,
    pub(crate) receiver: Option<(LocalName, Type)>,
    pub(crate) parameters: Vec<(LocalName, Type)>,
    pub(crate) result: Option<Type>,
    pub(crate) body: Vec<Statement>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct TypeParameter {
    pub(crate) name: ExportedName,
    pub(crate) constraint: Constraint,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Constraint {
    pub(crate) ability: Ability,
    pub(crate) traits: BTreeSet<ExportedName>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Instance {
    pub(crate) name: ExportedName,
    pub(crate) arguments: Vec<Type>,
}

impl From<ExportedName> for Instance {
    fn from(name: ExportedName) -> Self {
        let arguments = Vec::new();
        Instance { name, arguments }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Type {
    Bool,
    Integer(Integer),
    Float(Float),
    Rune,
    String,
    Empty,
    Named(Instance),
    Option(Box<Type>),
    Result(Box<Type>, Box<Type>),
    Box(Box<Type>),
    Slice(Box<Type>),
    Map(Box<Type>, Box<Type>),
    Pointer(Box<Type>),
    Function {
        derived: Derived,
        of: Box<Type>,
    },
    Closure {
        parameters: Vec<Type>,
        result: Option<Box<Type>>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Statement {
    Var {
        name: LocalName,
        ty: Type,
        init: Expr,
    },
    Declare {
        name: LocalName,
        ty: Type,
    },
    Assign {
        place: Target,
        value: Expr,
    },
    Append {
        place: Target,
        value: Expr,
    },
    Discard(Expr),
    Call {
        callee: Callee,
        arguments: Vec<Expr>,
    },
    Return(Option<Expr>),
    If(Box<If>),
    Switch {
        subject: Expr,
        cases: Vec<(AtLeastOne<Expr>, Vec<Statement>)>,
        otherwise: Vec<Statement>,
    },
    TypeSwitch {
        name: Option<LocalName>,
        subject: Expr,
        cases: Vec<(AtLeastOne<Instance>, Vec<Statement>)>,
        otherwise: Vec<Statement>,
    },
    ConditionSwitch {
        cases: Vec<(AtLeastOne<Expr>, Vec<Statement>)>,
        otherwise: Vec<Statement>,
    },
    Assert {
        value: Option<LocalName>,
        holds: LocalName,
        subject: Expr,
        variant: Instance,
    },
    Panic(Expr),
    Exit(Expr),
    Print {
        stream: Stream,
        printed: Printed,
    },
    Block(Vec<Statement>),
    For {
        label: Option<LocalName>,
        clause: Clause,
        body: Vec<Statement>,
    },
    Break(Option<LocalName>),
    Continue(Option<LocalName>),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct If {
    pub(crate) condition: Expr,
    pub(crate) then: Vec<Statement>,
    pub(crate) otherwise: Else,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Else {
    Nothing,
    If(Box<If>),
    Block(Box<AtLeastOne<Statement>>),
}

impl From<Vec<Statement>> for Else {
    fn from(statements: Vec<Statement>) -> Self {
        match AtLeastOne::new(statements) {
            None => Else::Nothing,
            Some(AtLeastOne {
                first: Statement::If(only),
                more,
            }) if more.is_empty() => Else::If(only),
            Some(statements) => Else::Block(Box::new(statements)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Clause {
    Endless,
    While(Expr),
    Range {
        variable: Option<LocalName>,
        over: Expr,
    },
    Each {
        key: Option<LocalName>,
        value: Option<LocalName>,
        items: Expr,
    },
    Count {
        counting: Counting,
        counter: LocalName,
        start: Expr,
        end: CountOperand,
        limit: CountLimit,
    },
    Steps(Box<Steps>),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Steps {
    pub(crate) counter: LocalName,
    pub(crate) start: Expr,
    pub(crate) end: CountOperand,
    pub(crate) step: CountOperand,
    pub(crate) limit: StepLimit,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum CountOperand {
    InPlace(Expr),
    Saved(LocalName, Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum CountLimit {
    Excluded,
    Included,
    IncludedExtreme { more: LocalName },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum StepLimit {
    Excluded,
    ExcludedExtreme,
    Included,
    IncludedExtreme { more: LocalName },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Target {
    Variable(LocalName),
    Pointee(Box<Target>),
    Field { of: Box<Target>, field: Member },
    Element { of: Box<Target>, index: Expr },
    Part { of: Box<Target>, cut: Cut },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Cut {
    From(Expr),
    By(HelperName, Box<[Expr; 2]>),
}

impl Cut {
    pub(crate) fn map(self, mut change: impl FnMut(Expr) -> Expr) -> Self {
        match self {
            Cut::From(start) => Cut::From(change(start)),
            Cut::By(helper, ends) => Cut::By(helper, Box::new(ends.map(change))),
        }
    }

    pub(crate) fn part_of(self, receiver: Expr) -> Expr {
        match self {
            Cut::From(start) => Expr::Rest {
                receiver: Box::new(receiver),
                start: Box::new(start),
            },
            Cut::By(helper, ends) => Expr::Call {
                callee: Callee::Helper {
                    helper,
                    type_argument: None,
                },
                arguments: std::iter::once(receiver).chain(*ends).collect(),
            },
        }
    }
}

impl From<LocalName> for Target {
    fn from(variable: LocalName) -> Self {
        Target::Variable(variable)
    }
}

impl From<&Target> for Expr {
    fn from(target: &Target) -> Self {
        match target {
            Target::Variable(name) => Expr::Local(name.clone()),
            Target::Pointee(pointer) => Expr::Pointee(Box::new(Expr::from(pointer.as_ref()))),
            Target::Field { of, field } => Expr::Field {
                receiver: Box::new(Expr::from(of.as_ref())),
                field: field.clone(),
            },
            Target::Element { of, index } => Expr::Index {
                receiver: Box::new(Expr::from(of.as_ref())),
                index: Box::new(index.clone()),
            },
            Target::Part { of, cut } => cut.clone().part_of(Expr::from(of.as_ref())),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Member {
    Exported(ExportedName),
    Value,
    Error,
    IsSome,
    IsOk,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expr {
    Bool(bool),
    Integer {
        sign: Sign,
        magnitude: u128,
    },
    Named(NamedNumber),
    Float(Decimal),
    Character(char),
    Byte(u8),
    Text(String),
    Local(LocalName),
    Pointee(Box<Expr>),
    Constant(ExportedName),
    Not(Box<Expr>),
    Binary {
        operator: Operator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Joined {
        operator: Logical,
        first: Box<Expr>,
        more: Box<AtLeastOne<Expr>>,
    },
    Concatenated {
        left: Box<Expr>,
        right: Box<Expr>,
    },
    OfFloats {
        operator: FloatOperator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Division {
        operator: Division,
        dividend: Box<Expr>,
        divisor: Divisor,
    },
    Call {
        callee: Callee,
        arguments: Vec<Expr>,
    },
    Bitwise {
        operator: Bitwise,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Shifted {
        direction: Direction,
        value: Box<Expr>,
        count: ShiftCount,
    },
    Position(Box<Expr>),
    Complement(Box<Expr>),
    Negative(Box<Expr>),
    Struct {
        item: Instance,
        fields: Vec<(ExportedName, Expr)>,
    },
    Field {
        receiver: Box<Expr>,
        field: Member,
    },
    Unboxed(Box<Expr>),
    Pointer(Box<Expr>),
    Literal {
        ty: Type,
        values: Vec<Expr>,
    },
    Index {
        receiver: Box<Expr>,
        index: Box<Expr>,
    },
    Rest {
        receiver: Box<Expr>,
        start: Box<Expr>,
    },
    Function {
        derived: Derived,
        by: Derivation,
    },
    Formatted(Vec<Format>),
    DebugFormat(Box<DebugFormat>),
    Item(ExportedName),
    Unicode(UnicodeFunction),
    Helper(HelperName),
    Closure(Closure),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DebugFormat {
    pub(crate) layout: Layout,
    pub(crate) has_sign: bool,
    pub(crate) padding: Option<DebugPadding>,
    pub(crate) precision: Option<u16>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DebugPadding {
    pub(crate) has_zeros: bool,
    pub(crate) width: Width<Expr>,
    pub(crate) fill: char,
    pub(crate) pad: Option<HelperName>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Closure {
    pub(crate) parameters: Vec<(LocalName, Type)>,
    pub(crate) result: Option<Type>,
    pub(crate) body: Vec<Statement>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum FloatOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Printed {
    Value(Option<Expr>, Ending),
    Format(Vec<Format>),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Format {
    Text(String),
    Value(Verb, Expr),
    Padded(Padded, Width<Expr>, Verb, Expr),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Verb {
    Integer,
    Character,
    Text,
    TextUpTo(u16),
    Value,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Padded {
    Start,
    End,
    Zeros,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Callee {
    Main,
    Item(Instance),
    Method {
        receiver: Box<Expr>,
        method: Instance,
    },
    Value(Box<Expr>),
    Helper {
        helper: HelperName,
        type_argument: Option<Type>,
    },
    Len,
    LenOfMap,
    Extreme(Extreme),
    Compare,
    Bits(BitsFunction, Integer),
    Append,
    AppendAll,
    Delete,
    CopyEntries,
    Repeat,
    Reverse,
    Sort,
    Compact,
    Backward,
    Contains,
    IsSorted,
    ConcatSlices,
    ConcatChars,
    Strings(StringsFunction),
    Math(MathFunction),
    Unicode(UnicodeFunction),
    Sprint,
    Derived {
        derived: Derived,
        by: Derivation,
    },
    Conversion(Type),
    Constructor {
        constructor: Constructor,
        type_argument: Option<Type>,
    },
    NewBox,
    New,
    Make(Type),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum BitsFunction {
    OnesCount,
    LeadingZeros,
    TrailingZeros,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum StringsFunction {
    Join,
    TrimSpace,
    TrimLeftFunc,
    TrimRightFunc,
    Map,
    Repeat,
    Contains,
    ContainsAny,
    ContainsFunc,
    Index,
    IndexAny,
    IndexFunc,
    LastIndex,
    LastIndexAny,
    LastIndexFunc,
    HasPrefix,
    HasSuffix,
    CutPrefix,
    CutSuffix,
    Trim,
    TrimLeft,
    TrimRight,
    ReplaceAll,
    Fields,
    Split,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum UnicodeFunction {
    IsControl,
    IsSpace,
    IsSurrogate,
    IsValid,
    LengthInUtf8,
    LengthInUtf16,
}

impl UnicodeFunction {
    pub(crate) fn package(self) -> Package {
        match self {
            UnicodeFunction::IsControl | UnicodeFunction::IsSpace => Package::Unicode,
            UnicodeFunction::IsValid | UnicodeFunction::LengthInUtf8 => Package::Utf8,
            UnicodeFunction::IsSurrogate | UnicodeFunction::LengthInUtf16 => Package::Utf16,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum MathFunction {
    Mod,
    Inf,
    Abs,
    Sqrt,
    Floor,
    Ceil,
    Trunc,
    Round,
    RoundToEven,
    Copysign,
    FusedMultiplyAdd,
    IsNan,
    IsInf,
    Signbit,
    Bits(Float),
    FromBits(Float),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Derivation {
    Defined {
        of: Type,
        by: Box<Definer>,
        functions: Vec<Derivation>,
    },
    Slice(Type),
    Map(Type, Type),
    Parts(Whole),
    Shown(HelperName, Box<Derivation>),
    Tuple(Box<AtLeastOne<Derivation>>),
    Function(LocalName),
    Plain {
        helper: HelperName,
        of: Option<Type>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Definer {
    Derived,
    Method(ExportedName),
    Function(Instance),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Whole {
    Option(Box<Derivation>),
    Result(Box<Derivation>, Box<Derivation>),
    Slice(Box<Derivation>),
    Box(Box<Derivation>),
    Map { key: Key, value: Box<Derivation> },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Key {
    Type(Type),
    Function(Box<Derivation>),
}

impl Whole {
    pub(crate) fn helper(&self, derived: Derived) -> HelperName {
        match (self, derived) {
            (Whole::Option(_), Derived::Clone) => HelperName::CloneOptions,
            (Whole::Option(_), Derived::Equality) => HelperName::EqualOptions,
            (Whole::Option(_), Derived::Debug) => HelperName::DebugOptions,
            (Whole::Result(..), Derived::Clone) => HelperName::CloneResults,
            (Whole::Result(..), Derived::Equality) => HelperName::EqualResults,
            (Whole::Result(..), Derived::Debug) => HelperName::DebugResults,
            (Whole::Slice(_), Derived::Clone) => HelperName::CloneSlices,
            (Whole::Slice(_), Derived::Equality) => HelperName::EqualSlices,
            (Whole::Slice(_), Derived::Debug) => HelperName::DebugSlices,
            (Whole::Box(_), Derived::Clone) => HelperName::CloneBoxes,
            (Whole::Box(_), Derived::Equality) => HelperName::EqualBoxes,
            (Whole::Box(_), Derived::Debug) => HelperName::DebugBoxes,
            (Whole::Map { .. }, Derived::Clone) => HelperName::CloneMaps,
            (Whole::Map { .. }, Derived::Equality) => HelperName::EqualMaps,
            (Whole::Map { .. }, Derived::Debug) => HelperName::DebugMaps,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum NamedNumber {
    Limit(Limit),
    UintSize,
    Float(Sign, NamedFloat),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum NamedFloat {
    Math(MathConstant),
    Largest(Float),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Limit {
    extreme: Extreme,
    pub(crate) of: Integer,
}

impl Limit {
    pub(crate) fn new(extreme: Extreme, of: Integer) -> Option<Self> {
        match extreme {
            Extreme::Min if !of.is_signed() => None,
            _ => Some(Limit { extreme, of }),
        }
    }

    pub(crate) fn number(self) -> Option<i128> {
        let numbers = match self.of {
            Integer::Isize | Integer::Usize => return None,
            of => of.numbers(),
        };
        Some(match self.extreme {
            Extreme::Min => *numbers.start(),
            Extreme::Max => *numbers.end(),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Divisor {
    sign: Sign,
    magnitude: u128,
}

impl Divisor {
    pub(crate) fn new(sign: Sign, magnitude: u128) -> Option<Self> {
        match (sign, magnitude) {
            (_, 0) | (Sign::Negative, 1) => None,
            _ => Some(Divisor { sign, magnitude }),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ShiftCount(u128);

impl ShiftCount {
    pub(crate) fn new(shifted: Integer, sign: Sign, magnitude: u128) -> Option<Self> {
        match sign {
            Sign::Positive if magnitude < shifted.width() => Some(ShiftCount(magnitude)),
            _ => None,
        }
    }

    pub(crate) fn largest_constant(&self, direction: Direction, magnitude: u128) -> u128 {
        match direction {
            Direction::Left => magnitude.saturating_mul(1 << self.0),
            Direction::Right => magnitude,
        }
    }
}

impl Display for File {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        writeln!(f, "package {}", self.package)?;
        let packages: Vec<String> = self.packages.iter().map(Package::path).collect();
        match packages.as_slice() {
            [] => {}
            [package] => writeln!(f, "\nimport \"{package}\"")?,
            packages => writeln!(f, "\nimport (\n\t\"{}\"\n)", packages.join("\"\n\t\""))?,
        }
        for definition in &self.definitions {
            let Definition {
                name,
                type_parameters,
                content,
                derived,
            } = definition;
            let parameters = type_parameters.iter();
            let parameters = parameters.map(|parameter| parameter.name.clone().into());
            let parameters: Vec<Type> = parameters.map(Type::Named).collect();
            let item = |name: &ExportedName| Instance {
                name: name.clone(),
                arguments: parameters.clone(),
            };
            let of = item(name);
            match content {
                Content::Struct(fields) => {
                    let structure = Struct {
                        name,
                        type_parameters,
                        fields,
                    };
                    write!(f, "\n{structure}")?;
                }
                Content::Constants(constants) => {
                    let of = match constants {
                        Units::InOrder(_) => Integer::Isize,
                        Units::Numbered(of, _) => *of,
                    };
                    writeln!(f, "\ntype {name} {}", Type::Integer(of))?;
                    let lines: Vec<String> = match constants {
                        Units::InOrder(constants) => match constants.as_slice() {
                            [] => Vec::new(),
                            [first, rest @ ..] => {
                                let first = format!("{first} {name} = iota + 1");
                                let rest = rest.iter().map(ExportedName::to_string);
                                std::iter::once(first).chain(rest).collect()
                            }
                        },
                        Units::Numbered(_, constants) => {
                            let width = |name: &ExportedName| name.to_string().chars().count();
                            let AtLeastOne { first, more } = constants.borrowed();
                            let more = more.iter().map(|(constant, _)| width(constant));
                            let widest = more.fold(width(&first.0), usize::max);
                            let constants = constants.iter().map(|(constant, number)| {
                                let blank = " ".repeat(widest - width(constant));
                                format!("{constant}{blank} {name} = {number}")
                            });
                            constants.collect()
                        }
                    };
                    if !lines.is_empty() {
                        writeln!(f, "\nconst (\n\t{}\n)", lines.join("\n\t"))?;
                    }
                }
                Content::Methods(methods) if methods.is_empty() => {
                    writeln!(f, "\ntype {name} interface{{}}")?;
                }
                Content::Methods(methods) => {
                    writeln!(f, "\ntype {name} interface {{")?;
                    for method in methods {
                        let parameters = method.parameters.iter().map(Type::to_string);
                        let parameters: Vec<String> = parameters.collect();
                        write!(f, "\t{}({})", method.name, parameters.join(", "))?;
                        if let Some(result) = &method.result {
                            write!(f, " {result}")?;
                        }
                        f.write_str("\n")?;
                    }
                    f.write_str("}\n")?;
                }
                Content::Interface(variants) => {
                    let marker = of.arguments.iter().map(Type::to_string);
                    let marker: Vec<String> = marker.collect();
                    let marker = format!("is{name}({})", marker.join(", "));
                    let declared = Declared(type_parameters);
                    writeln!(f, "\ntype {name}{declared} interface {{\n\t{marker}")?;
                    for DerivedMethods { functions, methods } in derived {
                        let functions = functions.iter().map(|(_, ty)| ty.to_string());
                        match methods {
                            Methods::Clone(_) => {
                                let functions: Vec<String> = functions.collect();
                                writeln!(f, "\tclone({}) {of}", functions.join(", "))?;
                            }
                            Methods::Equality(_) => {
                                let parameters = std::iter::once(of.to_string());
                                let parameters: Vec<String> = parameters.chain(functions).collect();
                                writeln!(f, "\tequal({}) bool", parameters.join(", "))?;
                            }
                            Methods::Debug { .. } => {
                                let parameters =
                                    std::iter::once(HelperName::DebugFormat.to_string());
                                let parameters: Vec<String> = parameters.chain(functions).collect();
                                writeln!(f, "\tdebug({}) string", parameters.join(", "))?;
                            }
                        }
                    }
                    f.write_str("}\n")?;
                    for (variant, fields) in variants {
                        let structure = Struct {
                            name: variant,
                            type_parameters,
                            fields,
                        };
                        let variant = item(variant);
                        write!(f, "\n{structure}\nfunc ({variant}) {marker} {{}}\n")?;
                    }
                }
            }
            for DerivedMethods { functions, methods } in derived {
                let functions = functions.iter().map(|(name, ty)| format!("{name} {ty}"));
                let methods: Vec<(&Method, String)> = match methods {
                    Methods::Clone(methods) => {
                        let functions: Vec<String> = functions.collect();
                        let signature = format!("clone({}) {of}", functions.join(", "));
                        let methods = methods.iter();
                        let methods = methods.map(|method| (method, signature.clone()));
                        methods.collect()
                    }
                    Methods::Equality(methods) => {
                        let methods = methods.iter().map(|EqualMethod { other, method }| {
                            let parameters = std::iter::once(format!("{other} {of}"));
                            let parameters = parameters.chain(functions.clone());
                            let parameters: Vec<String> = parameters.collect();
                            (method, format!("equal({}) bool", parameters.join(", ")))
                        });
                        methods.collect()
                    }
                    Methods::Debug { format, methods } => {
                        let parameters =
                            std::iter::once(format!("{format} {}", HelperName::DebugFormat));
                        let parameters: Vec<String> = parameters.chain(functions).collect();
                        let signature = format!("debug({}) string", parameters.join(", "));
                        let methods = methods.iter();
                        let methods = methods.map(|method| (method, signature.clone()));
                        methods.collect()
                    }
                };
                for (method, signature) in methods {
                    let Method { of, receiver, body } = method;
                    writeln!(f, "\nfunc ({receiver} {of}) {signature} {{")?;
                    write_body(f, body)?;
                    f.write_str("}\n")?;
                }
            }
        }
        for kept in [Kept::Constant, Kept::Variable] {
            let declared = self.constants.iter();
            let mut declared = declared.filter(|constant| constant.kept == kept).peekable();
            if declared.peek().is_some() {
                f.write_str("\n")?;
            }
            let keyword = match kept {
                Kept::Constant => "const",
                Kept::Variable => "var",
            };
            for Constant {
                name, ty, value, ..
            } in declared
            {
                writeln!(f, "{keyword} {name} {ty} = {value}")?;
            }
        }
        for function in &self.functions {
            let parameters: Vec<String> = function
                .parameters
                .iter()
                .map(|(name, ty)| format!("{name} {ty}"))
                .collect();
            let parameters = parameters.join(", ");
            let Function {
                name,
                receiver,
                result,
                ..
            } = function;
            f.write_str("\nfunc ")?;
            if let Some((receiver, of)) = receiver {
                write!(f, "({receiver} {of}) ")?;
            }
            let declared = Declared(&function.type_parameters);
            write!(f, "{name}{declared}({parameters}) ")?;
            if let Some(result) = result {
                write!(f, "{result} ")?;
            }
            f.write_str("{\n")?;
            write_body(f, &function.body)?;
            f.write_str("}\n")?;
        }
        if let Some(body) = &self.main {
            f.write_str("\nfunc main() {\n")?;
            write_body(f, body)?;
            f.write_str("}\n")?;
        }
        Ok(())
    }
}

impl Display for SharedFile<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        writeln!(f, "package {}", self.package)?;
        match self.shared {
            Shared::Integer => f.write_str(INTEGER_CONSTRAINT),
            Shared::Library(LibraryType::Option) => f.write_str(OPTION),
            Shared::Library(LibraryType::Result) => f.write_str(RESULT),
            Shared::Library(LibraryType::Box) => f.write_str(BOX),
            Shared::Library(LibraryType::Iterator) => f.write_str(ITERATOR),
            Shared::Library(LibraryType::Range(kind)) => f.write_str(match kind {
                RangeKind::From => RANGE_FROM,
                RangeKind::Excluded => RANGE,
                RangeKind::Included => RANGE_INCLUSIVE,
            }),
            Shared::Library(LibraryType::ParseError(error)) => f.write_str(match error {
                ParseError::Integer => PARSE_INT_ERROR,
                ParseError::Float => PARSE_FLOAT_ERROR,
                ParseError::Bool => PARSE_BOOL_ERROR,
            }),
            Shared::Library(LibraryType::IntErrorKind) => f.write_str(INT_ERROR_KIND),
            Shared::Library(library @ LibraryType::Tuple(size)) => {
                let is = "is a tuple. Its parts are numbered from 0.";
                writeln!(f, "\n// {library} {is}")?;
                writeln!(f, "type {library}[{} any] struct {{", parameters_of(size))?;
                let names = size.positions().map(ExportedName::unnamed);
                let names: Vec<String> = names.map(|name| name.to_string()).collect();
                let width = names.iter().map(String::len).fold(0, usize::max);
                for (position, name) in names.iter().enumerate() {
                    writeln!(f, "\t{name:width$} T{position}")?;
                }
                f.write_str("}\n")
            }
            Shared::TupleFunction(function) => {
                let TupleFunction { derived, size } = function;
                let of = format!("{}[{}]", LibraryType::Tuple(size), parameters_of(size));
                let functions = size.positions().map(|position| match derived {
                    Derived::Clone => {
                        format!("clone{position} func(value T{position}) T{position}")
                    }
                    Derived::Equality => format!("equal{position} func(a, b T{position}) bool"),
                    Derived::Debug => {
                        let options = HelperName::DebugFormat;
                        format!("debug{position} func(value T{position}, f {options}) string")
                    }
                });
                let functions: Vec<String> = functions.collect();
                let functions = functions.join(", ");
                let fields = size.positions();
                let fields = fields.map(|position| (position, ExportedName::unnamed(position)));
                let parameters = format!("[{} any]({functions})", parameters_of(size));
                match derived {
                    Derived::Clone => {
                        let does = "returns a function that copies a tuple, and each part with its function.";
                        writeln!(f, "\n// {function} {does}")?;
                        writeln!(f, "func {function}{parameters} func(t {of}) {of} {{")?;
                        writeln!(f, "\treturn func(t {of}) {of} {{")?;
                        for (position, field) in fields {
                            writeln!(f, "\t\tt.{field} = clone{position}(t.{field})")?;
                        }
                        f.write_str("\t\treturn t\n\t}\n}\n")
                    }
                    Derived::Equality => {
                        let equal = fields.map(|(position, field)| {
                            format!("equal{position}(a.{field}, b.{field})")
                        });
                        let equal: Vec<String> = equal.collect();
                        let does = "returns a function that compares tuples, and each part with its function.";
                        writeln!(f, "\n// {function} {does}")?;
                        writeln!(f, "func {function}{parameters} func(a, b {of}) bool {{")?;
                        writeln!(f, "\treturn func(a, b {of}) bool {{")?;
                        writeln!(f, "\t\treturn {}\n\t}}\n}}", equal.join(" && "))
                    }
                    Derived::Debug => {
                        let shown = fields
                            .map(|(position, field)| format!("debug{position}(t.{field}, f)"));
                        let shown: Vec<String> = shown.collect();
                        let end = match shown.as_slice() {
                            [_] => ",)",
                            _ => ")",
                        };
                        let does = "returns a function that shows a tuple for debugging, and each part with its function.";
                        let taken = format!("func(t {of}, f {}) string", HelperName::DebugFormat);
                        writeln!(f, "\n// {function} {does}")?;
                        writeln!(f, "func {function}{parameters} {taken} {{")?;
                        writeln!(f, "\treturn {taken} {{")?;
                        let parts = format!("[]string{{{}}}", shown.join(", "));
                        writeln!(f, "\t\treturn f.joined(\"(\", {parts}, \"{end}\")")?;
                        f.write_str("\t}\n}\n")
                    }
                }
            }
            Shared::Length(length) => f.write_str(match length {
                Length::Slice => LENGTH_OF_SLICE,
                Length::Range => LENGTH_OF_RANGE,
                Length::Inclusive => LENGTH_OF_INCLUSIVE,
                Length::LentRange => LENGTH_OF_LENT_RANGE,
                Length::RangeBy => LENGTH_OF_RANGE_BY,
                Length::Mapped => LENGTH_OF_MAPPED,
                Length::Enumerated => LENGTH_OF_ENUMERATED,
                Length::Skipped => LENGTH_OF_SKIPPED,
                Length::Zipped => LENGTH_OF_ZIPPED,
                Length::Taken => LENGTH_OF_TAKEN,
                Length::Spaced => LENGTH_OF_SPACED,
                Length::Inspected => LENGTH_OF_INSPECTED,
                Length::Reversed => LENGTH_OF_REVERSED,
            }),
            Shared::Back(back) => f.write_str(match back {
                Back::Slice => BACK_OF_SLICE,
                Back::Range => BACK_OF_RANGE,
                Back::Inclusive => BACK_OF_INCLUSIVE,
                Back::LentRange => BACK_OF_LENT_RANGE,
                Back::RangeBy => BACK_OF_RANGE_BY,
                Back::Chars => BACK_OF_CHARS,
                Back::CharIndices => BACK_OF_CHAR_INDICES,
                Back::Split => BACK_OF_SPLIT,
                Back::Option => BACK_OF_OPTION,
                Back::Mapped => BACK_OF_MAPPED,
                Back::Filtered => BACK_OF_FILTERED,
                Back::FilterMapped => BACK_OF_FILTER_MAPPED,
                Back::Inspected => BACK_OF_INSPECTED,
                Back::Chained => BACK_OF_CHAINED,
                Back::Flattened => BACK_OF_FLATTENED,
                Back::Enumerated => BACK_OF_ENUMERATED,
                Back::Skipped => BACK_OF_SKIPPED,
                Back::Taken => BACK_OF_TAKEN,
                Back::Spaced => BACK_OF_SPACED,
                Back::Zipped => BACK_OF_ZIPPED,
                Back::Paired => BACK_OF_INDEXED_PAIRS,
                Back::Fused => BACK_OF_FUSED,
            }),
            Shared::Helper(helper) => {
                f.write_str(helper.imports())?;
                let (result, definition) = helper.definition();
                let (keyword, end) = match (helper, helper.runes()) {
                    (HelperName::DebugFormat, _) => ("type", String::new()),
                    (_, Some(runes)) => {
                        let lines = runes.chunks(16).map(|line| {
                            let runes = line.iter().map(|rune| format!("{rune:#x},"));
                            format!("\n\t{}", runes.collect::<Vec<_>>().join(" "))
                        });
                        ("var", lines.collect::<String>() + "\n}")
                    }
                    (_, None) => ("func", String::new()),
                };
                writeln!(
                    f,
                    "\n// {helper} {result}\n{keyword} {helper}{definition}{end}"
                )
            }
        }
    }
}

fn parameters_of(size: TupleSize) -> String {
    let parameters = size.positions().map(|position| format!("T{position}"));
    parameters.collect::<Vec<String>>().join(", ")
}

const LENGTH_OF_SLICE: &str = "
// Len returns how many values are left.
func (it *sliceIter[T]) Len() uint {
	return uint(len(it.rest))
}
";

const LENGTH_OF_RANGE: &str = "
// Len returns how many numbers are left.
func (it *rangeIter[T]) Len() uint {
	if it.start >= it.end {
		return 0
	}
	return uint(it.end) - uint(it.start)
}
";

const LENGTH_OF_INCLUSIVE: &str = "
// Len returns how many numbers are left.
func (it *inclusiveIter[T]) Len() uint {
	if it.isDone {
		return 0
	}
	return uint(it.end) - uint(it.start) + 1
}
";

const LENGTH_OF_LENT_RANGE: &str = "
// Len returns how many numbers are left.
func (it *lentRangeIter[T]) Len() uint {
	if it.Start >= it.End {
		return 0
	}
	return uint(it.End) - uint(it.Start)
}
";

const LENGTH_OF_RANGE_BY: &str = "
// Len returns how many numbers are left.
func (it *rangeByIter[T]) Len() uint {
	if it.isDone {
		return 0
	}
	return (uint(it.last)-uint(it.next))/it.step + 1
}
";

const LENGTH_OF_MAPPED: &str = "
// Len returns how many values are left.
func (it mappedIter[T, U]) Len() uint {
	return lenOf(it.source)
}
";

const LENGTH_OF_ENUMERATED: &str = "
// Len returns how many values are left.
func (it *enumeratedIter[T]) Len() uint {
	return lenOf(it.source)
}
";

const LENGTH_OF_SKIPPED: &str = "
// Len returns how many values are left after those to skip.
func (it *skippedIter[T]) Len() uint {
	left := lenOf(it.source)
	return left - min(left, it.count)
}
";

const LENGTH_OF_ZIPPED: &str = "
// Len returns how many pairs are left.
func (it zippedIter[T, U]) Len() uint {
	return min(lenOf(it.left), lenOf(it.right))
}
";

const LENGTH_OF_TAKEN: &str = "
// Len returns how many values are left up to the count.
func (it *takenIter[T]) Len() uint {
	return min(lenOf(it.source), it.count)
}
";

const LENGTH_OF_SPACED: &str = "
// Len returns how many values are left without those to pass over.
func (it *spacedIter[T]) Len() uint {
	left := lenOf(it.source)
	if left <= it.between {
		return 0
	}
	return (left-it.between-1)/it.step + 1
}
";

const LENGTH_OF_INSPECTED: &str = "
// Len returns how many values are left.
func (it inspectedIter[T]) Len() uint {
	return lenOf(it.source)
}
";

const LENGTH_OF_REVERSED: &str = "
// Len returns how many values are left.
func (it reversedIter[T]) Len() uint {
	return lenOf(it.source)
}
";

const BACK_OF_SLICE: &str = r#"
// NextBack returns the last of the values that are left.
func (it *sliceIter[T]) NextBack() Option[T] {
	if len(it.rest) == 0 {
		return None[T]()
	}
	end := len(it.rest) - 1
	last := it.rest[end]
	it.rest = it.rest[:end]
	return Some(last)
}
"#;

const BACK_OF_RANGE: &str = r#"
// NextBack returns the last of the numbers that are left.
func (it *rangeIter[T]) NextBack() Option[T] {
	if it.start >= it.end {
		return None[T]()
	}
	it.end--
	return Some(it.end)
}
"#;

const BACK_OF_INCLUSIVE: &str = r#"
// NextBack returns the last of the numbers that are left. After the only one it is done, as there may be none before it.
func (it *inclusiveIter[T]) NextBack() Option[T] {
	if it.isDone {
		return None[T]()
	}
	last := it.end
	it.isDone = it.start == it.end
	it.end--
	return Some(last)
}
"#;

const BACK_OF_LENT_RANGE: &str = r#"
// NextBack takes the last of the numbers out of the range.
func (it *lentRangeIter[T]) NextBack() Option[T] {
	if it.Start >= it.End {
		return None[T]()
	}
	it.End--
	return Some(it.End)
}
"#;

const BACK_OF_RANGE_BY: &str = r#"
// NextBack returns the last of the numbers that are left. After the only one it is done, as there may be none before it.
func (it *rangeByIter[T]) NextBack() Option[T] {
	if it.isDone {
		return None[T]()
	}
	last := it.last
	it.isDone = it.next == it.last
	it.last -= T(it.step)
	return Some(last)
}
"#;

const BACK_OF_CHARS: &str = r#"
import "unicode/utf8"

// NextBack returns the last of the chars that are left.
func (it *charsIter) NextBack() Option[rune] {
	if it.rest == "" {
		return None[rune]()
	}
	last, size := utf8.DecodeLastRuneInString(it.rest)
	it.rest = it.rest[:len(it.rest)-size]
	return Some(last)
}
"#;

const BACK_OF_CHAR_INDICES: &str = r#"
import "unicode/utf8"

// NextBack returns the last of the chars that are left, with the index of its first byte.
func (it *charIndicesIter) NextBack() Option[Tuple2[uint, rune]] {
	if it.index == len(it.text) {
		return None[Tuple2[uint, rune]]()
	}
	last, size := utf8.DecodeLastRuneInString(it.text)
	it.text = it.text[:len(it.text)-size]
	return Some(Tuple2[uint, rune]{uint(len(it.text)), last})
}
"#;

const BACK_OF_SPLIT: &str = r#"
import (
	"strings"
	"unicode/utf8"
)

// NextBack returns the last of the parts that are left, and asks holds only down to the start of the part.
func (it *splitIter) NextBack() Option[string] {
	if it.isDone {
		return None[string]()
	}
	part := it.rest
	index := strings.LastIndexFunc(part, it.holds)
	if index < 0 {
		it.isDone = true
		return Some(part)
	}
	_, size := utf8.DecodeRuneInString(part[index:])
	it.rest = part[:index]
	return Some(part[index+size:])
}
"#;

const BACK_OF_OPTION: &str = r#"
// NextBack returns the value if it is left.
func (it *optionIter[T]) NextBack() Option[T] {
	return it.Next()
}
"#;

const BACK_OF_MAPPED: &str = r#"
// NextBack returns what the function makes of the last of the values that are left.
func (it mappedIter[T, U]) NextBack() Option[U] {
	if last := nextBack(it.source); last.some {
		return Some(it.change(last.value))
	}
	return None[U]()
}
"#;

const BACK_OF_FILTERED: &str = r#"
// NextBack returns the last value that is left for which the function holds.
func (it filteredIter[T]) NextBack() Option[T] {
	last := nextBack(it.source)
	for last.some && !it.holds(last.value) {
		last = nextBack(it.source)
	}
	return last
}
"#;

const BACK_OF_FILTER_MAPPED: &str = r#"
// NextBack returns the last that the function makes of the values that are left, without each None.
func (it filterMappedIter[T, U]) NextBack() Option[U] {
	for last := nextBack(it.source); last.some; last = nextBack(it.source) {
		if changed := it.change(last.value); changed.some {
			return changed
		}
	}
	return None[U]()
}
"#;

const BACK_OF_INSPECTED: &str = r#"
// NextBack returns the last of the values that are left, after it shows it to the function.
func (it inspectedIter[T]) NextBack() Option[T] {
	last := nextBack(it.source)
	if last.some {
		it.look(last.value)
	}
	return last
}
"#;

const BACK_OF_CHAINED: &str = r#"
// NextBack returns the last value of the second one, or of the first one when the second is at its end.
func (it *chainedIter[T]) NextBack() Option[T] {
	if last := nextBack(it.second); last.some || it.first == nil {
		return last
	}
	return nextBack(it.first)
}
"#;

const BACK_OF_ENUMERATED: &str = r#"
// NextBack returns the last of the values that are left, with its number from the start.
func (it *enumeratedIter[T]) NextBack() Option[Tuple2[uint, T]] {
	last := nextBack(it.source)
	if !last.some {
		return None[Tuple2[uint, T]]()
	}
	return Some(Tuple2[uint, T]{it.number + lenOf(it.source), last.value})
}
"#;

const BACK_OF_SKIPPED: &str = r#"
// NextBack returns the last of the values that are left. It never passes over the first ones.
func (it *skippedIter[T]) NextBack() Option[T] {
	if lenOf(it.source) <= it.count {
		return None[T]()
	}
	return nextBack(it.source)
}
"#;

const BACK_OF_TAKEN: &str = r#"
// NextBack returns the last of the values up to the count, after it passes over those behind it.
func (it *takenIter[T]) NextBack() Option[T] {
	if it.count == 0 {
		return None[T]()
	}
	for left := lenOf(it.source); left > it.count; left-- {
		nextBack(it.source)
	}
	it.count--
	return nextBack(it.source)
}
"#;

const BACK_OF_SPACED: &str = r#"
// NextBack returns the last of the values that are left, after it passes over those behind it.
func (it *spacedIter[T]) NextBack() Option[T] {
	behind := lenOf(it.source)
	if behind > it.between {
		behind = (behind - it.between - 1) % it.step
	}
	for ; behind > 0; behind-- {
		nextBack(it.source)
	}
	return nextBack(it.source)
}
"#;

const BACK_OF_ZIPPED: &str = r#"
// NextBack returns the last of the pairs that are left, after it passes over what only one of both has.
func (it zippedIter[T, U]) NextBack() Option[Tuple2[T, U]] {
	count := it.Len()
	for left := lenOf(it.left); left > count; left-- {
		nextBack(it.left)
	}
	for left := lenOf(it.right); left > count; left-- {
		nextBack(it.right)
	}
	left, right := nextBack(it.left), nextBack(it.right)
	if !left.some {
		return None[Tuple2[T, U]]()
	}
	return Some(Tuple2[T, U]{left.value, right.value})
}
"#;

const BACK_OF_INDEXED_PAIRS: &str = r#"
// NextBack returns the last of the pairs that are left. It asks nothing when there is none.
func (it indexedPairsIter[T, U]) NextBack() Option[Tuple2[T, U]] {
	count := it.Len()
	if count == 0 {
		return None[Tuple2[T, U]]()
	}
	for left := lenOf(it.left); left > count; left-- {
		nextBack(it.left)
	}
	for left := lenOf(it.right); left > count; left-- {
		nextBack(it.right)
	}
	return Some(Tuple2[T, U]{nextBack(it.left).value, nextBack(it.right).value})
}
"#;

const BACK_OF_FUSED: &str = r#"
// NextBack returns the last of the values that are left, and does not ask again after the end.
func (it *fusedIter[T]) NextBack() Option[T] {
	if it.source == nil {
		return None[T]()
	}
	last := nextBack(it.source)
	if !last.some {
		it.source = nil
	}
	return last
}
"#;

const BACK_OF_FLATTENED: &str = r#"
// NextBack returns the last of the values that are left. It asks the iterators from the last one.
func (it *flattenedIter[T]) NextBack() Option[T] {
	source, isKnown := it.source.(*withLast[T])
	if !isKnown {
		source = &withLast[T]{source: it.source}
		it.source = source
	}
	for {
		if source.last == nil {
			previous := nextBack(source.source)
			if !previous.some {
				break
			}
			source.last = previous.value
		}
		if last := nextBack(source.last); last.some {
			return last
		}
		source.last = nil
	}
	if it.current == nil {
		return None[T]()
	}
	return nextBack(it.current)
}

// withLast returns the iterators of the source, then the last one, which was asked from its end.
type withLast[T any] struct {
	source Iterator[Iterator[T]]
	last   Iterator[T]
}

func (it *withLast[T]) Next() Option[Iterator[T]] {
	if next := it.source.Next(); next.some || it.last == nil {
		return next
	}
	last := it.last
	it.last = nil
	return Some(last)
}
"#;

const OPTION: &str = "
// Option is Some with a value or None, which is the zero value.
type Option[T any] struct {
	value T
	some  bool
}

// Some returns an Option with a value.
func Some[T any](value T) Option[T] {
	return Option[T]{value: value, some: true}
}

// None returns an Option without a value.
func None[T any]() Option[T] {
	return Option[T]{}
}

// Get returns the value and true, or a zero value and false for None.
func (o Option[T]) Get() (T, bool) {
	return o.value, o.some
}
";

const RESULT: &str = "
// Result is Ok with a value or Err with an error. The zero value is an Err.
type Result[T, E any] struct {
	value T
	err   E
	ok    bool
}

// Ok returns a Result with a value.
func Ok[E, T any](value T) Result[T, E] {
	return Result[T, E]{value: value, ok: true}
}

// Err returns a Result with an error.
func Err[T, E any](err E) Result[T, E] {
	return Result[T, E]{err: err}
}

// Get returns the value, a zero error and true, or a zero value, the error and false.
func (r Result[T, E]) Get() (T, E, bool) {
	return r.value, r.err, r.ok
}
";

const BOX: &str = "
// Box is the T it was made of. A struct can contain itself in a Box, and ==
// compares what is inside. The zero value holds nothing, so only NewBox makes one.
type Box[T any] struct {
	inside any
}

// NewBox returns a Box of a value.
func NewBox[T any](inside T) Box[T] {
	return Box[T]{inside: inside}
}

// Get returns the value inside.
func (b Box[T]) Get() T {
	return b.inside.(T)
}
";

const ITERATOR: &str = "
// Iterator returns its next value each time it is asked, and None at the end.
type Iterator[T any] interface {
	Next() Option[T]
}
";

const RANGE: &str = "
// Range is start..end: from Start to before End.
type Range[T any] struct {
	Start, End T
}
";

const RANGE_INCLUSIVE: &str = "
// RangeInclusive is start..=end: from Start to End.
type RangeInclusive[T any] struct {
	Start, End T
}
";

const RANGE_FROM: &str = "
// RangeFrom is start..: from Start on.
type RangeFrom[T any] struct {
	Start T
}
";

const PARSE_INT_ERROR: &str = r#"
// ParseIntError says why a text is no integer of the type sought.
type ParseIntError struct {
	Kind IntErrorKind
}

// Error returns the reason in the words of Rust.
func (e ParseIntError) Error() string {
	switch e.Kind {
	case IntErrorKindEmpty:
		return "cannot parse integer from empty string"
	case IntErrorKindInvalidDigit:
		return "invalid digit found in string"
	case IntErrorKindPosOverflow:
		return "number too large to fit in target type"
	case IntErrorKindNegOverflow:
		return "number too small to fit in target type"
	default:
		return "number would be zero for non-zero type"
	}
}
"#;

const INT_ERROR_KIND: &str = "
// IntErrorKind is a reason why a text is no integer.
type IntErrorKind int

const (
	IntErrorKindEmpty IntErrorKind = iota + 1
	IntErrorKindInvalidDigit
	IntErrorKindPosOverflow
	IntErrorKindNegOverflow
	IntErrorKindZero
)
";

const PARSE_FLOAT_ERROR: &str = r#"
// ParseFloatError says why a text is no float.
type ParseFloatError struct {
	isEmpty bool
}

// Error returns the reason in the words of Rust.
func (e ParseFloatError) Error() string {
	if e.isEmpty {
		return "cannot parse float from empty string"
	}
	return "invalid float literal"
}
"#;

const PARSE_BOOL_ERROR: &str = r#"
// ParseBoolError says that a text is neither true nor false.
type ParseBoolError struct{}

// Error returns the reason in the words of Rust.
func (ParseBoolError) Error() string {
	return "provided string was not `true` or `false`"
}
"#;

const INTEGER_CONSTRAINT: &str = "
type integer interface {
	int | int8 | int16 | int32 | int64 | uint | uint8 | uint16 | uint32 | uint64
}
";

struct Declared<'a>(&'a [TypeParameter]);

impl Display for Declared<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let Declared(parameters) = self;
        if parameters.is_empty() {
            return Ok(());
        }
        f.write_str("[")?;
        for (index, TypeParameter { name, constraint }) in parameters.iter().enumerate() {
            write!(f, "{name}")?;
            let next = parameters.get(index + 1);
            if next.is_none_or(|next| next.constraint != *constraint) {
                write!(f, " {constraint}")?;
            }
            if next.is_some() {
                f.write_str(", ")?;
            }
        }
        f.write_str("]")
    }
}

impl Display for Constraint {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let ability = match self.ability {
            Ability::Any => None,
            Ability::Comparable => Some(Predeclared::Comparable.to_string()),
            Ability::Ordered => Some(format!("{}.Ordered", Package::Cmp)),
            Ability::Calculated => Some(Shared::Integer.to_string()),
        };
        let traits = self.traits.iter().map(ExportedName::to_string);
        let constraints: Vec<String> = ability.into_iter().chain(traits).collect();
        match constraints.as_slice() {
            [] => write!(f, "{}", Predeclared::Any),
            [constraint] => f.write_str(constraint),
            constraints => write!(f, "interface {{\n\t{}\n}}", constraints.join("\n\t")),
        }
    }
}

impl Display for Instance {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.name)?;
        if self.arguments.is_empty() {
            return Ok(());
        }
        let arguments: Vec<String> = self.arguments.iter().map(Type::to_string).collect();
        write!(f, "[{}]", arguments.join(", "))
    }
}

struct Struct<'a> {
    name: &'a ExportedName,
    type_parameters: &'a [TypeParameter],
    fields: &'a [(ExportedName, Type)],
}

impl Display for Struct<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let Struct {
            name,
            type_parameters,
            fields,
        } = self;
        let declared = Declared(type_parameters);
        let names: Vec<String> = fields.iter().map(|(name, _)| name.to_string()).collect();
        let Some(width) = names.iter().map(|name| name.chars().count()).max() else {
            return writeln!(f, "type {name}{declared} struct{{}}");
        };
        writeln!(f, "type {name}{declared} struct {{")?;
        for (name, (_, ty)) in names.iter().zip(*fields) {
            writeln!(f, "\t{name:width$} {ty}")?;
        }
        f.write_str("}\n")
    }
}

impl Display for UnicodeFunction {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let name = match self {
            UnicodeFunction::IsControl => "IsControl",
            UnicodeFunction::IsSpace => "IsSpace",
            UnicodeFunction::IsSurrogate => "IsSurrogate",
            UnicodeFunction::IsValid => "ValidRune",
            UnicodeFunction::LengthInUtf8 | UnicodeFunction::LengthInUtf16 => "RuneLen",
        };
        write!(f, "{}.{name}", self.package())
    }
}

#[derive(PartialEq)]
enum Reading {
    InFunction,
    BehindPointer,
    OfArguments,
}

impl Callee {
    fn is_function(&self) -> bool {
        self.reading() == Reading::InFunction
    }

    fn reading(&self) -> Reading {
        match self {
            Callee::Main
            | Callee::Item(_)
            | Callee::Method { .. }
            | Callee::Value(_)
            | Callee::Helper { .. }
            | Callee::Append
            | Callee::AppendAll
            | Callee::Delete
            | Callee::CopyEntries
            | Callee::Repeat
            | Callee::Reverse
            | Callee::Sort
            | Callee::Compact
            | Callee::Strings(
                StringsFunction::Repeat
                | StringsFunction::ContainsFunc
                | StringsFunction::IndexFunc
                | StringsFunction::LastIndexFunc
                | StringsFunction::TrimLeftFunc
                | StringsFunction::TrimRightFunc,
            )
            | Callee::Sprint
            | Callee::Derived { .. } => Reading::InFunction,
            Callee::LenOfMap
            | Callee::Backward
            | Callee::Contains
            | Callee::IsSorted
            | Callee::ConcatSlices
            | Callee::ConcatChars
            | Callee::Strings(StringsFunction::Join) => Reading::BehindPointer,
            Callee::Len
            | Callee::Extreme(_)
            | Callee::Compare
            | Callee::Bits(..)
            | Callee::Math(_)
            | Callee::Unicode(_)
            | Callee::Conversion(_)
            | Callee::Constructor { .. }
            | Callee::NewBox
            | Callee::New
            | Callee::Make(_)
            | Callee::Strings(
                StringsFunction::TrimSpace
                | StringsFunction::Map
                | StringsFunction::Contains
                | StringsFunction::ContainsAny
                | StringsFunction::Index
                | StringsFunction::IndexAny
                | StringsFunction::LastIndex
                | StringsFunction::LastIndexAny
                | StringsFunction::HasPrefix
                | StringsFunction::HasSuffix
                | StringsFunction::CutPrefix
                | StringsFunction::CutSuffix
                | StringsFunction::Trim
                | StringsFunction::TrimLeft
                | StringsFunction::TrimRight
                | StringsFunction::ReplaceAll
                | StringsFunction::Fields
                | StringsFunction::Split,
            ) => Reading::OfArguments,
        }
    }
}

impl Callee {
    fn write(&self, f: &mut Formatter<'_>, depth: Depth, place: Place) -> Result {
        match self {
            Callee::Main => f.write_str("main"),
            Callee::Item(item) => write!(f, "{item}"),
            Callee::Method { receiver, method } => {
                receiver.write_before(f, Suffix::Method(method), depth, place)
            }
            Callee::Value(value) => value.write(f, Precedence::Primary, depth, place),
            Callee::Helper {
                helper,
                type_argument: Some(ty),
            } => write!(f, "{helper}[{ty}]"),
            Callee::Helper {
                helper,
                type_argument: None,
            } => write!(f, "{helper}"),
            Callee::Len | Callee::LenOfMap => write!(f, "{}", Predeclared::Len),
            Callee::Extreme(Extreme::Min) => write!(f, "{}", Predeclared::Min),
            Callee::Extreme(Extreme::Max) => write!(f, "{}", Predeclared::Max),
            Callee::Compare => write!(f, "{}.Compare", Package::Cmp),
            Callee::Bits(function, of) => {
                let name = match function {
                    BitsFunction::OnesCount => "OnesCount",
                    BitsFunction::LeadingZeros => "LeadingZeros",
                    BitsFunction::TrailingZeros => "TrailingZeros",
                };
                write!(f, "{}.{name}", Package::Bits)?;
                match of {
                    Integer::Isize | Integer::Usize => Ok(()),
                    _ => write!(f, "{}", of.width()),
                }
            }
            Callee::Append | Callee::AppendAll => write!(f, "{}", Predeclared::Append),
            Callee::Delete => write!(f, "{}", Predeclared::Delete),
            Callee::CopyEntries => write!(f, "{}.Copy", Package::Maps),
            Callee::Repeat => write!(f, "{}.Repeat", Package::Slices),
            Callee::Reverse => write!(f, "{}.Reverse", Package::Slices),
            Callee::Sort => write!(f, "{}.Sort", Package::Slices),
            Callee::Compact => write!(f, "{}.Compact", Package::Slices),
            Callee::Backward => write!(f, "{}.Backward", Package::Slices),
            Callee::Contains => write!(f, "{}.Contains", Package::Slices),
            Callee::IsSorted => write!(f, "{}.IsSorted", Package::Slices),
            Callee::ConcatSlices => write!(f, "{}.Concat", Package::Slices),
            Callee::ConcatChars => write!(f, "{}", Type::String),
            Callee::Strings(function) => {
                let name = match function {
                    StringsFunction::Join => "Join",
                    StringsFunction::TrimSpace => "TrimSpace",
                    StringsFunction::TrimLeftFunc => "TrimLeftFunc",
                    StringsFunction::TrimRightFunc => "TrimRightFunc",
                    StringsFunction::Map => "Map",
                    StringsFunction::Repeat => "Repeat",
                    StringsFunction::Contains => "Contains",
                    StringsFunction::ContainsAny => "ContainsAny",
                    StringsFunction::ContainsFunc => "ContainsFunc",
                    StringsFunction::Index => "Index",
                    StringsFunction::IndexAny => "IndexAny",
                    StringsFunction::IndexFunc => "IndexFunc",
                    StringsFunction::LastIndex => "LastIndex",
                    StringsFunction::LastIndexAny => "LastIndexAny",
                    StringsFunction::LastIndexFunc => "LastIndexFunc",
                    StringsFunction::HasPrefix => "HasPrefix",
                    StringsFunction::HasSuffix => "HasSuffix",
                    StringsFunction::CutPrefix => "CutPrefix",
                    StringsFunction::CutSuffix => "CutSuffix",
                    StringsFunction::Trim => "Trim",
                    StringsFunction::TrimLeft => "TrimLeft",
                    StringsFunction::TrimRight => "TrimRight",
                    StringsFunction::ReplaceAll => "ReplaceAll",
                    StringsFunction::Fields => "Fields",
                    StringsFunction::Split => "Split",
                };
                write!(f, "{}.{name}", Package::Strings)
            }
            Callee::Math(function) => {
                let name = match function {
                    MathFunction::Mod => "Mod",
                    MathFunction::Inf => "Inf",
                    MathFunction::Abs => "Abs",
                    MathFunction::Sqrt => "Sqrt",
                    MathFunction::Floor => "Floor",
                    MathFunction::Ceil => "Ceil",
                    MathFunction::Trunc => "Trunc",
                    MathFunction::Round => "Round",
                    MathFunction::RoundToEven => "RoundToEven",
                    MathFunction::Copysign => "Copysign",
                    MathFunction::FusedMultiplyAdd => "FMA",
                    MathFunction::IsNan => "IsNaN",
                    MathFunction::IsInf => "IsInf",
                    MathFunction::Signbit => "Signbit",
                    MathFunction::Bits(Float::F32) => "Float32bits",
                    MathFunction::Bits(Float::F64) => "Float64bits",
                    MathFunction::FromBits(Float::F32) => "Float32frombits",
                    MathFunction::FromBits(Float::F64) => "Float64frombits",
                };
                write!(f, "{}.{name}", Package::Math)
            }
            Callee::Unicode(function) => write!(f, "{function}"),
            Callee::Sprint => write!(f, "{}.Sprint", Package::Fmt),
            Callee::Derived { derived, by } => f.write_str(&by.of_function(*derived)),
            Callee::Conversion(
                ty @ (Type::Pointer(_) | Type::Function { .. } | Type::Closure { .. }),
            ) => write!(f, "({ty})"),
            Callee::Conversion(ty) => write!(f, "{ty}"),
            Callee::Constructor {
                constructor,
                type_argument: Some(ty),
            } => write!(f, "{}[{ty}]", constructor.name()),
            Callee::Constructor {
                constructor,
                type_argument: None,
            } => f.write_str(constructor.name()),
            Callee::NewBox => f.write_str(NEW_BOX),
            Callee::New => write!(f, "{}", Predeclared::New),
            Callee::Make(_) => write!(f, "{}", Predeclared::Make),
        }
    }
}

impl HelperName {
    fn runes(self) -> Option<&'static [u32]> {
        match self {
            HelperName::EscapedRunes => Some(&ESCAPED),
            HelperName::AlphabeticRunes => Some(&ALPHABETIC),
            HelperName::NumericRunes => Some(&NUMERIC),
            HelperName::WhitespaceRunes => Some(&WHITESPACE),
            HelperName::UppercaseRunes => Some(&UPPERCASE),
            HelperName::LowercaseRunes => Some(&LOWERCASE),
            _ => None,
        }
    }

    fn imports(self) -> &'static str {
        match self {
            HelperName::FormatFloat => "\nimport (\n\t\"math\"\n\t\"strconv\"\n\t\"strings\"\n)\n",
            HelperName::Clamp
            | HelperName::SwapRemove
            | HelperName::SwapElements
            | HelperName::SliceOf
            | HelperName::SliceThrough
            | HelperName::TextOf
            | HelperName::TextThrough => "\nimport \"fmt\"\n",
            HelperName::CheckEdge => "\nimport (\n\t\"fmt\"\n\t\"unicode/utf8\"\n)\n",
            HelperName::FormatDecimals => "\nimport \"strconv\"\n",
            HelperName::QuietNan
            | HelperName::Abs32
            | HelperName::Copysign32
            | HelperName::SignumFloat
            | HelperName::FractFloat
            | HelperName::ToDegrees
            | HelperName::ToRadians
            | HelperName::NextUp
            | HelperName::DivEuclidFloat
            | HelperName::RemEuclidFloat
            | HelperName::MidpointFloat
            | HelperName::MulAdd32
            | HelperName::IsNormal
            | HelperName::IsSubnormal
            | HelperName::SumFloats => "\nimport \"math\"\n",
            HelperName::WithCapacity => "\nimport (\n\t\"math\"\n\t\"reflect\"\n)\n",
            HelperName::ValuesOf | HelperName::InOrder => "\nimport \"iter\"\n",
            HelperName::KeysOf => "\nimport (\n\t\"maps\"\n\t\"reflect\"\n\t\"slices\"\n)\n",
            HelperName::CompareKeys => "\nimport (\n\t\"cmp\"\n\t\"reflect\"\n)\n",
            HelperName::MinIter
            | HelperName::MaxIter
            | HelperName::MinByKeyIter
            | HelperName::MaxByKeyIter
            | HelperName::IsSorted => "\nimport \"cmp\"\n",
            HelperName::IsInRanges
            | HelperName::RetainElements
            | HelperName::IntersectionOf
            | HelperName::DifferenceOf => "\nimport \"slices\"\n",
            HelperName::RuneFrom => "\nimport (\n\t\"unicode\"\n\t\"unicode/utf16\"\n)\n",
            HelperName::ProgramArgs => "\nimport (\n\t\"fmt\"\n\t\"os\"\n\t\"unicode/utf8\"\n)\n",
            HelperName::DebugFormat => "\nimport (\n\t\"cmp\"\n\t\"strings\"\n)\n",
            HelperName::DebugBool | HelperName::DebugInteger => "\nimport \"fmt\"\n",
            HelperName::DebugFloat => "\nimport (\n\t\"fmt\"\n\t\"math\"\n\t\"strings\"\n)\n",
            HelperName::SplitFunc
            | HelperName::SplitOnceFunc
            | HelperName::RsplitOnceFunc
            | HelperName::TrimFunc => "\nimport (\n\t\"strings\"\n\t\"unicode/utf8\"\n)\n",
            HelperName::DebugString
            | HelperName::IsAnyOf
            | HelperName::SplitOnce
            | HelperName::RsplitOnce
            | HelperName::LinesOf
            | HelperName::ReplaceFunc
            | HelperName::TrimStartMatches
            | HelperName::TrimEndMatches
            | HelperName::CollectText => "\nimport \"strings\"\n",
            HelperName::EscapeChar | HelperName::InsertElement | HelperName::RemoveElement => {
                "\nimport (\n\t\"fmt\"\n\t\"slices\"\n)\n"
            }
            HelperName::IsCharBoundary
            | HelperName::IterChars
            | HelperName::IterCharIndices
            | HelperName::IterRunesFrom
            | HelperName::PopChar
            | HelperName::RemoveChar
            | HelperName::StartsWithFunc
            | HelperName::EndsWithFunc
            | HelperName::StripPrefixFunc
            | HelperName::StripSuffixFunc => "\nimport \"unicode/utf8\"\n",
            HelperName::SplitText => "\nimport (\n\t\"slices\"\n\t\"strings\"\n)\n",
            HelperName::ParseFloat => "\nimport (\n\t\"errors\"\n\t\"strconv\"\n\t\"strings\"\n)\n",
            HelperName::PointFirst => "\nimport (\n\t\"strconv\"\n\t\"strings\"\n)\n",
            HelperName::RepeatText => "\nimport (\n\t\"math\"\n\t\"strings\"\n)\n",
            _ => "",
        }
    }

    fn definition(self) -> (&'static str, &'static str) {
        match self {
            HelperName::Add => (
                "returns a + b, or panics if T cannot hold it.",
                r#"[T integer](a, b T) T {
	sum := a + b
	if (sum < a) != (b < 0) {
		panic("attempt to add with overflow")
	}
	return sum
}"#,
            ),
            HelperName::Sub => (
                "returns a - b, or panics if T cannot hold it.",
                r#"[T integer](a, b T) T {
	difference := a - b
	if (difference > a) != (b < 0) {
		panic("attempt to subtract with overflow")
	}
	return difference
}"#,
            ),
            HelperName::Mul => (
                "returns a * b, or panics if T cannot hold it.",
                r#"[T integer](a, b T) T {
	product := a * b
	if b != 0 && (product/b != a || a < 0 && b < 0 && product < 0) {
		panic("attempt to multiply with overflow")
	}
	return product
}"#,
            ),
            HelperName::Div => (
                "returns a / b, or panics if b is 0 or T cannot hold the result.",
                r#"[T integer](a, b T) T {
	quotient := a / b
	if a < 0 && b < 0 && quotient < 0 {
		panic("attempt to divide with overflow")
	}
	return quotient
}"#,
            ),
            HelperName::Rem => (
                "returns a % b, or panics if b is 0 or T cannot hold a / b.",
                r#"[T integer](a, b T) T {
	if a < 0 && b < 0 && a/b < 0 {
		panic("attempt to calculate the remainder with overflow")
	}
	return a % b
}"#,
            ),
            HelperName::Neg => (
                "returns -a, or panics if T cannot hold it.",
                r#"[T integer](a T) T {
	if a < 0 && -a < 0 {
		panic("attempt to negate with overflow")
	}
	return -a
}"#,
            ),
            HelperName::Abs => (
                "returns a without its sign, or panics if T cannot hold it.",
                r#"[T integer](a T) T {
	if a < 0 {
		return neg(a)
	}
	return a
}"#,
            ),
            HelperName::AbsDiff => (
                "returns how far a and b are apart. U is T without a sign.",
                r#"[U, T integer](a, b T) U {
	return U(max(a, b)) - U(min(a, b))
}"#,
            ),
            HelperName::Clamp => (
                "returns a or the limit that it is beyond, or panics if lowest > highest.",
                r#"[T integer](a, lowest, highest T) T {
	if lowest > highest {
		panic(fmt.Sprintf("min > max. min = %d, max = %d", lowest, highest))
	}
	return min(max(a, lowest), highest)
}"#,
            ),
            HelperName::DivEuclid => (
                "returns a / b, rounded so that a - b*quotient is not negative, or panics as div does.",
                r#"[T integer](a, b T) T {
	quotient := div(a, b)
	switch {
	case a%b >= 0:
		return quotient
	case b > 0:
		return quotient - 1
	default:
		return quotient + 1
	}
}"#,
            ),
            HelperName::Pow => (
                "returns a to the power of the exponent, or panics if T cannot hold it.",
                r#"[T integer](a T, exponent uint32) T {
	var power, factor T
	switch {
	case exponent == 0:
		return 1
	case exponent%2 == 1:
		power, factor = pow(a, exponent-1), a
	default:
		power = pow(a, exponent/2)
		factor = power
	}
	result := power * factor
	if factor != 0 && result/factor != power {
		panic("attempt to exponentiate with overflow")
	}
	return result
}"#,
            ),
            HelperName::RemEuclid => (
                "returns what is left of a after divEuclid, which is not negative, or panics as rem does.",
                r#"[T integer](a, b T) T {
	remainder := rem(a, b)
	switch {
	case remainder >= 0:
		return remainder
	case b > 0:
		return remainder + b
	default:
		return remainder - b
	}
}"#,
            ),
            HelperName::FromBool => (
                "returns 1 for true and 0 for false.",
                r#"[T integer](value bool) T {
	if value {
		return 1
	}
	return 0
}"#,
            ),
            HelperName::FromFloat => (
                "returns the value without its fraction, the nearest T if T cannot hold it, or 0 for NaN.",
                r#"[T integer, F float32 | float64](value F) T {
	var highest T
	for bit := T(1); bit > 0; bit <<= 1 {
		highest |= bit
	}
	switch lowest := ^highest; {
	case value != value:
		return 0
	case float64(value) >= float64(highest):
		return highest
	case float64(value) <= float64(lowest):
		return lowest
	default:
		return T(value)
	}
}"#,
            ),
            HelperName::ParseInt => (
                "returns the integer that a text says in decimal, or the first reason why it says none.",
                r#"[T integer](text string) Result[T, ParseIntError] {
	refused := func(kind IntErrorKind) Result[T, ParseIntError] {
		return Err[T](ParseIntError{Kind: kind})
	}
	if text == "" {
		return refused(IntErrorKindEmpty)
	}
	var value, one T = 0, 1
	digits, isNegative := text, false
	switch {
	case text[0] == '+':
		digits = text[1:]
	case text[0] == '-' && -one < 0:
		digits, isNegative = text[1:], true
	}
	if digits == "" {
		return refused(IntErrorKindInvalidDigit)
	}
	for _, c := range []byte(digits) {
		if c < '0' || c > '9' {
			return refused(IntErrorKindInvalidDigit)
		}
		tens, digit := value*10, T(c-'0')
		isTooLarge := tens/10 != value
		switch {
		case isNegative && (isTooLarge || tens-digit > tens):
			return refused(IntErrorKindNegOverflow)
		case isNegative:
			value = tens - digit
		case isTooLarge || tens+digit < tens:
			return refused(IntErrorKindPosOverflow)
		default:
			value = tens + digit
		}
	}
	return Ok[ParseIntError](value)
}"#,
            ),
            HelperName::ParseFloat => (
                "returns the float nearest to the number that a text says, or the reason why it says none.",
                r#"[F float32 | float64](text string) Result[F, ParseFloatError] {
	if text == "" {
		return Err[F](ParseFloatError{isEmpty: true})
	}
	switch strings.ToLower(text) {
	case "nan", "+nan":
		return Ok[ParseFloatError](quietNaN[F]())
	case "-nan":
		return Ok[ParseFloatError](-quietNaN[F]())
	}
	bits := 64
	if _, isSingle := any(F(0)).(float32); isSingle {
		bits = 32
	}
	value, err := strconv.ParseFloat(text, bits)
	if errors.Is(err, strconv.ErrSyntax) || strings.ContainsAny(text, "_xX") {
		return Err[F](ParseFloatError{})
	}
	if len(text) > 9000 {
		value, _ = strconv.ParseFloat(pointFirst(text), bits)
	}
	return Ok[ParseFloatError](F(value))
}"#,
            ),
            HelperName::PointFirst => (
                "returns a number with its point before the first digit that counts.\n// strconv reads only five digits of an exponent, which a long text may need to be small.\n// The exponent stops growing at 1<<16 because the standard library of Rust stops there too.",
                r#"(text string) string {
	number, exponent, _ := strings.Cut(strings.ToLower(text), "e")
	whole, fraction, _ := strings.Cut(strings.TrimLeft(number, "+-"), ".")
	digits := strings.TrimLeft(whole+fraction, "0")
	power := 0
	for _, c := range []byte(strings.TrimLeft(exponent, "+-")) {
		if power < 1<<16 {
			power = power*10 + int(c-'0')
		}
	}
	if strings.HasPrefix(exponent, "-") {
		power = -power
	}
	sign := ""
	if strings.HasPrefix(number, "-") {
		sign = "-"
	}
	return sign + "0." + digits + "e" + strconv.Itoa(len(digits)-len(fraction)+power)
}"#,
            ),
            HelperName::ParseBool => (
                "returns the bool that a text says, or an error for each other text.",
                r#"(text string) Result[bool, ParseBoolError] {
	switch text {
	case "true":
		return Ok[ParseBoolError](true)
	case "false":
		return Ok[ParseBoolError](false)
	default:
		return Err[bool](ParseBoolError{})
	}
}"#,
            ),
            HelperName::QuietNan => (
                "returns the NaN of Rust, which has other bits than math.NaN().",
                r#"[F float32 | float64]() F {
	return F(math.Float64frombits(0x7ff8000000000000))
}"#,
            ),
            HelperName::Abs32 => (
                "returns a without its sign, every other bit kept, also those of a NaN.",
                r#"(a float32) float32 {
	return math.Float32frombits(math.Float32bits(a) &^ (1 << 31))
}"#,
            ),
            HelperName::Copysign32 => (
                "returns a with the sign of b, every other bit kept, also those of a NaN.",
                r#"(a, b float32) float32 {
	const sign = 1 << 31
	return math.Float32frombits(math.Float32bits(a)&^sign | math.Float32bits(b)&sign)
}"#,
            ),
            HelperName::SignumFloat => (
                "returns 1 with the sign of a, or NaN for NaN.",
                r#"[F float32 | float64](a F) F {
	if a != a {
		return quietNaN[F]()
	}
	return F(math.Copysign(1, float64(a)))
}"#,
            ),
            HelperName::FractFloat => (
                "returns what a has after the point, with the sign of a.",
                r#"[F float32 | float64](a F) F {
	return a - F(math.Trunc(float64(a)))
}"#,
            ),
            HelperName::ToDegrees => (
                "returns the angle in degrees, rounded as Rust does.",
                r#"[F float32 | float64](radians F) F {
	return F(radians * (180 / math.Pi))
}"#,
            ),
            HelperName::ToRadians => (
                "returns the angle in radians, rounded as Rust does.",
                r#"[F float32 | float64](degrees F) F {
	return F(degrees * (math.Pi / 180))
}"#,
            ),
            HelperName::NextUp => (
                "returns the least float greater than a, or a itself for NaN and infinity.",
                r#"[F float32 | float64](a F) F {
	if a != a {
		return a
	}
	if a, ok := any(a).(float32); ok {
		return F(math.Nextafter32(a, float32(math.Inf(1))))
	}
	return F(math.Nextafter(float64(a), math.Inf(1)))
}"#,
            ),
            HelperName::NextDown => (
                "returns the greatest float less than a, or a itself for NaN and -infinity.",
                r#"[F float32 | float64](a F) F {
	if a != a {
		return a
	}
	return -nextUp(-a)
}"#,
            ),
            HelperName::MinFloat => (
                "returns the lower of a and b, or the other one if one is NaN. Go's min returns NaN then.",
                r#"[F float32 | float64](a, b F) F {
	if a < b || b != b {
		return a
	}
	return b
}"#,
            ),
            HelperName::MaxFloat => (
                "returns the higher of a and b, or the other one if one is NaN. Go's max returns NaN then.",
                r#"[F float32 | float64](a, b F) F {
	if a > b || b != b {
		return a
	}
	return b
}"#,
            ),
            HelperName::ClampFloat => (
                "returns a or the limit that it is beyond, or panics if lowest <= highest does not hold.",
                r#"[F float32 | float64](a, lowest, highest F) F {
	switch {
	case !(lowest <= highest):
		lowest, highest := debugFloat(lowest, debugFormat{}), debugFloat(highest, debugFormat{})
		panic("min > max, or either was NaN. min = " + lowest + ", max = " + highest)
	case a < lowest:
		return lowest
	case a > highest:
		return highest
	default:
		return a
	}
}"#,
            ),
            HelperName::DivEuclidFloat => (
                "returns a / b as a whole number, rounded so that a - b*quotient is not negative.",
                r#"[F float32 | float64](a, b F) F {
	quotient := F(math.Trunc(float64(F(a / b))))
	switch {
	case !(math.Mod(float64(a), float64(b)) < 0):
		return quotient
	case b > 0:
		return quotient - 1
	default:
		return quotient + 1
	}
}"#,
            ),
            HelperName::RemEuclidFloat => (
                "returns what is left of a after divEuclidFloat, which is not negative.",
                r#"[F float32 | float64](a, b F) F {
	remainder := F(math.Mod(float64(a), float64(b)))
	if remainder < 0 {
		return remainder + F(math.Abs(float64(b)))
	}
	return remainder
}"#,
            ),
            HelperName::MidpointFloat => (
                "returns the middle of a and b, also where a + b is too large for F.",
                r#"[F float32 | float64](a, b F) F {
	x, y := float64(a), float64(b)
	if max(math.Abs(x), math.Abs(y)) <= math.MaxFloat64/2 {
		return F((x + y) / 2)
	}
	return F(x/2 + y/2)
}"#,
            ),
            HelperName::MulAdd32 => (
                "returns a*b + c rounded once. The sum of float64 is moved to an odd neighbor if it is not exact, as it is rounded again.",
                r#"(a, b, c float32) float32 {
	product, added := float64(a)*float64(b), float64(c)
	sum := product + added
	rest := (product - (sum - (sum - product))) + (added - (sum - product))
	switch isEven := math.Float64bits(sum)%2 == 0; {
	case isEven && rest > 0:
		sum = math.Nextafter(sum, math.Inf(1))
	case isEven && rest < 0:
		sum = math.Nextafter(sum, math.Inf(-1))
	}
	return float32(sum)
}"#,
            ),
            HelperName::IsNormal => (
                "returns whether a is neither zero, subnormal, infinite nor NaN.",
                r#"[F float32 | float64](a F) bool {
	size := math.Abs(float64(a))
	return size < math.Inf(1) && size > 0 && !isSubnormal(a)
}"#,
            ),
            HelperName::IsSubnormal => (
                "returns whether a is not zero, but too small to have every digit of F.",
                r#"[F float32 | float64](a F) bool {
	smallest := 0x1p-1022
	if _, ok := any(a).(float32); ok {
		smallest = 0x1p-126
	}
	return a != 0 && math.Abs(float64(a)) < smallest
}"#,
            ),
            HelperName::IsAlphabetic => (
                "reports whether c is alphabetic in the version of Unicode that Rust has.",
                r#"(c rune) bool {
	return isInRanges(c, alphabeticRunes)
}"#,
            ),
            HelperName::IsNumeric => (
                "reports whether c is numeric in the version of Unicode that Rust has.",
                r#"(c rune) bool {
	return isInRanges(c, numericRunes)
}"#,
            ),
            HelperName::IsAlphanumeric => (
                "reports whether c is alphabetic or numeric in the version of Unicode that Rust has.",
                r#"(c rune) bool {
	return isAlphabetic(c) || isNumeric(c)
}"#,
            ),
            HelperName::IsWhitespace => (
                "reports whether c is whitespace in the version of Unicode that Rust has.",
                r#"(c rune) bool {
	return isInRanges(c, whitespaceRunes)
}"#,
            ),
            HelperName::IsUppercase => (
                "reports whether c is uppercase in the version of Unicode that Rust has.",
                r#"(c rune) bool {
	return isInRanges(c, uppercaseRunes)
}"#,
            ),
            HelperName::IsLowercase => (
                "reports whether c is lowercase in the version of Unicode that Rust has.",
                r#"(c rune) bool {
	return isInRanges(c, lowercaseRunes)
}"#,
            ),
            HelperName::IsInRanges => (
                "reports whether c is in one of the ranges, given by the first rune of each and the first one after it.",
                r#"(c rune, ranges []rune) bool {
	i, isListed := slices.BinarySearch(ranges, c)
	return (i%2 == 0) == isListed
}"#,
            ),
            HelperName::AlphabeticRunes => (
                "holds the first rune of each range that Rust calls alphabetic, and the first one after it.",
                " = []rune{",
            ),
            HelperName::NumericRunes => (
                "holds the first rune of each range that Rust calls numeric, and the first one after it.",
                " = []rune{",
            ),
            HelperName::WhitespaceRunes => (
                "holds the first rune of each range that Rust calls whitespace, and the first one after it.",
                " = []rune{",
            ),
            HelperName::UppercaseRunes => (
                "holds the first rune of each range that Rust calls uppercase, and the first one after it.",
                " = []rune{",
            ),
            HelperName::LowercaseRunes => (
                "holds the first rune of each range that Rust calls lowercase, and the first one after it.",
                " = []rune{",
            ),
            HelperName::IsAsciiAlphabetic => (
                "reports whether c is an ASCII letter.",
                r#"[T rune | uint8](c T) bool {
	return isASCIIUppercase(c) || isASCIILowercase(c)
}"#,
            ),
            HelperName::IsAsciiUppercase => (
                "reports whether c is an uppercase ASCII letter.",
                r#"[T rune | uint8](c T) bool {
	return c >= 'A' && c <= 'Z'
}"#,
            ),
            HelperName::IsAsciiLowercase => (
                "reports whether c is a lowercase ASCII letter.",
                r#"[T rune | uint8](c T) bool {
	return c >= 'a' && c <= 'z'
}"#,
            ),
            HelperName::IsAsciiAlphanumeric => (
                "reports whether c is an ASCII letter or digit.",
                r#"[T rune | uint8](c T) bool {
	return isASCIIAlphabetic(c) || isASCIIDigit(c)
}"#,
            ),
            HelperName::IsAsciiDigit => (
                "reports whether c is an ASCII digit.",
                r#"[T rune | uint8](c T) bool {
	return c >= '0' && c <= '9'
}"#,
            ),
            HelperName::IsAsciiHexDigit => (
                "reports whether c is a hexadecimal ASCII digit.",
                r#"[T rune | uint8](c T) bool {
	return c >= '0' && c <= '9' || c >= 'A' && c <= 'F' || c >= 'a' && c <= 'f'
}"#,
            ),
            HelperName::IsAsciiPunctuation => (
                "reports whether c is ASCII punctuation.",
                r#"[T rune | uint8](c T) bool {
	return isASCIIGraphic(c) && !isASCIIAlphanumeric(c)
}"#,
            ),
            HelperName::IsAsciiGraphic => (
                "reports whether c is an ASCII character that is visible.",
                r#"[T rune | uint8](c T) bool {
	return c >= '!' && c <= '~'
}"#,
            ),
            HelperName::IsAsciiWhitespace => (
                "reports whether c is ASCII whitespace.",
                r#"[T rune | uint8](c T) bool {
	return c == ' ' || c == '\t' || c == '\n' || c == '\f' || c == '\r'
}"#,
            ),
            HelperName::IsAsciiControl => (
                "reports whether c is an ASCII control character.",
                r#"[T rune | uint8](c T) bool {
	return c < ' ' || c == '\x7f'
}"#,
            ),
            HelperName::ToAsciiUppercase => (
                "returns c, or the uppercase letter of a lowercase ASCII letter.",
                r#"[T rune | uint8](c T) T {
	if isASCIILowercase(c) {
		return c - 'a' + 'A'
	}
	return c
}"#,
            ),
            HelperName::ToAsciiLowercase => (
                "returns c, or the lowercase letter of an uppercase ASCII letter.",
                r#"[T rune | uint8](c T) T {
	if isASCIIUppercase(c) {
		return c - 'A' + 'a'
	}
	return c
}"#,
            ),
            HelperName::EqualIgnoringAsciiCase => (
                "reports whether a and b are equal, where the case of ASCII letters makes no difference.",
                r#"[T rune | uint8](a, b T) bool {
	return toASCIILowercase(a) == toASCIILowercase(b)
}"#,
            ),
            HelperName::IsDigit => (
                "reports whether c is a digit in the radix, or panics if the radix is not in 2 to 36.",
                r#"(c rune, radix uint32) bool {
	if radix < 2 || radix > 36 {
		panic("to_digit: invalid radix -- radix must be in the range 2 to 36 inclusive")
	}
	switch {
	case c >= '0' && c <= '9':
		return uint32(c-'0') < radix
	case c >= 'A' && c <= 'Z':
		return uint32(c-'A')+10 < radix
	case c >= 'a' && c <= 'z':
		return uint32(c-'a')+10 < radix
	default:
		return false
	}
}"#,
            ),
            HelperName::ToDigit => (
                "returns the number that c means as a digit in the radix, or panics if the radix is not in 2 to 36.",
                r#"(c rune, radix uint32) Option[uint32] {
	switch {
	case !isDigit(c, radix):
		return None[uint32]()
	case c <= '9':
		return Some(uint32(c - '0'))
	case c <= 'Z':
		return Some(uint32(c-'A') + 10)
	default:
		return Some(uint32(c-'a') + 10)
	}
}"#,
            ),
            HelperName::FromDigit => (
                "returns the digit for a number in the radix, or panics if the radix is above 36.",
                r#"(number, radix uint32) Option[rune] {
	switch {
	case radix > 36:
		panic("from_digit: radix is too high (maximum 36)")
	case number >= radix:
		return None[rune]()
	case number < 10:
		return Some('0' + rune(number))
	default:
		return Some('a' + rune(number-10))
	}
}"#,
            ),
            HelperName::RuneFrom => (
                "returns the character with the number, or None where Unicode has none.",
                r#"(number uint32) Option[rune] {
	if number > unicode.MaxRune || utf16.IsSurrogate(rune(number)) {
		return None[rune]()
	}
	return Some(rune(number))
}"#,
            ),
            HelperName::Shl => (
                "returns a << count, or panics if T does not have more than count bits.",
                r#"[T, N integer](a T, count N) T {
	if count < 0 || T(1)<<count == 0 {
		panic("attempt to shift left with overflow")
	}
	return a << count
}"#,
            ),
            HelperName::Shr => (
                "returns a >> count, or panics if T does not have more than count bits.",
                r#"[T, N integer](a T, count N) T {
	if count < 0 || T(1)<<count == 0 {
		panic("attempt to shift right with overflow")
	}
	return a >> count
}"#,
            ),
            HelperName::StrictAnd => (
                "returns whether a and b are true. Go evaluates both before the call.",
                r#"(a, b bool) bool {
	return a && b
}"#,
            ),
            HelperName::StrictOr => (
                "returns whether a or b is true. Go evaluates both before the call.",
                r#"(a, b bool) bool {
	return a || b
}"#,
            ),
            HelperName::ElementAt => (
                "returns the element at the index, or panics if there is none.",
                r#"[T any](values []T, index uint) T {
	return values[index]
}"#,
            ),
            HelperName::SliceFrom => (
                "returns the elements from start, or panics if there are fewer.",
                r#"[T any](values []T, start uint) []T {
	return values[start:]
}"#,
            ),
            HelperName::SliceOf => (
                "returns the elements from start to before end, or panics as Rust does.",
                r#"[T any](values []T, start, end uint) []T {
	switch count := uint(len(values)); {
	case start > count:
		panic(fmt.Sprintf("range start index %d out of range for slice of length %d", start, count))
	case end > count:
		panic(fmt.Sprintf("range end index %d out of range for slice of length %d", end, count))
	case start > end:
		panic(fmt.Sprintf("slice index starts at %d but ends at %d", start, end))
	}
	return values[start:end:end]
}"#,
            ),
            HelperName::SliceThrough => (
                "returns the elements from start to last, or panics as Rust does.",
                r#"[T any](values []T, start, last uint) []T {
	if count := uint(len(values)); start <= count && last >= count {
		panic(fmt.Sprintf("range end index %d out of range for slice of length %d", last, count))
	}
	return sliceOf(values, start, last+1)
}"#,
            ),
            HelperName::TextFrom => (
                "returns the text from the byte at start, or panics as Rust does.",
                r#"(text string, start uint) string {
	return textOf(text, start, uint(len(text)))
}"#,
            ),
            HelperName::TextOf => (
                "returns the text of the bytes from start to before end, or panics as Rust does.",
                r#"(text string, start, end uint) string {
	switch count := uint(len(text)); {
	case start > count:
		panic(fmt.Sprintf("start byte index %d is out of bounds for string of length %d", start, count))
	case end > count:
		panic(fmt.Sprintf("end byte index %d is out of bounds for string of length %d", end, count))
	case start > end:
		panic(fmt.Sprintf("byte range starts at %d but ends at %d", start, end))
	}
	checkEdge(text, "start", start)
	checkEdge(text, "end", end)
	return text[start:end]
}"#,
            ),
            HelperName::TextThrough => (
                "returns the text of the bytes from start to last, or panics as Rust does.",
                r#"(text string, start, last uint) string {
	if count := uint(len(text)); start <= count && last >= count {
		if last == count {
			checkEdge(text, "start", start)
		}
		panic(fmt.Sprintf("end byte index %d is out of bounds for string of length %d", last, count))
	}
	return textOf(text, start, last+1)
}"#,
            ),
            HelperName::CheckEdge => (
                "panics as Rust does if the index is inside a char of the text.",
                r#"(text, edge string, index uint) {
	if index == uint(len(text)) || utf8.RuneStart(text[index]) {
		return
	}
	first := index
	for !utf8.RuneStart(text[first]) {
		first--
	}
	inside, size := utf8.DecodeRuneInString(text[first:])
	shown := debugChar(inside, debugFormat{})
	panic(fmt.Sprintf("%s byte index %d is not a char boundary; it is inside %s (bytes %d..%d of string)", edge, index, shown, first, first+uint(size)))
}"#,
            ),
            HelperName::IsCharBoundary => (
                "returns whether a char starts at the index or the text ends there.",
                r#"(text string, index uint) bool {
	count := uint(len(text))
	return index == count || index < count && utf8.RuneStart(text[index])
}"#,
            ),
            HelperName::RepeatText => (
                "returns the text count times in a row, or panics if the result is too long.",
                r#"(text string, count uint) string {
	if text == "" {
		return ""
	}
	if count > math.MaxInt/uint(len(text)) {
		panic("capacity overflow")
	}
	return strings.Repeat(text, int(count))
}"#,
            ),
            HelperName::PopChar => (
                "removes the last char and returns it, or None if there is none.",
                r#"(text *string) Option[rune] {
	if *text == "" {
		return None[rune]()
	}
	last, size := utf8.DecodeLastRuneInString(*text)
	*text = (*text)[:len(*text)-size]
	return Some(last)
}"#,
            ),
            HelperName::RemoveChar => (
                "removes the char at the index and returns it, or panics as Rust does.",
                r#"(text *string, index uint) rune {
	rest := textFrom(*text, index)
	if rest == "" {
		panic("cannot remove a char from the end of a string")
	}
	removed, size := utf8.DecodeRuneInString(rest)
	*text = (*text)[:index] + rest[size:]
	return removed
}"#,
            ),
            HelperName::InsertText => (
                "inserts a text at the index, or panics if no char starts or ends there.",
                r#"(text *string, index uint, inserted string) {
	if !isCharBoundary(*text, index) {
		panic("assertion failed: self.is_char_boundary(idx)")
	}
	*text = (*text)[:index] + inserted + (*text)[index:]
}"#,
            ),
            HelperName::TruncateText => (
                "shortens a longer text to the length, or panics if that is inside a char.",
                r#"(text *string, length uint) {
	if length > uint(len(*text)) {
		return
	}
	if !isCharBoundary(*text, length) {
		panic("assertion failed: self.is_char_boundary(new_len)")
	}
	*text = (*text)[:length]
}"#,
            ),
            HelperName::IsAsciiText => (
                "reports whether every char of the text is in ASCII.",
                r#"(text string) bool {
	for _, c := range text {
		if c > '\x7f' {
			return false
		}
	}
	return true
}"#,
            ),
            HelperName::EqualTextsIgnoringAsciiCase => (
                "reports whether the texts are equal, where the case of ASCII letters makes no difference.",
                r#"(a, b string) bool {
	if len(a) != len(b) {
		return false
	}
	for index := range len(a) {
		if !equalIgnoringASCIICase(a[index], b[index]) {
			return false
		}
	}
	return true
}"#,
            ),
            HelperName::FoundAt => (
                "returns an index found in a text, or None for one below zero.",
                r#"(index int) Option[uint] {
	if index < 0 {
		return None[uint]()
	}
	return Some(uint(index))
}"#,
            ),
            HelperName::StartsWithFunc => (
                "reports whether holds returns true for the first char, and calls it at most once.",
                r#"(text string, holds func(c rune) bool) bool {
	first, size := utf8.DecodeRuneInString(text)
	return size > 0 && holds(first)
}"#,
            ),
            HelperName::EndsWithFunc => (
                "reports whether holds returns true for the last char, and calls it at most once.",
                r#"(text string, holds func(c rune) bool) bool {
	last, size := utf8.DecodeLastRuneInString(text)
	return size > 0 && holds(last)
}"#,
            ),
            HelperName::OptionOf => (
                "returns the value if there is one, or else None.",
                r#"[T any](value T, some bool) Option[T] {
	if some {
		return Some(value)
	}
	return None[T]()
}"#,
            ),
            HelperName::StripPrefixFunc => (
                "returns the text without its first char, or None if holds returns false for it.",
                r#"(text string, holds func(c rune) bool) Option[string] {
	first, size := utf8.DecodeRuneInString(text)
	if size > 0 && holds(first) {
		return Some(text[size:])
	}
	return None[string]()
}"#,
            ),
            HelperName::StripSuffixFunc => (
                "returns the text without its last char, or None if holds returns false for it.",
                r#"(text string, holds func(c rune) bool) Option[string] {
	last, size := utf8.DecodeLastRuneInString(text)
	if size > 0 && holds(last) {
		return Some(text[:len(text)-size])
	}
	return None[string]()
}"#,
            ),
            HelperName::SplitOnce => (
                "returns the parts around the first separator, or None if there is none.",
                r#"(text, separator string) Option[Tuple2[string, string]] {
	before, after, found := strings.Cut(text, separator)
	if found {
		return Some(Tuple2[string, string]{before, after})
	}
	return None[Tuple2[string, string]]()
}"#,
            ),
            HelperName::RsplitOnce => (
                "returns the parts around the last separator, or None if there is none.",
                r#"(text, separator string) Option[Tuple2[string, string]] {
	index := strings.LastIndex(text, separator)
	if index < 0 {
		return None[Tuple2[string, string]]()
	}
	return Some(Tuple2[string, string]{text[:index], text[index+len(separator):]})
}"#,
            ),
            HelperName::SplitOnceFunc => (
                "returns the parts around the first char for which holds returns true, or None if there is none.",
                r#"(text string, holds func(c rune) bool) Option[Tuple2[string, string]] {
	index := strings.IndexFunc(text, holds)
	if index < 0 {
		return None[Tuple2[string, string]]()
	}
	_, size := utf8.DecodeRuneInString(text[index:])
	return Some(Tuple2[string, string]{text[:index], text[index+size:]})
}"#,
            ),
            HelperName::RsplitOnceFunc => (
                "returns the parts around the last char for which holds returns true, or None if there is none.",
                r#"(text string, holds func(c rune) bool) Option[Tuple2[string, string]] {
	index := strings.LastIndexFunc(text, holds)
	if index < 0 {
		return None[Tuple2[string, string]]()
	}
	_, size := utf8.DecodeRuneInString(text[index:])
	return Some(Tuple2[string, string]{text[:index], text[index+size:]})
}"#,
            ),
            HelperName::SplitText => (
                "returns the parts of a text between the separators; an empty one is also at both ends.",
                r#"(text, separator string) []string {
	parts := strings.Split(text, separator)
	if separator == "" {
		return slices.Concat([]string{""}, parts, []string{""})
	}
	return parts
}"#,
            ),
            HelperName::SplitFunc => (
                "returns an iterator over the parts between the chars for which holds returns true, and asks it only up to the end of each part.",
                r#"(text string, holds func(c rune) bool) Iterator[string] {
	return &splitIter{rest: text, holds: holds}
}

type splitIter struct {
	rest   string
	holds  func(c rune) bool
	isDone bool
}

func (it *splitIter) Next() Option[string] {
	if it.isDone {
		return None[string]()
	}
	part := it.rest
	index := strings.IndexFunc(part, it.holds)
	if index < 0 {
		it.isDone = true
		return Some(part)
	}
	_, size := utf8.DecodeRuneInString(part[index:])
	it.rest = part[index+size:]
	return Some(part[:index])
}"#,
            ),
            HelperName::LinesOf => (
                "returns the lines of a text without their ends, which are \"\\n\" or \"\\r\\n\".",
                r#"(text string) []string {
	lines := strings.SplitAfter(text, "\n")
	if lines[len(lines)-1] == "" {
		lines = lines[:len(lines)-1]
	}
	for i, line := range lines {
		if ended, isEnded := strings.CutSuffix(line, "\n"); isEnded {
			lines[i] = strings.TrimSuffix(ended, "\r")
		}
	}
	return lines
}"#,
            ),
            HelperName::TrimFunc => (
                "removes the chars at both ends for which holds returns true, and calls it once for each char.",
                r#"(text string, holds func(c rune) bool) string {
	start := strings.IndexFunc(text, func(c rune) bool { return !holds(c) })
	if start < 0 {
		return ""
	}
	_, size := utf8.DecodeRuneInString(text[start:])
	end := start + size
	return text[start:end] + strings.TrimRightFunc(text[end:], holds)
}"#,
            ),
            HelperName::TrimStartMatches => (
                "removes the other text from the start as often as it is there.",
                r#"(text, removed string) string {
	for removed != "" && strings.HasPrefix(text, removed) {
		text = text[len(removed):]
	}
	return text
}"#,
            ),
            HelperName::TrimEndMatches => (
                "removes the other text from the end as often as it is there.",
                r#"(text, removed string) string {
	for removed != "" && strings.HasSuffix(text, removed) {
		text = text[:len(text)-len(removed)]
	}
	return text
}"#,
            ),
            HelperName::ReplaceFunc => (
                "returns the text with the other one in place of each char for which holds returns true.",
                r#"(text string, holds func(c rune) bool, with string) string {
	var replaced strings.Builder
	for _, c := range text {
		if holds(c) {
			replaced.WriteString(with)
		} else {
			replaced.WriteRune(c)
		}
	}
	return replaced.String()
}"#,
            ),
            HelperName::ReplaceAny => (
                "returns the text with the other one in place of each char that is one of those in chars.",
                r#"(text, chars, with string) string {
	return replaceFunc(text, isAnyOf(chars), with)
}"#,
            ),
            HelperName::IsAnyOf => (
                "returns a function that reports whether a char is one of those in a text.",
                r#"(chars string) func(c rune) bool {
	return func(c rune) bool { return strings.ContainsRune(chars, c) }
}"#,
            ),
            HelperName::GetElement => (
                "returns the element at the index, or None if there is none.",
                r#"[T any](values []T, index uint) Option[T] {
	if index < uint(len(values)) {
		return Some(values[index])
	}
	return None[T]()
}"#,
            ),
            HelperName::GetSliceFrom => (
                "returns the elements from start, or None if there are fewer.",
                r#"[T any](values []T, start uint) Option[[]T] {
	return getSliceOf(values, start, uint(len(values)))
}"#,
            ),
            HelperName::GetSliceOf => (
                "returns the elements from start to before end, or None if one is missing.",
                r#"[T any](values []T, start, end uint) Option[[]T] {
	if start > end || end > uint(len(values)) {
		return None[[]T]()
	}
	return Some(values[start:end:end])
}"#,
            ),
            HelperName::GetSliceThrough => (
                "returns the elements from start to last, or None if one is missing.",
                r#"[T any](values []T, start, last uint) Option[[]T] {
	if last >= uint(len(values)) {
		return None[[]T]()
	}
	return getSliceOf(values, start, last+1)
}"#,
            ),
            HelperName::GetTextFrom => (
                "returns the text from the byte at start, or None if that is past the end or inside a char.",
                r#"(text string, start uint) Option[string] {
	return getTextOf(text, start, uint(len(text)))
}"#,
            ),
            HelperName::GetTextOf => (
                "returns the text of the bytes from start to before end, or None if one is missing or a char is cut.",
                r#"(text string, start, end uint) Option[string] {
	if start > end || !isCharBoundary(text, start) || !isCharBoundary(text, end) {
		return None[string]()
	}
	return Some(text[start:end])
}"#,
            ),
            HelperName::GetTextThrough => (
                "returns the text of the bytes from start to last, or None if one is missing or a char is cut.",
                r#"(text string, start, last uint) Option[string] {
	if last >= uint(len(text)) {
		return None[string]()
	}
	return getTextOf(text, start, last+1)
}"#,
            ),
            HelperName::LastElement => (
                "returns the last element, or None if there is none.",
                r#"[T any](values []T) Option[T] {
	if len(values) == 0 {
		return None[T]()
	}
	return Some(values[len(values)-1])
}"#,
            ),
            HelperName::ContainsElement => (
                "returns whether an element is equal to the sought one.",
                r#"[T any](values []T, sought T, equal func(a, b T) bool) bool {
	for _, value := range values {
		if equal(value, sought) {
			return true
		}
	}
	return false
}"#,
            ),
            HelperName::IsSorted => (
                "returns whether each element is at most the next one, which no NaN is.",
                r#"[T cmp.Ordered](values []T) bool {
	for index := 1; index < len(values); index++ {
		if !(values[index-1] <= values[index]) {
			return false
		}
	}
	return true
}"#,
            ),
            HelperName::JoinSlices => (
                "returns the elements of all values with those of separator between them.",
                r#"[T any](values [][]T, separator []T) []T {
	joined := []T{}
	for index, value := range values {
		if index > 0 {
			joined = append(joined, separator...)
		}
		joined = append(joined, value...)
	}
	return joined
}"#,
            ),
            HelperName::ValueAt => (
                "returns the value of a key, or panics if there is none.",
                r#"[K comparable, V any](values map[K]V, key K) V {
	value, found := values[key]
	if !found {
		panic("no entry found for key")
	}
	return value
}"#,
            ),
            HelperName::GetValue => (
                "returns the value of a key, or None if there is none.",
                r#"[K comparable, V any](values map[K]V, key K) Option[V] {
	if value, found := values[key]; found {
		return Some(value)
	}
	return None[V]()
}"#,
            ),
            HelperName::OrInsert => (
                "returns the value of a key, after setting it to value if it has none.",
                r#"[K comparable, V any](values map[K]V, key K, value V) V {
	if old, found := values[key]; found {
		return old
	}
	values[key] = value
	return value
}"#,
            ),
            HelperName::OrInsertWith => (
                "returns the value of a key, after setting it to what value returns if it has none.",
                r#"[K comparable, V any](values map[K]V, key K, value func() V) V {
	if old, found := values[key]; found {
		return old
	}
	made := value()
	values[key] = made
	return made
}"#,
            ),
            HelperName::HasKey => (
                "returns whether there is a value for the key.",
                r#"[K comparable, V any](values map[K]V, key K) bool {
	_, found := values[key]
	return found
}"#,
            ),
            HelperName::PopLast => (
                "removes the last value and returns it, or None if there is none.",
                r#"[T any](values *[]T) Option[T] {
	last := len(*values) - 1
	if last < 0 {
		return None[T]()
	}
	value := (*values)[last]
	*values = (*values)[:last]
	return Some(value)
}"#,
            ),
            HelperName::WithCapacity => (
                "returns an empty slice with the capacity, or panics if it is too large. A T without a size has no limit.",
                r#"[T any](capacity uint) []T {
	size := uint(reflect.TypeFor[T]().Size())
	if size == 0 {
		return []T{}
	}
	if capacity > math.MaxInt/size {
		panic("capacity overflow")
	}
	return make([]T, 0, capacity)
}"#,
            ),
            HelperName::WithoutLimit => (
                "returns an empty slice for any capacity, since a T has no size in Rust.",
                r#"[T any](_ uint) []T {
	return []T{}
}"#,
            ),
            HelperName::InsertElement => (
                "inserts a value at the index, or panics if the index is past the end.",
                r#"[T any](values *[]T, index uint, value T) {
	if count := uint(len(*values)); index > count {
		panic(fmt.Sprintf("insertion index (is %d) should be <= len (is %d)", index, count))
	}
	*values = slices.Insert(*values, int(index), value)
}"#,
            ),
            HelperName::RemoveElement => (
                "removes the element at the index and returns it, or panics if there is none.",
                r#"[T any](values *[]T, index uint) T {
	if count := uint(len(*values)); index >= count {
		panic(fmt.Sprintf("removal index (is %d) should be < len (is %d)", index, count))
	}
	value := (*values)[index]
	*values = slices.Delete(*values, int(index), int(index)+1)
	return value
}"#,
            ),
            HelperName::SwapRemove => (
                "returns the element at the index and moves the last one there, or panics if there is none.",
                r#"[T any](values *[]T, index uint) T {
	count := uint(len(*values))
	if index >= count {
		panic(fmt.Sprintf("swap_remove index (is %d) should be < len (is %d)", index, count))
	}
	value := (*values)[index]
	(*values)[index] = (*values)[count-1]
	*values = (*values)[:count-1]
	return value
}"#,
            ),
            HelperName::SwapElements => (
                "swaps the elements at a and b, or panics if one of them does not exist.",
                r#"[T any](values []T, a, b uint) {
	for _, index := range [2]uint{a, b} {
		if count := uint(len(values)); index >= count {
			panic(fmt.Sprintf("index out of bounds: the len is %d but the index is %d", count, index))
		}
	}
	values[a], values[b] = values[b], values[a]
}"#,
            ),
            HelperName::TruncateSlice => (
                "removes the elements from the count on, if there are more.",
                r#"[T any](values *[]T, count uint) {
	if count < uint(len(*values)) {
		*values = (*values)[:count]
	}
}"#,
            ),
            HelperName::MoveElements => (
                "moves the elements of from to the end of values. It leaves from empty.",
                r#"[T any](values, from *[]T) {
	*values = append(*values, *from...)
	*from = []T{}
}"#,
            ),
            HelperName::ModifyValue => (
                "lets change change the value of a key, if it has one.",
                r#"[K comparable, V any](values map[K]V, key K, change func(value *V)) {
	if value, found := values[key]; found {
		change(&value)
		values[key] = value
	}
}"#,
            ),
            HelperName::DedupElements => (
                "removes the elements that are equal to the last one before them that is kept.",
                r#"[T any](values []T, equal func(a, b T) bool) []T {
	kept := values[:min(1, len(values))]
	for _, value := range values[len(kept):] {
		if !equal(value, kept[len(kept)-1]) {
			kept = append(kept, value)
		}
	}
	return kept
}"#,
            ),
            HelperName::RetainElements => (
                "removes the elements that are not to be kept.",
                r#"[T any](values *[]T, keep func(value T) bool) {
	*values = slices.DeleteFunc(*values, func(value T) bool { return !keep(value) })
}"#,
            ),
            HelperName::RetainEntries => (
                "removes the entries that are not to be kept. The values may be changed by keep.",
                r#"[K comparable, V any](values map[K]V, keep func(key K, value *V) bool) {
	for key, value := range inOrder(values) {
		if keep(key, &value) {
			values[key] = value
		} else {
			delete(values, key)
		}
	}
}"#,
            ),
            HelperName::RetainMembers => (
                "removes the members that are not to be kept.",
                r#"[T comparable](members map[T]struct{}, keep func(member T) bool) {
	for member := range inOrder(members) {
		if !keep(member) {
			delete(members, member)
		}
	}
}"#,
            ),
            HelperName::TakeEntries => (
                "moves all entries to a new map. It leaves values empty.",
                r#"[K comparable, V any](values map[K]V) map[K]V {
	entries := make(map[K]V, len(values))
	for key, value := range values {
		entries[key] = value
		delete(values, key)
	}
	return entries
}"#,
            ),
            HelperName::InsertValue => (
                "sets the value of a key and returns the one it had, or None.",
                r#"[K comparable, V any](values map[K]V, key K, value V) Option[V] {
	old, found := values[key]
	values[key] = value
	if found {
		return Some(old)
	}
	return None[V]()
}"#,
            ),
            HelperName::RemoveKey => (
                "removes a key and returns the value it had, or None.",
                r#"[K comparable, V any](values map[K]V, key K) Option[V] {
	old, found := values[key]
	delete(values, key)
	if found {
		return Some(old)
	}
	return None[V]()
}"#,
            ),
            HelperName::InsertMember => (
                "adds a member to a set and returns whether it is new.",
                r#"[T comparable](members map[T]struct{}, member T) bool {
	_, found := members[member]
	members[member] = struct{}{}
	return !found
}"#,
            ),
            HelperName::InsertEntries => (
                "adds each pair of a key with its value. The last value of a key stays.",
                r#"[K comparable, V any](values map[K]V, it Iterator[Tuple2[K, V]]) {
	for next := it.Next(); next.some; next = it.Next() {
		values[next.value.Field0] = next.value.Field1
	}
}"#,
            ),
            HelperName::InsertMembers => (
                "adds each member to a set.",
                r#"[T comparable](members map[T]struct{}, it Iterator[T]) {
	for next := it.Next(); next.some; next = it.Next() {
		members[next.value] = struct{}{}
	}
}"#,
            ),
            HelperName::RemoveMember => (
                "removes a member from a set and returns whether it was there.",
                r#"[T comparable](members map[T]struct{}, member T) bool {
	_, found := members[member]
	delete(members, member)
	return found
}"#,
            ),
            HelperName::ValueBehind => (
                "returns the value behind the pointer, or the zero value if the pointer is nil.",
                r#"[T any](pointer *T) T {
	if pointer == nil {
		var zero T
		return zero
	}
	return *pointer
}"#,
            ),
            HelperName::UnwrapOption => (
                "returns the value, or panics if there is none.",
                r#"[T any](o Option[T]) T {
	if !o.some {
		panic("called `Option::unwrap()` on a `None` value")
	}
	return o.value
}"#,
            ),
            HelperName::UnwrapResult => (
                "returns the value, or panics with the error.",
                r#"[T, E any](r Result[T, E], debug func(err E, f debugFormat) string) T {
	if !r.ok {
		panic("called `Result::unwrap()` on an `Err` value: " + debug(r.err, debugFormat{}))
	}
	return r.value
}"#,
            ),
            HelperName::ExpectOption => (
                "returns the value, or panics with the message if there is none.",
                r#"[T any](o Option[T], message string) T {
	if !o.some {
		panic(message)
	}
	return o.value
}"#,
            ),
            HelperName::ExpectResult => (
                "returns the value, or panics with the message and the error.",
                r#"[T, E any](r Result[T, E], message string, debug func(err E, f debugFormat) string) T {
	if !r.ok {
		panic(message + ": " + debug(r.err, debugFormat{}))
	}
	return r.value
}"#,
            ),
            HelperName::UnwrapErr => (
                "returns the error, or panics with the value.",
                r#"[T, E any](r Result[T, E], debug func(value T, f debugFormat) string) E {
	if r.ok {
		panic("called `Result::unwrap_err()` on an `Ok` value: " + debug(r.value, debugFormat{}))
	}
	return r.err
}"#,
            ),
            HelperName::ExpectErr => (
                "returns the error, or panics with the message and the value.",
                r#"[T, E any](r Result[T, E], message string, debug func(value T, f debugFormat) string) E {
	if r.ok {
		panic(message + ": " + debug(r.value, debugFormat{}))
	}
	return r.err
}"#,
            ),
            HelperName::UnwrapOptionOr => (
                "returns the value, or the other one if there is none.",
                r#"[T any](o Option[T], other T) T {
	if o.some {
		return o.value
	}
	return other
}"#,
            ),
            HelperName::UnwrapResultOr => (
                "returns the value, or the other one instead of an error.",
                r#"[T, E any](r Result[T, E], other T) T {
	if r.ok {
		return r.value
	}
	return other
}"#,
            ),
            HelperName::OkOption => (
                "returns the value, or None instead of an error.",
                r#"[T, E any](r Result[T, E]) Option[T] {
	if r.ok {
		return Some(r.value)
	}
	return None[T]()
}"#,
            ),
            HelperName::ErrOption => (
                "returns the error, or None instead of a value.",
                r#"[T, E any](r Result[T, E]) Option[E] {
	if r.ok {
		return None[E]()
	}
	return Some(r.err)
}"#,
            ),
            HelperName::OkOr => (
                "returns the value as Ok, or the error if there is none.",
                r#"[T, E any](o Option[T], err E) Result[T, E] {
	if o.some {
		return Ok[E](o.value)
	}
	return Err[T](err)
}"#,
            ),
            HelperName::MapOption => (
                "returns what the function makes of the value, or None if there is none.",
                r#"[T, U any](o Option[T], change func(T) U) Option[U] {
	if o.some {
		return Some(change(o.value))
	}
	return None[U]()
}"#,
            ),
            HelperName::MapResult => (
                "returns what the function makes of the value, or the error.",
                r#"[T, U, E any](r Result[T, E], change func(T) U) Result[U, E] {
	if r.ok {
		return Ok[E](change(r.value))
	}
	return Err[U](r.err)
}"#,
            ),
            HelperName::MapErr => (
                "returns the value, or what the function makes of the error.",
                r#"[T, E, F any](r Result[T, E], change func(E) F) Result[T, F] {
	if r.ok {
		return Ok[F](r.value)
	}
	return Err[T](change(r.err))
}"#,
            ),
            HelperName::AndThenOption => (
                "returns the result of the function for the value, or None if there is none.",
                r#"[T, U any](o Option[T], next func(T) Option[U]) Option[U] {
	if o.some {
		return next(o.value)
	}
	return None[U]()
}"#,
            ),
            HelperName::AndThenResult => (
                "returns the result of the function for the value, or the error.",
                r#"[T, U, E any](r Result[T, E], next func(T) Result[U, E]) Result[U, E] {
	if r.ok {
		return next(r.value)
	}
	return Err[U](r.err)
}"#,
            ),
            HelperName::UnwrapOptionOrElse => (
                "returns the value, or the result of the function if there is none.",
                r#"[T any](o Option[T], other func() T) T {
	if o.some {
		return o.value
	}
	return other()
}"#,
            ),
            HelperName::UnwrapResultOrElse => (
                "returns the value, or the result of the function for the error.",
                r#"[T, E any](r Result[T, E], other func(E) T) T {
	if r.ok {
		return r.value
	}
	return other(r.err)
}"#,
            ),
            HelperName::FilterOption => (
                "returns the value if the function holds for it, or None.",
                r#"[T any](o Option[T], holds func(T) bool) Option[T] {
	if o.some && holds(o.value) {
		return o
	}
	return None[T]()
}"#,
            ),
            HelperName::OrElseOption => (
                "returns the value, or the result of the function if there is none.",
                r#"[T any](o Option[T], other func() Option[T]) Option[T] {
	if o.some {
		return o
	}
	return other()
}"#,
            ),
            HelperName::OrElseResult => (
                "returns the value, or the result of the function for the error.",
                r#"[T, E, F any](r Result[T, E], other func(E) Result[T, F]) Result[T, F] {
	if r.ok {
		return Ok[F](r.value)
	}
	return other(r.err)
}"#,
            ),
            HelperName::OkOrElse => (
                "returns the value as Ok, or the result of the function as the error.",
                r#"[T, E any](o Option[T], err func() E) Result[T, E] {
	if o.some {
		return Ok[E](o.value)
	}
	return Err[T](err())
}"#,
            ),
            HelperName::IsSomeAnd => (
                "returns whether there is a value and the function holds for it.",
                r#"[T any](o Option[T], holds func(T) bool) bool {
	return o.some && holds(o.value)
}"#,
            ),
            HelperName::IsOkAnd => (
                "returns whether there is a value and the function holds for it.",
                r#"[T, E any](r Result[T, E], holds func(T) bool) bool {
	return r.ok && holds(r.value)
}"#,
            ),
            HelperName::DebugFormat => (
                "says how Rust shows the values inside another one for debugging.",
                r#" struct {
	isIndented bool
	hasSign    bool
	hasZeros   bool
	width      int
	fill       string
	pad        func(text string, width int, fill string) string
	precision  *int
}

func (f debugFormat) number(text string) string {
	if f.hasSign && text[0] != '-' && text != "NaN" {
		text = "+" + text
	}
	if f.hasZeros {
		return padZeros(text, f.width)
	}
	return f.padded(text, padStart)
}

func (f debugFormat) word(text string) string {
	if f.precision != nil {
		text = text[:min(*f.precision, len(text))]
	}
	return f.padded(text, padEnd)
}

func (f debugFormat) padded(text string, pad func(text string, width int, fill string) string) string {
	if f.pad != nil {
		pad = f.pad
	}
	return pad(text, f.width, cmp.Or(f.fill, " "))
}

func (f debugFormat) joined(start string, parts []string, end string) string {
	if !f.isIndented || len(parts) == 0 {
		return start + strings.Join(parts, ", ") + end
	}
	var lines strings.Builder
	lines.WriteString(strings.TrimRight(start, " ") + "\n")
	for _, part := range parts {
		lines.WriteString("    " + strings.ReplaceAll(part, "\n", "\n    ") + ",\n")
	}
	return lines.String() + strings.TrimLeft(end, " ,")
}"#,
            ),
            HelperName::DebugFields => (
                "returns how Rust shows a struct with named fields for debugging.",
                r#"(f debugFormat, name string, fields ...string) string {
	return f.joined(name+" { ", fields, " }")
}"#,
            ),
            HelperName::DebugValues => (
                "returns how Rust shows a struct with unnamed fields for debugging.",
                r#"(f debugFormat, name string, values ...string) string {
	return f.joined(name+"(", values, ")")
}"#,
            ),
            HelperName::DebugBool => (
                "returns how Rust shows a bool for debugging.",
                r#"(value bool, f debugFormat) string {
	return f.word(fmt.Sprint(value))
}"#,
            ),
            HelperName::DebugInteger => (
                "returns how Rust shows an integer for debugging.",
                r#"[T integer](value T, f debugFormat) string {
	return f.number(fmt.Sprint(value))
}"#,
            ),
            HelperName::DebugFloat => (
                "returns how Rust shows a float for debugging: with an exponent if it is large or small.",
                r#"[F float32 | float64](value F, f debugFormat) string {
	if f.precision != nil {
		return f.number(formatDecimals(value, *f.precision))
	}
	text := formatFloat(value)
	size := max(value, -value)
	switch {
	case value != value || math.IsInf(float64(value), 0):
		return f.number(text)
	case 0 < size && size < 1e-4 || size >= 1e16:
		whole, decimals, _ := strings.Cut(strings.TrimPrefix(text, "-"), ".")
		digits := strings.TrimLeft(whole+decimals, "0")
		exponent := len(digits) - len(decimals) - 1
		digits = strings.TrimRight(digits, "0")
		if len(digits) > 1 {
			digits = digits[:1] + "." + digits[1:]
		}
		if value < 0 {
			digits = "-" + digits
		}
		text = fmt.Sprintf("%se%d", digits, exponent)
	case !strings.Contains(text, "."):
		text += ".0"
	}
	return f.number(text)
}"#,
            ),
            HelperName::DebugChar => (
                "returns how Rust shows a char for debugging.",
                r#"(value rune, _ debugFormat) string {
	if value == '"' {
		return `'"'`
	}
	return "'" + escapeChar(value) + "'"
}"#,
            ),
            HelperName::DebugExitCode => (
                "returns how Rust shows an exit code for debugging.",
                r#"(code uint8, f debugFormat) string {
	return debugValues(f, "ExitCode", debugValues(f, "unix_exit_status", debugInteger(code, f)))
}"#,
            ),
            HelperName::DebugParseIntError => (
                "returns how Rust shows a ParseIntError for debugging.",
                r#"(e ParseIntError, f debugFormat) string {
	return debugFields(f, "ParseIntError", "kind: "+debugIntErrorKind(e.Kind, f))
}"#,
            ),
            HelperName::DebugParseFloatError => (
                "returns how Rust shows a ParseFloatError for debugging.",
                r#"(e ParseFloatError, f debugFormat) string {
	kind := "Invalid"
	if e.isEmpty {
		kind = "Empty"
	}
	return debugFields(f, "ParseFloatError", "kind: "+kind)
}"#,
            ),
            HelperName::DebugParseBoolError => (
                "returns how Rust shows a ParseBoolError for debugging.",
                r#"(_ ParseBoolError, _ debugFormat) string {
	return "ParseBoolError"
}"#,
            ),
            HelperName::DebugIntErrorKind => (
                "returns how Rust shows an IntErrorKind for debugging.",
                r#"(kind IntErrorKind, _ debugFormat) string {
	switch kind {
	case IntErrorKindEmpty:
		return "Empty"
	case IntErrorKindInvalidDigit:
		return "InvalidDigit"
	case IntErrorKindPosOverflow:
		return "PosOverflow"
	case IntErrorKindNegOverflow:
		return "NegOverflow"
	default:
		return "Zero"
	}
}"#,
            ),
            HelperName::DebugString => (
                "returns how Rust shows a string for debugging.",
                r#"(value string, _ debugFormat) string {
	var shown strings.Builder
	for _, c := range value {
		if c == '\'' {
			shown.WriteRune(c)
		} else {
			shown.WriteString(escapeChar(c))
		}
	}
	return `"` + shown.String() + `"`
}"#,
            ),
            HelperName::DebugUnit => (
                "returns how Rust shows () for debugging.",
                r#"(_ struct{}, f debugFormat) string {
	return f.word("()")
}"#,
            ),
            HelperName::DebugOptions => (
                "returns a function that shows Options for debugging, and their values with debug.",
                r#"[T any](debug func(value T, f debugFormat) string) func(o Option[T], f debugFormat) string {
	return func(o Option[T], f debugFormat) string {
		if o.some {
			return debugValues(f, "Some", debug(o.value, f))
		}
		return "None"
	}
}"#,
            ),
            HelperName::DebugResults => (
                "returns a function that shows Results for debugging, and what is inside with the two functions.",
                r#"[T, E any](debug func(value T, f debugFormat) string, debugErr func(err E, f debugFormat) string) func(r Result[T, E], f debugFormat) string {
	return func(r Result[T, E], f debugFormat) string {
		if r.ok {
			return debugValues(f, "Ok", debug(r.value, f))
		}
		return debugValues(f, "Err", debugErr(r.err, f))
	}
}"#,
            ),
            HelperName::DebugSlices => (
                "returns a function that shows slices for debugging, and their values with debug.",
                r#"[T any](debug func(value T, f debugFormat) string) func(values []T, f debugFormat) string {
	return func(values []T, f debugFormat) string {
		parts := make([]string, len(values))
		for i, value := range values {
			parts[i] = debug(value, f)
		}
		return f.joined("[", parts, "]")
	}
}"#,
            ),
            HelperName::DebugMaps => (
                "returns a function that shows maps for debugging, and what is inside with the two functions.",
                r#"[K comparable, V any](debugKey func(key K, f debugFormat) string, debug func(value V, f debugFormat) string) func(values map[K]V, f debugFormat) string {
	return func(values map[K]V, f debugFormat) string {
		var parts []string
		for key, value := range inOrder(values) {
			parts = append(parts, debugKey(key, f)+": "+debug(value, f))
		}
		return f.joined("{", parts, "}")
	}
}"#,
            ),
            HelperName::DebugSets => (
                "returns a function that shows sets for debugging, and their members with debug.",
                r#"[T comparable](debug func(member T, f debugFormat) string) func(members map[T]struct{}, f debugFormat) string {
	return func(members map[T]struct{}, f debugFormat) string {
		var parts []string
		for _, member := range keysOf(members) {
			parts = append(parts, debug(member, f))
		}
		return f.joined("{", parts, "}")
	}
}"#,
            ),
            HelperName::DebugBoxes => (
                "returns a function that shows what a pointer points to for debugging with debug.",
                r#"[T any](debug func(value T, f debugFormat) string) func(pointer *T, f debugFormat) string {
	return func(pointer *T, f debugFormat) string {
		return debug(*pointer, f)
	}
}"#,
            ),
            HelperName::DebugRanges => (
                "returns a function that shows a Range for debugging, and its ends with debug.",
                r#"[T any](debug func(value T, f debugFormat) string) func(r Range[T], f debugFormat) string {
	return func(r Range[T], f debugFormat) string {
		return debug(r.Start, f) + ".." + debug(r.End, f)
	}
}"#,
            ),
            HelperName::DebugInclusiveRanges => (
                "returns a function that shows a RangeInclusive for debugging, and its ends with debug.",
                r#"[T any](debug func(value T, f debugFormat) string) func(r RangeInclusive[T], f debugFormat) string {
	return func(r RangeInclusive[T], f debugFormat) string {
		return debug(r.Start, f) + "..=" + debug(r.End, f)
	}
}"#,
            ),
            HelperName::DebugRangesFrom => (
                "returns a function that shows a RangeFrom for debugging, and its start with debug.",
                r#"[T any](debug func(value T, f debugFormat) string) func(r RangeFrom[T], f debugFormat) string {
	return func(r RangeFrom[T], f debugFormat) string {
		return debug(r.Start, f) + ".."
	}
}"#,
            ),
            HelperName::EscapeChar => (
                "returns a character, or what Rust writes for it where it cannot be seen.",
                r#"(c rune) string {
	i, isListed := slices.BinarySearch(escapedRunes, c)
	switch {
	case c == 0:
		return `\0`
	case c == '\t':
		return `\t`
	case c == '\n':
		return `\n`
	case c == '\r':
		return `\r`
	case c == '"' || c == '\'' || c == '\\':
		return `\` + string(c)
	case (i%2 == 0) == isListed:
		return fmt.Sprintf(`\u{%x}`, c)
	default:
		return string(c)
	}
}"#,
            ),
            HelperName::EscapedRunes => (
                "holds the first rune of each range that Rust escapes, and the first one after it.",
                " = []rune{",
            ),
            HelperName::Same => (
                "returns a == b.",
                r#"[T comparable](a, b T) bool {
	return a == b
}"#,
            ),
            HelperName::EqualSlices => (
                "returns a function that compares slices, and their values with equal.",
                r#"[T any](equal func(a, b T) bool) func(a, b []T) bool {
	return func(a, b []T) bool {
		if len(a) != len(b) {
			return false
		}
		for i := range a {
			if !equal(a[i], b[i]) {
				return false
			}
		}
		return true
	}
}"#,
            ),
            HelperName::EqualMaps => (
                "returns a function that compares maps, and their values with equal.",
                r#"[K comparable, V any](equal func(a, b V) bool) func(a, b map[K]V) bool {
	return func(a, b map[K]V) bool {
		if len(a) != len(b) {
			return false
		}
		for key, value := range inOrder(a) {
			if other, found := b[key]; !found || !equal(value, other) {
				return false
			}
		}
		return true
	}
}"#,
            ),
            HelperName::EqualOptions => (
                "returns a function that compares Options, and their values with equal.",
                r#"[T any](equal func(a, b T) bool) func(a, b Option[T]) bool {
	return func(a, b Option[T]) bool {
		if a.some && b.some {
			return equal(a.value, b.value)
		}
		return a.some == b.some
	}
}"#,
            ),
            HelperName::EqualResults => (
                "returns a function that compares Results, and what is inside with the two functions.",
                r#"[T, E any](equal func(a, b T) bool, equalErr func(a, b E) bool) func(a, b Result[T, E]) bool {
	return func(a, b Result[T, E]) bool {
		switch {
		case a.ok != b.ok:
			return false
		case a.ok:
			return equal(a.value, b.value)
		default:
			return equalErr(a.err, b.err)
		}
	}
}"#,
            ),
            HelperName::EqualBoxes => (
                "returns a function that compares what two pointers point to with equal.",
                r#"[T any](equal func(a, b T) bool) func(a, b *T) bool {
	return func(a, b *T) bool {
		return equal(*a, *b)
	}
}"#,
            ),
            HelperName::ValuesOf => (
                "returns the values that are left, for a loop to range over.",
                r#"[T any](it Iterator[T]) iter.Seq[T] {
	return func(yield func(T) bool) {
		for next := it.Next(); next.some && yield(next.value); next = it.Next() {
		}
	}
}"#,
            ),
            HelperName::InOrder => (
                "returns the keys of a map with their values, in the order of keysOf.",
                r#"[K comparable, V any](values map[K]V) iter.Seq2[K, V] {
	return func(yield func(key K, value V) bool) {
		for _, key := range keysOf(values) {
			if !yield(key, values[key]) {
				return
			}
		}
	}
}"#,
            ),
            HelperName::KeysOf => (
                "returns the keys of a map in one order each time, as Rust does while no key is added.",
                r#"[K comparable, V any](values map[K]V) []K {
	return slices.SortedFunc(maps.Keys(values), func(a, b K) int {
		return compareKeys(reflect.ValueOf(&a).Elem(), reflect.ValueOf(&b).Elem())
	})
}"#,
            ),
            HelperName::ValuesOfMap => (
                "returns the values of a map in the order of its keys.",
                r#"[K comparable, V any](entries map[K]V) []V {
	values := make([]V, 0, len(entries))
	for _, value := range inOrder(entries) {
		values = append(values, value)
	}
	return values
}"#,
            ),
            HelperName::EntriesOf => (
                "returns each key of a map with its value, in the order of the keys.",
                r#"[K comparable, V any](values map[K]V) []Tuple2[K, V] {
	entries := make([]Tuple2[K, V], 0, len(values))
	for key, value := range inOrder(values) {
		entries = append(entries, Tuple2[K, V]{Field0: key, Field1: value})
	}
	return entries
}"#,
            ),
            HelperName::SetOf => (
                "returns a set with the members.",
                r#"[T comparable](members []T) map[T]struct{} {
	set := make(map[T]struct{}, len(members))
	for _, member := range members {
		set[member] = struct{}{}
	}
	return set
}"#,
            ),
            HelperName::UnionOf => (
                "returns the members of the larger set, or of a if none is, and then those that only the other has.",
                r#"[T comparable](a, b map[T]struct{}) []T {
	if len(a) < len(b) {
		a, b = b, a
	}
	return append(keysOf(a), differenceOf(b, a)...)
}"#,
            ),
            HelperName::IntersectionOf => (
                "returns the members that both sets have.",
                r#"[T comparable](a, b map[T]struct{}) []T {
	return slices.DeleteFunc(keysOf(a), func(member T) bool { return !hasKey(b, member) })
}"#,
            ),
            HelperName::DifferenceOf => (
                "returns the members of a that b does not have.",
                r#"[T comparable](a, b map[T]struct{}) []T {
	return slices.DeleteFunc(keysOf(a), func(member T) bool { return hasKey(b, member) })
}"#,
            ),
            HelperName::SymmetricDifferenceOf => (
                "returns the members that only a has, and then those that only b has.",
                r#"[T comparable](a, b map[T]struct{}) []T {
	return append(differenceOf(a, b), differenceOf(b, a)...)
}"#,
            ),
            HelperName::IsSubset => (
                "returns whether b has every member of a.",
                r#"[T comparable](a, b map[T]struct{}) bool {
	for member := range a {
		if !hasKey(b, member) {
			return false
		}
	}
	return true
}"#,
            ),
            HelperName::IsSuperset => (
                "returns whether a has every member of b.",
                r#"[T comparable](a, b map[T]struct{}) bool {
	return isSubset(b, a)
}"#,
            ),
            HelperName::IsDisjoint => (
                "returns whether no member is in both sets.",
                r#"[T comparable](a, b map[T]struct{}) bool {
	for member := range a {
		if hasKey(b, member) {
			return false
		}
	}
	return true
}"#,
            ),
            HelperName::CompareKeys => (
                "compares two keys of one type part by part, and returns 0 only for equal ones.",
                r#"(a, b reflect.Value) int {
	switch a.Kind() {
	case reflect.Bool:
		return cmp.Compare(fromBool[int](a.Bool()), fromBool[int](b.Bool()))
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		return cmp.Compare(a.Int(), b.Int())
	case reflect.String:
		return cmp.Compare(a.String(), b.String())
	case reflect.Struct:
		for i := range a.NumField() {
			if order := compareKeys(a.Field(i), b.Field(i)); order != 0 {
				return order
			}
		}
		return 0
	case reflect.Interface:
		a, b = a.Elem(), b.Elem()
		switch {
		case !a.IsValid() || !b.IsValid():
			return cmp.Compare(fromBool[int](a.IsValid()), fromBool[int](b.IsValid()))
		case a.Type() != b.Type():
			return cmp.Compare(a.Type().String(), b.Type().String())
		default:
			return compareKeys(a, b)
		}
	default:
		return cmp.Compare(a.Uint(), b.Uint())
	}
}"#,
            ),
            HelperName::ProgramArgs => (
                "returns an iterator over the arguments of the program, which panics at one that is not UTF-8.",
                r#"() Iterator[string] {
	return mapIter(iterSlice(os.Args), func(arg string) string {
		if !utf8.ValidString(arg) {
			panic(fmt.Sprintf("called `Result::unwrap()` on an `Err` value: %q", arg))
		}
		return arg
	})
}"#,
            ),
            HelperName::IterSlice => (
                "returns an iterator over the elements of a slice.",
                r#"[T any](values []T) Iterator[T] {
	return &sliceIter[T]{rest: values}
}

type sliceIter[T any] struct {
	rest []T
}

func (it *sliceIter[T]) Next() Option[T] {
	if len(it.rest) == 0 {
		return None[T]()
	}
	next := it.rest[0]
	it.rest = it.rest[1:]
	return Some(next)
}"#,
            ),
            HelperName::IterPointers => (
                "returns an iterator over pointers to the elements of a slice.",
                r#"[T any](values []T) Iterator[*T] {
	pointers := make([]*T, len(values))
	for index := range values {
		pointers[index] = &values[index]
	}
	return iterSlice(pointers)
}"#,
            ),
            HelperName::IterRange => (
                "returns an iterator over the numbers from start to the one before end.",
                r#"[T integer](start, end T) Iterator[T] {
	return &rangeIter[T]{start: start, end: end}
}

type rangeIter[T integer] struct {
	start, end T
}

func (it *rangeIter[T]) Next() Option[T] {
	if it.start >= it.end {
		return None[T]()
	}
	next := it.start
	it.start++
	return Some(next)
}"#,
            ),
            HelperName::IterInclusive => (
                "returns an iterator over the numbers from start to end. After end it is done, as end may be the largest number of its type.",
                r#"[T integer](start, end T) Iterator[T] {
	return &inclusiveIter[T]{start: start, end: end, isDone: start > end}
}

type inclusiveIter[T integer] struct {
	start, end T
	isDone     bool
}

func (it *inclusiveIter[T]) Next() Option[T] {
	if it.isDone {
		return None[T]()
	}
	next := it.start
	it.isDone = it.start == it.end
	it.start++
	return Some(next)
}"#,
            ),
            HelperName::IterRangeOf => (
                "returns an iterator over the numbers of r.",
                r#"[T integer](r Range[T]) Iterator[T] {
	return iterRange(r.Start, r.End)
}"#,
            ),
            HelperName::IterInclusiveOf => (
                "returns an iterator over the numbers of r.",
                r#"[T integer](r RangeInclusive[T]) Iterator[T] {
	return iterInclusive(r.Start, r.End)
}"#,
            ),
            HelperName::IterFrom => (
                "returns an iterator over the numbers from start on, which panics when asked for the largest of T.",
                r#"[T integer](start T) Iterator[T] {
	return &fromIter[T]{start: start}
}

type fromIter[T integer] struct {
	start T
}

func (it *fromIter[T]) Next() Option[T] {
	next := it.start
	it.start = add(next, 1)
	return Some(next)
}"#,
            ),
            HelperName::IterRangeBy => (
                "returns an iterator over start and each number that is step after the one before it, up to the one before end.",
                r#"[T integer](start, end T, step uint) Iterator[T] {
	return &rangeByIter[T]{next: start, last: lastInSteps(start, end-1, step), step: step, isDone: start >= end}
}"#,
            ),
            HelperName::IterInclusiveBy => (
                "returns an iterator over start and each number that is step after the one before it, up to end.",
                r#"[T integer](start, end T, step uint) Iterator[T] {
	return &rangeByIter[T]{next: start, last: lastInSteps(start, end, step), step: step, isDone: start > end}
}

type rangeByIter[T integer] struct {
	next, last T
	step       uint
	isDone     bool
}

func (it *rangeByIter[T]) Next() Option[T] {
	if it.isDone {
		return None[T]()
	}
	next := it.next
	it.isDone = it.next == it.last
	it.next += T(it.step)
	return Some(next)
}"#,
            ),
            HelperName::LastInSteps => (
                "returns the last number up to end that steps from start lead to. The distance between them may be too large for a uint of 32 bits.",
                r#"[T integer](start, end T, step uint) T {
	return end - T((uint64(end)-uint64(start))%uint64(stepOf(step)))
}"#,
            ),
            HelperName::IterFromBy => (
                "returns an iterator over start and each number that is step after the one before it, which panics when it would reach the largest of T.",
                r#"[T integer](start T, step uint) Iterator[T] {
	return &fromByIter[T]{start: start, step: stepOf(step)}
}

type fromByIter[T integer] struct {
	start         T
	step, between uint
}

func (it *fromByIter[T]) Next() Option[T] {
	next := it.start + T(it.between)
	if next < it.start || uint(next)-uint(it.start) != it.between {
		panic("attempt to add with overflow")
	}
	it.start = add(next, 1)
	it.between = it.step - 1
	return Some(next)
}"#,
            ),
            HelperName::LendRange => (
                "returns an iterator that takes its numbers out of r, so that r holds those that are left.",
                r#"[T integer](r *Range[T]) Iterator[T] {
	return (*lentRangeIter[T])(r)
}

type lentRangeIter[T integer] Range[T]

func (it *lentRangeIter[T]) Next() Option[T] {
	if it.Start >= it.End {
		return None[T]()
	}
	next := it.Start
	it.Start++
	return Some(next)
}"#,
            ),
            HelperName::LendFrom => (
                "returns an iterator that takes its numbers out of r, so that r holds those that are left. It panics when asked for the largest of T.",
                r#"[T integer](r *RangeFrom[T]) Iterator[T] {
	return (*lentFromIter[T])(r)
}

type lentFromIter[T integer] RangeFrom[T]

func (it *lentFromIter[T]) Next() Option[T] {
	next := it.Start
	it.Start = add(next, 1)
	return Some(next)
}"#,
            ),
            HelperName::IterRunesFrom => (
                "returns an iterator over the runes from start on without surrogates, which panics when asked for the largest.",
                r#"(start rune) Iterator[rune] {
	return &runesFromIter{start: start}
}

type runesFromIter struct {
	start rune
}

func (it *runesFromIter) Next() Option[rune] {
	next := it.start
	switch next {
	case 0xd7ff:
		it.start = 0xe000
	case utf8.MaxRune:
		panic("overflow in `Step::forward`")
	default:
		it.start++
	}
	return Some(next)
}"#,
            ),
            HelperName::IterChars => (
                "returns an iterator over the chars of a text.",
                r#"(text string) Iterator[rune] {
	return &charsIter{rest: text}
}

type charsIter struct {
	rest string
}

func (it *charsIter) Next() Option[rune] {
	if it.rest == "" {
		return None[rune]()
	}
	next, size := utf8.DecodeRuneInString(it.rest)
	it.rest = it.rest[size:]
	return Some(next)
}"#,
            ),
            HelperName::IterCharIndices => (
                "returns an iterator over the chars of a text, each with the index of its first byte.",
                r#"(text string) Iterator[Tuple2[uint, rune]] {
	return &charIndicesIter{text: text}
}

type charIndicesIter struct {
	text  string
	index int
}

func (it *charIndicesIter) Next() Option[Tuple2[uint, rune]] {
	if it.index == len(it.text) {
		return None[Tuple2[uint, rune]]()
	}
	index := it.index
	next, size := utf8.DecodeRuneInString(it.text[index:])
	it.index += size
	return Some(Tuple2[uint, rune]{uint(index), next})
}"#,
            ),
            HelperName::MapIter => (
                "returns an iterator over what the function makes of each value when asked for it.",
                r#"[T, U any](it Iterator[T], change func(T) U) Iterator[U] {
	return mappedIter[T, U]{source: it, change: change}
}

type mappedIter[T, U any] struct {
	source Iterator[T]
	change func(T) U
}

func (it mappedIter[T, U]) Next() Option[U] {
	if next := it.source.Next(); next.some {
		return Some(it.change(next.value))
	}
	return None[U]()
}"#,
            ),
            HelperName::FilterIter => (
                "returns an iterator over the values for which the function holds.",
                r#"[T any](it Iterator[T], holds func(T) bool) Iterator[T] {
	return filteredIter[T]{source: it, holds: holds}
}

type filteredIter[T any] struct {
	source Iterator[T]
	holds  func(T) bool
}

func (it filteredIter[T]) Next() Option[T] {
	next := it.source.Next()
	for next.some && !it.holds(next.value) {
		next = it.source.Next()
	}
	return next
}"#,
            ),
            HelperName::FilterMapIter => (
                "returns an iterator over what the function makes of the values, without each None.",
                r#"[T, U any](it Iterator[T], change func(T) Option[U]) Iterator[U] {
	return filterMappedIter[T, U]{source: it, change: change}
}

type filterMappedIter[T, U any] struct {
	source Iterator[T]
	change func(T) Option[U]
}

func (it filterMappedIter[T, U]) Next() Option[U] {
	for next := it.source.Next(); next.some; next = it.source.Next() {
		if changed := it.change(next.value); changed.some {
			return changed
		}
	}
	return None[U]()
}"#,
            ),
            HelperName::SkipWhileIter => (
                "returns an iterator from the first value for which the function does not hold.",
                r#"[T any](it Iterator[T], holds func(T) bool) Iterator[T] {
	return &skippedWhileIter[T]{source: it, holds: holds}
}

type skippedWhileIter[T any] struct {
	source  Iterator[T]
	holds   func(T) bool
	started bool
}

func (it *skippedWhileIter[T]) Next() Option[T] {
	next := it.source.Next()
	for !it.started && next.some {
		if !it.holds(next.value) {
			it.started = true
			break
		}
		next = it.source.Next()
	}
	return next
}"#,
            ),
            HelperName::TakeWhileIter => (
                "returns an iterator that ends at the first value for which the function does not hold.",
                r#"[T any](it Iterator[T], holds func(T) bool) Iterator[T] {
	return &takenWhileIter[T]{source: it, holds: holds}
}

type takenWhileIter[T any] struct {
	source Iterator[T]
	holds  func(T) bool
	ended  bool
}

func (it *takenWhileIter[T]) Next() Option[T] {
	if it.ended {
		return None[T]()
	}
	next := it.source.Next()
	if next.some && !it.holds(next.value) {
		it.ended = true
		return None[T]()
	}
	return next
}"#,
            ),
            HelperName::MapWhileIter => (
                "returns an iterator over what the function makes of each value, which gives None where the function does.",
                r#"[T, U any](it Iterator[T], change func(T) Option[U]) Iterator[U] {
	return mappedWhileIter[T, U]{source: it, change: change}
}

type mappedWhileIter[T, U any] struct {
	source Iterator[T]
	change func(T) Option[U]
}

func (it mappedWhileIter[T, U]) Next() Option[U] {
	if next := it.source.Next(); next.some {
		return it.change(next.value)
	}
	return None[U]()
}"#,
            ),
            HelperName::InspectIter => (
                "returns an iterator over the values, which shows each to the function when asked for it.",
                r#"[T any](it Iterator[T], look func(T)) Iterator[T] {
	return inspectedIter[T]{source: it, look: look}
}

type inspectedIter[T any] struct {
	source Iterator[T]
	look   func(T)
}

func (it inspectedIter[T]) Next() Option[T] {
	next := it.source.Next()
	if next.some {
		it.look(next.value)
	}
	return next
}"#,
            ),
            HelperName::EnumerateIter => (
                "returns an iterator over the values, each with its number from 0.",
                r#"[T any](it Iterator[T]) Iterator[Tuple2[uint, T]] {
	return &enumeratedIter[T]{source: it}
}

type enumeratedIter[T any] struct {
	source Iterator[T]
	number uint
}

func (it *enumeratedIter[T]) Next() Option[Tuple2[uint, T]] {
	next := it.source.Next()
	if !next.some {
		return None[Tuple2[uint, T]]()
	}
	number := it.number
	it.number++
	return Some(Tuple2[uint, T]{number, next.value})
}"#,
            ),
            HelperName::ZipIter => (
                "returns an iterator over pairs of both, which ends with the first one that ends.",
                r#"[T, U any](left Iterator[T], right Iterator[U]) Iterator[Tuple2[T, U]] {
	return zippedIter[T, U]{left: left, right: right}
}

type zippedIter[T, U any] struct {
	left  Iterator[T]
	right Iterator[U]
}

func (it zippedIter[T, U]) Next() Option[Tuple2[T, U]] {
	left := it.left.Next()
	if !left.some {
		return None[Tuple2[T, U]]()
	}
	right := it.right.Next()
	if !right.some {
		return None[Tuple2[T, U]]()
	}
	return Some(Tuple2[T, U]{left.value, right.value})
}"#,
            ),
            HelperName::ZipIndexed => (
                "returns an iterator over pairs of both, which asks neither for more than the shorter one has.",
                r#"[T, U any](left Iterator[T], right Iterator[U]) Iterator[Tuple2[T, U]] {
	return indexedPairsIter[T, U]{left: left, right: right}
}

type indexedPairsIter[T, U any] struct {
	left  Iterator[T]
	right Iterator[U]
}

func (it indexedPairsIter[T, U]) Next() Option[Tuple2[T, U]] {
	if it.Len() == 0 {
		return None[Tuple2[T, U]]()
	}
	return Some(Tuple2[T, U]{it.left.Next().value, it.right.Next().value})
}

func (it indexedPairsIter[T, U]) Len() uint {
	return min(lenOf(it.left), lenOf(it.right))
}"#,
            ),
            HelperName::LenOf => (
                "returns how many values are left in an iterator that knows it.",
                r#"(iterator any) uint {
	return iterator.(interface{ Len() uint }).Len()
}"#,
            ),
            HelperName::ChainIter => (
                "returns an iterator over the values of the first one, then those of the second.",
                r#"[T any](first, second Iterator[T]) Iterator[T] {
	return &chainedIter[T]{first: first, second: second}
}

type chainedIter[T any] struct {
	first, second Iterator[T]
}

func (it *chainedIter[T]) Next() Option[T] {
	if it.first != nil {
		if next := it.first.Next(); next.some {
			return next
		}
		it.first = nil
	}
	return it.second.Next()
}"#,
            ),
            HelperName::SkipIter => (
                "returns an iterator without the first values. It passes over them when it is first asked.",
                r#"[T any](it Iterator[T], count uint) Iterator[T] {
	return &skippedIter[T]{source: it, count: count}
}

type skippedIter[T any] struct {
	source Iterator[T]
	count  uint
}

func (it *skippedIter[T]) Next() Option[T] {
	for ; it.count > 0; it.count-- {
		if !it.source.Next().some {
			return None[T]()
		}
	}
	return it.source.Next()
}"#,
            ),
            HelperName::TakeIter => (
                "returns an iterator over the first values. It does not ask for more than their count.",
                r#"[T any](it Iterator[T], count uint) Iterator[T] {
	return &takenIter[T]{source: it, count: count}
}

type takenIter[T any] struct {
	source Iterator[T]
	count  uint
}

func (it *takenIter[T]) Next() Option[T] {
	if it.count == 0 {
		return None[T]()
	}
	it.count--
	return it.source.Next()
}"#,
            ),
            HelperName::StepByIter => (
                "returns an iterator over the first value and each that is step after the one before it. It passes over those between them when it is asked for the next.",
                r#"[T any](it Iterator[T], step uint) Iterator[T] {
	return &spacedIter[T]{source: it, step: stepOf(step)}
}

type spacedIter[T any] struct {
	source        Iterator[T]
	step, between uint
}

func (it *spacedIter[T]) Next() Option[T] {
	between := it.between
	it.between = it.step - 1
	for ; between > 0; between-- {
		if !it.source.Next().some {
			return None[T]()
		}
	}
	return it.source.Next()
}"#,
            ),
            HelperName::StepOf => (
                "returns step, and panics if it is 0.",
                r#"(step uint) uint {
	if step == 0 {
		panic("assertion failed: step != 0")
	}
	return step
}"#,
            ),
            HelperName::FlattenIter => (
                "returns an iterator over the values of each iterator in turn.",
                r#"[T any](it Iterator[Iterator[T]]) Iterator[T] {
	return &flattenedIter[T]{source: it}
}

type flattenedIter[T any] struct {
	source  Iterator[Iterator[T]]
	current Iterator[T]
}

func (it *flattenedIter[T]) Next() Option[T] {
	for {
		if it.current != nil {
			if next := it.current.Next(); next.some {
				return next
			}
			it.current = nil
		}
		following := it.source.Next()
		if !following.some {
			return None[T]()
		}
		it.current = following.value
	}
}"#,
            ),
            HelperName::IterOption => (
                "returns an iterator over the value of an Option, if it has one.",
                r#"[T any](option Option[T]) Iterator[T] {
	return &optionIter[T]{rest: option}
}

type optionIter[T any] struct {
	rest Option[T]
}

func (it *optionIter[T]) Next() Option[T] {
	next := it.rest
	it.rest = None[T]()
	return next
}"#,
            ),
            HelperName::FuseIter => (
                "returns an iterator over the values up to the first end, which is not asked again after it.",
                r#"[T any](it Iterator[T]) Iterator[T] {
	return &fusedIter[T]{source: it}
}

type fusedIter[T any] struct {
	source Iterator[T]
}

func (it *fusedIter[T]) Next() Option[T] {
	if it.source == nil {
		return None[T]()
	}
	next := it.source.Next()
	if !next.some {
		it.source = nil
	}
	return next
}"#,
            ),
            HelperName::RevIter => (
                "returns an iterator over the values from the last to the first.",
                r#"[T any](it Iterator[T]) Iterator[T] {
	return reversedIter[T]{source: it}
}

type reversedIter[T any] struct {
	source Iterator[T]
}

func (it reversedIter[T]) Next() Option[T] {
	return nextBack(it.source)
}

// NextBack returns the first of the values that are left.
func (it reversedIter[T]) NextBack() Option[T] {
	return it.source.Next()
}"#,
            ),
            HelperName::NextBack => (
                "returns the last of the values that are left in an iterator that can be asked from its end.",
                r#"[T any](it Iterator[T]) Option[T] {
	return it.(interface{ NextBack() Option[T] }).NextBack()
}"#,
            ),
            HelperName::CountIter => (
                "returns how many values are left. It asks for each of them.",
                r#"[T any](it Iterator[T]) uint {
	var count uint
	for it.Next().some {
		count++
	}
	return count
}"#,
            ),
            HelperName::LastIter => (
                "returns the last of the values that are left.",
                r#"[T any](it Iterator[T]) Option[T] {
	var last Option[T]
	for next := it.Next(); next.some; next = it.Next() {
		last = next
	}
	return last
}"#,
            ),
            HelperName::NthIter => (
                "returns the value after the first n. It does not ask again after the end.",
                r#"[T any](it Iterator[T], n uint) Option[T] {
	for ; n > 0; n-- {
		if !it.Next().some {
			return None[T]()
		}
	}
	return it.Next()
}"#,
            ),
            HelperName::FoldIter => (
                "returns what the function makes of the result so far and each value in turn.",
                r#"[T, U any](it Iterator[T], result U, combine func(U, T) U) U {
	for next := it.Next(); next.some; next = it.Next() {
		result = combine(result, next.value)
	}
	return result
}"#,
            ),
            HelperName::ForEachIter => (
                "calls the function with each value that is left.",
                r#"[T any](it Iterator[T], do func(T)) {
	for next := it.Next(); next.some; next = it.Next() {
		do(next.value)
	}
}"#,
            ),
            HelperName::AnyIter => (
                "returns whether the function holds for a value. It asks for none after that one.",
                r#"[T any](it Iterator[T], holds func(T) bool) bool {
	for next := it.Next(); next.some; next = it.Next() {
		if holds(next.value) {
			return true
		}
	}
	return false
}"#,
            ),
            HelperName::AllIter => (
                "returns whether the function holds for all values. It asks for none after one for which it does not.",
                r#"[T any](it Iterator[T], holds func(T) bool) bool {
	for next := it.Next(); next.some; next = it.Next() {
		if !holds(next.value) {
			return false
		}
	}
	return true
}"#,
            ),
            HelperName::FindIter => (
                "returns the first value for which the function holds. It asks for none after that one.",
                r#"[T any](it Iterator[T], holds func(T) bool) Option[T] {
	next := it.Next()
	for next.some && !holds(next.value) {
		next = it.Next()
	}
	return next
}"#,
            ),
            HelperName::FindMapIter => (
                "returns the first Some that the function makes of a value. It asks for none after that one.",
                r#"[T, U any](it Iterator[T], change func(T) Option[U]) Option[U] {
	for next := it.Next(); next.some; next = it.Next() {
		if changed := change(next.value); changed.some {
			return changed
		}
	}
	return None[U]()
}"#,
            ),
            HelperName::PositionIter => (
                "returns the number, counted from 0, of the first value for which the function holds. It asks for none after that one.",
                r#"[T any](it Iterator[T], holds func(T) bool) Option[uint] {
	var position uint
	for next := it.Next(); next.some; next = it.Next() {
		if holds(next.value) {
			return Some(position)
		}
		position++
	}
	return None[uint]()
}"#,
            ),
            HelperName::RpositionIter => (
                "returns the number, counted from 0 at the start, of the last value for which the function holds. It asks for none before that one.",
                r#"[T any](it Iterator[T], holds func(T) bool) Option[uint] {
	position := lenOf(it)
	for last := nextBack(it); last.some; last = nextBack(it) {
		position--
		if holds(last.value) {
			return Some(position)
		}
	}
	return None[uint]()
}"#,
            ),
            HelperName::MinIter => (
                "returns the smallest of the values that are left, and the first of equal ones.",
                r#"[T cmp.Ordered](it Iterator[T]) Option[T] {
	smallest := it.Next()
	for next := smallest; next.some; next = it.Next() {
		if next.value < smallest.value {
			smallest = next
		}
	}
	return smallest
}"#,
            ),
            HelperName::MaxIter => (
                "returns the largest of the values that are left, and the last of equal ones.",
                r#"[T cmp.Ordered](it Iterator[T]) Option[T] {
	largest := it.Next()
	for next := largest; next.some; next = it.Next() {
		if next.value >= largest.value {
			largest = next
		}
	}
	return largest
}"#,
            ),
            HelperName::MinByKeyIter => (
                "returns the value with the smallest key, and the first of those with equal keys.",
                r#"[T any, K cmp.Ordered](it Iterator[T], keyOf func(T) K) Option[T] {
	smallest := it.Next()
	if !smallest.some {
		return smallest
	}
	lowest := keyOf(smallest.value)
	for next := it.Next(); next.some; next = it.Next() {
		if key := keyOf(next.value); key < lowest {
			smallest, lowest = next, key
		}
	}
	return smallest
}"#,
            ),
            HelperName::MaxByKeyIter => (
                "returns the value with the largest key, and the last of those with equal keys.",
                r#"[T any, K cmp.Ordered](it Iterator[T], keyOf func(T) K) Option[T] {
	largest := it.Next()
	if !largest.some {
		return largest
	}
	highest := keyOf(largest.value)
	for next := it.Next(); next.some; next = it.Next() {
		if key := keyOf(next.value); key >= highest {
			largest, highest = next, key
		}
	}
	return largest
}"#,
            ),
            HelperName::SumIter => (
                "returns the sum of the values that are left, or panics if T cannot hold it.",
                r#"[T integer](it Iterator[T]) T {
	var sum T
	for next := it.Next(); next.some; next = it.Next() {
		before := sum
		sum += next.value
		if (sum < before) != (next.value < 0) {
			panic("attempt to add with overflow")
		}
	}
	return sum
}"#,
            ),
            HelperName::SumFloats => (
                "returns the sum of the values that are left, or -0 if there are none.",
                r#"[F float32 | float64](it Iterator[F]) F {
	sum := F(math.Copysign(0, -1))
	for next := it.Next(); next.some; next = it.Next() {
		sum += next.value
	}
	return sum
}"#,
            ),
            HelperName::ProductIter => (
                "returns the product of the values that are left, or panics if T cannot hold it.",
                r#"[T integer](it Iterator[T]) T {
	product := T(1)
	for next := it.Next(); next.some; next = it.Next() {
		product = mul(product, next.value)
	}
	return product
}"#,
            ),
            HelperName::ProductFloats => (
                "returns the product of the values that are left.",
                r#"[F float32 | float64](it Iterator[F]) F {
	product := F(1)
	for next := it.Next(); next.some; next = it.Next() {
		product = F(product * next.value)
	}
	return product
}"#,
            ),
            HelperName::CollectIter => (
                "returns a slice of the values that are left.",
                r#"[T any](it Iterator[T]) []T {
	values := []T{}
	for next := it.Next(); next.some; next = it.Next() {
		values = append(values, next.value)
	}
	return values
}"#,
            ),
            HelperName::CollectText => (
                "returns the text of the characters or parts of text that are left.",
                r#"[T rune | string](it Iterator[T]) string {
	var text strings.Builder
	for next := it.Next(); next.some; next = it.Next() {
		text.WriteString(string(next.value))
	}
	return text.String()
}"#,
            ),
            HelperName::CollectMap => (
                "returns a map of the pairs that are left. The last value of a key stays.",
                r#"[K comparable, V any](it Iterator[Tuple2[K, V]]) map[K]V {
	values := map[K]V{}
	insertEntries(values, it)
	return values
}"#,
            ),
            HelperName::CollectSet => (
                "returns a set of the values that are left.",
                r#"[T comparable](it Iterator[T]) map[T]struct{} {
	members := map[T]struct{}{}
	insertMembers(members, it)
	return members
}"#,
            ),
            HelperName::ExhaustIter => (
                "asks for every value that is left, each of which is the empty one.",
                r#"(it Iterator[struct{}]) struct{} {
	for it.Next().some {
	}
	return struct{}{}
}"#,
            ),
            HelperName::UntilNone => (
                "returns what the function makes of the values before the first None, or None if there is one. It asks for none after that one.",
                r#"[T, U any](it Iterator[Option[T]], gather func(Iterator[T]) U) Option[U] {
	values := &untilNoneIter[T]{source: it}
	if gathered := gather(values); !values.stopped {
		return Some(gathered)
	}
	return None[U]()
}

type untilNoneIter[T any] struct {
	source  Iterator[Option[T]]
	stopped bool
}

func (it *untilNoneIter[T]) Next() Option[T] {
	next := it.source.Next()
	it.stopped = next.some && !next.value.some
	return next.value
}"#,
            ),
            HelperName::UntilErr => (
                "returns what the function makes of the values before the first Err, or that error if there is one. It asks for none after that one.",
                r#"[T, U, E any](it Iterator[Result[T, E]], gather func(Iterator[T]) U) Result[U, E] {
	values := &untilErrIter[T, E]{source: it}
	if gathered := gather(values); !values.failed.some {
		return Ok[E](gathered)
	}
	return Err[U](values.failed.value)
}

type untilErrIter[T, E any] struct {
	source Iterator[Result[T, E]]
	failed Option[E]
}

func (it *untilErrIter[T, E]) Next() Option[T] {
	next := it.source.Next()
	if !next.some {
		return None[T]()
	}
	if !next.value.ok {
		it.failed = Some(next.value.err)
		return None[T]()
	}
	return Some(next.value.value)
}"#,
            ),
            HelperName::Itself => (
                "returns its argument.",
                r#"[T any](value T) T {
	return value
}"#,
            ),
            HelperName::PadStart => (
                "returns the text with fills before it, up to a width in characters.",
                r#"(text string, width int, fill string) string {
	for range width - len([]rune(text)) {
		text = fill + text
	}
	return text
}"#,
            ),
            HelperName::PadBoth => (
                "returns the text with fills on both sides, up to a width in characters.",
                r#"(text string, width int, fill string) string {
	for missing := width - len([]rune(text)); missing > 0; missing-- {
		if missing%2 == 0 {
			text = fill + text
		} else {
			text += fill
		}
	}
	return text
}"#,
            ),
            HelperName::PadEnd => (
                "returns the text with fills after it, up to a width in characters.",
                r#"(text string, width int, fill string) string {
	for range width - len([]rune(text)) {
		text += fill
	}
	return text
}"#,
            ),
            HelperName::PadZeros => (
                "returns the number with zeros after its sign, up to a width in characters.",
                r#"(number string, width int) string {
	start := 0
	if number[0] == '-' || number[0] == '+' {
		start = 1
	}
	for len(number) < width {
		number = number[:start] + "0" + number[start:]
	}
	return number
}"#,
            ),
            HelperName::FormatFloat => (
                "returns the fewest digits that read back as the value. Of two that are as near,\n// Rust takes the larger, but strconv the even one.",
                r#"[F float32 | float64](value F) string {
	bits := 64
	if _, isSingle := any(value).(float32); isSingle {
		bits = 32
	}
	text := strconv.FormatFloat(float64(value), 'f', -1, bits)
	switch text {
	case "+Inf":
		return "inf"
	case "-Inf":
		return "-inf"
	}
	last := len(text) - 1
	decimals := len(text) - strings.Index(text, ".")
	longer := strconv.FormatFloat(float64(value), 'f', decimals, 64)
	isExact := math.Mod(float64(value), math.Ldexp(1, -decimals)) == 0
	if isExact && longer == text+"5" {
		return text[:last] + string(text[last]+1)
	}
	return text
}"#,
            ),
            HelperName::FormatDecimals => (
                "returns the value rounded to a number of decimals.",
                r#"[F float32 | float64](value F, decimals int) string {
	switch text := strconv.FormatFloat(float64(value), 'f', decimals, 64); text {
	case "+Inf":
		return "inf"
	case "-Inf":
		return "-inf"
	default:
		return text
	}
}"#,
            ),
            HelperName::CheckedWidth => (
                "returns the width, or panics if it is more than Rust can format.",
                r#"(width uint) int {
	if width > 65535 {
		panic("Formatting argument out of range")
	}
	return int(width)
}"#,
            ),
            HelperName::CloneRepeated => (
                "returns a slice with the value at the end, and before it copies made with clone.",
                r#"[T any](clone func(value T) T, value T, count int) []T {
	values := make([]T, count)
	for i := range values {
		if i < count-1 {
			values[i] = clone(value)
		} else {
			values[i] = value
		}
	}
	return values
}"#,
            ),
            HelperName::CloneSlices => (
                "returns a function that copies a slice, and its values with clone.",
                r#"[T any](clone func(value T) T) func(values []T) []T {
	return func(values []T) []T {
		cloned := make([]T, len(values))
		for i, value := range values {
			cloned[i] = clone(value)
		}
		return cloned
	}
}"#,
            ),
            HelperName::CloneMaps => (
                "returns a function that copies a map, and its values with clone.",
                r#"[K comparable, V any](clone func(value V) V) func(values map[K]V) map[K]V {
	return func(values map[K]V) map[K]V {
		cloned := make(map[K]V, len(values))
		for key, value := range inOrder(values) {
			cloned[key] = clone(value)
		}
		return cloned
	}
}"#,
            ),
            HelperName::CloneOptions => (
                "returns a function that copies an Option, and its value with clone.",
                r#"[T any](clone func(value T) T) func(o Option[T]) Option[T] {
	return func(o Option[T]) Option[T] {
		if o.some {
			return Some(clone(o.value))
		}
		return o
	}
}"#,
            ),
            HelperName::CloneBoxes => (
                "returns a function that copies what a pointer points to with clone.",
                r#"[T any](clone func(value T) T) func(pointer *T) *T {
	return func(pointer *T) *T {
		return new(clone(*pointer))
	}
}"#,
            ),
            HelperName::CloneResults => (
                "returns a function that copies a Result, and what is inside with the two functions.",
                r#"[T, E any](clone func(value T) T, cloneErr func(err E) E) func(r Result[T, E]) Result[T, E] {
	return func(r Result[T, E]) Result[T, E] {
		if r.ok {
			return Ok[E](clone(r.value))
		}
		return Err[T](cloneErr(r.err))
	}
}"#,
            ),
        }
    }
}

impl Display for DebugFormat {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let DebugFormat {
            layout,
            has_sign,
            padding,
            precision,
        } = self;
        let is_indented = *layout == Layout::Indented;
        let padding = padding.iter().flat_map(|padding| {
            let width = match &padding.width {
                Width::Literal(width) => width.to_string(),
                Width::Argument(width) => width.to_string(),
            };
            let fill = Expr::Text(padding.fill.to_string());
            [
                padding.has_zeros.then(|| "hasZeros: true".to_string()),
                Some(format!("width: {width}")),
                (padding.fill != ' ').then(|| format!("fill: {fill}")),
                padding.pad.map(|pad| format!("pad: {pad}")),
            ]
        });
        let flags = [
            is_indented.then(|| "isIndented: true".to_string()),
            has_sign.then(|| "hasSign: true".to_string()),
        ];
        let precision = precision.map(|precision| format!("precision: new({precision})"));
        let set = flags.into_iter().chain(padding).chain([precision]);
        let set: Vec<String> = set.flatten().collect();
        write!(f, "{}{{{}}}", HelperName::DebugFormat, set.join(", "))
    }
}

impl Display for Derived {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(match self {
            Derived::Clone => "clone",
            Derived::Equality => "equal",
            Derived::Debug => "debug",
        })
    }
}

fn of_package(package: Package, derived: Derived) -> String {
    let function = ExportedName::from(derived.to_string().as_str());
    format!("{package}.{function}")
}

impl Derivation {
    fn of_function(&self, derived: Derived) -> String {
        match (self, derived) {
            (Derivation::Defined { of, by, functions }, _) if functions.is_empty() => match &**by {
                Definer::Derived => format!("{of}.{derived}"),
                Definer::Method(name) => format!("{of}.{name}"),
                Definer::Function(item) => item.to_string(),
            },
            (Derivation::Defined { of, by, functions }, _) => {
                let functions = functions.iter().map(|by| by.of_function(derived));
                let (head, other) = match derived {
                    Derived::Clone => (format!("func(a {of}) {of} "), None),
                    Derived::Equality => (format!("func(a, b {of}) bool "), Some("b".to_string())),
                    Derived::Debug => {
                        let head = format!("func(a {of}, f {}) string ", HelperName::DebugFormat);
                        (head, Some("f".to_string()))
                    }
                };
                let receiver = match **by {
                    Definer::Derived | Definer::Method(_) => None,
                    Definer::Function(_) => Some("a".to_string()),
                };
                let arguments = receiver.into_iter().chain(other).chain(functions);
                let arguments: Vec<String> = arguments.collect();
                let called = match &**by {
                    Definer::Derived => format!("a.{derived}"),
                    Definer::Method(name) => format!("a.{name}"),
                    Definer::Function(item) => item.to_string(),
                };
                let only = format!("return {called}({})", arguments.join(", "));
                match Closure::is_one_line(&head, &only) {
                    true => format!("{head}{{ {only} }}"),
                    false => format!("{head}{{\n\t{}\n}}", only.replace('\n', "\n\t")),
                }
            }
            (Derivation::Slice(element), _) => {
                format!("{}[[]{element}]", of_package(Package::Slices, derived))
            }
            (Derivation::Map(key, value), Derived::Clone) => {
                let function = of_package(Package::Maps, derived);
                format!("{function}[map[{key}]{value}]")
            }
            (Derivation::Map(key, value), _) => {
                let function = of_package(Package::Maps, derived);
                format!("{function}[map[{key}]{value}, map[{key}]{value}]")
            }
            (Derivation::Tuple(functions), _) => {
                let size = TupleSize::of(functions);
                let functions = functions.iter().map(|by| by.of_function(derived));
                let functions: Vec<String> = functions.collect();
                format!(
                    "{}({})",
                    TupleFunction { derived, size },
                    functions.join(", ")
                )
            }
            (Derivation::Shown(helper, inside), _) => {
                format!("{helper}({})", inside.of_function(derived))
            }
            (Derivation::Function(name), _) => name.to_string(),
            (Derivation::Plain { helper, of: None }, _) => helper.to_string(),
            (
                Derivation::Plain {
                    helper,
                    of: Some(of),
                },
                _,
            ) => format!("{helper}[{of}]"),
            (Derivation::Parts(whole), _) => {
                let helper = whole.helper(derived);
                match whole {
                    Whole::Option(value) | Whole::Slice(value) | Whole::Box(value) => {
                        format!("{helper}({})", value.of_function(derived))
                    }
                    Whole::Result(value, error) => {
                        let [value, error] = [value, error].map(|part| part.of_function(derived));
                        format!("{helper}({value}, {error})")
                    }
                    Whole::Map { key, value } => {
                        let value = value.of_function(derived);
                        match key {
                            Key::Type(key) => format!("{helper}[{key}]({value})"),
                            Key::Function(key) => {
                                format!("{helper}({}, {value})", key.of_function(derived))
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Display for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let predeclared = match self {
            Type::Bool => Predeclared::Bool,
            Type::Integer(Integer::I8) => Predeclared::Int8,
            Type::Integer(Integer::I16) => Predeclared::Int16,
            Type::Integer(Integer::I32) => Predeclared::Int32,
            Type::Integer(Integer::I64) => Predeclared::Int64,
            Type::Integer(Integer::Isize) => Predeclared::Int,
            Type::Integer(Integer::U8) => Predeclared::Uint8,
            Type::Integer(Integer::U16) => Predeclared::Uint16,
            Type::Integer(Integer::U32) => Predeclared::Uint32,
            Type::Integer(Integer::U64) => Predeclared::Uint64,
            Type::Integer(Integer::Usize) => Predeclared::Uint,
            Type::Float(Float::F32) => Predeclared::Float32,
            Type::Float(Float::F64) => Predeclared::Float64,
            Type::Rune => Predeclared::Rune,
            Type::String => Predeclared::String,
            Type::Empty => return f.write_str("struct{}"),
            Type::Named(name) => return write!(f, "{name}"),
            Type::Option(value) => {
                return write!(f, "{}[{value}]", LibraryType::Option);
            }
            Type::Result(value, error) => {
                return write!(f, "{}[{value}, {error}]", LibraryType::Result);
            }
            Type::Slice(element) => return write!(f, "[]{element}"),
            Type::Map(key, value) => return write!(f, "map[{key}]{value}"),
            Type::Pointer(to) => return write!(f, "*{to}"),
            Type::Function { derived, of } => {
                return match derived {
                    Derived::Clone => write!(f, "func({of}) {of}"),
                    Derived::Equality => write!(f, "func(a, b {of}) {}", Predeclared::Bool),
                    Derived::Debug => {
                        let (options, text) = (HelperName::DebugFormat, Predeclared::String);
                        write!(f, "func({of}, {options}) {text}")
                    }
                };
            }
            Type::Closure { parameters, result } => {
                let parameters: Vec<String> = parameters.iter().map(Type::to_string).collect();
                write!(f, "func({})", parameters.join(", "))?;
                let mut result = result.iter();
                return result.try_for_each(|result| write!(f, " {result}"));
            }
            Type::Box(inside) => return write!(f, "{}[{inside}]", LibraryType::Box),
        };
        write!(f, "{predeclared}")
    }
}

impl Display for Member {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Member::Exported(name) => write!(f, "{name}"),
            Member::Value => f.write_str("value"),
            Member::Error => f.write_str("err"),
            Member::IsSome => f.write_str("some"),
            Member::IsOk => f.write_str("ok"),
        }
    }
}

fn write_body<'a>(
    f: &mut Formatter<'_>,
    statements: impl IntoIterator<Item = &'a Statement>,
) -> Result {
    for statement in statements {
        if let Statement::For {
            label: Some(label), ..
        } = statement
        {
            writeln!(f, "{label}:")?;
        }
        for line in statement.to_string().lines() {
            writeln!(f, "\t{line}")?;
        }
    }
    Ok(())
}

impl Display for Statement {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Statement::Var { name, ty, init } => writeln!(f, "var {name} {ty} = {init}"),
            Statement::Declare { name, ty } => writeln!(f, "var {name} {ty}"),
            Statement::Assign { place, value } => {
                writeln!(f, "{} = {value}", Expr::from(place))
            }
            Statement::Append { place, value } => {
                writeln!(f, "{} += {value}", Expr::from(place))
            }
            Statement::Discard(value) => writeln!(f, "_ = {value}"),
            Statement::Call { callee, arguments } => {
                write_call(f, callee, arguments, Depth::OUTSIDE, Place::Anywhere)?;
                f.write_str("\n")
            }
            Statement::Return(None) => f.write_str("return\n"),
            Statement::Return(Some(value)) => writeln!(f, "return {value}"),
            Statement::If(branches) => branches.fmt(f),
            Statement::Switch {
                subject,
                cases,
                otherwise,
            } => {
                f.write_str("switch ")?;
                subject.write(f, Precedence::Lowest, Depth::OUTSIDE, Place::BeforeBlock)?;
                write_cases(f, cases, otherwise)
            }
            Statement::TypeSwitch {
                name,
                subject,
                cases,
                otherwise,
            } => {
                f.write_str("switch ")?;
                if let Some(name) = name {
                    write!(f, "{name} := ")?;
                }
                let (depth, place) = (Depth::OUTSIDE, Place::BeforeBlock);
                subject.write_before(f, Suffix::TypeOfSwitch, depth, place)?;
                write_cases(f, cases, otherwise)
            }
            Statement::ConditionSwitch { cases, otherwise } => {
                f.write_str("switch")?;
                write_cases(f, cases, otherwise)
            }
            Statement::Assert {
                value,
                holds,
                subject,
                variant,
            } => {
                let value = value.as_ref().map_or("_".to_string(), LocalName::to_string);
                write!(f, "{value}, {holds} := ")?;
                let (depth, place) = (Depth::OUTSIDE, Place::Anywhere);
                subject.write_before(f, Suffix::Assertion(variant), depth, place)?;
                f.write_str("\n")
            }
            Statement::Panic(value) => writeln!(f, "{}({value})", Predeclared::Panic),
            Statement::Exit(status) => writeln!(f, "{}.Exit({status})", Package::Os),
            Statement::Print { stream, printed } => {
                let name = match (stream, printed) {
                    (Stream::Output, Printed::Value(_, Ending::Open)) => "Print",
                    (Stream::Output, Printed::Value(_, Ending::Line)) => "Println",
                    (Stream::Output, Printed::Format(_)) => "Printf",
                    (Stream::Error, Printed::Value(_, Ending::Open)) => "Fprint",
                    (Stream::Error, Printed::Value(_, Ending::Line)) => "Fprintln",
                    (Stream::Error, Printed::Format(_)) => "Fprintf",
                };
                write!(f, "{}.{name}(", Package::Fmt)?;
                let (separator, depth) = match stream {
                    Stream::Output => ("", Depth::OUTSIDE),
                    Stream::Error => {
                        write!(f, "{}.Stderr", Package::Os)?;
                        (", ", Depth::OUTSIDE.inside())
                    }
                };
                match printed {
                    Printed::Value(None, _) => {}
                    Printed::Value(Some(value), _) => {
                        f.write_str(separator)?;
                        value.write(f, Precedence::Lowest, depth, Place::Anywhere)?;
                    }
                    Printed::Format(format) => {
                        f.write_str(separator)?;
                        write_format(f, format, depth)?;
                    }
                }
                f.write_str(")\n")
            }
            Statement::Block(inside) => {
                f.write_str("{\n")?;
                write_body(f, inside)?;
                f.write_str("}\n")
            }
            Statement::For { clause, body, .. } => {
                f.write_str("for ")?;
                clause.write(f)?;
                f.write_str("{\n")?;
                if let Clause::Count {
                    counting: Counting::Down,
                    counter,
                    limit: CountLimit::Excluded,
                    ..
                } = clause
                {
                    writeln!(f, "\t{counter}--")?;
                }
                write_body(f, body)?;
                f.write_str("}\n")
            }
            Statement::Break(None) => f.write_str("break\n"),
            Statement::Break(Some(label)) => writeln!(f, "break {label}"),
            Statement::Continue(None) => f.write_str("continue\n"),
            Statement::Continue(Some(label)) => writeln!(f, "continue {label}"),
        }
    }
}

impl Closure {
    const LONGEST_LINE: usize = 80;

    fn is_one_line(head: &str, only: &str) -> bool {
        !only.contains('\n') && head.len() + only.len() <= Self::LONGEST_LINE
    }
}

impl Display for Closure {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let parameters = self.parameters.iter();
        let parameters = parameters.map(|(name, ty)| format!("{name} {ty}"));
        let parameters: Vec<String> = parameters.collect();
        let result = self.result.iter().map(|result| format!("{result} "));
        let head = format!(
            "func({}) {}",
            parameters.join(", "),
            result.collect::<String>()
        );
        f.write_str(&head)?;
        let body = std::fmt::from_fn(|f| write_body(f, &self.body)).to_string();
        match (self.body.as_slice(), body.trim()) {
            ([Statement::Return(Some(_))], only) if Closure::is_one_line(&head, only) => {
                write!(f, "{{ {only} }}")
            }
            _ => write!(f, "{{\n{body}}}"),
        }
    }
}

impl Display for If {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let condition = &self.condition;
        f.write_str("if ")?;
        condition.write(f, Precedence::Lowest, Depth::OUTSIDE, Place::BeforeBlock)?;
        f.write_str(" {\n")?;
        write_body(f, &self.then)?;
        f.write_str("}")?;
        match &self.otherwise {
            Else::Nothing => f.write_str("\n"),
            Else::If(next) => {
                f.write_str(" else ")?;
                next.fmt(f)
            }
            Else::Block(statements) => {
                f.write_str(" else {\n")?;
                write_body(f, statements.iter())?;
                f.write_str("}\n")
            }
        }
    }
}

impl Clause {
    fn write(&self, f: &mut Formatter<'_>) -> Result {
        let before_block = |f: &mut Formatter<'_>, expr: &Expr| {
            expr.write(f, Precedence::Lowest, Depth::OUTSIDE, Place::BeforeBlock)?;
            f.write_str(" ")
        };
        match self {
            Clause::Endless => Ok(()),
            Clause::While(condition) => before_block(f, condition),
            Clause::Range { variable, over } => {
                if let Some(variable) = variable {
                    write!(f, "{variable} := ")?;
                }
                f.write_str("range ")?;
                before_block(f, over)
            }
            Clause::Each { key, value, items } => {
                match (key, value) {
                    (None, None) => {}
                    (Some(key), None) => write!(f, "{key} := ")?,
                    (None, Some(value)) => write!(f, "_, {value} := ")?,
                    (Some(key), Some(value)) => write!(f, "{key}, {value} := ")?,
                }
                f.write_str("range ")?;
                before_block(f, items)
            }
            Clause::Count {
                counting,
                counter,
                start,
                end,
                limit,
            } => {
                let (saved, end) = end.read();
                let more = match limit {
                    CountLimit::Excluded | CountLimit::Included => None,
                    CountLimit::IncludedExtreme { more } => Some((more, &Expr::Bool(true))),
                };
                let from = Some((counter, start));
                let in_order_of_rust = match counting {
                    Counting::Up => [from, saved],
                    Counting::Down => [saved, from],
                };
                let variables = in_order_of_rust.into_iter().chain([more]).flatten();
                write_variables(f, variables)?;
                let (before, sign) = match counting {
                    Counting::Up => ("<", "+"),
                    Counting::Down => (">", "-"),
                };
                match (limit, counting) {
                    (CountLimit::Excluded, Counting::Up) => {
                        write!(f, "{counter} < {end}; {counter}++ ")
                    }
                    (CountLimit::Excluded, Counting::Down) => write!(f, "{counter} > {end}; "),
                    (CountLimit::Included, _) => {
                        write!(f, "{counter} {before}= {end}; {counter}{sign}{sign} ")
                    }
                    (CountLimit::IncludedExtreme { more }, _) => write!(
                        f,
                        "{more} && {counter} {before}= {end}; {counter}, {more} = {counter}{sign}1, {counter} {before} {end} "
                    ),
                }
            }
            Clause::Steps(steps) => steps.write(f),
        }
    }
}

impl Steps {
    fn write(&self, f: &mut Formatter<'_>) -> Result {
        let Steps {
            counter,
            start,
            end,
            step,
            limit,
        } = self;
        let (saved_end, end) = end.read();
        let (saved_step, step) = step.read();
        let more = match limit {
            StepLimit::Excluded | StepLimit::ExcludedExtreme | StepLimit::Included => None,
            StepLimit::IncludedExtreme { more } => Some((more, &Expr::Bool(true))),
        };
        let variables = [Some((counter, start)), saved_end, saved_step, more];
        write_variables(f, variables.into_iter().flatten())?;
        match limit {
            StepLimit::Excluded => write!(f, "{counter} < {end}; {counter} += {step} "),
            StepLimit::ExcludedExtreme => write!(
                f,
                "{counter} < {end}; {counter} += {}({step}, {end}-{counter}) ",
                Predeclared::Min
            ),
            StepLimit::Included => write!(f, "{counter} <= {end}; {counter} += {step} "),
            StepLimit::IncludedExtreme { more } => write!(
                f,
                "{more} && {counter} <= {end}; {counter}, {more} = {counter}+{step}, {end}-{counter} >= {step} "
            ),
        }
    }
}

impl CountOperand {
    fn read(&self) -> (Option<(&LocalName, &Expr)>, String) {
        match self {
            CountOperand::InPlace(value) => {
                let depth = Depth::OUTSIDE.inside();
                let value = std::fmt::from_fn(|f| {
                    value.write(f, Precedence::Sum, depth, Place::BeforeBlock)
                });
                (None, value.to_string())
            }
            CountOperand::Saved(name, value) => (Some((name, value)), name.to_string()),
        }
    }
}

fn write_variables<'a>(
    f: &mut Formatter<'_>,
    variables: impl Iterator<Item = (&'a LocalName, &'a Expr)>,
) -> Result {
    let (names, values): (Vec<_>, Vec<_>) = variables.unzip();
    let depth = match values.as_slice() {
        [_] => Depth::OUTSIDE,
        _ => Depth::OUTSIDE.inside(),
    };
    let names: Vec<String> = names.into_iter().map(LocalName::to_string).collect();
    let values = values.into_iter().map(|value| {
        let value =
            std::fmt::from_fn(|f| value.write(f, Precedence::Lowest, depth, Place::BeforeBlock));
        value.to_string()
    });
    let values: Vec<String> = values.collect();
    write!(f, "{} := {}; ", names.join(", "), values.join(", "))
}

fn write_cases<T: Display>(
    f: &mut Formatter<'_>,
    cases: &[(AtLeastOne<T>, Vec<Statement>)],
    otherwise: &[Statement],
) -> Result {
    f.write_str(" {\n")?;
    for (values, body) in cases {
        let values: Vec<String> = values.iter().map(T::to_string).collect();
        writeln!(f, "case {}:", values.join(", "))?;
        write_body(f, body)?;
    }
    f.write_str("default:\n")?;
    write_body(f, otherwise)?;
    f.write_str("}\n")
}

fn write_call(
    f: &mut Formatter<'_>,
    callee: &Callee,
    arguments: &[Expr],
    depth: Depth,
    place: Place,
) -> Result {
    let written = match callee {
        Callee::Derived {
            by: Derivation::Defined { by, functions, .. },
            ..
        } => {
            let before_name = match **by {
                Definer::Derived | Definer::Method(_) => 1,
                Definer::Function(_) => 0,
            };
            functions.len() + arguments.len() - before_name
        }
        _ => arguments.len(),
    };
    let depth = match written {
        0 | 1 => depth,
        _ => depth.inside(),
    };
    let arguments = match (callee, arguments) {
        (
            Callee::Derived {
                derived,
                by: Derivation::Defined { by, .. },
            },
            [receiver, others @ ..],
        ) => {
            let method = match &**by {
                Definer::Derived => Suffix::Derived(*derived),
                Definer::Method(name) => Suffix::Method(&name.clone().into()),
                Definer::Function(item) => {
                    write!(f, "{item}(")?;
                    return write_arguments(f, callee, arguments, depth);
                }
            };
            receiver.write_before(f, method, depth, place)?;
            f.write_str("(")?;
            others
        }
        (
            Callee::Derived {
                derived,
                by: Derivation::Slice(_),
            },
            arguments,
        ) => {
            write!(f, "{}(", of_package(Package::Slices, *derived))?;
            arguments
        }
        (
            Callee::Derived {
                derived,
                by: Derivation::Map(..),
            },
            arguments,
        ) => {
            write!(f, "{}(", of_package(Package::Maps, *derived))?;
            arguments
        }
        (
            Callee::Derived {
                by: Derivation::Plain { helper, .. },
                ..
            },
            arguments,
        ) => {
            write!(f, "{helper}(")?;
            arguments
        }
        _ => {
            callee.write(f, depth, place)?;
            f.write_str("(")?;
            arguments
        }
    };
    write_arguments(f, callee, arguments, depth)
}

fn write_arguments(
    f: &mut Formatter<'_>,
    callee: &Callee,
    arguments: &[Expr],
    depth: Depth,
) -> Result {
    if let Callee::Make(ty) = callee {
        write!(f, "{ty}, ")?;
    }
    for (index, argument) in arguments.iter().enumerate() {
        if index > 0 {
            f.write_str(", ")?;
        }
        argument.write(f, Precedence::Lowest, depth, Place::Anywhere)?;
    }
    if let Callee::AppendAll | Callee::ConcatSlices = callee {
        f.write_str("...")?;
    }
    if let Callee::Derived {
        derived,
        by: Derivation::Defined { functions, .. },
    } = callee
    {
        for (index, by) in functions.iter().enumerate() {
            if index + arguments.len() > 0 {
                f.write_str(", ")?;
            }
            f.write_str(&by.of_function(*derived))?;
        }
    }
    f.write_str(")")
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Precedence {
    Lowest,
    Or,
    And,
    Comparison,
    Sum,
    Product,
    Unary,
    Primary,
}

fn notation(operator: Operator) -> (Precedence, Precedence, &'static str) {
    match operator {
        Operator::Logical(Logical::Or) => (Precedence::Or, Precedence::And, "||"),
        Operator::Logical(Logical::And) => (Precedence::And, Precedence::Comparison, "&&"),
        Operator::Equality(equality) => {
            let symbol = match equality {
                Equality::Equal => "==",
                Equality::NotEqual => "!=",
            };
            (Precedence::Comparison, Precedence::Sum, symbol)
        }
        Operator::Ordering(ordering) => {
            let symbol = match ordering {
                Ordering::Less => "<",
                Ordering::LessEqual => "<=",
                Ordering::Greater => ">",
                Ordering::GreaterEqual => ">=",
            };
            (Precedence::Comparison, Precedence::Sum, symbol)
        }
    }
}

fn bitwise(operator: Bitwise) -> (Precedence, Precedence, &'static str) {
    match operator {
        Bitwise::And => (Precedence::Product, Precedence::Unary, "&"),
        Bitwise::Or => (Precedence::Sum, Precedence::Product, "|"),
        Bitwise::ExclusiveOr => (Precedence::Sum, Precedence::Product, "^"),
    }
}

fn of_floats(operator: FloatOperator) -> (Precedence, Precedence, &'static str) {
    match operator {
        FloatOperator::Add => (Precedence::Sum, Precedence::Product, "+"),
        FloatOperator::Subtract => (Precedence::Sum, Precedence::Product, "-"),
        FloatOperator::Multiply => (Precedence::Product, Precedence::Unary, "*"),
        FloatOperator::Divide => (Precedence::Product, Precedence::Unary, "/"),
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Depth(usize);

impl Depth {
    const OUTSIDE: Self = Depth(1);

    fn inside(self) -> Self {
        let Depth(depth) = self;
        Depth(depth + 1)
    }

    fn in_parentheses(self) -> Self {
        let Depth(depth) = self;
        Depth(depth.saturating_sub(1).max(1))
    }
}

struct Infix<'a> {
    whole: &'a Expr,
    tighter: Precedence,
    symbol: &'static str,
    first: &'a Expr,
    more: Vec<&'a Expr>,
}

impl Infix<'_> {
    fn write(&self, f: &mut Formatter<'_>, depth: Depth, place: Place) -> Result {
        let precedence = self.whole.precedence();
        let blank = self.whole.blank(depth);
        let write = |f: &mut Formatter<'_>, operand: &Expr, context| {
            let continues = operand.precedence() == precedence && context == precedence;
            let depth = match continues {
                true => depth,
                false => depth.inside(),
            };
            operand.write(f, context, depth, place)
        };
        write(f, self.first, precedence)?;
        for operand in &self.more {
            let is_decrement = self.symbol == "-"
                && operand.precedence() >= self.tighter
                && operand.starts_with_minus();
            let after = if is_decrement { " " } else { blank };
            write!(f, "{blank}{}{after}", self.symbol)?;
            write(f, operand, self.tighter)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Anywhere,
    BeforeBlock,
}

enum Suffix<'a> {
    Field(&'a Member),
    Method(&'a Instance),
    Unboxing,
    Derived(Derived),
    Index(&'a Expr),
    Start(&'a Expr),
    Assertion(&'a Instance),
    TypeOfSwitch,
}

impl Display for Expr {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        self.write(f, Precedence::Lowest, Depth::OUTSIDE, Place::Anywhere)
    }
}

fn write_escaped(f: &mut Formatter<'_>, quote: char, text: &str) -> Result {
    for character in text.chars() {
        match character {
            '\\' => f.write_str("\\\\")?,
            character if character == quote => write!(f, "\\{character}")?,
            '\n' => f.write_str("\\n")?,
            '\r' => f.write_str("\\r")?,
            '\t' => f.write_str("\\t")?,
            character if INVISIBLE.iter().any(|range| range.contains(&character)) => {
                match u32::from(character) {
                    code @ ..=0xffff => write!(f, "\\u{code:04x}")?,
                    code => write!(f, "\\U{code:08x}")?,
                }
            }
            visible => write!(f, "{visible}")?,
        }
    }
    Ok(())
}

impl Display for Verb {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Verb::Integer => f.write_str("d"),
            Verb::Character => f.write_str("c"),
            Verb::Text => f.write_str("s"),
            Verb::TextUpTo(characters) => write!(f, ".{characters}s"),
            Verb::Value => f.write_str("v"),
        }
    }
}

fn write_format(f: &mut Formatter<'_>, format: &[Format], depth: Depth) -> Result {
    f.write_str("\"")?;
    for part in format {
        match part {
            Format::Text(text) => write_escaped(f, '"', &text.replace('%', "%%"))?,
            Format::Value(verb, _) => write!(f, "%{verb}")?,
            Format::Padded(padded, width, verb, _) => {
                let flag = match padded {
                    Padded::Start => "",
                    Padded::End => "-",
                    Padded::Zeros => "0",
                };
                match width {
                    Width::Literal(width) => write!(f, "%{flag}{width}{verb}")?,
                    Width::Argument(_) => write!(f, "%{flag}*{verb}")?,
                }
            }
        }
    }
    f.write_str("\"")?;
    for argument in format.iter().flat_map(Format::arguments) {
        f.write_str(", ")?;
        argument.write(f, Precedence::Lowest, depth.inside(), Place::Anywhere)?;
    }
    Ok(())
}

impl Format {
    fn arguments(&self) -> Vec<&Expr> {
        match self {
            Format::Text(_) => Vec::new(),
            Format::Value(_, value) | Format::Padded(_, Width::Literal(_), _, value) => {
                vec![value]
            }
            Format::Padded(_, Width::Argument(width), _, value) => vec![width, value],
        }
    }
}

impl Expr {
    pub(crate) fn has_effect(&self) -> bool {
        let reads = |part: &Expr| match part {
            Expr::Index { .. } | Expr::Rest { .. } => true,
            Expr::Call { callee, .. } => *callee == Callee::LenOfMap,
            _ => false,
        };
        self.calls() || self.any(&reads)
    }

    pub(crate) fn calls(&self) -> bool {
        self.any(&Expr::is_call)
    }

    fn is_call(&self) -> bool {
        match self {
            Expr::Call { callee, .. } => callee.is_function(),
            Expr::Formatted(_) => true,
            _ => false,
        }
    }

    pub(crate) fn runs_before_indexes(&self) -> bool {
        self.calls() || self.any(&|part| matches!(part, Expr::Rest { .. }))
    }

    pub(crate) fn checks_outside_calls(&self) -> Vec<HelperName> {
        match self {
            Expr::Index { .. } => vec![HelperName::ElementAt],
            Expr::Rest { .. } => vec![HelperName::SliceFrom],
            Expr::Call { callee, .. } if callee.is_function() => Vec::new(),
            Expr::Formatted(_) => Vec::new(),
            _ => {
                let parts = self.parts().into_iter();
                parts.flat_map(Expr::checks_outside_calls).collect()
            }
        }
    }

    pub(crate) fn with_calls_for_checks(self) -> Self {
        let changed = |part: Box<Expr>| Box::new(part.with_calls_for_checks());
        match self {
            Expr::Index { receiver, index } => Expr::Call {
                callee: Callee::Helper {
                    helper: HelperName::ElementAt,
                    type_argument: None,
                },
                arguments: vec![*receiver, *index],
            },
            Expr::Rest { receiver, start } => Expr::Call {
                callee: Callee::Helper {
                    helper: HelperName::SliceFrom,
                    type_argument: None,
                },
                arguments: vec![*receiver, *start],
            },
            Expr::Call { callee, arguments } if !callee.is_function() => {
                let arguments = arguments.into_iter();
                let arguments = arguments.map(Expr::with_calls_for_checks).collect();
                Expr::Call { callee, arguments }
            }
            Expr::Bool(_)
            | Expr::Integer { .. }
            | Expr::Named(_)
            | Expr::Float(_)
            | Expr::Character(_)
            | Expr::Byte(_)
            | Expr::Text(_)
            | Expr::Local(_)
            | Expr::Constant(_)
            | Expr::Pointer(_)
            | Expr::Function { .. }
            | Expr::Formatted(_)
            | Expr::DebugFormat(_)
            | Expr::Item(_)
            | Expr::Unicode(_)
            | Expr::Helper(_)
            | Expr::Closure(_)
            | Expr::Call { .. } => self,
            Expr::Not(inside) => Expr::Not(changed(inside)),
            Expr::Pointee(pointer) => Expr::Pointee(changed(pointer)),
            Expr::Unboxed(inside) => Expr::Unboxed(changed(inside)),
            Expr::Binary {
                operator,
                left,
                right,
            } => Expr::Binary {
                operator,
                left: changed(left),
                right: changed(right),
            },
            Expr::Joined {
                operator,
                first,
                more,
            } => Expr::Joined {
                operator,
                first: changed(first),
                more: Box::new(more.map(Expr::with_calls_for_checks)),
            },
            Expr::Concatenated { left, right } => Expr::Concatenated {
                left: changed(left),
                right: changed(right),
            },
            Expr::OfFloats {
                operator,
                left,
                right,
            } => Expr::OfFloats {
                operator,
                left: changed(left),
                right: changed(right),
            },
            Expr::Division {
                operator,
                dividend,
                divisor,
            } => Expr::Division {
                operator,
                dividend: changed(dividend),
                divisor,
            },
            Expr::Bitwise {
                operator,
                left,
                right,
            } => Expr::Bitwise {
                operator,
                left: changed(left),
                right: changed(right),
            },
            Expr::Shifted {
                direction,
                value,
                count,
            } => Expr::Shifted {
                direction,
                value: changed(value),
                count,
            },
            Expr::Position(constant) => Expr::Position(changed(constant)),
            Expr::Complement(inside) => Expr::Complement(changed(inside)),
            Expr::Negative(inside) => Expr::Negative(changed(inside)),
            Expr::Struct { item, fields } => {
                let fields = fields.into_iter();
                let fields = fields.map(|(field, value)| (field, value.with_calls_for_checks()));
                let fields = fields.collect();
                Expr::Struct { item, fields }
            }
            Expr::Field { receiver, field } => Expr::Field {
                receiver: changed(receiver),
                field,
            },
            Expr::Literal { ty, values } => {
                let values = values.into_iter();
                let values = values.map(Expr::with_calls_for_checks).collect();
                Expr::Literal { ty, values }
            }
        }
    }

    pub(crate) fn is_silent(&self) -> bool {
        let is_made = |part: &Expr| match part {
            Expr::Call { callee, .. } => matches!(callee, Callee::Make(_)),
            _ => false,
        };
        !self.has_effect() && !self.any(&is_made)
    }

    pub(crate) fn is_zero(&self) -> bool {
        match self {
            Expr::Bool(value) => !value,
            Expr::Integer { magnitude, .. } => *magnitude == 0,
            Expr::Float(value) => *value == Decimal::zero(),
            Expr::Text(text) => text.is_empty(),
            Expr::Literal {
                ty: Type::Slice(_),
                values,
            } => values.is_empty(),
            _ => false,
        }
    }

    pub(crate) fn only_returned(&self) -> Option<&Expr> {
        match self {
            Expr::Closure(Closure { body, .. }) => match body.as_slice() {
                [Statement::Return(returned)] => returned.as_ref(),
                _ => None,
            },
            _ => None,
        }
    }

    pub(crate) fn called_alone(&self) -> Option<&ExportedName> {
        match self {
            Expr::Call {
                callee: Callee::Item(Instance { name, arguments }),
                arguments: values,
            } if arguments.is_empty() && values.is_empty() => Some(name),
            _ => None,
        }
    }

    pub(crate) fn is_path(&self) -> bool {
        !self.any(&|part| {
            !matches!(
                part,
                Expr::Integer { .. }
                    | Expr::Character(_)
                    | Expr::Byte(_)
                    | Expr::Named(_)
                    | Expr::Local(_)
                    | Expr::Pointee(_)
                    | Expr::Field { .. }
            )
        })
    }

    pub(crate) fn target(&self) -> Option<Target> {
        match self {
            Expr::Local(name) => Some(Target::Variable(name.clone())),
            Expr::Pointee(pointer) => Some(Target::Pointee(Box::new(pointer.target()?))),
            Expr::Field { receiver, field } => Some(Target::Field {
                of: Box::new(receiver.target()?),
                field: field.clone(),
            }),
            _ => None,
        }
    }

    pub(crate) fn address(self) -> Expr {
        match self {
            Expr::Pointee(pointer) => *pointer,
            place => Expr::Pointer(Box::new(place)),
        }
    }

    pub(crate) fn number(&self) -> Option<(Sign, u128)> {
        match self {
            Expr::Integer { sign, magnitude } => Some((*sign, *magnitude)),
            Expr::Byte(value) => Some((Sign::Positive, (*value).into())),
            _ => None,
        }
    }

    pub(crate) fn below_zero(&self) -> Option<Self> {
        match self {
            Expr::Float(number) => number.below_zero().map(Expr::Float),
            Expr::Named(NamedNumber::Float(Sign::Positive, named)) => {
                Some(Expr::Named(NamedNumber::Float(Sign::Negative, *named)))
            }
            _ => None,
        }
    }

    pub(crate) fn is_place(&self) -> bool {
        match self {
            Expr::Local(_) => true,
            Expr::Field { receiver, .. } | Expr::Unboxed(receiver) | Expr::Pointee(receiver) => {
                receiver.is_place()
            }
            _ => false,
        }
    }

    pub(crate) fn is_constant(&self) -> bool {
        !self.any(&|part| !part.is_of_constants())
    }

    pub(crate) fn stays_same(&self, may_change: &impl Fn(&LocalName) -> bool) -> bool {
        !self.any(&|part| match part {
            Expr::Local(name) => may_change(name),
            part => part.reads_behind_a_pointer(),
        })
    }

    pub(crate) fn reads_behind_a_pointer(&self) -> bool {
        match self {
            Expr::Pointee(_) | Expr::Unboxed(_) | Expr::Index { .. } | Expr::Rest { .. } => true,
            Expr::Call { callee, .. } => callee.reading() == Reading::BehindPointer,
            Expr::Bool(_)
            | Expr::Integer { .. }
            | Expr::Named(_)
            | Expr::Float(_)
            | Expr::Character(_)
            | Expr::Byte(_)
            | Expr::Text(_)
            | Expr::Local(_)
            | Expr::Constant(_)
            | Expr::Not(_)
            | Expr::Binary { .. }
            | Expr::Joined { .. }
            | Expr::Concatenated { .. }
            | Expr::OfFloats { .. }
            | Expr::Division { .. }
            | Expr::Bitwise { .. }
            | Expr::Shifted { .. }
            | Expr::Position(_)
            | Expr::Complement(_)
            | Expr::Negative(_)
            | Expr::Struct { .. }
            | Expr::Field { .. }
            | Expr::Pointer(_)
            | Expr::Literal { .. }
            | Expr::Function { .. }
            | Expr::Formatted(_)
            | Expr::DebugFormat(_)
            | Expr::Item(_)
            | Expr::Unicode(_)
            | Expr::Helper(_)
            | Expr::Closure(_) => false,
        }
    }

    fn is_of_constants(&self) -> bool {
        matches!(
            self,
            Expr::Bool(_)
                | Expr::Integer { .. }
                | Expr::Named(_)
                | Expr::Float(_)
                | Expr::Character(_)
                | Expr::Byte(_)
                | Expr::Text(_)
                | Expr::Constant(_)
                | Expr::Not(_)
                | Expr::Complement(_)
                | Expr::Position(_)
                | Expr::Binary { .. }
                | Expr::Joined { .. }
                | Expr::Bitwise { .. }
                | Expr::Concatenated { .. }
                | Expr::Division { .. }
                | Expr::Shifted { .. }
                | Expr::Call {
                    callee: Callee::Conversion(_) | Callee::Len | Callee::Extreme(_),
                    ..
                }
        ) && !matches!(
            self,
            Expr::Call {
                callee: Callee::Conversion(Type::Slice(_)),
                ..
            }
        )
    }

    pub(crate) fn any(&self, holds: &impl Fn(&Expr) -> bool) -> bool {
        let mut parts = self.parts().into_iter();
        parts.any(|part| part.any(holds)) || holds(self)
    }

    pub(crate) fn any_outside_calls(&self, holds: &impl Fn(&Expr) -> bool) -> bool {
        let mut parts = self.parts().into_iter();
        !self.is_call() && (parts.any(|part| part.any_outside_calls(holds)) || holds(self))
    }

    pub(crate) fn locals(&self) -> Vec<&LocalName> {
        match self {
            Expr::Local(name) => vec![name],
            whole => whole.parts().into_iter().flat_map(Expr::locals).collect(),
        }
    }

    fn parts(&self) -> Vec<&Expr> {
        match self {
            Expr::Bool(_)
            | Expr::Integer { .. }
            | Expr::Named(_)
            | Expr::Float(_)
            | Expr::Character(_)
            | Expr::Byte(_)
            | Expr::Text(_)
            | Expr::Local(_)
            | Expr::Constant(_)
            | Expr::Function { .. }
            | Expr::Item(_)
            | Expr::Unicode(_)
            | Expr::Helper(_)
            | Expr::Closure(_) => Vec::new(),
            Expr::Not(inside)
            | Expr::Complement(inside)
            | Expr::Negative(inside)
            | Expr::Pointee(inside)
            | Expr::Unboxed(inside)
            | Expr::Pointer(inside) => vec![inside],
            Expr::Binary { left, right, .. }
            | Expr::Bitwise { left, right, .. }
            | Expr::OfFloats { left, right, .. }
            | Expr::Concatenated { left, right } => {
                vec![left, right]
            }
            Expr::Joined { first, more, .. } => {
                std::iter::once(&**first).chain(more.iter()).collect()
            }
            Expr::Division { dividend, .. } => vec![dividend],
            Expr::Shifted { value, .. } => vec![value],
            Expr::Position(constant) => vec![constant],
            Expr::Formatted(format) => format.iter().flat_map(Format::arguments).collect(),
            Expr::DebugFormat(format) => match &format.padding {
                Some(DebugPadding {
                    width: Width::Argument(width),
                    ..
                }) => vec![width],
                Some(DebugPadding {
                    width: Width::Literal(_),
                    ..
                })
                | None => Vec::new(),
            },
            Expr::Struct { fields, .. } => fields.iter().map(|(_, value)| value).collect(),
            Expr::Field { receiver, .. } => vec![receiver],
            Expr::Index { receiver, index } => vec![receiver, index],
            Expr::Rest { receiver, start } => vec![receiver, start],
            Expr::Call {
                callee: Callee::Value(callee),
                arguments,
            } => std::iter::once(&**callee).chain(arguments).collect(),
            Expr::Call {
                arguments: values, ..
            }
            | Expr::Literal { values, .. } => values.iter().collect(),
        }
    }

    fn precedence(&self) -> Precedence {
        match self {
            Expr::Binary { operator, .. } => notation(*operator).0,
            Expr::Joined { operator, .. } => notation(Operator::Logical(*operator)).0,
            Expr::Concatenated { .. } => Precedence::Sum,
            Expr::Division { .. } | Expr::Shifted { .. } => Precedence::Product,
            Expr::Bitwise { operator, .. } => bitwise(*operator).0,
            Expr::OfFloats { operator, .. } => of_floats(*operator).0,
            Expr::Position(_) => Precedence::Sum,
            Expr::Integer { .. }
            | Expr::Named(NamedNumber::Float(..))
            | Expr::Float(_)
            | Expr::Pointee(_)
            | Expr::Not(_)
            | Expr::Complement(_)
            | Expr::Negative(_)
            | Expr::Pointer(_) => Precedence::Unary,
            Expr::Bool(_)
            | Expr::Named(NamedNumber::Limit(_) | NamedNumber::UintSize)
            | Expr::Character(_)
            | Expr::Byte(_)
            | Expr::Text(_)
            | Expr::Local(_)
            | Expr::Constant(_)
            | Expr::Call { .. }
            | Expr::Struct { .. }
            | Expr::Field { .. }
            | Expr::Unboxed(_)
            | Expr::Literal { .. }
            | Expr::Index { .. }
            | Expr::Rest { .. }
            | Expr::Function { .. }
            | Expr::Formatted(_)
            | Expr::DebugFormat(_)
            | Expr::Item(_)
            | Expr::Unicode(_)
            | Expr::Helper(_)
            | Expr::Closure(_) => Precedence::Primary,
        }
    }

    fn starts_with_minus(&self) -> bool {
        match self {
            Expr::Negative(_) | Expr::Named(NamedNumber::Float(Sign::Negative, _)) => true,
            Expr::Float(value) => value.to_string().starts_with('-'),
            Expr::OfFloats { left, .. } if left.precedence() >= self.precedence() => {
                left.starts_with_minus()
            }
            _ => false,
        }
    }

    fn without_parentheses(&self) -> Vec<&Expr> {
        let precedence = self.precedence();
        let parts = self.parts().into_iter().enumerate();
        let inside = parts.filter(|(index, part)| {
            let inside = part.precedence();
            let continues = *index == 0 && inside == precedence;
            inside < Precedence::Unary && (continues || inside > precedence)
        });
        let inside = inside.flat_map(|(_, part)| part.without_parentheses());
        inside.chain([self]).collect()
    }

    fn blank(&self, depth: Depth) -> &'static str {
        let precedence = self.precedence();
        if precedence <= Precedence::Comparison {
            return " ";
        }
        let operators = self.without_parentheses();
        let has = |precedence| {
            let mut operators = operators.iter();
            operators.any(|operator| operator.precedence() == precedence)
        };
        let is_other_operator = |operator: &&Expr| {
            matches!(operator, Expr::Bitwise { operator: Bitwise::And, right, .. }
                if matches!(**right, Expr::Complement(_)))
                || matches!(operator, Expr::OfFloats { operator: FloatOperator::Divide, right, .. }
                    if matches!(**right, Expr::Pointee(_)))
        };
        let is_decrement = |operator: &&Expr| {
            matches!(operator, Expr::OfFloats { operator: FloatOperator::Subtract, right, .. }
                if right.precedence() == Precedence::Unary && right.starts_with_minus())
        };
        let is_mixed = has(Precedence::Sum) && has(Precedence::Product);
        let has_blank = operators.iter().any(is_other_operator)
            || precedence == Precedence::Sum && operators.iter().any(is_decrement)
            || depth == Depth::OUTSIDE && !(is_mixed && precedence == Precedence::Product);
        match has_blank {
            true => " ",
            false => "",
        }
    }

    fn write_before(
        &self,
        f: &mut Formatter<'_>,
        suffix: Suffix<'_>,
        depth: Depth,
        place: Place,
    ) -> Result {
        match (self, &suffix) {
            (Expr::Pointee(pointer), Suffix::Field(_) | Suffix::Method(_) | Suffix::Unboxing) => {
                pointer.write(f, Precedence::Primary, depth, place)?
            }
            (_, Suffix::Index(_) | Suffix::Start(_)) => {
                self.write(f, Precedence::Primary, Depth::OUTSIDE, place)?
            }
            _ => self.write(f, Precedence::Primary, depth, place)?,
        }
        match suffix {
            Suffix::Field(field) => write!(f, ".{field}"),
            Suffix::Method(method) => write!(f, ".{method}"),
            Suffix::Unboxing => f.write_str(".Get()"),
            Suffix::Derived(derived) => write!(f, ".{derived}"),
            Suffix::Index(index) => {
                f.write_str("[")?;
                index.write(f, Precedence::Lowest, depth.inside(), Place::Anywhere)?;
                f.write_str("]")
            }
            Suffix::Start(start) => {
                f.write_str("[")?;
                start.write(f, Precedence::Lowest, depth.inside(), Place::Anywhere)?;
                f.write_str(":]")
            }
            Suffix::Assertion(variant) => write!(f, ".({variant})"),
            Suffix::TypeOfSwitch => f.write_str(".(type)"),
        }
    }

    fn write(
        &self,
        f: &mut Formatter<'_>,
        context: Precedence,
        depth: Depth,
        place: Place,
    ) -> Result {
        let is_taken_for_a_block =
            place == Place::BeforeBlock && matches!(self, Expr::Struct { .. });
        if self.precedence() < context || is_taken_for_a_block {
            f.write_str("(")?;
            let depth = depth.in_parentheses();
            self.write(f, Precedence::Lowest, depth, Place::Anywhere)?;
            return f.write_str(")");
        }
        match self {
            Expr::Bool(true) => write!(f, "{}", Predeclared::True),
            Expr::Bool(false) => write!(f, "{}", Predeclared::False),
            Expr::Integer {
                sign: Sign::Positive,
                magnitude,
            } => write!(f, "{magnitude}"),
            Expr::Integer {
                sign: Sign::Negative,
                magnitude,
            } => write!(f, "-{magnitude}"),
            Expr::Named(NamedNumber::Limit(Limit { extreme, of })) => {
                let extreme = match extreme {
                    Extreme::Min => "Min",
                    Extreme::Max => "Max",
                };
                let of = ExportedName::from(Type::Integer(*of).to_string().as_str());
                write!(f, "{}.{extreme}{of}", Package::Math)
            }
            Expr::Named(NamedNumber::Float(sign, named)) => {
                let sign = match sign {
                    Sign::Positive => "",
                    Sign::Negative => "-",
                };
                let name = match named {
                    NamedFloat::Math(MathConstant::Pi) => "Pi",
                    NamedFloat::Math(MathConstant::E) => "E",
                    NamedFloat::Math(MathConstant::GoldenRatio) => "Phi",
                    NamedFloat::Math(MathConstant::Sqrt2) => "Sqrt2",
                    NamedFloat::Math(MathConstant::Ln2) => "Ln2",
                    NamedFloat::Math(MathConstant::Ln10) => "Ln10",
                    NamedFloat::Math(MathConstant::Log2E) => "Log2E",
                    NamedFloat::Math(MathConstant::Log10E) => "Log10E",
                    NamedFloat::Largest(Float::F32) => "MaxFloat32",
                    NamedFloat::Largest(Float::F64) => "MaxFloat64",
                };
                write!(f, "{sign}{}.{name}", Package::Math)
            }
            Expr::Named(NamedNumber::UintSize) => write!(f, "{}.UintSize", Package::Bits),
            Expr::Float(value) => write!(f, "{value}"),
            Expr::Character(value) => {
                f.write_str("'")?;
                write_escaped(f, '\'', &value.to_string())?;
                f.write_str("'")
            }
            Expr::Byte(value @ (b'\t' | b'\n' | b'\r' | b' '..=b'~')) => {
                let character = Expr::Character((*value).into());
                character.write(f, context, depth, place)
            }
            Expr::Byte(value) => write!(f, "'\\x{value:02x}'"),
            Expr::Text(value) => {
                f.write_str("\"")?;
                write_escaped(f, '"', value)?;
                f.write_str("\"")
            }
            Expr::Local(name) => write!(f, "{name}"),
            Expr::Pointee(pointer) => {
                f.write_str("*")?;
                pointer.write(f, Precedence::Unary, Depth::OUTSIDE, place)
            }
            Expr::Constant(name) | Expr::Item(name) => write!(f, "{name}"),
            Expr::Unicode(function) => write!(f, "{function}"),
            Expr::Helper(helper) => write!(f, "{helper}"),
            Expr::Closure(closure) => closure.fmt(f),
            Expr::Function { derived, by } => f.write_str(&by.of_function(*derived)),
            Expr::Not(operand) => {
                f.write_str("!")?;
                operand.write(f, Precedence::Unary, depth, place)
            }
            Expr::Binary {
                operator,
                left,
                right,
            } => {
                let (_, tighter, symbol) = notation(*operator);
                let infix = Infix {
                    whole: self,
                    tighter,
                    symbol,
                    first: left,
                    more: vec![right],
                };
                infix.write(f, depth, place)
            }
            Expr::Joined {
                operator,
                first,
                more,
            } => {
                let (_, tighter, symbol) = notation(Operator::Logical(*operator));
                let infix = Infix {
                    whole: self,
                    tighter,
                    symbol,
                    first,
                    more: more.iter().collect(),
                };
                infix.write(f, depth, place)
            }
            Expr::Bitwise {
                operator,
                left,
                right,
            } => {
                let (_, tighter, symbol) = bitwise(*operator);
                let infix = Infix {
                    whole: self,
                    tighter,
                    symbol,
                    first: left,
                    more: vec![right],
                };
                infix.write(f, depth, place)
            }
            Expr::OfFloats {
                operator,
                left,
                right,
            } => {
                let (_, tighter, symbol) = of_floats(*operator);
                let infix = Infix {
                    whole: self,
                    tighter,
                    symbol,
                    first: left,
                    more: vec![right],
                };
                infix.write(f, depth, place)
            }
            Expr::Shifted {
                direction,
                value,
                count,
            } => {
                let ShiftCount(magnitude) = *count;
                let count = Expr::Integer {
                    sign: Sign::Positive,
                    magnitude,
                };
                let infix = Infix {
                    whole: self,
                    tighter: Precedence::Unary,
                    symbol: match direction {
                        Direction::Left => "<<",
                        Direction::Right => ">>",
                    },
                    first: value,
                    more: vec![&count],
                };
                infix.write(f, depth, place)
            }
            Expr::Position(constant) => {
                let one = Expr::Integer {
                    sign: Sign::Positive,
                    magnitude: 1,
                };
                let infix = Infix {
                    whole: self,
                    tighter: Precedence::Product,
                    symbol: "-",
                    first: constant,
                    more: vec![&one],
                };
                infix.write(f, depth, place)
            }
            Expr::Complement(operand) => {
                f.write_str("^")?;
                operand.write(f, Precedence::Unary, depth, place)
            }
            Expr::Negative(operand) => {
                f.write_str("-")?;
                operand.write(f, Precedence::Unary, depth, place)
            }
            Expr::Concatenated { left, right } => {
                let infix = Infix {
                    whole: self,
                    tighter: Precedence::Sum,
                    symbol: "+",
                    first: left,
                    more: vec![right],
                };
                infix.write(f, depth, place)
            }
            Expr::Division {
                operator,
                dividend,
                divisor: Divisor { sign, magnitude },
            } => {
                let (sign, magnitude) = (*sign, *magnitude);
                let divisor = Expr::Integer { sign, magnitude };
                let infix = Infix {
                    whole: self,
                    tighter: Precedence::Unary,
                    symbol: match operator {
                        Division::Quotient => "/",
                        Division::Remainder => "%",
                    },
                    first: dividend,
                    more: vec![&divisor],
                };
                infix.write(f, depth, place)
            }
            Expr::Call { callee, arguments } => write_call(f, callee, arguments, depth, place),
            Expr::Formatted(format) => {
                write!(f, "{}.Sprintf(", Package::Fmt)?;
                write_format(f, format, depth)?;
                f.write_str(")")
            }
            Expr::DebugFormat(format) => format.fmt(f),
            Expr::Struct { item, fields } => {
                write!(f, "{item}{{")?;
                for (index, (name, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{name}: {value}")?;
                }
                f.write_str("}")
            }
            Expr::Field { receiver, field } => {
                receiver.write_before(f, Suffix::Field(field), depth, place)
            }
            Expr::Literal { ty, values } => {
                let values: Vec<String> = values.iter().map(Expr::to_string).collect();
                write!(f, "{ty}{{{}}}", values.join(", "))
            }
            Expr::Index { receiver, index } => {
                receiver.write_before(f, Suffix::Index(index), depth, place)
            }
            Expr::Rest { receiver, start } => {
                receiver.write_before(f, Suffix::Start(start), depth, place)
            }
            Expr::Pointer(inside) => {
                f.write_str("&")?;
                inside.write(f, Precedence::Unary, depth, place)
            }
            Expr::Unboxed(inside) => inside.write_before(f, Suffix::Unboxing, depth, place),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::Scope;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_display_with_each_type_then_returns_go_type_of_same_width() {
        let cases = [
            (Type::Bool, "bool"),
            (Type::Integer(Integer::I8), "int8"),
            (Type::Integer(Integer::I16), "int16"),
            (Type::Integer(Integer::I32), "int32"),
            (Type::Integer(Integer::I64), "int64"),
            (Type::Integer(Integer::Isize), "int"),
            (Type::Integer(Integer::U8), "uint8"),
            (Type::Integer(Integer::U16), "uint16"),
            (Type::Integer(Integer::U32), "uint32"),
            (Type::Integer(Integer::U64), "uint64"),
            (Type::Integer(Integer::Usize), "uint"),
            (Type::Float(Float::F32), "float32"),
            (Type::Float(Float::F64), "float64"),
            (Type::Rune, "rune"),
            (Type::String, "string"),
        ];
        for (ty, expected) in cases {
            assert_eq!(ty.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_struct_then_returns_its_types_in_one_column() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let file = File {
            main: None,
            package: PackageName::Library(package.parse().unwrap()),
            definitions: vec![
                Definition {
                    type_parameters: Vec::new(),
                    name: ExportedName::from("Shape"),
                    content: Content::Struct(vec![
                        (ExportedName::from("a"), Type::Bool),
                        (
                            ExportedName::from("origin"),
                            Type::Named(ExportedName::from("Point").into()),
                        ),
                        (ExportedName::from("合計"), Type::Bool),
                    ]),
                    derived: vec![],
                },
                Definition {
                    type_parameters: Vec::new(),
                    name: ExportedName::from("Point"),
                    content: Content::Struct(vec![]),
                    derived: vec![],
                },
            ],
            constants: Vec::new(),
            functions: vec![],
            packages: BTreeSet::new(),
        };
        let expected = [
            &format!("package {package}"),
            "",
            "type Shape struct {",
            "\tA      bool",
            "\tOrigin Point",
            "\tX合計    bool",
            "}",
            "",
            "type Point struct{}",
            "",
        ];
        assert_eq!(file.to_string(), expected.join("\n"));
    }

    #[test]
    fn when_display_with_type_of_the_library_then_returns_its_arguments_in_brackets() {
        let option = || Box::new(Type::Option(Box::new(Type::Bool)));
        let named = Box::new(Type::Named(ExportedName::from("s").into()));
        let cases = [
            (Type::Option(named), "Option[S]"),
            (Type::Result(option(), Box::new(Type::String)), {
                "Result[Option[bool], string]"
            }),
            (Type::Box(option()), "Box[Option[bool]]"),
            (Type::Option(Box::new(Type::Empty)), "Option[struct{}]"),
        ];
        for (ty, expected) in cases {
            assert_eq!(ty.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_method_of_a_literal_then_returns_parentheses_only_before_a_block() {
        let name = ExportedName::from("s");
        let callee = Callee::Method {
            receiver: Box::new(Expr::Struct {
                item: name.clone().into(),
                fields: vec![],
            }),
            method: name.into(),
        };
        let arguments = vec![];
        let call = Expr::Call { callee, arguments };
        assert_eq!(call.to_string(), "S{}.S()");
        let assertion = Statement::Assert {
            value: None,
            holds: Scope::default().introduce("a"),
            subject: Expr::Struct {
                item: ExportedName::from("s").into(),
                fields: vec![],
            },
            variant: ExportedName::from("s").into(),
        };
        assert_eq!(assertion.to_string(), "_, a := S{}.(S)\n");
        let statement = Statement::If(Box::new(If {
            condition: call,
            then: vec![],
            otherwise: Else::Nothing,
        }));
        let function = Function {
            name: ExportedName::from("f"),
            type_parameters: vec![],
            receiver: Some((Scope::default().introduce("a"), Type::String)),
            parameters: vec![],
            result: None,
            body: vec![statement],
        };
        let file = File {
            main: None,
            package: PackageName::Library("p".parse().unwrap()),
            definitions: vec![],
            constants: Vec::new(),
            functions: vec![function],
            packages: BTreeSet::new(),
        };
        let expected = "package p\n\nfunc (a string) F() {\n\tif (S{}).S() {\n\t}\n}\n";
        assert_eq!(file.to_string(), expected);
    }

    #[test]
    fn when_display_with_pointee_then_returns_the_star_only_where_go_needs_it() {
        let mut scope = Scope::default();
        let pointee = || {
            Box::new(Expr::Pointee(Box::new(Expr::Local(
                Scope::default().introduce("a"),
            ))))
        };
        let field = || Expr::Field {
            receiver: pointee(),
            field: Member::Value,
        };
        let name = ExportedName::from("s");
        let method = Callee::Method {
            receiver: pointee(),
            method: name.clone().into(),
        };
        let clone = Callee::Derived {
            derived: Derived::Clone,
            by: Derivation::Defined {
                by: Box::new(Definer::Derived),
                of: Type::Named(name.clone().into()),
                functions: vec![],
            },
        };
        let cases = [
            (*pointee(), "*a"),
            (Expr::Pointee(Box::new(field())), "*a.value"),
            (
                Expr::Pointee(Box::new(Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: pointee(),
                    right: pointee(),
                })),
                "*(*a == *a)",
            ),
            (
                Expr::Field {
                    receiver: Box::new(Expr::Pointee(Box::new(field()))),
                    field: Member::Exported(name.clone()),
                },
                "a.value.S",
            ),
            (
                Expr::Field {
                    receiver: pointee(),
                    field: Member::Exported(name),
                },
                "a.S",
            ),
            (
                Expr::Call {
                    callee: method,
                    arguments: vec![*pointee()],
                },
                "a.S(*a)",
            ),
            (
                Expr::Call {
                    callee: clone,
                    arguments: vec![*pointee()],
                },
                "(*a).clone()",
            ),
            (
                Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: pointee(),
                    right: Box::new(Expr::Local(scope.introduce("b"))),
                },
                "*a == b",
            ),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.to_string(), expected);
            assert_eq!(expr.clone().with_calls_for_checks(), expr);
            let is_path = !expected.contains(['(', '=']);
            assert_eq!(expr.is_path(), is_path, "{expected}");
        }
        let pointer = Type::Pointer(Box::new(Type::Bool));
        assert_eq!(pointer.to_string(), "*bool");
    }

    #[test]
    fn when_display_with_suffix_then_returns_parentheses_around_an_operator_before_it() {
        let name = format!("v{}", RandomState::new().hash_one("name"));
        let local = Scope::default().introduce(&name);
        let operand = || Box::new(Expr::Local(local.clone()));
        let integer = Expr::Integer {
            sign: Sign::Negative,
            magnitude: 1,
        };
        let float = Expr::Float(Decimal::try_from("-1.5").unwrap());
        let equal = Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: operand(),
            right: operand(),
        };
        let call = Expr::Call {
            callee: Callee::Value(operand()),
            arguments: vec![],
        };
        let cases = [
            (*operand(), name.clone(), name.clone()),
            (call, format!("{name}()"), format!("{name}()")),
            (
                Expr::Pointee(Box::new(Expr::Local(local.clone()))),
                name.clone(),
                format!("(*{name})"),
            ),
            (
                Expr::Pointer(operand()),
                format!("(&{name})"),
                format!("(&{name})"),
            ),
            (
                Expr::Not(operand()),
                format!("(!{name})"),
                format!("(!{name})"),
            ),
            (
                Expr::Complement(operand()),
                format!("(^{name})"),
                format!("(^{name})"),
            ),
            (
                Expr::Negative(operand()),
                format!("(-{name})"),
                format!("(-{name})"),
            ),
            (integer, "(-1)".to_string(), "(-1)".to_string()),
            (float, "(-1.5)".to_string(), "(-1.5)".to_string()),
            (
                Expr::Position(operand()),
                format!("({name} - 1)"),
                format!("({name} - 1)"),
            ),
            (
                equal,
                format!("({name} == {name})"),
                format!("({name} == {name})"),
            ),
        ];
        for (expr, before_selector, before_others) in cases {
            let receiver = || Box::new(expr.clone());
            let item = || Instance::from(ExportedName::from("s"));
            let method = Callee::Method {
                receiver: receiver(),
                method: item(),
            };
            let clone = Callee::Derived {
                derived: Derived::Clone,
                by: Derivation::Defined {
                    by: Box::new(Definer::Derived),
                    of: Type::Named(item()),
                    functions: vec![],
                },
            };
            let field = Expr::Field {
                receiver: receiver(),
                field: Member::Value,
            };
            let index = Expr::Index {
                receiver: receiver(),
                index: operand(),
            };
            let rest = Expr::Rest {
                receiver: receiver(),
                start: operand(),
            };
            let called = |callee, arguments| Expr::Call { callee, arguments };
            let written = [
                (field, format!("{before_selector}.value")),
                (called(method, vec![]), format!("{before_selector}.S()")),
                (
                    Expr::Unboxed(receiver()),
                    format!("{before_selector}.Get()"),
                ),
                (index, format!("{before_others}[{name}]")),
                (rest, format!("{before_others}[{name}:]")),
                (
                    called(Callee::Value(receiver()), vec![]),
                    format!("{before_others}()"),
                ),
                (
                    called(clone, vec![*receiver()]),
                    format!("{before_others}.clone()"),
                ),
            ];
            for (whole, expected) in written {
                assert_eq!(whole.to_string(), expected);
            }
            let assertion = Statement::Assert {
                value: None,
                holds: local.clone(),
                subject: *receiver(),
                variant: item(),
            };
            let written = format!("_, {name} := {before_others}.(S)\n");
            assert_eq!(assertion.to_string(), written);
            let switch = Statement::TypeSwitch {
                name: None,
                subject: *receiver(),
                cases: vec![],
                otherwise: vec![],
            };
            let written = format!("switch {before_others}.(type) {{\ndefault:\n}}\n");
            assert_eq!(switch.to_string(), written);
        }
    }

    #[test]
    fn when_display_with_prefix_then_returns_parentheses_only_around_an_infix() {
        let pointee = || {
            Box::new(Expr::Pointee(Box::new(Expr::Local(
                Scope::default().introduce("a"),
            ))))
        };
        let cases = [
            (Expr::Not(pointee()), "!*a"),
            (Expr::Complement(pointee()), "^*a"),
            (Expr::Negative(pointee()), "-*a"),
            (Expr::Pointer(pointee()), "&*a"),
            (Expr::Position(pointee()), "*a - 1"),
            (
                Expr::Complement(Box::new(Expr::Position(pointee()))),
                "^(*a - 1)",
            ),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_conversion_then_returns_parentheses_around_pointers_and_functions() {
        let bool = || Box::new(Type::Bool);
        let equality = Type::Function {
            derived: Derived::Equality,
            of: bool(),
        };
        let closure = Type::Closure {
            parameters: vec![],
            result: None,
        };
        let cases = [
            (Type::Pointer(bool()), "(*bool)(true)"),
            (equality, "(func(a, b bool) bool)(true)"),
            (closure, "(func())(true)"),
            (Type::Slice(bool()), "[]bool(true)"),
            (Type::Bool, "bool(true)"),
        ];
        for (ty, expected) in cases {
            let expr = Expr::Call {
                callee: Callee::Conversion(ty),
                arguments: vec![Expr::Bool(true)],
            };
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_callee_of_the_library_then_returns_type_argument_in_brackets() {
        let callee = |constructor, type_argument| Callee::Constructor {
            constructor,
            type_argument,
        };
        let cases = [
            (callee(Constructor::Some, None), "Some()"),
            (callee(Constructor::None, Some(Type::Bool)), "None[bool]()"),
            (callee(Constructor::Ok, Some(Type::String)), "Ok[string]()"),
            (callee(Constructor::Err, Some(Type::Bool)), "Err[bool]()"),
            (Callee::NewBox, "NewBox()"),
            (Callee::New, "new()"),
            (Callee::Compare, "cmp.Compare()"),
            (Callee::Extreme(Extreme::Min), "min()"),
            (Callee::Extreme(Extreme::Max), "max()"),
        ];
        for (callee, expected) in cases {
            let arguments = vec![];
            let call = Expr::Call { callee, arguments };
            assert_eq!(call.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_each_library_type_then_returns_a_definition_of_its_names() {
        let tuple = LibraryType::Tuple(TupleSize::of(&AtLeastOne {
            first: (),
            more: vec![()],
        }));
        let ranges = RangeKind::ALL.map(LibraryType::Range);
        let others = ranges.into_iter().chain([LibraryType::Iterator, tuple]);
        for library in LibraryType::WITH_CONSTRUCTORS.into_iter().chain(others) {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let file = SharedFile {
                package: &PackageName::Library(package.parse().unwrap()),
                shared: Shared::Library(library),
            };
            let text = file.to_string();
            assert!(text.starts_with(&format!("package {package}\n\n")));
            let functions = library.functions().into_iter();
            let functions = functions.map(|name| format!("\nfunc {name}["));
            let names = functions.chain([format!("\ntype {library}[")]);
            for name in names {
                assert!(text.contains(&name), "{name}");
            }
        }
    }

    #[test]
    fn when_display_with_each_library_type_without_arguments_then_returns_a_definition_of_its_names()
     {
        let errors = ParseError::ALL.map(LibraryType::ParseError);
        for library in errors.into_iter().chain([LibraryType::IntErrorKind]) {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let file = SharedFile {
                package: &PackageName::Library(package.parse().unwrap()),
                shared: Shared::Library(library),
            };
            let text = file.to_string();
            assert!(text.starts_with(&format!("package {package}\n\n")));
            assert!(text.contains(&format!("\ntype {library} ")), "{library}");
            for name in library.names() {
                assert!(text.contains(&format!("{name}")), "{name}");
            }
        }
    }

    #[test]
    fn when_display_with_if_without_otherwise_then_returns_no_else() {
        let variable = Expr::Local(Scope::default().introduce("a"));
        let members = [Member::Value, Member::Error, Member::IsSome, Member::IsOk];
        let read = members
            .into_iter()
            .fold(variable.clone(), |receiver, field| {
                let receiver = Box::new(receiver);
                Expr::Field { receiver, field }
            });
        let statement = Statement::If(Box::new(If {
            condition: Expr::Unboxed(Box::new(variable)),
            then: vec![Statement::Return(Some(read))],
            otherwise: Else::Nothing,
        }));
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let file = File {
            main: None,
            package: PackageName::Library(package.parse().unwrap()),
            definitions: vec![],
            constants: Vec::new(),
            functions: vec![Function {
                name: ExportedName::from("f"),
                type_parameters: vec![],
                receiver: None,
                parameters: vec![],
                result: Some(Type::Bool),
                body: vec![statement],
            }],
            packages: BTreeSet::new(),
        };
        let body = "\tif a.Get() {\n\t\treturn a.value.err.some.ok\n\t}\n";
        let expected = format!("package {package}\n\nfunc F() bool {{\n{body}}}\n");
        assert_eq!(file.to_string(), expected);
    }

    #[test]
    fn when_display_with_constants_then_returns_none_that_is_the_zero_value() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let definitions = [("Never", &[][..]), ("Color", &["ColorRed", "ColorBlue"])];
        let definitions = definitions.map(|(name, constants)| {
            let constants = constants.iter().map(|name| ExportedName::from(*name));
            Definition {
                type_parameters: Vec::new(),
                name: ExportedName::from(name),
                content: Content::Constants(Units::InOrder(constants.collect())),
                derived: vec![],
            }
        });
        let file = File {
            main: None,
            package: PackageName::Library(package.parse().unwrap()),
            definitions: definitions.into(),
            constants: Vec::new(),
            functions: vec![],
            packages: BTreeSet::new(),
        };
        let expected = [
            &format!("package {package}"),
            "",
            "type Never int",
            "",
            "type Color int",
            "",
            "const (",
            "\tColorRed Color = iota + 1",
            "\tColorBlue",
            ")",
            "",
        ];
        assert_eq!(file.to_string(), expected.join("\n"));
    }

    #[test]
    fn when_display_with_numbered_constants_then_returns_their_numbers_in_one_column() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let constants = AtLeastOne {
            first: ("LevelLow", -1),
            more: vec![("LevelHéé", 10), ("LevelMiddle", 0)],
        };
        let constants = constants.map(|(name, number)| (ExportedName::from(name), number));
        let file = File {
            main: None,
            package: PackageName::Library(package.parse().unwrap()),
            definitions: vec![Definition {
                type_parameters: Vec::new(),
                name: ExportedName::from("Level"),
                content: Content::Constants(Units::Numbered(Integer::I8, constants)),
                derived: vec![],
            }],
            constants: Vec::new(),
            functions: vec![],
            packages: BTreeSet::new(),
        };
        let expected = [
            &format!("package {package}"),
            "",
            "type Level int8",
            "",
            "const (",
            "\tLevelLow    Level = -1",
            "\tLevelHéé    Level = 10",
            "\tLevelMiddle Level = 0",
            ")",
            "",
        ];
        assert_eq!(file.to_string(), expected.join("\n"));
    }

    #[test]
    fn when_display_with_interface_then_returns_a_struct_for_each_variant() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let [name, dot, square] = ["Shape", "ShapeDot", "ShapeSquare"].map(ExportedName::from);
        let side = (ExportedName::from("Side"), Type::Bool);
        let file = File {
            main: None,
            package: PackageName::Library(package.parse().unwrap()),
            definitions: vec![Definition {
                type_parameters: Vec::new(),
                name,
                content: Content::Interface(vec![(dot, vec![]), (square, vec![side])]),
                derived: vec![],
            }],
            constants: Vec::new(),
            functions: vec![],
            packages: BTreeSet::new(),
        };
        let expected = [
            &format!("package {package}"),
            "",
            "type Shape interface {",
            "\tisShape()",
            "}",
            "",
            "type ShapeDot struct{}",
            "",
            "func (ShapeDot) isShape() {}",
            "",
            "type ShapeSquare struct {",
            "\tSide bool",
            "}",
            "",
            "func (ShapeSquare) isShape() {}",
            "",
        ];
        assert_eq!(file.to_string(), expected.join("\n"));
    }

    #[test]
    fn when_display_with_bits_then_returns_the_function_of_the_width() {
        let cases = [
            (BitsFunction::OnesCount, Integer::I8, "bits.OnesCount8()"),
            (BitsFunction::OnesCount, Integer::Isize, "bits.OnesCount()"),
            (
                BitsFunction::LeadingZeros,
                Integer::U16,
                "bits.LeadingZeros16()",
            ),
            (
                BitsFunction::TrailingZeros,
                Integer::Usize,
                "bits.TrailingZeros()",
            ),
        ];
        for (function, of, expected) in cases {
            let call = Expr::Call {
                callee: Callee::Bits(function, of),
                arguments: vec![],
            };
            assert_eq!(call.to_string(), expected);
        }
    }

    #[test]
    fn when_new_limit_with_each_integer_then_returns_its_name_and_number_unless_it_is_zero() {
        let cases = [
            (Integer::I8, Some(("math.MinInt8", Some(-128)))),
            (Integer::U8, None),
            (Integer::Isize, Some(("math.MinInt", None))),
            (Integer::Usize, None),
        ];
        for (of, expected) in cases {
            let limit = Limit::new(Extreme::Min, of);
            let named = limit.map(|limit| {
                let name = Expr::Named(NamedNumber::Limit(limit)).to_string();
                (name, limit.number())
            });
            let expected = expected.map(|(name, number)| (name.to_string(), number));
            assert_eq!(named, expected, "{of:?}");
        }
        let cases = [
            (Integer::I16, "math.MaxInt16", Some(32767)),
            (
                Integer::U64,
                "math.MaxUint64",
                Some(18_446_744_073_709_551_615),
            ),
            (Integer::Usize, "math.MaxUint", None),
        ];
        for (of, name, number) in cases {
            let limit = Limit::new(Extreme::Max, of).unwrap();
            let named = Expr::Named(NamedNumber::Limit(limit));
            assert_eq!(named.to_string(), name);
            assert_eq!(limit.number(), number, "{name}");
            assert_eq!(limit.of, of);
        }
    }

    #[test]
    fn when_display_with_each_literal_then_returns_go_literal() {
        let cases = [
            (Expr::Constant(ExportedName::from("red")), "Red"),
            (Expr::Bool(true), "true"),
            (Expr::Bool(false), "false"),
            (
                Expr::Integer {
                    sign: Sign::Positive,
                    magnitude: u64::MAX.into(),
                },
                "18446744073709551615",
            ),
            (
                Expr::Integer {
                    sign: Sign::Negative,
                    magnitude: 1 << 63,
                },
                "-9223372036854775808",
            ),
        ];
        for (literal, expected) in cases {
            assert_eq!(literal.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_text_then_returns_escapes_for_what_a_reader_cannot_see() {
        let cases = [
            ("", r#""""#),
            ("it's 値 😀", r#""it's 値 😀""#),
            ("e\u{301} नमस्ते", "\"e\u{301} नमस्ते\""),
            ("\"\\\n\r\t", r#""\"\\\n\r\t""#),
            ("\0\u{7f}\u{85}", r#""\u0000\u007f\u0085""#),
            (
                "\u{a0}\u{feff}\u{202e}\u{200d}",
                r#""\u00a0\ufeff\u202e\u200d""#,
            ),
            ("\u{e0001}", r#""\U000e0001""#),
            ("a\u{3000}b\u{3164}\u{2800}", r#""a\u3000b\u3164\u2800""#),
            (
                "❤\u{fe0f} 葛\u{e0100} 👨\u{200d}👩",
                r#""❤\ufe0f 葛\U000e0100 👨\u200d👩""#,
            ),
            ("\u{600}١٢ שלום", "\"\u{600}١٢ שלום\""),
            ("%d ${a} `", r#""%d ${a} `""#),
        ];
        for (value, expected) in cases {
            assert_eq!(Expr::Text(value.to_string()).to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_character_then_returns_escapes_for_its_quote_only() {
        let cases = [
            ('a', "'a'"),
            ('"', "'\"'"),
            ('\'', r"'\''"),
            ('\\', r"'\\'"),
            ('\n', r"'\n'"),
            ('\0', r"'\u0000'"),
            ('\u{200d}', r"'\u200d'"),
            ('\u{fffe}', r"'\ufffe'"),
            ('\u{10ffff}', r"'\U0010ffff'"),
            ('😀', "'😀'"),
        ];
        for (value, expected) in cases {
            assert_eq!(Expr::Character(value).to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_byte_then_returns_a_character_or_its_two_digits() {
        let cases = [
            (b'a', "'a'"),
            (b' ', "' '"),
            (b'~', "'~'"),
            (b'\'', r"'\''"),
            (b'\\', r"'\\'"),
            (b'\n', r"'\n'"),
            (b'\r', r"'\r'"),
            (b'\t', r"'\t'"),
            (0, r"'\x00'"),
            (0x1f, r"'\x1f'"),
            (0x7f, r"'\x7f'"),
            (0xff, r"'\xff'"),
        ];
        for (value, expected) in cases {
            let byte = Expr::Byte(value);
            assert_eq!(byte.to_string(), expected);
            assert!(byte.is_path() && byte.is_constant(), "{expected}");
            assert_eq!(byte.clone().with_calls_for_checks(), byte);
        }
    }

    #[test]
    fn when_display_with_length_then_returns_it_converted() {
        let local = Expr::Local(Scope::default().introduce("a"));
        let length = Expr::Call {
            callee: Callee::Len,
            arguments: vec![local],
        };
        let converted = Expr::Call {
            callee: Callee::Conversion(Type::Integer(Integer::Usize)),
            arguments: vec![length],
        };
        assert_eq!(converted.to_string(), "uint(len(a))");
    }

    #[test]
    fn when_display_with_each_operator_then_returns_go_operator() {
        let cases = [
            (Operator::Logical(Logical::And), "true && false"),
            (Operator::Logical(Logical::Or), "true || false"),
            (Operator::Equality(Equality::Equal), "true == false"),
            (Operator::Equality(Equality::NotEqual), "true != false"),
            (Operator::Ordering(Ordering::Less), "true < false"),
            (Operator::Ordering(Ordering::LessEqual), "true <= false"),
            (Operator::Ordering(Ordering::Greater), "true > false"),
            (Operator::Ordering(Ordering::GreaterEqual), "true >= false"),
        ];
        for (operator, expected) in cases {
            let expr = Expr::Binary {
                operator,
                left: Box::new(Expr::Bool(true)),
                right: Box::new(Expr::Bool(false)),
            };
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_each_pair_of_precedences_then_returns_needed_parentheses() {
        let or = Operator::Logical(Logical::Or);
        let and = Operator::Logical(Logical::And);
        let equal = Operator::Equality(Equality::Equal);
        let less = Operator::Ordering(Ordering::Less);
        let cases = [
            (or, or, "true || true || (true || true)"),
            (or, and, "true && true || true && true"),
            (or, equal, "true == true || true == true"),
            (or, less, "true < true || true < true"),
            (and, or, "(true || true) && (true || true)"),
            (and, and, "true && true && (true && true)"),
            (and, equal, "true == true && true == true"),
            (and, less, "true < true && true < true"),
            (equal, or, "(true || true) == (true || true)"),
            (equal, and, "(true && true) == (true && true)"),
            (equal, equal, "true == true == (true == true)"),
            (equal, less, "true < true == (true < true)"),
            (less, or, "(true || true) < (true || true)"),
            (less, and, "(true && true) < (true && true)"),
            (less, equal, "true == true < (true == true)"),
            (less, less, "true < true < (true < true)"),
        ];
        for (outer, inner, expected) in cases {
            let [left, right] = [(); 2].map(|()| {
                Box::new(Expr::Binary {
                    operator: inner,
                    left: Box::new(Expr::Bool(true)),
                    right: Box::new(Expr::Bool(true)),
                })
            });
            let expr = Expr::Binary {
                operator: outer,
                left,
                right,
            };
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_joined_operands_then_returns_needed_parentheses() {
        let joined = |operator, inner| {
            let inner = Expr::Joined {
                operator: inner,
                first: Box::new(Expr::Bool(true)),
                more: Box::new(AtLeastOne {
                    first: Expr::Bool(false),
                    more: vec![],
                }),
            };
            let equal = Expr::Binary {
                operator: Operator::Equality(Equality::Equal),
                left: Box::new(Expr::Bool(true)),
                right: Box::new(Expr::Bool(true)),
            };
            Expr::Joined {
                operator,
                first: Box::new(inner),
                more: Box::new(AtLeastOne {
                    first: equal,
                    more: vec![Expr::Bool(true)],
                }),
            }
        };
        let (and, or) = (Logical::And, Logical::Or);
        let cases = [
            (joined(and, or), "(true || false) && true == true && true"),
            (joined(or, and), "true && false || true == true || true"),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_switches_then_returns_cases_in_the_column_of_the_switch() {
        let [first, second] = ["First", "Second"].map(ExportedName::from);
        let [a, b] = ["a", "b"].map(|name| Scope::default().introduce(name));
        let local = |name: &LocalName| Expr::Local(name.clone());
        let returned = |value| vec![Statement::Return(Some(Expr::Bool(value)))];
        let field = || Expr::Field {
            receiver: Box::new(Expr::Struct {
                item: first.clone().into(),
                fields: vec![],
            }),
            field: Member::Exported(second.clone()),
        };
        let either = |first, more| AtLeastOne { first, more };
        let on_values = Statement::Switch {
            subject: field(),
            cases: vec![
                (either(local(&a), vec![local(&b)]), returned(true)),
                (either(Expr::Bool(true), vec![]), returned(false)),
            ],
            otherwise: vec![Statement::Panic(Expr::Text("unreachable".to_string()))],
        };
        let on_types = |name| Statement::TypeSwitch {
            name,
            subject: field(),
            cases: vec![(
                AtLeastOne {
                    first: first.clone().into(),
                    more: vec![second.clone().into()],
                },
                returned(true),
            )],
            otherwise: returned(false),
        };
        let on_conditions = Statement::ConditionSwitch {
            cases: vec![(either(local(&a), vec![local(&b)]), returned(true))],
            otherwise: vec![on_types(None)],
        };
        let assert = |value, subject| Statement::Assert {
            value,
            holds: b.clone(),
            subject,
            variant: first.clone().into(),
        };
        let cases = [
            (
                on_values,
                &[
                    "switch (First{}).Second {",
                    "case a, b:",
                    "\treturn true",
                    "case true:",
                    "\treturn false",
                    "default:",
                    "\tpanic(\"unreachable\")",
                    "}",
                ][..],
            ),
            (
                on_types(Some(a.clone())),
                &[
                    "switch a := (First{}).Second.(type) {",
                    "case First, Second:",
                    "\treturn true",
                    "default:",
                    "\treturn false",
                    "}",
                ],
            ),
            (
                on_conditions,
                &[
                    "switch {",
                    "case a, b:",
                    "\treturn true",
                    "default:",
                    "\tswitch (First{}).Second.(type) {",
                    "\tcase First, Second:",
                    "\t\treturn true",
                    "\tdefault:",
                    "\t\treturn false",
                    "\t}",
                    "}",
                ],
            ),
            (assert(None, Expr::Local(a.clone())), &["_, b := a.(First)"]),
            (
                assert(
                    Some(a.clone()),
                    Expr::Field {
                        receiver: Box::new(Expr::Local(a.clone())),
                        field: Member::Exported(second.clone()),
                    },
                ),
                &["a, b := a.Second.(First)"],
            ),
        ];
        for (statement, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let file = File {
                main: None,
                package: PackageName::Library(package.parse().unwrap()),
                definitions: vec![],
                constants: Vec::new(),
                functions: vec![Function {
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    receiver: None,
                    parameters: vec![],
                    result: Some(Type::Bool),
                    body: vec![statement],
                }],
                packages: BTreeSet::new(),
            };
            let body: String = expected.iter().map(|line| format!("\t{line}\n")).collect();
            let expected = format!("package {package}\n\nfunc F() bool {{\n{body}}}\n");
            assert_eq!(file.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_not_then_returns_parentheses_around_binary_only() {
        let binary = Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: Box::new(Expr::Bool(true)),
            right: Box::new(Expr::Bool(false)),
        };
        let cases = [
            (binary, "!(true == false)"),
            (Expr::Not(Box::new(Expr::Bool(true))), "!!true"),
            (Expr::Bool(true), "!true"),
        ];
        for (operand, expected) in cases {
            assert_eq!(Expr::Not(Box::new(operand)).to_string(), expected);
        }
    }

    #[test]
    fn when_else_with_statements_then_returns_an_if_only_where_it_is_alone() {
        let branches = || {
            Box::new(If {
                condition: Expr::Local(Scope::default().introduce("a")),
                then: vec![Statement::Return(None)],
                otherwise: Else::Nothing,
            })
        };
        let block = |first, more| Else::Block(Box::new(AtLeastOne { first, more }));
        let cases = [
            (vec![], Else::Nothing),
            (vec![Statement::If(branches())], Else::If(branches())),
            (
                vec![Statement::Panic(Expr::Text("unreachable".to_string()))],
                block(
                    Statement::Panic(Expr::Text("unreachable".to_string())),
                    vec![],
                ),
            ),
            (
                vec![
                    Statement::If(branches()),
                    Statement::Panic(Expr::Text("unreachable".to_string())),
                ],
                block(
                    Statement::If(branches()),
                    vec![Statement::Panic(Expr::Text("unreachable".to_string()))],
                ),
            ),
            (
                vec![
                    Statement::Panic(Expr::Text("unreachable".to_string())),
                    Statement::If(branches()),
                ],
                block(
                    Statement::Panic(Expr::Text("unreachable".to_string())),
                    vec![Statement::If(branches())],
                ),
            ),
        ];
        for (statements, expected) in cases {
            assert_eq!(Else::from(statements), expected);
        }
    }

    #[test]
    fn when_display_with_ladder_then_returns_every_branch_at_one_indent() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let branch = |name, otherwise| {
            Box::new(If {
                condition: Expr::Local(Scope::default().introduce(name)),
                then: vec![Statement::Return(None)],
                otherwise,
            })
        };
        let ladder = branch(
            "a",
            Else::If(branch("b", Else::If(branch("c", Else::Nothing)))),
        );
        let file = File {
            main: None,
            package: PackageName::Library(package.parse().unwrap()),
            definitions: vec![],
            constants: Vec::new(),
            functions: vec![Function {
                name: ExportedName::from("f"),
                type_parameters: vec![],
                receiver: None,
                parameters: vec![],
                result: None,
                body: vec![Statement::If(ladder)],
            }],
            packages: BTreeSet::new(),
        };
        let expected = "
func F() {
	if a {
		return
	} else if b {
		return
	} else if c {
		return
	}
}
";
        let text = file.to_string();
        assert!(text.ends_with(expected), "{text}");
    }

    #[test]
    fn when_display_with_call_then_returns_arguments_between_commas() {
        let random = RandomState::new().hash_one("local");
        let local = Scope::default().introduce(&format!("local{random}"));
        let binary = Expr::Binary {
            operator: Operator::Logical(Logical::Or),
            left: Box::new(Expr::Bool(true)),
            right: Box::new(Expr::Local(local.clone())),
        };
        let cases = [
            (vec![], "Called()".to_string()),
            (
                vec![Expr::Local(local.clone()), binary],
                format!("Called({local}, true || {local})"),
            ),
        ];
        for (arguments, expected) in cases {
            let call = Expr::Call {
                callee: Callee::Item(ExportedName::from("Called").into()),
                arguments,
            };
            assert_eq!(call.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_file_then_returns_each_statement_at_its_indent() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let inner = Statement::If(Box::new(If {
            condition: Expr::Local(Scope::default().introduce("a")),
            then: vec![Statement::Return(Some(Expr::Bool(true)))],
            otherwise: vec![Statement::Return(Some(Expr::Bool(false)))].into(),
        }));
        let outer = Statement::If(Box::new(If {
            condition: Expr::Local(Scope::default().introduce("b")),
            then: vec![inner],
            otherwise: vec![
                Statement::Var {
                    name: Scope::default().introduce("c"),
                    ty: Type::Bool,
                    init: Expr::Bool(true),
                },
                Statement::Discard(Expr::Local(Scope::default().introduce("c"))),
                Statement::Declare {
                    name: Scope::default().introduce("d"),
                    ty: Type::Bool,
                },
                Statement::Block(vec![Statement::Assign {
                    place: Target::from(Scope::default().introduce("d")),
                    value: Expr::Bool(false),
                }]),
                Statement::Return(Some(Expr::Bool(true))),
            ]
            .into(),
        }));
        let file = File {
            main: None,
            package: PackageName::Library(package.parse().unwrap()),
            definitions: vec![],
            constants: Vec::new(),
            functions: vec![
                Function {
                    name: ExportedName::from("First"),
                    type_parameters: vec![],
                    receiver: None,
                    parameters: vec![
                        (Scope::default().introduce("a"), Type::Bool),
                        (Scope::default().introduce("b"), Type::Bool),
                    ],
                    result: Some(Type::Bool),
                    body: vec![outer],
                },
                Function {
                    name: ExportedName::from("Second"),
                    type_parameters: vec![],
                    receiver: None,
                    parameters: vec![],
                    result: Some(Type::Bool),
                    body: vec![Statement::Return(Some(Expr::Bool(true)))],
                },
            ],
            packages: BTreeSet::new(),
        };
        let expected = [
            &format!("package {package}"),
            "",
            "func First(a bool, b bool) bool {",
            "\tif b {",
            "\t\tif a {",
            "\t\t\treturn true",
            "\t\t} else {",
            "\t\t\treturn false",
            "\t\t}",
            "\t} else {",
            "\t\tvar c bool = true",
            "\t\t_ = c",
            "\t\tvar d bool",
            "\t\t{",
            "\t\t\td = false",
            "\t\t}",
            "\t\treturn true",
            "\t}",
            "}",
            "",
            "func Second() bool {",
            "\treturn true",
            "}",
            "",
        ];
        assert_eq!(file.to_string(), expected.join("\n"));
    }

    #[test]
    fn when_display_with_struct_literal_then_returns_names_with_values() {
        let literal = |fields| Expr::Struct {
            item: ExportedName::from("s").into(),
            fields,
        };
        let [a, b] = ["a", "b"].map(ExportedName::from);
        let half = Expr::Division {
            operator: Division::Quotient,
            dividend: Box::new(Expr::Local(Scope::default().introduce("c"))),
            divisor: Divisor::new(Sign::Positive, 2).unwrap(),
        };
        let nested = literal(vec![(b, literal(vec![])), (a, half)]);
        let cases = [(literal(vec![]), "S{}"), (nested, "S{B: S{}, A: c / 2}")];
        for (expr, expected) in cases {
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_struct_literal_in_condition_then_returns_parentheses_where_go_needs_them()
    {
        let literal = |fields| Expr::Struct {
            item: ExportedName::from("s").into(),
            fields,
        };
        let empty = || Box::new(literal(vec![]));
        let field = |receiver| Expr::Field {
            receiver,
            field: Member::Exported(ExportedName::from("a")),
        };
        let equal = |left, right| Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left,
            right,
        };
        let call = Expr::Call {
            callee: Callee::Item(ExportedName::from("f").into()),
            arguments: vec![*empty()],
        };
        let index = Expr::Index {
            receiver: empty(),
            index: empty(),
        };
        let half = Expr::Division {
            operator: Division::Quotient,
            dividend: Box::new(field(empty())),
            divisor: Divisor::new(Sign::Positive, 2).unwrap(),
        };
        let a = ExportedName::from("a");
        let bool = Box::new(Expr::Bool(true));
        let in_parentheses = equal(Box::new(equal(empty(), empty())), bool);
        let in_parentheses = Expr::Not(Box::new(in_parentheses));
        let cases = [
            (equal(empty(), empty()), "(S{}) == (S{})"),
            (field(empty()), "(S{}).A"),
            (index, "(S{})[S{}]"),
            (Expr::Not(Box::new(field(empty()))), "!(S{}).A"),
            (
                field(Box::new(literal(vec![(a, *empty())]))),
                "(S{A: S{}}).A",
            ),
            (call, "F(S{})"),
            (half, "(S{}).A / 2"),
            (in_parentheses, "!(S{} == S{} == true)"),
        ];
        for (condition, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let file = File {
                main: None,
                package: PackageName::Library(package.parse().unwrap()),
                definitions: vec![],
                constants: Vec::new(),
                functions: vec![Function {
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    receiver: None,
                    parameters: vec![],
                    result: Some(Type::Bool),
                    body: vec![Statement::If(Box::new(If {
                        condition,
                        then: vec![],
                        otherwise: Else::Nothing,
                    }))],
                }],
                packages: BTreeSet::new(),
            };
            let text = file.to_string();
            let written = text.lines().find_map(|line| line.strip_prefix("\tif "));
            assert_eq!(written, Some(format!("{expected} {{").as_str()));
        }
    }

    #[test]
    fn when_divisor_with_literals_then_returns_none_where_go_could_panic() {
        let cases = [
            (Sign::Positive, 0, false),
            (Sign::Negative, 0, false),
            (Sign::Negative, 1, false),
            (Sign::Positive, 1, true),
            (Sign::Negative, 2, true),
        ];
        for (sign, magnitude, divides) in cases {
            let divisor = Divisor::new(sign, magnitude);
            assert_eq!(divisor.is_some(), divides, "{sign:?} {magnitude}");
        }
    }

    #[test]
    fn when_display_with_division_then_returns_the_spaces_of_gofmt() {
        let halved = |operator, dividend| Expr::Division {
            operator,
            dividend: Box::new(dividend),
            divisor: Divisor::new(Sign::Negative, 2).unwrap(),
        };
        let local = || Expr::Local(Scope::default().introduce("a"));
        let half = || halved(Division::Quotient, local());
        let called = |arguments| Expr::Call {
            callee: Callee::Item(ExportedName::from("F").into()),
            arguments,
        };
        let equal = Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: Box::new(half()),
            right: Box::new(halved(Division::Remainder, half())),
        };
        let field = |receiver| Expr::Field {
            receiver: Box::new(receiver),
            field: Member::Exported(ExportedName::from("a")),
        };
        let indexed = |receiver, index| Expr::Index {
            receiver: Box::new(receiver),
            index: Box::new(index),
        };
        let compared = |by, other| Expr::Call {
            callee: Callee::Derived {
                derived: Derived::Equality,
                by: Derivation::Defined {
                    by: Box::new(by),
                    of: Type::Bool,
                    functions: vec![],
                },
            },
            arguments: vec![local(), other],
        };
        let cases = [
            (half(), "a / -2"),
            (halved(Division::Remainder, half()), "a / -2 % -2"),
            (equal, "a/-2 == a/-2%-2"),
            (called(vec![half()]), "F(a / -2)"),
            (called(vec![half(), local()]), "F(a/-2, a)"),
            (
                halved(Division::Remainder, called(vec![half()])),
                "F(a/-2) % -2",
            ),
            (Expr::Not(Box::new(called(vec![half()]))), "!F(a / -2)"),
            (field(called(vec![half()])), "F(a / -2).A"),
            (
                halved(Division::Remainder, field(called(vec![half()]))),
                "F(a/-2).A % -2",
            ),
            (
                called(vec![indexed(called(vec![half()]), half()), local()]),
                "F(F(a / -2)[a/-2], a)",
            ),
            (
                compared(Definer::Derived, called(vec![half()])),
                "a.equal(F(a / -2))",
            ),
            (
                compared(
                    Definer::Method(ExportedName::from("e")),
                    called(vec![half()]),
                ),
                "a.E(F(a / -2))",
            ),
            (
                compared(
                    Definer::Function(ExportedName::from("e").into()),
                    called(vec![half()]),
                ),
                "E(a, F(a/-2))",
            ),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_new_shift_count_with_number_then_returns_none_without_that_many_bits() {
        let cases = [
            (Integer::U8, Sign::Positive, 0, true),
            (Integer::U8, Sign::Positive, 7, true),
            (Integer::U8, Sign::Positive, 8, false),
            (Integer::U8, Sign::Negative, 1, false),
            (Integer::Isize, Sign::Positive, 63, true),
            (Integer::Isize, Sign::Positive, 64, false),
        ];
        for (shifted, sign, magnitude, expected) in cases {
            let count = ShiftCount::new(shifted, sign, magnitude);
            assert_eq!(
                count.is_some(),
                expected,
                "{shifted:?} {sign:?} {magnitude}"
            );
        }
    }

    #[test]
    fn when_largest_constant_with_direction_then_returns_the_result_only_if_it_is_larger() {
        let cases = [
            (Direction::Left, 3, 24),
            (Direction::Right, 24, 24),
            (Direction::Left, u128::MAX, u128::MAX),
        ];
        let count = ShiftCount::new(Integer::U8, Sign::Positive, 3).unwrap();
        for (direction, magnitude, expected) in cases {
            let largest = count.largest_constant(direction, magnitude);
            assert_eq!(largest, expected, "{direction:?} {magnitude}");
        }
    }

    #[test]
    fn when_display_with_bitwise_operators_then_returns_the_spaces_of_gofmt() {
        let local = || Expr::Local(Scope::default().introduce("a"));
        let calculated = |operator, left, right| Expr::Bitwise {
            operator,
            left: Box::new(left),
            right: Box::new(right),
        };
        let and = |left, right| calculated(Bitwise::And, left, right);
        let or = |left, right| calculated(Bitwise::Or, left, right);
        let different = |left, right| calculated(Bitwise::ExclusiveOr, left, right);
        let complement = |inside| Expr::Complement(Box::new(inside));
        let called = |arguments| Expr::Call {
            callee: Callee::Item(ExportedName::from("F").into()),
            arguments,
        };
        let equal = |left, right| Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: Box::new(left),
            right: Box::new(right),
        };
        let both = || and(local(), local());
        let any = || or(local(), local());
        let cases = [
            (both(), "a & a"),
            (and(both(), local()), "a & a & a"),
            (or(both(), local()), "a&a | a"),
            (or(local(), both()), "a | a&a"),
            (different(any(), both()), "a | a ^ a&a"),
            (or(local(), different(local(), local())), "a | (a ^ a)"),
            (and(any(), local()), "(a | a) & a"),
            (or(and(any(), local()), local()), "(a|a)&a | a"),
            (equal(both(), or(both(), local())), "a&a == a&a|a"),
            (equal(and(any(), local()), local()), "(a|a)&a == a"),
            (called(vec![or(both(), local())]), "F(a&a | a)"),
            (called(vec![or(both(), local()), local()]), "F(a&a|a, a)"),
            (complement(any()), "^(a | a)"),
            (and(local(), complement(local())), "a & ^a"),
            (or(local(), complement(local())), "a | ^a"),
            (or(and(local(), complement(local())), local()), "a & ^a | a"),
            (
                equal(
                    and(local(), complement(local())),
                    or(local(), complement(local())),
                ),
                "a & ^a == a|^a",
            ),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_helper_then_returns_one_function_with_its_name() {
        let cases = [
            (HelperName::Add, "add"),
            (HelperName::Sub, "sub"),
            (HelperName::Mul, "mul"),
            (HelperName::Div, "div"),
            (HelperName::Rem, "rem"),
            (HelperName::Neg, "neg"),
            (HelperName::Abs, "abs"),
            (HelperName::AbsDiff, "absDiff"),
            (HelperName::Clamp, "clamp"),
            (HelperName::DivEuclid, "divEuclid"),
            (HelperName::Pow, "pow"),
            (HelperName::RemEuclid, "remEuclid"),
            (HelperName::FromBool, "fromBool"),
            (HelperName::ParseInt, "parseInt"),
            (HelperName::ParseFloat, "parseFloat"),
            (HelperName::PointFirst, "pointFirst"),
            (HelperName::ParseBool, "parseBool"),
            (HelperName::FromFloat, "fromFloat"),
            (HelperName::QuietNan, "quietNaN"),
            (HelperName::Abs32, "abs32"),
            (HelperName::Copysign32, "copysign32"),
            (HelperName::SignumFloat, "signumFloat"),
            (HelperName::FractFloat, "fractFloat"),
            (HelperName::ToDegrees, "toDegrees"),
            (HelperName::ToRadians, "toRadians"),
            (HelperName::NextUp, "nextUp"),
            (HelperName::NextDown, "nextDown"),
            (HelperName::MinFloat, "minFloat"),
            (HelperName::MaxFloat, "maxFloat"),
            (HelperName::ClampFloat, "clampFloat"),
            (HelperName::DivEuclidFloat, "divEuclidFloat"),
            (HelperName::RemEuclidFloat, "remEuclidFloat"),
            (HelperName::MidpointFloat, "midpointFloat"),
            (HelperName::MulAdd32, "mulAdd32"),
            (HelperName::IsNormal, "isNormal"),
            (HelperName::IsSubnormal, "isSubnormal"),
            (HelperName::Shl, "shl"),
            (HelperName::Shr, "shr"),
            (HelperName::StrictAnd, "strictAnd"),
            (HelperName::StrictOr, "strictOr"),
            (HelperName::ElementAt, "elementAt"),
            (HelperName::SliceFrom, "sliceFrom"),
            (HelperName::SliceOf, "sliceOf"),
            (HelperName::SliceThrough, "sliceThrough"),
            (HelperName::TextFrom, "textFrom"),
            (HelperName::TextOf, "textOf"),
            (HelperName::TextThrough, "textThrough"),
            (HelperName::CheckEdge, "checkEdge"),
            (HelperName::IsCharBoundary, "isCharBoundary"),
            (HelperName::RepeatText, "repeatText"),
            (HelperName::PopChar, "popChar"),
            (HelperName::RemoveChar, "removeChar"),
            (HelperName::InsertText, "insertText"),
            (HelperName::TruncateText, "truncateText"),
            (HelperName::IsAsciiText, "isASCIIText"),
            (
                HelperName::EqualTextsIgnoringAsciiCase,
                "equalTextsIgnoringASCIICase",
            ),
            (HelperName::FoundAt, "foundAt"),
            (HelperName::StartsWithFunc, "startsWithFunc"),
            (HelperName::EndsWithFunc, "endsWithFunc"),
            (HelperName::IsAnyOf, "isAnyOf"),
            (HelperName::ReplaceFunc, "replaceFunc"),
            (HelperName::ReplaceAny, "replaceAny"),
            (HelperName::TrimFunc, "trimFunc"),
            (HelperName::TrimStartMatches, "trimStartMatches"),
            (HelperName::TrimEndMatches, "trimEndMatches"),
            (HelperName::OptionOf, "optionOf"),
            (HelperName::StripPrefixFunc, "stripPrefixFunc"),
            (HelperName::StripSuffixFunc, "stripSuffixFunc"),
            (HelperName::SplitOnce, "splitOnce"),
            (HelperName::RsplitOnce, "rsplitOnce"),
            (HelperName::SplitOnceFunc, "splitOnceFunc"),
            (HelperName::RsplitOnceFunc, "rsplitOnceFunc"),
            (HelperName::LinesOf, "linesOf"),
            (HelperName::IterChars, "iterChars"),
            (HelperName::IterCharIndices, "iterCharIndices"),
            (HelperName::SplitText, "splitText"),
            (HelperName::SplitFunc, "splitFunc"),
            (HelperName::GetElement, "getElement"),
            (HelperName::GetSliceFrom, "getSliceFrom"),
            (HelperName::GetSliceOf, "getSliceOf"),
            (HelperName::GetSliceThrough, "getSliceThrough"),
            (HelperName::GetTextFrom, "getTextFrom"),
            (HelperName::GetTextOf, "getTextOf"),
            (HelperName::GetTextThrough, "getTextThrough"),
            (HelperName::LastElement, "lastElement"),
            (HelperName::ContainsElement, "containsElement"),
            (HelperName::IsSorted, "isSorted"),
            (HelperName::JoinSlices, "joinSlices"),
            (HelperName::ValueAt, "valueAt"),
            (HelperName::GetValue, "getValue"),
            (HelperName::OrInsert, "orInsert"),
            (HelperName::OrInsertWith, "orInsertWith"),
            (HelperName::ModifyValue, "modifyValue"),
            (HelperName::HasKey, "hasKey"),
            (HelperName::PopLast, "popLast"),
            (HelperName::WithCapacity, "withCapacity"),
            (HelperName::WithoutLimit, "withoutLimit"),
            (HelperName::InsertElement, "insertElement"),
            (HelperName::RemoveElement, "removeElement"),
            (HelperName::SwapRemove, "swapRemove"),
            (HelperName::SwapElements, "swapElements"),
            (HelperName::TruncateSlice, "truncateSlice"),
            (HelperName::MoveElements, "moveElements"),
            (HelperName::DedupElements, "dedupElements"),
            (HelperName::RetainElements, "retainElements"),
            (HelperName::RetainEntries, "retainEntries"),
            (HelperName::RetainMembers, "retainMembers"),
            (HelperName::TakeEntries, "takeEntries"),
            (HelperName::InsertValue, "insertValue"),
            (HelperName::RemoveKey, "removeKey"),
            (HelperName::InsertMember, "insertMember"),
            (HelperName::InsertEntries, "insertEntries"),
            (HelperName::InsertMembers, "insertMembers"),
            (HelperName::RemoveMember, "removeMember"),
            (HelperName::ValueBehind, "valueBehind"),
            (HelperName::UnwrapOption, "unwrapOption"),
            (HelperName::UnwrapResult, "unwrapResult"),
            (HelperName::ExpectOption, "expectOption"),
            (HelperName::ExpectResult, "expectResult"),
            (HelperName::UnwrapErr, "unwrapErr"),
            (HelperName::ExpectErr, "expectErr"),
            (HelperName::UnwrapOptionOr, "unwrapOptionOr"),
            (HelperName::UnwrapResultOr, "unwrapResultOr"),
            (HelperName::OkOption, "okOption"),
            (HelperName::ErrOption, "errOption"),
            (HelperName::OkOr, "okOr"),
            (HelperName::MapOption, "mapOption"),
            (HelperName::MapResult, "mapResult"),
            (HelperName::MapErr, "mapErr"),
            (HelperName::AndThenOption, "andThenOption"),
            (HelperName::AndThenResult, "andThenResult"),
            (HelperName::UnwrapOptionOrElse, "unwrapOptionOrElse"),
            (HelperName::UnwrapResultOrElse, "unwrapResultOrElse"),
            (HelperName::FilterOption, "filterOption"),
            (HelperName::OrElseOption, "orElseOption"),
            (HelperName::OrElseResult, "orElseResult"),
            (HelperName::OkOrElse, "okOrElse"),
            (HelperName::IsSomeAnd, "isSomeAnd"),
            (HelperName::IsOkAnd, "isOkAnd"),
            (HelperName::DebugFields, "debugFields"),
            (HelperName::DebugValues, "debugValues"),
            (HelperName::DebugBool, "debugBool"),
            (HelperName::DebugInteger, "debugInteger"),
            (HelperName::DebugFloat, "debugFloat"),
            (HelperName::DebugChar, "debugChar"),
            (HelperName::DebugExitCode, "debugExitCode"),
            (HelperName::DebugParseIntError, "debugParseIntError"),
            (HelperName::DebugParseFloatError, "debugParseFloatError"),
            (HelperName::DebugParseBoolError, "debugParseBoolError"),
            (HelperName::DebugIntErrorKind, "debugIntErrorKind"),
            (HelperName::DebugString, "debugString"),
            (HelperName::DebugUnit, "debugUnit"),
            (HelperName::DebugOptions, "debugOptions"),
            (HelperName::DebugResults, "debugResults"),
            (HelperName::DebugSlices, "debugSlices"),
            (HelperName::DebugMaps, "debugMaps"),
            (HelperName::DebugSets, "debugSets"),
            (HelperName::DebugBoxes, "debugBoxes"),
            (HelperName::DebugRanges, "debugRanges"),
            (HelperName::DebugInclusiveRanges, "debugInclusiveRanges"),
            (HelperName::DebugRangesFrom, "debugRangesFrom"),
            (HelperName::EscapeChar, "escapeChar"),
            (HelperName::Same, "same"),
            (HelperName::EqualSlices, "equalSlices"),
            (HelperName::EqualMaps, "equalMaps"),
            (HelperName::EqualOptions, "equalOptions"),
            (HelperName::EqualResults, "equalResults"),
            (HelperName::EqualBoxes, "equalBoxes"),
            (HelperName::Itself, "itself"),
            (HelperName::CloneRepeated, "cloneRepeated"),
            (HelperName::CloneSlices, "cloneSlices"),
            (HelperName::CloneMaps, "cloneMaps"),
            (HelperName::CloneOptions, "cloneOptions"),
            (HelperName::CloneResults, "cloneResults"),
            (HelperName::CloneBoxes, "cloneBoxes"),
            (HelperName::PadStart, "padStart"),
            (HelperName::PadBoth, "padBoth"),
            (HelperName::PadEnd, "padEnd"),
            (HelperName::PadZeros, "padZeros"),
            (HelperName::FormatFloat, "formatFloat"),
            (HelperName::FormatDecimals, "formatDecimals"),
            (HelperName::CheckedWidth, "checkedWidth"),
            (HelperName::ValuesOf, "valuesOf"),
            (HelperName::InOrder, "inOrder"),
            (HelperName::KeysOf, "keysOf"),
            (HelperName::ValuesOfMap, "valuesOfMap"),
            (HelperName::EntriesOf, "entriesOf"),
            (HelperName::SetOf, "setOf"),
            (HelperName::UnionOf, "unionOf"),
            (HelperName::IntersectionOf, "intersectionOf"),
            (HelperName::DifferenceOf, "differenceOf"),
            (HelperName::SymmetricDifferenceOf, "symmetricDifferenceOf"),
            (HelperName::IsSubset, "isSubset"),
            (HelperName::IsSuperset, "isSuperset"),
            (HelperName::IsDisjoint, "isDisjoint"),
            (HelperName::CompareKeys, "compareKeys"),
            (HelperName::ProgramArgs, "programArgs"),
            (HelperName::IterSlice, "iterSlice"),
            (HelperName::IterPointers, "iterPointers"),
            (HelperName::IterRange, "iterRange"),
            (HelperName::IterInclusive, "iterInclusive"),
            (HelperName::IterRangeBy, "iterRangeBy"),
            (HelperName::IterInclusiveBy, "iterInclusiveBy"),
            (HelperName::IterFromBy, "iterFromBy"),
            (HelperName::LastInSteps, "lastInSteps"),
            (HelperName::IterRangeOf, "iterRangeOf"),
            (HelperName::IterInclusiveOf, "iterInclusiveOf"),
            (HelperName::IterFrom, "iterFrom"),
            (HelperName::LendRange, "lendRange"),
            (HelperName::LendFrom, "lendFrom"),
            (HelperName::IterRunesFrom, "iterRunesFrom"),
            (HelperName::MapIter, "mapIter"),
            (HelperName::FilterIter, "filterIter"),
            (HelperName::FilterMapIter, "filterMapIter"),
            (HelperName::SkipWhileIter, "skipWhileIter"),
            (HelperName::TakeWhileIter, "takeWhileIter"),
            (HelperName::MapWhileIter, "mapWhileIter"),
            (HelperName::InspectIter, "inspectIter"),
            (HelperName::EnumerateIter, "enumerateIter"),
            (HelperName::ZipIter, "zipIter"),
            (HelperName::ZipIndexed, "zipIndexed"),
            (HelperName::LenOf, "lenOf"),
            (HelperName::ChainIter, "chainIter"),
            (HelperName::SkipIter, "skipIter"),
            (HelperName::TakeIter, "takeIter"),
            (HelperName::StepByIter, "stepByIter"),
            (HelperName::StepOf, "stepOf"),
            (HelperName::FlattenIter, "flattenIter"),
            (HelperName::IterOption, "iterOption"),
            (HelperName::FuseIter, "fuseIter"),
            (HelperName::RevIter, "revIter"),
            (HelperName::NextBack, "nextBack"),
            (HelperName::CountIter, "countIter"),
            (HelperName::LastIter, "lastIter"),
            (HelperName::NthIter, "nthIter"),
            (HelperName::FoldIter, "foldIter"),
            (HelperName::ForEachIter, "forEachIter"),
            (HelperName::AnyIter, "anyIter"),
            (HelperName::AllIter, "allIter"),
            (HelperName::FindIter, "findIter"),
            (HelperName::FindMapIter, "findMapIter"),
            (HelperName::PositionIter, "positionIter"),
            (HelperName::RpositionIter, "rpositionIter"),
            (HelperName::MinIter, "minIter"),
            (HelperName::MaxIter, "maxIter"),
            (HelperName::MinByKeyIter, "minByKeyIter"),
            (HelperName::MaxByKeyIter, "maxByKeyIter"),
            (HelperName::SumIter, "sumIter"),
            (HelperName::SumFloats, "sumFloats"),
            (HelperName::ProductIter, "productIter"),
            (HelperName::ProductFloats, "productFloats"),
            (HelperName::CollectIter, "collectIter"),
            (HelperName::CollectText, "collectText"),
            (HelperName::CollectMap, "collectMap"),
            (HelperName::CollectSet, "collectSet"),
            (HelperName::ExhaustIter, "exhaustIter"),
            (HelperName::UntilNone, "untilNone"),
            (HelperName::UntilErr, "untilErr"),
            (HelperName::IsAlphabetic, "isAlphabetic"),
            (HelperName::IsNumeric, "isNumeric"),
            (HelperName::IsAlphanumeric, "isAlphanumeric"),
            (HelperName::IsWhitespace, "isWhitespace"),
            (HelperName::IsUppercase, "isUppercase"),
            (HelperName::IsLowercase, "isLowercase"),
            (HelperName::IsInRanges, "isInRanges"),
            (HelperName::IsAsciiAlphabetic, "isASCIIAlphabetic"),
            (HelperName::IsAsciiUppercase, "isASCIIUppercase"),
            (HelperName::IsAsciiLowercase, "isASCIILowercase"),
            (HelperName::IsAsciiAlphanumeric, "isASCIIAlphanumeric"),
            (HelperName::IsAsciiDigit, "isASCIIDigit"),
            (HelperName::IsAsciiHexDigit, "isASCIIHexDigit"),
            (HelperName::IsAsciiPunctuation, "isASCIIPunctuation"),
            (HelperName::IsAsciiGraphic, "isASCIIGraphic"),
            (HelperName::IsAsciiWhitespace, "isASCIIWhitespace"),
            (HelperName::IsAsciiControl, "isASCIIControl"),
            (HelperName::ToAsciiUppercase, "toASCIIUppercase"),
            (HelperName::ToAsciiLowercase, "toASCIILowercase"),
            (HelperName::EqualIgnoringAsciiCase, "equalIgnoringASCIICase"),
            (HelperName::IsDigit, "isDigit"),
            (HelperName::ToDigit, "toDigit"),
            (HelperName::FromDigit, "fromDigit"),
            (HelperName::RuneFrom, "runeFrom"),
        ];
        for (helper, name) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let file = SharedFile {
                package: &PackageName::Library(package.parse().unwrap()),
                shared: Shared::Helper(helper),
            };
            let text = file.to_string();
            let functions = text.lines().filter(|line| line.starts_with("func "));
            let functions = functions.filter(|line| !line.starts_with("func ("));
            let names: Vec<_> = functions
                .filter_map(|line| line.split(['[', '(']).next())
                .collect();
            assert_eq!(names, [format!("func {name}")]);
        }
    }

    #[test]
    fn when_display_with_helper_that_calls_a_package_then_returns_its_import() {
        let cases = [
            (HelperName::Clamp, "\nimport \"fmt\"\n"),
            (HelperName::ToDegrees, "\nimport \"math\"\n"),
            (HelperName::FormatDecimals, "\nimport \"strconv\"\n"),
            (
                HelperName::DebugFormat,
                "\nimport (\n\t\"cmp\"\n\t\"strings\"\n)\n",
            ),
            (HelperName::ValuesOf, "\nimport \"iter\"\n"),
            (HelperName::InOrder, "\nimport \"iter\"\n"),
            (
                HelperName::KeysOf,
                "\nimport (\n\t\"maps\"\n\t\"reflect\"\n\t\"slices\"\n)\n",
            ),
            (
                HelperName::CompareKeys,
                "\nimport (\n\t\"cmp\"\n\t\"reflect\"\n)\n",
            ),
            (HelperName::MinIter, "\nimport \"cmp\"\n"),
            (HelperName::MaxByKeyIter, "\nimport \"cmp\"\n"),
            (HelperName::SumFloats, "\nimport \"math\"\n"),
            (HelperName::IsInRanges, "\nimport \"slices\"\n"),
            (HelperName::IntersectionOf, "\nimport \"slices\"\n"),
            (HelperName::DifferenceOf, "\nimport \"slices\"\n"),
            (HelperName::IsCharBoundary, "\nimport \"unicode/utf8\"\n"),
            (
                HelperName::RepeatText,
                "\nimport (\n\t\"math\"\n\t\"strings\"\n)\n",
            ),
            (HelperName::PopChar, "\nimport \"unicode/utf8\"\n"),
            (HelperName::RemoveChar, "\nimport \"unicode/utf8\"\n"),
            (HelperName::StartsWithFunc, "\nimport \"unicode/utf8\"\n"),
            (HelperName::EndsWithFunc, "\nimport \"unicode/utf8\"\n"),
            (HelperName::IsAnyOf, "\nimport \"strings\"\n"),
            (HelperName::ReplaceFunc, "\nimport \"strings\"\n"),
            (HelperName::TrimStartMatches, "\nimport \"strings\"\n"),
            (HelperName::TrimEndMatches, "\nimport \"strings\"\n"),
            (HelperName::CollectText, "\nimport \"strings\"\n"),
            (
                HelperName::TrimFunc,
                "\nimport (\n\t\"strings\"\n\t\"unicode/utf8\"\n)\n",
            ),
            (HelperName::StripPrefixFunc, "\nimport \"unicode/utf8\"\n"),
            (HelperName::StripSuffixFunc, "\nimport \"unicode/utf8\"\n"),
            (HelperName::SplitOnce, "\nimport \"strings\"\n"),
            (HelperName::RsplitOnce, "\nimport \"strings\"\n"),
            (HelperName::LinesOf, "\nimport \"strings\"\n"),
            (HelperName::IterChars, "\nimport \"unicode/utf8\"\n"),
            (HelperName::IterCharIndices, "\nimport \"unicode/utf8\"\n"),
            (HelperName::IterRunesFrom, "\nimport \"unicode/utf8\"\n"),
            (
                HelperName::SplitText,
                "\nimport (\n\t\"slices\"\n\t\"strings\"\n)\n",
            ),
            (
                HelperName::ParseFloat,
                "\nimport (\n\t\"errors\"\n\t\"strconv\"\n\t\"strings\"\n)\n",
            ),
            (
                HelperName::PointFirst,
                "\nimport (\n\t\"strconv\"\n\t\"strings\"\n)\n",
            ),
            (
                HelperName::SplitFunc,
                "\nimport (\n\t\"strings\"\n\t\"unicode/utf8\"\n)\n",
            ),
            (
                HelperName::SplitOnceFunc,
                "\nimport (\n\t\"strings\"\n\t\"unicode/utf8\"\n)\n",
            ),
            (
                HelperName::RsplitOnceFunc,
                "\nimport (\n\t\"strings\"\n\t\"unicode/utf8\"\n)\n",
            ),
            (
                HelperName::RuneFrom,
                "\nimport (\n\t\"unicode\"\n\t\"unicode/utf16\"\n)\n",
            ),
        ];
        for (helper, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let file = SharedFile {
                package: &PackageName::Library(package.parse().unwrap()),
                shared: Shared::Helper(helper),
            };
            assert!(file.to_string().contains(expected), "{file}");
        }
    }

    #[test]
    fn when_display_with_helper_that_is_no_function_then_returns_a_type_or_a_variable() {
        let cases = [
            (HelperName::DebugFormat, "\ntype debugFormat struct {\n"),
            (
                HelperName::EscapedRunes,
                "\nvar escapedRunes = []rune{\n\t0x0, 0x20, 0x7f, 0xa1, 0xad, 0xae, 0x300, 0x370, 0x378, 0x37a, 0x380, 0x384, 0x38b, 0x38c, 0x38d, 0x38e,\n\t0x3a2, ",
            ),
            (HelperName::EscapedRunes, " 0x3fc40,\n}\n"),
            (
                HelperName::AlphabeticRunes,
                "\nvar alphabeticRunes = []rune{\n\t0x41, 0x5b, 0x61, 0x7b, 0xaa, ",
            ),
            (
                HelperName::NumericRunes,
                "\nvar numericRunes = []rune{\n\t0x30, 0x3a, 0xb2, 0xb4, 0xb9, ",
            ),
            (
                HelperName::WhitespaceRunes,
                "\nvar whitespaceRunes = []rune{\n\t0x9, 0xe, 0x20, 0x21, 0x85, ",
            ),
            (
                HelperName::UppercaseRunes,
                "\nvar uppercaseRunes = []rune{\n\t0x41, 0x5b, 0xc0, 0xd7, 0xd8, ",
            ),
            (
                HelperName::LowercaseRunes,
                "\nvar lowercaseRunes = []rune{\n\t0x61, 0x7b, 0xaa, 0xab, 0xb5, ",
            ),
        ];
        for (helper, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let file = SharedFile {
                package: &PackageName::Library(package.parse().unwrap()),
                shared: Shared::Helper(helper),
            };
            assert!(file.to_string().contains(expected), "{file}");
        }
    }

    #[test]
    fn when_display_with_tuple_then_returns_its_fields_in_one_column() {
        let cases = [
            (1, "type Tuple1[T0 any] struct {\n\tField0 T0\n}\n"),
            (
                2,
                "type Tuple2[T0, T1 any] struct {\n\tField0 T0\n\tField1 T1\n}\n",
            ),
            (11, "\n\tField9  T9\n\tField10 T10\n}\n"),
        ];
        for (size, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let size = TupleSize::of(&AtLeastOne {
                first: (),
                more: vec![(); size - 1],
            });
            let file = SharedFile {
                package: &PackageName::Library(package.parse().unwrap()),
                shared: Shared::Library(LibraryType::Tuple(size)),
            };
            assert!(file.to_string().ends_with(expected), "{file}");
        }
    }

    #[test]
    fn when_display_with_function_of_tuples_then_returns_one_that_takes_a_function_for_each_part() {
        let cases = [
            (
                (Derived::Clone, 1),
                "func cloneTuple1[T0 any](clone0 func(value T0) T0) func(t Tuple1[T0]) Tuple1[T0] {
\treturn func(t Tuple1[T0]) Tuple1[T0] {
\t\tt.Field0 = clone0(t.Field0)
\t\treturn t
\t}
}
",
            ),
            (
                (Derived::Equality, 2),
                "func equalTuple2[T0, T1 any](equal0 func(a, b T0) bool, equal1 func(a, b T1) bool) func(a, b Tuple2[T0, T1]) bool {
\treturn func(a, b Tuple2[T0, T1]) bool {
\t\treturn equal0(a.Field0, b.Field0) && equal1(a.Field1, b.Field1)
\t}
}
",
            ),
            (
                (Derived::Debug, 1),
                "func debugTuple1[T0 any](debug0 func(value T0, f debugFormat) string) func(t Tuple1[T0], f debugFormat) string {
\treturn func(t Tuple1[T0], f debugFormat) string {
\t\treturn f.joined(\"(\", []string{debug0(t.Field0, f)}, \",)\")
\t}
}
",
            ),
            (
                (Derived::Debug, 2),
                "func debugTuple2[T0, T1 any](debug0 func(value T0, f debugFormat) string, debug1 func(value T1, f debugFormat) string) func(t Tuple2[T0, T1], f debugFormat) string {
\treturn func(t Tuple2[T0, T1], f debugFormat) string {
\t\treturn f.joined(\"(\", []string{debug0(t.Field0, f), debug1(t.Field1, f)}, \")\")
\t}
}
",
            ),
        ];
        for ((derived, size), expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let size = TupleSize::of(&AtLeastOne {
                first: (),
                more: vec![(); size - 1],
            });
            let file = SharedFile {
                package: &PackageName::Library(package.parse().unwrap()),
                shared: Shared::TupleFunction(TupleFunction { derived, size }),
            };
            assert!(file.to_string().ends_with(expected), "{file}");
        }
    }

    #[test]
    fn when_display_with_length_then_returns_a_method_of_its_iterator() {
        let cases = [
            (
                Length::Slice,
                "lenOfSliceIter",
                HelperName::IterSlice,
                "*sliceIter[T]",
            ),
            (
                Length::Range,
                "lenOfRangeIter",
                HelperName::IterRange,
                "*rangeIter[T]",
            ),
            (
                Length::Inclusive,
                "lenOfInclusiveIter",
                HelperName::IterInclusive,
                "*inclusiveIter[T]",
            ),
            (
                Length::LentRange,
                "lenOfLentRangeIter",
                HelperName::LendRange,
                "*lentRangeIter[T]",
            ),
            (
                Length::RangeBy,
                "lenOfRangeByIter",
                HelperName::IterInclusiveBy,
                "*rangeByIter[T]",
            ),
            (
                Length::Mapped,
                "lenOfMappedIter",
                HelperName::MapIter,
                "mappedIter[T, U]",
            ),
            (
                Length::Enumerated,
                "lenOfEnumeratedIter",
                HelperName::EnumerateIter,
                "*enumeratedIter[T]",
            ),
            (
                Length::Skipped,
                "lenOfSkippedIter",
                HelperName::SkipIter,
                "*skippedIter[T]",
            ),
            (
                Length::Zipped,
                "lenOfZippedIter",
                HelperName::ZipIter,
                "zippedIter[T, U]",
            ),
            (
                Length::Taken,
                "lenOfTakenIter",
                HelperName::TakeIter,
                "*takenIter[T]",
            ),
            (
                Length::Spaced,
                "lenOfSpacedIter",
                HelperName::StepByIter,
                "*spacedIter[T]",
            ),
            (
                Length::Inspected,
                "lenOfInspectedIter",
                HelperName::InspectIter,
                "inspectedIter[T]",
            ),
            (
                Length::Reversed,
                "lenOfReversedIter",
                HelperName::RevIter,
                "reversedIter[T]",
            ),
        ];
        for (length, name, helper, receiver) in cases {
            assert_eq!(Shared::Length(length).to_string(), name);
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = &PackageName::Library(package.parse().unwrap());
            let [text, iterator] = [Shared::Length(length), Shared::Helper(helper)]
                .map(|shared| SharedFile { package, shared }.to_string());
            let header = format!("\nfunc (it {receiver}) Len() uint {{\n");
            assert!(text.contains(&header), "{text}");
            let header = format!("\nfunc (it {receiver}) Next() ");
            assert!(iterator.contains(&header), "{iterator}");
        }
    }

    #[test]
    fn when_display_with_back_then_returns_a_method_of_its_iterator() {
        let cases = [
            (
                Back::Slice,
                "nextBackOfSliceIter",
                HelperName::IterSlice,
                "*sliceIter[T]",
            ),
            (
                Back::Range,
                "nextBackOfRangeIter",
                HelperName::IterRange,
                "*rangeIter[T]",
            ),
            (
                Back::Inclusive,
                "nextBackOfInclusiveIter",
                HelperName::IterInclusive,
                "*inclusiveIter[T]",
            ),
            (
                Back::LentRange,
                "nextBackOfLentRangeIter",
                HelperName::LendRange,
                "*lentRangeIter[T]",
            ),
            (
                Back::RangeBy,
                "nextBackOfRangeByIter",
                HelperName::IterInclusiveBy,
                "*rangeByIter[T]",
            ),
            (
                Back::Chars,
                "nextBackOfCharsIter",
                HelperName::IterChars,
                "*charsIter",
            ),
            (
                Back::CharIndices,
                "nextBackOfCharIndicesIter",
                HelperName::IterCharIndices,
                "*charIndicesIter",
            ),
            (
                Back::Split,
                "nextBackOfSplitIter",
                HelperName::SplitFunc,
                "*splitIter",
            ),
            (
                Back::Option,
                "nextBackOfOptionIter",
                HelperName::IterOption,
                "*optionIter[T]",
            ),
            (
                Back::Mapped,
                "nextBackOfMappedIter",
                HelperName::MapIter,
                "mappedIter[T, U]",
            ),
            (
                Back::Filtered,
                "nextBackOfFilteredIter",
                HelperName::FilterIter,
                "filteredIter[T]",
            ),
            (
                Back::FilterMapped,
                "nextBackOfFilterMappedIter",
                HelperName::FilterMapIter,
                "filterMappedIter[T, U]",
            ),
            (
                Back::Inspected,
                "nextBackOfInspectedIter",
                HelperName::InspectIter,
                "inspectedIter[T]",
            ),
            (
                Back::Chained,
                "nextBackOfChainedIter",
                HelperName::ChainIter,
                "*chainedIter[T]",
            ),
            (
                Back::Flattened,
                "nextBackOfFlattenedIter",
                HelperName::FlattenIter,
                "*flattenedIter[T]",
            ),
            (
                Back::Enumerated,
                "nextBackOfEnumeratedIter",
                HelperName::EnumerateIter,
                "*enumeratedIter[T]",
            ),
            (
                Back::Skipped,
                "nextBackOfSkippedIter",
                HelperName::SkipIter,
                "*skippedIter[T]",
            ),
            (
                Back::Taken,
                "nextBackOfTakenIter",
                HelperName::TakeIter,
                "*takenIter[T]",
            ),
            (
                Back::Spaced,
                "nextBackOfSpacedIter",
                HelperName::StepByIter,
                "*spacedIter[T]",
            ),
            (
                Back::Zipped,
                "nextBackOfZippedIter",
                HelperName::ZipIter,
                "zippedIter[T, U]",
            ),
            (
                Back::Paired,
                "nextBackOfIndexedPairsIter",
                HelperName::ZipIndexed,
                "indexedPairsIter[T, U]",
            ),
            (
                Back::Fused,
                "nextBackOfFusedIter",
                HelperName::FuseIter,
                "*fusedIter[T]",
            ),
        ];
        for (back, name, helper, receiver) in cases {
            assert_eq!(Shared::Back(back).to_string(), name);
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = &PackageName::Library(package.parse().unwrap());
            let [text, iterator] = [Shared::Back(back), Shared::Helper(helper)]
                .map(|shared| SharedFile { package, shared }.to_string());
            let header = format!("\nfunc (it {receiver}) NextBack() ");
            assert!(text.contains(&header), "{text}");
            let header = format!("\nfunc (it {receiver}) Next() ");
            assert!(iterator.contains(&header), "{iterator}");
        }
    }

    #[test]
    fn when_display_with_integer_then_returns_its_constraint() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let file = SharedFile {
            package: &PackageName::Library(package.parse().unwrap()),
            shared: Shared::Integer,
        };
        let expected = format!("package {package}\n\ntype integer interface {{\n");
        assert!(file.to_string().starts_with(&expected));
    }

    #[test]
    fn when_display_with_helper_call_then_returns_type_argument_only_if_given() {
        let cases = [
            (HelperName::Add, "add"),
            (HelperName::Sub, "sub"),
            (HelperName::Mul, "mul"),
            (HelperName::Div, "div"),
            (HelperName::Rem, "rem"),
            (HelperName::Neg, "neg"),
        ];
        for (helper, name) in cases {
            let byte = Type::Integer(Integer::U8);
            for (type_argument, expected) in [
                (None, format!("{name}()")),
                (Some(byte), format!("{name}[uint8]()")),
            ] {
                let call = Expr::Call {
                    callee: Callee::Helper {
                        helper,
                        type_argument,
                    },
                    arguments: vec![],
                };
                assert_eq!(call.to_string(), expected);
            }
        }
    }

    #[test]
    fn when_display_with_concatenation_then_returns_the_spaces_of_gofmt() {
        let joined = |left, right| Expr::Concatenated {
            left: Box::new(left),
            right: Box::new(right),
        };
        let local = |name| Expr::Local(Scope::default().introduce(name));
        let two = || joined(local("a"), local("b"));
        let called = |arguments| Expr::Call {
            callee: Callee::Item(ExportedName::from("F").into()),
            arguments,
        };
        let equal = |left, right| Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: Box::new(left),
            right: Box::new(right),
        };
        let cases = [
            (two(), "a + b"),
            (joined(two(), local("c")), "a + b + c"),
            (joined(local("c"), two()), "c + a + b"),
            (equal(two(), two()), "a+b == a+b"),
            (called(vec![two()]), "F(a + b)"),
            (called(vec![two(), joined(two(), two())]), "F(a+b, a+b+a+b)"),
            (joined(called(vec![two()]), local("c")), "F(a+b) + c"),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_floats_then_returns_the_spaces_of_gofmt() {
        let of = |operator, left, right| Expr::OfFloats {
            operator,
            left: Box::new(left),
            right: Box::new(right),
        };
        let add = |left, right| of(FloatOperator::Add, left, right);
        let subtract = |left, right| of(FloatOperator::Subtract, left, right);
        let multiply = |left, right| of(FloatOperator::Multiply, left, right);
        let divide = |left, right| of(FloatOperator::Divide, left, right);
        let local = |name| Expr::Local(Scope::default().introduce(name));
        let (a, b, c) = (|| local("a"), || local("b"), || local("c"));
        let below = || Expr::Negative(Box::new(b()));
        let called = |first| Expr::Call {
            callee: Callee::Math(MathFunction::Mod),
            arguments: vec![first, local("d")],
        };
        let pointee = |pointer| Expr::Pointee(Box::new(pointer));
        let allocated = |value| Expr::Call {
            callee: Callee::New,
            arguments: vec![value],
        };
        let constant = |sign, named| Expr::Named(NamedNumber::Float(sign, named));
        let literal = Decimal::try_from("1.5").unwrap().below_zero().unwrap();
        let cases = [
            (subtract(a(), below()), "a - -b"),
            (subtract(a(), divide(below(), c())), "a - -b/c"),
            (subtract(a(), subtract(b(), c())), "a - (b - c)"),
            (add(a(), add(b(), c())), "a + (b + c)"),
            (divide(multiply(a(), b()), c()), "a * b / c"),
            (divide(a(), multiply(b(), c())), "a / (b * c)"),
            (called(subtract(a(), below())), "math.Mod(a - -b, d)"),
            (
                called(subtract(a(), Expr::Float(literal))),
                "math.Mod(a - -1.5, d)",
            ),
            (
                subtract(
                    a(),
                    multiply(
                        constant(Sign::Negative, NamedFloat::Largest(Float::F64)),
                        c(),
                    ),
                ),
                "a - -math.MaxFloat64*c",
            ),
            (
                called(subtract(
                    a(),
                    constant(Sign::Positive, NamedFloat::Math(MathConstant::Pi)),
                )),
                "math.Mod(a-math.Pi, d)",
            ),
            (
                called(subtract(
                    a(),
                    divide(
                        constant(Sign::Negative, NamedFloat::Math(MathConstant::Pi)),
                        c(),
                    ),
                )),
                "math.Mod(a- -math.Pi/c, d)",
            ),
            (
                called(subtract(a(), divide(below(), c()))),
                "math.Mod(a- -b/c, d)",
            ),
            (
                called(add(subtract(a(), below()), divide(a(), c()))),
                "math.Mod(a - -b + a/c, d)",
            ),
            (
                called(subtract(a(), subtract(below(), c()))),
                "math.Mod(a-(-b-c), d)",
            ),
            (called(add(a(), below())), "math.Mod(a+-b, d)"),
            (called(divide(a(), pointee(b()))), "math.Mod(a / *b, d)"),
            (
                called(subtract(a(), divide(multiply(a(), c()), pointee(b())))),
                "math.Mod(a - a*c / *b, d)",
            ),
            (called(multiply(a(), pointee(b()))), "math.Mod(a**b, d)"),
            (
                called(multiply(pointee(allocated(add(a(), b()))), c())),
                "math.Mod(*new(a + b)*c, d)",
            ),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_named_float_then_returns_its_name_in_go() {
        let cases = [
            (NamedFloat::Math(MathConstant::Pi), "math.Pi"),
            (NamedFloat::Math(MathConstant::E), "math.E"),
            (NamedFloat::Math(MathConstant::GoldenRatio), "math.Phi"),
            (NamedFloat::Math(MathConstant::Sqrt2), "math.Sqrt2"),
            (NamedFloat::Math(MathConstant::Ln2), "math.Ln2"),
            (NamedFloat::Math(MathConstant::Ln10), "math.Ln10"),
            (NamedFloat::Math(MathConstant::Log2E), "math.Log2E"),
            (NamedFloat::Math(MathConstant::Log10E), "math.Log10E"),
            (NamedFloat::Largest(Float::F32), "math.MaxFloat32"),
            (NamedFloat::Largest(Float::F64), "math.MaxFloat64"),
        ];
        for (named, expected) in cases {
            let named = Expr::Named(NamedNumber::Float(Sign::Positive, named));
            assert_eq!(named.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_function_of_math_then_returns_its_name_in_go() {
        let cases = [
            (MathFunction::Mod, "math.Mod()"),
            (MathFunction::Inf, "math.Inf()"),
            (MathFunction::Abs, "math.Abs()"),
            (MathFunction::Sqrt, "math.Sqrt()"),
            (MathFunction::Floor, "math.Floor()"),
            (MathFunction::Ceil, "math.Ceil()"),
            (MathFunction::Trunc, "math.Trunc()"),
            (MathFunction::Round, "math.Round()"),
            (MathFunction::RoundToEven, "math.RoundToEven()"),
            (MathFunction::Copysign, "math.Copysign()"),
            (MathFunction::FusedMultiplyAdd, "math.FMA()"),
            (MathFunction::IsNan, "math.IsNaN()"),
            (MathFunction::IsInf, "math.IsInf()"),
            (MathFunction::Signbit, "math.Signbit()"),
            (MathFunction::Bits(Float::F32), "math.Float32bits()"),
            (MathFunction::Bits(Float::F64), "math.Float64bits()"),
            (MathFunction::FromBits(Float::F32), "math.Float32frombits()"),
            (MathFunction::FromBits(Float::F64), "math.Float64frombits()"),
        ];
        for (function, expected) in cases {
            let called = Expr::Call {
                callee: Callee::Math(function),
                arguments: vec![],
            };
            assert_eq!(called.to_string(), expected);
        }
    }

    #[test]
    fn when_below_zero_with_expression_then_returns_it_only_for_a_positive_constant() {
        let pi = NamedFloat::Math(MathConstant::Pi);
        let named = |sign| Expr::Named(NamedNumber::Float(sign, pi));
        let cases = [
            (named(Sign::Positive), Some("-math.Pi")),
            (named(Sign::Negative), None),
            (Expr::Float(Decimal::try_from("1.5").unwrap()), Some("-1.5")),
            (Expr::Bool(true), None),
        ];
        for (expr, expected) in cases {
            let below = expr.below_zero().map(|below| below.to_string());
            assert_eq!(below.as_deref(), expected, "{expr}");
        }
    }

    #[test]
    fn when_locals_with_format_for_debugging_then_returns_the_width_it_reads() {
        let width = Scope::default().introduce("a");
        let cases = [
            (None, vec![]),
            (Some(Width::Literal(5)), vec![]),
            (
                Some(Width::Argument(Expr::Local(width.clone()))),
                vec![&width],
            ),
        ];
        for (width, expected) in cases {
            let format = Expr::DebugFormat(Box::new(DebugFormat {
                layout: Layout::Line,
                has_sign: false,
                padding: width.map(|width| DebugPadding {
                    has_zeros: false,
                    width,
                    fill: ' ',
                    pad: None,
                }),
                precision: None,
            }));
            assert_eq!(format.locals(), expected);
        }
    }

    #[test]
    fn when_reads_behind_a_pointer_with_expressions_then_returns_whether_a_pointer_may_lead_to_it()
    {
        let read = || Box::new(Expr::Local(Scope::default().introduce("a")));
        let call = |callee| Expr::Call {
            callee,
            arguments: vec![*read()],
        };
        let conversion = |ty| call(Callee::Conversion(ty));
        let cases = [
            (Expr::Pointee(read()), true),
            (Expr::Unboxed(read()), true),
            (
                Expr::Index {
                    receiver: read(),
                    index: read(),
                },
                true,
            ),
            (
                Expr::Rest {
                    receiver: read(),
                    start: read(),
                },
                true,
            ),
            (call(Callee::LenOfMap), true),
            (call(Callee::Backward), true),
            (call(Callee::Contains), true),
            (call(Callee::IsSorted), true),
            (call(Callee::ConcatSlices), true),
            (call(Callee::ConcatChars), true),
            (call(Callee::Strings(StringsFunction::Join)), true),
            (*read(), false),
            (Expr::Not(Expr::Pointee(read()).into()), false),
            (Expr::Pointer(read()), false),
            (call(Callee::Len), false),
            (call(Callee::Strings(StringsFunction::TrimSpace)), false),
            (conversion(Type::String), false),
            (call(Callee::Item(ExportedName::from("F").into())), false),
            (
                Expr::Field {
                    receiver: read(),
                    field: Member::Exported(ExportedName::from("b")),
                },
                false,
            ),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.reads_behind_a_pointer(), expected, "{expr:?}");
        }
    }

    #[test]
    fn when_stays_same_with_reads_then_returns_false_for_what_may_change() {
        let mut scope = Scope::default();
        let [stays, changes] = ["a", "b"].map(|name| scope.introduce(name));
        let field = |receiver| Expr::Field {
            receiver: Box::new(receiver),
            field: Member::Exported(ExportedName::from("c")),
        };
        let cases = [
            (Expr::Bool(true), true),
            (Expr::Local(stays.clone()), true),
            (Expr::Local(changes.clone()), false),
            (field(Expr::Local(stays.clone())), true),
            (field(Expr::Local(changes.clone())), false),
            (
                field(Expr::Pointee(Box::new(Expr::Local(stays.clone())))),
                false,
            ),
        ];
        for (expr, expected) in cases {
            let found = expr.stays_same(&|name| *name == changes);
            assert_eq!(found, expected, "{expr}");
        }
    }

    #[test]
    fn when_has_effect_with_each_expression_then_returns_whether_a_function_call_is_inside() {
        let plain = || Expr::Local(Scope::default().introduce("a"));
        let call = || Expr::Call {
            callee: Callee::Helper {
                helper: HelperName::Neg,
                type_argument: None,
            },
            arguments: vec![plain()],
        };
        let binary = |left, right| Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: Box::new(left),
            right: Box::new(right),
        };
        let joined = |first, second| Expr::Joined {
            operator: Logical::And,
            first: Box::new(first),
            more: Box::new(AtLeastOne {
                first: second,
                more: vec![],
            }),
        };
        let divided = |dividend| Expr::Division {
            operator: Division::Quotient,
            dividend: Box::new(dividend),
            divisor: Divisor::new(Sign::Positive, 2).unwrap(),
        };
        let concatenated = |left, right| Expr::Concatenated {
            left: Box::new(left),
            right: Box::new(right),
        };
        let one = Expr::Integer {
            sign: Sign::Positive,
            magnitude: 1,
        };
        let length = |argument| Expr::Call {
            callee: Callee::Len,
            arguments: vec![argument],
        };
        let converted = |argument| Expr::Call {
            callee: Callee::Conversion(Type::Integer(Integer::Usize)),
            arguments: vec![argument],
        };
        let field = |receiver| Expr::Field {
            receiver: Box::new(receiver),
            field: Member::Exported(ExportedName::from("b")),
        };
        let unboxed = |inside| Expr::Unboxed(Box::new(inside));
        let boxed = |inside| Expr::Call {
            callee: Callee::NewBox,
            arguments: vec![inside],
        };
        let constructed = |arguments| Expr::Call {
            callee: Callee::Constructor {
                constructor: Constructor::Some,
                type_argument: None,
            },
            arguments,
        };
        let literal = |values: Vec<Expr>| {
            let names = ["a", "b"].map(ExportedName::from);
            Expr::Struct {
                item: ExportedName::from("s").into(),
                fields: names.into_iter().zip(values).collect(),
            }
        };
        let cases = [
            (Expr::Bool(true), false),
            (Expr::Constant(ExportedName::from("a")), false),
            (one, false),
            (plain(), false),
            (Expr::Not(Box::new(plain())), false),
            (joined(plain(), plain()), false),
            (joined(plain(), call()), true),
            (joined(call(), plain()), true),
            (Expr::Not(Box::new(call())), true),
            (binary(plain(), plain()), false),
            (binary(call(), plain()), true),
            (binary(plain(), call()), true),
            (divided(plain()), false),
            (divided(call()), true),
            (concatenated(plain(), plain()), false),
            (concatenated(call(), plain()), true),
            (concatenated(plain(), call()), true),
            (call(), true),
            (Expr::Text("a".to_string()), false),
            (length(plain()), false),
            (length(call()), true),
            (converted(plain()), false),
            (converted(call()), true),
            (literal(vec![]), false),
            (literal(vec![plain(), plain()]), false),
            (literal(vec![plain(), call()]), true),
            (field(plain()), false),
            (field(call()), true),
            (unboxed(plain()), false),
            (unboxed(call()), true),
            (boxed(plain()), false),
            (boxed(call()), true),
            (constructed(vec![]), false),
            (constructed(vec![call()]), true),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.has_effect(), expected, "{expr}");
        }
    }

    #[test]
    fn when_is_path_with_each_expression_then_returns_whether_reading_it_twice_is_plain() {
        let local = || Expr::Local(Scope::default().introduce("a"));
        let field = |receiver| Expr::Field {
            receiver: Box::new(receiver),
            field: Member::Value,
        };
        let one = Expr::Integer {
            sign: Sign::Positive,
            magnitude: 1,
        };
        let cases = [
            (one, true),
            (local(), true),
            (field(field(local())), true),
            (Expr::Unboxed(Box::new(local())), false),
            (field(Expr::Unboxed(Box::new(local()))), false),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.is_path(), expected, "{expr}");
        }
    }

    #[test]
    fn when_display_with_loops_then_returns_the_clause_of_each() {
        let mut scope = Scope::default();
        let [i, end, more] = ["i", "end", "more"].map(|name| scope.introduce(name));
        let half = || Expr::Division {
            operator: Division::Quotient,
            dividend: Box::new(Expr::Local(i.clone())),
            divisor: Divisor::new(Sign::Positive, 2).unwrap(),
        };
        let range = |variable| Clause::Range {
            variable,
            over: half(),
        };
        let counting = |counting, end, limit| Clause::Count {
            counting,
            counter: i.clone(),
            start: half(),
            end,
            limit,
        };
        let count = |end, limit| counting(Counting::Up, end, limit);
        let count_down = |end, limit| counting(Counting::Down, end, limit);
        let empty = Expr::Struct {
            item: ExportedName::from("s").into(),
            fields: vec![],
        };
        let equal = Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: Box::new(Expr::Local(i.clone())),
            right: Box::new(Expr::Local(i.clone())),
        };
        let in_place = || CountOperand::InPlace(Expr::Local(end.clone()));
        let saved = || CountOperand::Saved(end.clone(), half());
        let extreme = || CountLimit::IncludedExtreme { more: more.clone() };
        let steps = |end, step, limit| {
            Clause::Steps(Box::new(Steps {
                counter: i.clone(),
                start: half(),
                end,
                step,
                limit,
            }))
        };
        let cases = [
            (
                steps(in_place(), in_place(), StepLimit::Excluded),
                "for i := i / 2; i < end; i += end {",
            ),
            (
                steps(saved(), in_place(), StepLimit::ExcludedExtreme),
                "for i, end := i/2, i/2; i < end; i += min(end, end-i) {",
            ),
            (
                steps(in_place(), in_place(), StepLimit::Included),
                "for i := i / 2; i <= end; i += end {",
            ),
            (
                steps(
                    in_place(),
                    CountOperand::Saved(more.clone(), half()),
                    StepLimit::IncludedExtreme { more: more.clone() },
                ),
                "for i, more, more := i/2, i/2, true; more && i <= end; i, more = i+more, end-i >= more {",
            ),
            (Clause::Endless, "for {"),
            (Clause::While(half()), "for i / 2 {"),
            (range(None), "for range i / 2 {"),
            (range(Some(i.clone())), "for i := range i / 2 {"),
            (
                count(in_place(), CountLimit::Excluded),
                "for i := i / 2; i < end; i++ {",
            ),
            (
                count(in_place(), CountLimit::Included),
                "for i := i / 2; i <= end; i++ {",
            ),
            (
                count(CountOperand::InPlace(half()), CountLimit::Excluded),
                "for i := i / 2; i < i/2; i++ {",
            ),
            (
                count(CountOperand::InPlace(empty), CountLimit::Excluded),
                "for i := i / 2; i < (S{}); i++ {",
            ),
            (
                count(CountOperand::InPlace(equal), CountLimit::Excluded),
                "for i := i / 2; i < (i == i); i++ {",
            ),
            (
                count(saved(), CountLimit::Excluded),
                "for i, end := i/2, i/2; i < end; i++ {",
            ),
            (
                count(in_place(), extreme()),
                "for i, more := i/2, true; more && i <= end; i, more = i+1, i < end {",
            ),
            (
                count(saved(), extreme()),
                "for i, end, more := i/2, i/2, true; more && i <= end; i, more = i+1, i < end {",
            ),
            (
                count_down(in_place(), CountLimit::Excluded),
                "for i := i / 2; i > end; {\n\t\ti--",
            ),
            (
                count_down(saved(), CountLimit::Excluded),
                "for end, i := i/2, i/2; i > end; {\n\t\ti--",
            ),
            (
                count_down(in_place(), CountLimit::Included),
                "for i := i / 2; i >= end; i-- {",
            ),
            (
                count_down(in_place(), extreme()),
                "for i, more := i/2, true; more && i >= end; i, more = i-1, i > end {",
            ),
            (
                count_down(saved(), extreme()),
                "for end, i, more := i/2, i/2, true; more && i >= end; i, more = i-1, i > end {",
            ),
        ];
        for (clause, expected) in cases {
            let file = File {
                main: None,
                package: PackageName::Library("sample".parse().unwrap()),
                definitions: vec![],
                constants: Vec::new(),
                functions: vec![Function {
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    receiver: None,
                    parameters: vec![],
                    result: None,
                    body: vec![Statement::For {
                        label: None,
                        clause,
                        body: vec![],
                    }],
                }],
                packages: BTreeSet::new(),
            };
            let expected = format!("package sample\n\nfunc F() {{\n\t{expected}\n\t}}\n}}\n");
            assert_eq!(file.to_string(), expected);
        }
    }

    #[test]
    fn when_with_calls_for_checks_with_each_expression_then_returns_a_call_for_those_outside_calls()
    {
        let local = |name: &str| Expr::Local(Scope::default().introduce(name));
        let element = || Expr::Index {
            receiver: Box::new(local("a")),
            index: Box::new(local("b")),
        };
        let boxed = || Box::new(element());
        let rest = |receiver| Expr::Rest {
            receiver,
            start: Box::new(local("b")),
        };
        let called = |callee| Expr::Call {
            callee,
            arguments: vec![element()],
        };
        let field = |receiver| Expr::Field {
            receiver,
            field: Member::Exported(ExportedName::from("c")),
        };
        let cases = [
            (element(), "elementAt(a, b)"),
            (rest(Box::new(local("a"))), "sliceFrom(a, b)"),
            (rest(boxed()), "sliceFrom(a[b], b)"),
            (Expr::Not(Box::new(rest(boxed()))), "!sliceFrom(a[b], b)"),
            (local("a"), "a"),
            (Expr::Bool(true), "true"),
            (called(Callee::Len), "len(elementAt(a, b))"),
            (called(Callee::NewBox), "NewBox(elementAt(a, b))"),
            (called(Callee::CopyEntries), "maps.Copy(a[b])"),
            (called(Callee::Sort), "slices.Sort(a[b])"),
            (called(Callee::Compact), "slices.Compact(a[b])"),
            (
                called(Callee::Item(ExportedName::from("f").into())),
                "F(a[b])",
            ),
            (Expr::Not(boxed()), "!elementAt(a, b)"),
            (Expr::Complement(boxed()), "^elementAt(a, b)"),
            (Expr::Negative(boxed()), "-elementAt(a, b)"),
            (
                called(Callee::Math(MathFunction::Mod)),
                "math.Mod(elementAt(a, b))",
            ),
            (called(Callee::Compare), "cmp.Compare(elementAt(a, b))"),
            (
                called(Callee::Bits(BitsFunction::OnesCount, Integer::U8)),
                "bits.OnesCount8(elementAt(a, b))",
            ),
            (
                called(Callee::Extreme(Extreme::Min)),
                "min(elementAt(a, b))",
            ),
            (
                Expr::OfFloats {
                    operator: FloatOperator::Divide,
                    left: boxed(),
                    right: boxed(),
                },
                "elementAt(a, b) / elementAt(a, b)",
            ),
            (Expr::Position(boxed()), "elementAt(a, b) - 1"),
            (Expr::Unboxed(boxed()), "elementAt(a, b).Get()"),
            (Expr::Pointer(boxed()), "&a[b]"),
            (field(boxed()), "elementAt(a, b).C"),
            (
                Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: boxed(),
                    right: boxed(),
                },
                "elementAt(a, b) == elementAt(a, b)",
            ),
            (
                Expr::Bitwise {
                    operator: Bitwise::And,
                    left: boxed(),
                    right: boxed(),
                },
                "elementAt(a, b) & elementAt(a, b)",
            ),
            (
                Expr::Shifted {
                    direction: Direction::Right,
                    value: boxed(),
                    count: ShiftCount::new(Integer::U8, Sign::Positive, 2).unwrap(),
                },
                "elementAt(a, b) >> 2",
            ),
            (
                Expr::Joined {
                    operator: Logical::And,
                    first: boxed(),
                    more: Box::new(AtLeastOne {
                        first: element(),
                        more: vec![],
                    }),
                },
                "elementAt(a, b) && elementAt(a, b)",
            ),
            (
                Expr::Division {
                    operator: Division::Quotient,
                    dividend: boxed(),
                    divisor: Divisor::new(Sign::Positive, 2).unwrap(),
                },
                "elementAt(a, b) / 2",
            ),
            (
                Expr::Concatenated {
                    left: boxed(),
                    right: boxed(),
                },
                "elementAt(a, b) + elementAt(a, b)",
            ),
            (
                Expr::Struct {
                    item: ExportedName::from("s").into(),
                    fields: vec![(ExportedName::from("c"), element())],
                },
                "S{C: elementAt(a, b)}",
            ),
            (
                Expr::Literal {
                    ty: Type::Slice(Box::new(Type::Bool)),
                    values: vec![element()],
                },
                "[]bool{elementAt(a, b)}",
            ),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.with_calls_for_checks().to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_closure_then_returns_one_line_only_for_a_short_value() {
        let [value, more] = ["value", "more"].map(|name| Scope::default().introduce(name));
        let bool = Type::Bool;
        let returned = |value| Statement::Return(Some(value));
        let local = || Expr::Local(value.clone());
        let long = |count: usize| Expr::Text("a".repeat(count));
        let nested = Expr::Closure(Closure {
            parameters: vec![],
            result: None,
            body: vec![Statement::Return(None)],
        });
        let cases = [
            (vec![], None, vec![], "func() {\n}"),
            (
                vec![(value.clone(), bool.clone())],
                Some(bool.clone()),
                vec![returned(local())],
                "func(value bool) bool { return value }",
            ),
            (
                vec![(value.clone(), bool.clone()), (more, bool.clone())],
                None,
                vec![Statement::Discard(local())],
                "func(value bool, more bool) {\n\t_ = value\n}",
            ),
            (
                vec![],
                None,
                vec![Statement::Return(None)],
                "func() {\n\treturn\n}",
            ),
            (
                vec![],
                Some(bool.clone()),
                vec![Statement::Discard(local()), returned(local())],
                "func() bool {\n\t_ = value\n\treturn value\n}",
            ),
            (
                vec![],
                Some(bool.clone()),
                vec![returned(nested)],
                "func() bool {\n\treturn func() {\n\t\treturn\n\t}\n}",
            ),
            (
                vec![],
                Some(bool.clone()),
                vec![returned(long(59))],
                &format!("func() bool {{ return \"{}\" }}", "a".repeat(59)),
            ),
            (
                vec![],
                Some(bool),
                vec![returned(long(60))],
                &format!("func() bool {{\n\treturn \"{}\"\n}}", "a".repeat(60)),
            ),
        ];
        for (parameters, result, body, expected) in cases {
            let closure = Closure {
                parameters,
                result,
                body,
            };
            assert_eq!(Expr::Closure(closure).to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_type_of_a_closure_then_returns_its_types_without_names() {
        let closure = |parameters: &[Type], result: Option<Type>| Type::Closure {
            parameters: parameters.to_vec(),
            result: result.map(Box::new),
        };
        let (bool, text) = (Type::Bool, Type::String);
        let cases = [
            (closure(&[], None), "func()"),
            (closure(std::slice::from_ref(&bool), None), "func(bool)"),
            (
                closure(&[bool.clone(), text.clone()], Some(bool)),
                "func(bool, string) bool",
            ),
        ];
        for (ty, expected) in cases {
            assert_eq!(ty.to_string(), expected);
        }
    }

    #[test]
    fn when_target_with_each_expression_then_returns_it_only_for_places() {
        let local = || Expr::Local(Scope::default().introduce("a"));
        let pointee = || Expr::Pointee(Box::new(Expr::Local(Scope::default().introduce("a"))));
        let field = |receiver| Expr::Field {
            receiver: Box::new(receiver),
            field: Member::Value,
        };
        let cases = [
            (local(), true),
            (pointee(), true),
            (field(field(local())), true),
            (field(pointee()), true),
            (Expr::Pointee(Box::new(field(pointee()))), true),
            (Expr::Pointee(Box::new(Expr::Bool(true))), false),
            (Expr::Bool(true), false),
            (field(Expr::Unboxed(Box::new(local()))), false),
        ];
        for (place, is_target) in cases {
            let target = place.target().map(|target| Expr::from(&target));
            assert_eq!(target, is_target.then_some(place));
        }
    }

    #[test]
    fn when_address_with_each_place_then_returns_the_pointer_to_it() {
        let name = || Scope::default().introduce("a");
        let cases = [
            (Expr::Local(name()), "&a"),
            (Expr::Pointee(Box::new(Expr::Local(name()))), "a"),
            (
                Expr::Field {
                    receiver: Box::new(Expr::Pointee(Box::new(Expr::Local(name())))),
                    field: Member::Value,
                },
                "&a.value",
            ),
        ];
        for (place, expected) in cases {
            assert_eq!(place.address().to_string(), expected);
        }
    }

    #[test]
    fn when_of_function_with_each_length_then_returns_the_form_of_gofmt() {
        let of = |layers| (0..layers).fold(Type::Bool, |of, _| Type::Slice(Box::new(of)));
        let method = |layers, inside| Derivation::Defined {
            by: Box::new(Definer::Derived),
            of: of(layers),
            functions: vec![inside],
        };
        let by_hand = |by, functions| Derivation::Defined {
            by: Box::new(by),
            of: Type::Bool,
            functions,
        };
        let name = || ExportedName::from("f");
        let function = || {
            Definer::Function(Instance {
                name: name(),
                arguments: vec![Type::Bool],
            })
        };
        let plain = |helper| Derivation::Plain {
            helper,
            of: Some(Type::Bool),
        };
        let [itself, same] =
            [HelperName::Itself, HelperName::Same].map(|helper| move || plain(helper));
        let [eight, nine, fifteen, sixteen] =
            [8, 9, 15, 16].map(|layers| format!("{}bool", "[]".repeat(layers)));
        let cases = [
            (
                method(8, itself()),
                Derived::Clone,
                format!("func(a {eight}) {eight} {{ return a.clone(itself[bool]) }}"),
            ),
            (
                method(9, itself()),
                Derived::Clone,
                format!("func(a {nine}) {nine} {{\n\treturn a.clone(itself[bool])\n}}"),
            ),
            (
                method(15, same()),
                Derived::Equality,
                format!("func(a, b {fifteen}) bool {{ return a.equal(b, same[bool]) }}"),
            ),
            (
                method(16, same()),
                Derived::Equality,
                format!("func(a, b {sixteen}) bool {{\n\treturn a.equal(b, same[bool])\n}}"),
            ),
            (
                method(0, method(9, itself())),
                Derived::Clone,
                format!(
                    "func(a bool) bool {{\n\treturn a.clone(func(a {nine}) {nine} {{\n\t\t\
                     return a.clone(itself[bool])\n\t}})\n}}"
                ),
            ),
            (
                by_hand(Definer::Method(name()), vec![]),
                Derived::Clone,
                "bool.F".to_string(),
            ),
            (
                by_hand(function(), vec![]),
                Derived::Equality,
                "F[bool]".to_string(),
            ),
            (
                by_hand(Definer::Method(name()), vec![same()]),
                Derived::Equality,
                "func(a, b bool) bool { return a.F(b, same[bool]) }".to_string(),
            ),
            (
                by_hand(function(), vec![same(), same()]),
                Derived::Equality,
                "func(a, b bool) bool { return F[bool](a, b, same[bool], same[bool]) }".to_string(),
            ),
        ];
        for (derivation, derived, expected) in cases {
            assert_eq!(derivation.of_function(derived), expected);
        }
    }

    #[test]
    fn when_file_display_with_constants_then_returns_constants_before_variables() {
        let constant = |kept, name: &str, magnitude| Constant {
            kept,
            name: ExportedName::from(name),
            ty: Type::Integer(Integer::U8),
            value: Expr::Integer {
                sign: Sign::Positive,
                magnitude,
            },
        };
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let file = File {
            package: PackageName::Library(package.parse().unwrap()),
            definitions: vec![],
            constants: vec![
                constant(Kept::Constant, "A", 1),
                constant(Kept::Variable, "B", 2),
                constant(Kept::Constant, "C", 3),
            ],
            functions: vec![],
            main: None,
            packages: BTreeSet::new(),
        };
        let expected = format!(
            "package {package}\n\nconst A uint8 = 1\nconst C uint8 = 3\n\nvar B uint8 = 2\n"
        );
        assert_eq!(file.to_string(), expected);
    }
}
