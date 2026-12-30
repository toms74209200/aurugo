use std::collections::{BTreeSet, HashMap, HashSet};
use std::convert::Infallible;
use std::marker::PhantomData;
use std::rc::Rc;

use crate::at_least_one::AtLeastOne;
use crate::library::LastBy;
use crate::parsed::{ParseError, Parsed};
use crate::primitive::{Ability, Float, Integer, RangeKind};
use crate::program::{
    Constraint, Effect, ParameterId, ParsedId, TooManyParts, TraitId, Type, TypeId,
};
use crate::resolve::at_end::{AtEnd, AtEndOfAny};
use crate::resolve::from_end::{Follows, FromBothEnds, FromEnd, Order};
use crate::resolve::generics::{BoundedParameter, Of};
use crate::resolve::unending::Unending;
use crate::resolve::{NamedFunction, Parameter};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Inferred {
    Reference(Slot),
    MutableReference(Slot),
    Value(Value),
}

impl Inferred {
    pub(crate) const UNIT: Self = Inferred::Value(Value::Unit);
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Value {
    Bool,
    Integer(Integer),
    OpenInteger(Unknown),
    Float(Float),
    OpenFloat(Unknown<Float>),
    Char,
    ExitCode,
    ParseError(ParseError),
    IntErrorKind,
    Str,
    String,
    Defined(TypeId, Slots),
    Object(TraitId),
    Parameter(ParameterId),
    Box(Slot),
    Option(Slot),
    Result(Slot, Slot),
    Vec(Slot),
    Slice(Slot),
    HashMap(Slot, Slot),
    HashSet(Slot),
    Unit,
    Tuple(TupleSlots),
    Function(FunctionSlots),
    Iterator(Slot, Running),
    Range(RangeKind, Slot),
    Open(Slot),
}

impl Value {
    pub(crate) const USIZE: Self = Value::Integer(Integer::Usize);
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Unknown<N = Integer>(usize, PhantomData<N>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Slot(usize);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Slots {
    first: usize,
    count: usize,
}

impl Slots {
    fn at(self, ParameterId(index): ParameterId) -> Inferred {
        Inferred::Value(Value::Open(Slot(self.first + index)))
    }

    fn slots(self) -> impl Iterator<Item = Slot> {
        (self.first..self.first + self.count).map(Slot)
    }

    pub(crate) fn types(self) -> impl Iterator<Item = Inferred> {
        let slots = self.slots();
        slots.map(|slot| Inferred::Value(Value::Open(slot)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TupleSlots {
    first: Slot,
    more: Slots,
}

impl TupleSlots {
    fn slots(self) -> AtLeastOne<Slot> {
        AtLeastOne {
            first: self.first,
            more: self.more.slots().collect(),
        }
    }

    pub(crate) fn types(self) -> AtLeastOne<Inferred> {
        let slots = self.slots();
        slots.map(|slot| Inferred::Value(Value::Open(slot)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Identity {
    Itself(usize),
    Given(CallId, NamedFunction),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CallId(usize);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FunctionSlots {
    pub(crate) identity: Identity,
    pub(crate) parameters: Slots,
    pub(crate) result: Option<Slot>,
}

pub(crate) struct Changes {
    pub(crate) effect: Effect,
    pub(crate) captured: Vec<Inferred>,
}

impl Changes {
    const NOTHING: Self = Changes {
        effect: Effect::Nothing,
        captured: Vec::new(),
    };
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Running {
    identity: Identity,
    asking: AskingId,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct AskingId(usize);

enum Asked {
    SameAs(AskingId),
    Is(Box<Asking>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Way {
    Stepped,
    Borrowed,
    Reversed,
    Taken,
    Chained,
    Spaced,
    Ranged,
    Owned,
    ByIndex,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Ran {
    Nothing,
    Clone(Slot),
    Closure,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Fused {
    ByType,
    Never,
}

#[derive(Debug, Clone)]
pub(crate) struct Asking {
    pub(crate) way: Way,
    pub(crate) for_each: Ran,
    pub(crate) for_skipped: Ran,
    pub(crate) at_end: AtEndOfAny,
    pub(crate) from_end: FromEnd<Back>,
    pub(crate) fused: Fused,
    pub(crate) unending: Unending,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Size {
    Exact,
    Unknown,
}

#[derive(Debug, Clone)]
pub(crate) struct Back {
    pub(crate) size: Size,
    pub(crate) last_by: LastBy,
    pub(crate) follows: Follows,
    pub(crate) left_out: Ran,
    pub(crate) in_pairs: Ran,
}

impl Back {
    pub(crate) fn new(size: Size) -> Self {
        Back {
            size,
            last_by: LastBy::Asking,
            follows: Follows {
                at_end: AtEnd::UNHEARD.into(),
                from_both_ends: FromBothEnds::Alike,
            },
            left_out: Ran::Nothing,
            in_pairs: Ran::Nothing,
        }
    }

    pub(crate) fn with_unknown_size(self) -> Self {
        let size = Size::Unknown;
        Back { size, ..self }
    }

    pub(crate) fn following(self, step: impl FnOnce(Follows) -> Follows) -> Self {
        let follows = step(self.follows);
        Back { follows, ..self }
    }
}

impl FromEnd<Back> {
    pub(crate) fn counted(self) -> Self {
        match self {
            FromEnd::Asked(back) if back.size == Size::Exact => FromEnd::Asked(Back {
                last_by: LastBy::Counting,
                ..back
            }),
            FromEnd::Asked(_) | FromEnd::Never => FromEnd::Never,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AtBothEnds {
    at_end: AtEndOfAny,
    from_end: FromEnd<Follows>,
    unending: Unending,
}

impl AtBothEnds {
    fn or(&self, other: &Self) -> Self {
        let from_end = self.from_end.as_ref().and(other.from_end.as_ref());
        AtBothEnds {
            at_end: self.at_end.or(&other.at_end),
            from_end: from_end.map(|(follows, other)| follows.or(other)),
            unending: self.unending.or(&other.unending),
        }
    }
}

impl From<Way> for Asking {
    fn from(way: Way) -> Self {
        Asking {
            way,
            for_each: Ran::Nothing,
            for_skipped: Ran::Nothing,
            at_end: AtEnd::UNHEARD.into(),
            from_end: FromEnd::Asked(Back::new(match way {
                Way::Ranged | Way::Owned | Way::ByIndex => Size::Exact,
                Way::Stepped
                | Way::Borrowed
                | Way::Reversed
                | Way::Taken
                | Way::Chained
                | Way::Spaced => Size::Unknown,
            })),
            fused: Fused::ByType,
            unending: Unending::NOTHING,
        }
    }
}

impl Asking {
    fn at_both_ends(&self) -> AtBothEnds {
        AtBothEnds {
            at_end: self.at_end.clone(),
            from_end: self.from_end.as_ref().map(|back| back.follows.clone()),
            unending: self.unending.clone(),
        }
    }

    fn with(self, at_both_ends: AtBothEnds) -> Self {
        let AtBothEnds {
            at_end,
            from_end,
            unending,
        } = at_both_ends;
        let from_end = self.from_end.and(from_end);
        Asking {
            at_end,
            from_end: from_end.map(|(back, follows)| Back { follows, ..back }),
            unending,
            ..self
        }
    }

    pub(crate) fn asked_before(self, order: Order) -> Self {
        let FromEnd::Asked(back) = self.from_end else {
            return self;
        };
        let from_both_ends = back.follows.from_both_ends;
        let asked_before = |at_end: AtEnd| at_end.asked_before(from_both_ends);
        match order {
            Order::FromStart => Asking {
                from_end: FromEnd::Asked(back.following(|follows| follows.each(asked_before))),
                ..self
            },
            Order::FromEnd => Asking {
                at_end: self.at_end.each(asked_before),
                from_end: FromEnd::Asked(back),
                ..self
            },
        }
    }

    pub(crate) fn is_heard_after_end(&self) -> bool {
        let from_end = match &self.from_end {
            FromEnd::Never => false,
            FromEnd::Asked(back) => back.follows.at_end.any(AtEnd::is_heard_after_end),
        };
        from_end || self.at_end.any(AtEnd::is_heard_after_end)
    }

    pub(crate) fn unequal_when_empty(self) -> Self {
        let Asking {
            at_end, from_end, ..
        } = self;
        let from_end =
            from_end.map(|back| back.following(|follows| follows.unequal_when_empty(&at_end)));
        Asking {
            at_end,
            from_end,
            ..self
        }
    }

    pub(crate) fn reversed(&self, back: &Back) -> Self {
        Asking {
            way: self.way.min(Way::Reversed),
            for_each: self.for_each,
            for_skipped: match self.way {
                Way::ByIndex => Ran::Nothing,
                Way::Stepped
                | Way::Borrowed
                | Way::Reversed
                | Way::Taken
                | Way::Chained
                | Way::Spaced
                | Way::Ranged
                | Way::Owned => back.left_out,
            },
            at_end: back.follows.at_end.clone(),
            from_end: FromEnd::Asked(Back {
                follows: Follows {
                    at_end: self.at_end.clone(),
                    from_both_ends: back.follows.from_both_ends,
                },
                left_out: self.for_skipped,
                ..back.clone()
            }),
            fused: self.fused,
            unending: self.unending.clone(),
        }
    }

    pub(crate) fn each_end(self, step: impl Fn(AtEnd) -> AtEnd) -> Self {
        Asking {
            at_end: self.at_end.each(&step),
            from_end: (self.from_end).map(|back| back.following(|follows| follows.each(step))),
            ..self
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Within {
    Function,
    Instance(Slots),
    Call(Slots, CallId),
}

impl Within {
    pub(crate) fn argument(self, id: ParameterId) -> Inferred {
        match self {
            Within::Function => Inferred::Value(Value::Parameter(id)),
            Within::Instance(arguments) | Within::Call(arguments, _) => arguments.at(id),
        }
    }
}

#[derive(Default)]
pub(crate) struct Unknowns<'a> {
    integers: Vec<Finding<Integer>>,
    floats: Vec<Finding<Float>>,
    slots: Vec<Argument<'a>>,
    identities: usize,
    same_identities: HashMap<Identity, Identity>,
    changes: HashMap<Identity, Changes>,
    calls: usize,
    functions_if_any: HashMap<Slot, FunctionSlots>,
    askings: Vec<Asked>,
    foreseen: Vec<AtBothEnds>,
    without_type: Vec<Slot>,
    foreseen_lending: Vec<Option<Lending>>,
    reads: Vec<(AskingId, AtBothEnds)>,
    pub(crate) demands: Vec<Demand>,
    pub(crate) mentions: Vec<Mention>,
    pub(crate) ranges: Vec<RangeEnds>,
    parses: Vec<Parse>,
    parses_into_unknown: Vec<ParsedId>,
}

struct Parse {
    line: usize,
    into: Slot,
    error: Slot,
}

pub(crate) struct RangeEnds {
    pub(crate) line: usize,
    pub(crate) kind: RangeKind,
    pub(crate) ty: Inferred,
}

pub(crate) struct Mention {
    pub(crate) line: usize,
    pub(crate) of: Of,
    pub(crate) type_arguments: Slots,
}

pub(crate) struct Demand {
    pub(crate) line: usize,
    pub(crate) ty: Inferred,
    pub(crate) constraint: Constraint,
}

#[derive(Clone, Copy)]
enum Finding<N> {
    Open,
    SameAs(Unknown<N>),
    Is(N),
}

fn unknown<N>(findings: &mut Vec<Finding<N>>, suffix: Option<N>) -> Unknown<N> {
    findings.push(suffix.map_or(Finding::Open, Finding::Is));
    Unknown(findings.len() - 1, PhantomData)
}

fn finding<N: Copy>(findings: &[Finding<N>], unknown: Unknown<N>) -> Result<N, Unknown<N>> {
    match findings[unknown.0] {
        Finding::Open => Err(unknown),
        Finding::SameAs(other) => finding(findings, other),
        Finding::Is(number) => Ok(number),
    }
}

fn solved<N: Copy>(findings: &[Finding<N>], fallback: N) -> Vec<N> {
    let start = Vec::with_capacity(findings.len());
    findings.iter().fold(start, |mut solved, finding| {
        solved.push(match finding {
            Finding::Open => fallback,
            Finding::SameAs(older) => solved[older.0],
            Finding::Is(number) => *number,
        });
        solved
    })
}

fn parsed(into: &Type) -> Option<Parsed> {
    match into {
        Type::Integer(integer) => Some(Parsed::Integer(*integer)),
        Type::Float(float) => Some(Parsed::Float(*float)),
        Type::Bool => Some(Parsed::Bool),
        _ => None,
    }
}

struct Argument<'a> {
    origin: Origin<'a>,
    ty: Option<Inferred>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Origin<'a> {
    pub(crate) line: usize,
    pub(crate) of: SlotOf<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum SlotOf<'a> {
    Let,
    Omitted,
    Reference,
    MutableReference,
    Closure,
    Call,
    Iterator,
    For,
    Map,
    FlatMap,
    Enumerate,
    Zip,
    Found,
    BuiltIn(&'static str),
    Parameter(&'a str),
}

#[derive(Clone, Copy, PartialEq)]
enum Kept {
    Closure,
    Iterator,
    Lent,
    Shown,
}

impl Kept {
    fn of(ty: &Type) -> Option<Self> {
        match ty {
            Type::Function { .. } => Some(Kept::Closure),
            Type::Iterator(..) => Some(Kept::Iterator),
            Type::Reference(to) => match Kept::of(to) {
                Some(Kept::Lent | Kept::Shown) => Some(Kept::Shown),
                Some(Kept::Closure | Kept::Iterator) | None => None,
            },
            ty => ty.lends_to_change().then_some(Kept::Lent),
        }
    }
}

impl<'a> SlotOf<'a> {
    pub(crate) fn name(self) -> &'a str {
        match self {
            SlotOf::Let => "let",
            SlotOf::Omitted => "_",
            SlotOf::Reference => "&",
            SlotOf::MutableReference => "&mut",
            SlotOf::Closure => "|..|",
            SlotOf::Call => "call",
            SlotOf::Iterator => "Iterator",
            SlotOf::For => "for",
            SlotOf::Map => "map",
            SlotOf::FlatMap => "flat_map",
            SlotOf::Enumerate => "enumerate",
            SlotOf::Zip => "zip",
            SlotOf::Found => "Option",
            SlotOf::BuiltIn(name) | SlotOf::Parameter(name) => name,
        }
    }

    fn keeps(self, kept: Kept) -> bool {
        let all: &[Kept] = match self {
            SlotOf::Let | SlotOf::Omitted => {
                &[Kept::Closure, Kept::Iterator, Kept::Lent, Kept::Shown]
            }
            SlotOf::Reference => &[Kept::Closure],
            SlotOf::MutableReference | SlotOf::FlatMap => &[Kept::Iterator],
            SlotOf::Closure | SlotOf::Iterator | SlotOf::Map => {
                &[Kept::Iterator, Kept::Lent, Kept::Shown]
            }
            SlotOf::Call | SlotOf::For => &[Kept::Lent, Kept::Shown],
            SlotOf::Enumerate | SlotOf::Zip | SlotOf::Found => &[Kept::Lent],
            SlotOf::BuiltIn(_) | SlotOf::Parameter(_) => &[],
        };
        all.contains(&kept)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Lending {
    Itself,
    Shown(Box<Lending>),
    Parts(Box<AtLeastOne<Option<Lending>>>),
}

impl Lending {
    fn by(ty: &Type) -> Option<Self> {
        match ty {
            Type::MutableReference(_) => Some(Lending::Itself),
            Type::Reference(to) => Lending::by(to).map(|to| Lending::Shown(Box::new(to))),
            Type::Tuple(parts) if ty.lends_to_change() => {
                let parts = parts.borrowed();
                Some(Lending::Parts(Box::new(
                    parts.map(|part| Lending::by(part)),
                )))
            }
            _ => None,
        }
    }
}

pub(crate) struct Steps {
    pub(crate) layers: Vec<Inferred>,
    pub(crate) value: Value,
}

impl Steps {
    pub(crate) fn every(&self) -> Vec<Inferred> {
        let layers = self.layers.iter().copied();
        let value = std::iter::once(Inferred::Value(self.value));
        layers.chain(value).collect()
    }

    pub(crate) fn boxes(&self) -> usize {
        let layers = self.layers.iter();
        let boxes = layers.filter(|layer| matches!(layer, Inferred::Value(_)));
        boxes.count()
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct Mismatch;

#[derive(Debug, PartialEq)]
pub(crate) enum Unsolved<'a> {
    Argument(Origin<'a>),
    Size(Origin<'a>),
    Closure(Origin<'a>),
    Iterator(Origin<'a>),
    MutableReference(Origin<'a>),
    Parsed { line: usize, into: Rc<Type> },
}

#[derive(Debug, PartialEq)]
pub(crate) struct Solution {
    pub(crate) parsed: Vec<Parsed>,
    known: Known,
    slots: Vec<Rc<Type>>,
}

#[derive(Debug, PartialEq)]
struct Known {
    integers: Vec<Integer>,
    floats: Vec<Float>,
    effects: HashMap<Identity, Effect>,
    itself: Option<(ParameterId, Type)>,
}

impl<'a> Unknowns<'a> {
    pub(crate) fn foreseeing(
        foreseen: Vec<AtBothEnds>,
        foreseen_lending: Vec<Option<Lending>>,
    ) -> Self {
        Unknowns {
            foreseen,
            foreseen_lending,
            ..Self::default()
        }
    }

    pub(crate) fn integer(&mut self, suffix: Option<Integer>) -> Unknown {
        unknown(&mut self.integers, suffix)
    }

    pub(crate) fn float(&mut self, suffix: Option<Float>) -> Value {
        Value::OpenFloat(unknown(&mut self.floats, suffix))
    }

    pub(crate) fn slot(&mut self, origin: Origin<'a>, ty: Option<Inferred>) -> Slot {
        let is_left_out = ty.is_none() && origin.of.keeps(Kept::Lent);
        let ty = match is_left_out {
            true => {
                let foreseen = self.foreseen_lending.get(self.without_type.len());
                let foreseen = foreseen.cloned().flatten();
                foreseen.map(|lending| self.lending(origin, lending))
            }
            false => ty,
        };
        self.slots.push(Argument { origin, ty });
        let slot = Slot(self.slots.len() - 1);
        if is_left_out {
            self.without_type.push(slot);
        }
        slot
    }

    fn lending(&mut self, origin: Origin<'a>, lending: Lending) -> Inferred {
        match lending {
            Lending::Itself => {
                let of = SlotOf::MutableReference;
                let line = origin.line;
                Inferred::MutableReference(self.slot(Origin { line, of }, None))
            }
            Lending::Shown(to) => {
                let to = self.lending(origin, *to);
                Inferred::Reference(self.slot(origin, Some(to)))
            }
            Lending::Parts(parts) => {
                let parts = parts.map(|part| part.map(|part| self.lending(origin, part)));
                Inferred::Value(Value::Tuple(self.parts(origin, parts)))
            }
        }
    }

    pub(crate) fn lending_known_later(&self) -> Option<Vec<Option<Lending>>> {
        let known = self.known(None);
        let closed = &mut HashMap::new();
        let lending = self.without_type.iter().map(|slot| {
            let ty = self.closed(&known, closed, *slot, Type::MOST_PARTS);
            ty.ok().and_then(|ty| Lending::by(&ty))
        });
        let lending: Vec<Option<Lending>> = lending.collect();
        let foreseen = self.foreseen_lending.iter();
        let foreseen = foreseen.map(Option::as_ref).chain(std::iter::repeat(None));
        let mut both = lending.iter().map(Option::as_ref).zip(foreseen);
        let is_foreseen = both.all(|(lending, foreseen)| lending == foreseen);
        (!is_foreseen).then_some(lending)
    }

    pub(crate) fn open(&mut self, line: usize) -> Inferred {
        let origin = Origin {
            line,
            of: SlotOf::Let,
        };
        Inferred::Value(Value::Open(self.slot(origin, None)))
    }

    pub(crate) fn open_or_function(&mut self, line: usize, function: FunctionSlots) -> Inferred {
        let origin = Origin {
            line,
            of: SlotOf::Let,
        };
        let slot = self.slot(origin, None);
        self.functions_if_any.insert(slot, function);
        Inferred::Value(Value::Open(slot))
    }

    pub(crate) fn expected_function(&self, expected: Option<Inferred>) -> Option<FunctionSlots> {
        match self.found(expected?) {
            Inferred::Value(Value::Function(slots)) => Some(slots),
            Inferred::Value(Value::Open(slot)) => self.functions_if_any.get(&slot).copied(),
            _ => None,
        }
    }

    pub(crate) fn reference(&mut self, line: usize, to: Inferred) -> Inferred {
        let origin = Origin {
            line,
            of: SlotOf::Reference,
        };
        Inferred::Reference(self.slot(origin, Some(to)))
    }

    pub(crate) fn range(&mut self, line: usize, kind: RangeKind, ty: Inferred) -> Inferred {
        self.ranges.push(RangeEnds { line, kind, ty });
        let of = SlotOf::BuiltIn(kind.name());
        Inferred::Value(Value::Range(kind, self.slot(Origin { line, of }, Some(ty))))
    }

    pub(crate) fn mutable_reference(&mut self, line: usize, to: Inferred) -> Slot {
        let origin = Origin {
            line,
            of: SlotOf::MutableReference,
        };
        self.slot(origin, Some(to))
    }

    pub(crate) fn option(&mut self, origin: Origin<'a>, expected: Option<Inferred>) -> Slot {
        match expected.map(|ty| self.found(ty)) {
            Some(Inferred::Value(Value::Option(inside))) => inside,
            _ => self.slot(origin, None),
        }
    }

    pub(crate) fn vec(&mut self, line: usize, expected: Option<Inferred>) -> Slot {
        match expected.map(|ty| self.found(ty)) {
            Some(Inferred::Value(Value::Vec(element))) => element,
            _ => self.slot(
                Origin {
                    line,
                    of: SlotOf::BuiltIn("Vec"),
                },
                None,
            ),
        }
    }

    pub(crate) fn hash_map(&mut self, line: usize, expected: Option<Inferred>) -> (Slot, Slot) {
        if let Some(Inferred::Value(Value::HashMap(key, value))) = expected.map(|ty| self.found(ty))
        {
            return (key, value);
        }
        let of = SlotOf::BuiltIn("HashMap");
        let [key, value] = [None, None].map(|ty| self.slot(Origin { line, of }, ty));
        self.key(line, key);
        (key, value)
    }

    pub(crate) fn hash_set(&mut self, line: usize, expected: Option<Inferred>) -> Slot {
        if let Some(Inferred::Value(Value::HashSet(member))) = expected.map(|ty| self.found(ty)) {
            return member;
        }
        let of = SlotOf::BuiltIn("HashSet");
        let member = self.slot(Origin { line, of }, None);
        self.key(line, member);
        member
    }

    fn key(&mut self, line: usize, key: Slot) {
        self.demands.push(Demand {
            line,
            ty: Inferred::Value(Value::Open(key)),
            constraint: Constraint {
                ability: Ability::Comparable,
                traits: BTreeSet::new(),
            },
        });
    }

    pub(crate) fn instance(
        &mut self,
        line: usize,
        instantiated: Of,
        parameters: &'a [BoundedParameter],
    ) -> Slots {
        let arguments = parameters.iter().map(|parameter| Argument {
            origin: Origin {
                line,
                of: SlotOf::Parameter(parameter.name.written()),
            },
            ty: None,
        });
        self.arguments(line, instantiated, arguments.collect())
    }

    pub(crate) fn tuple(&mut self, line: usize, parts: AtLeastOne<Option<Inferred>>) -> TupleSlots {
        self.parts(
            Origin {
                line,
                of: SlotOf::BuiltIn("(..)"),
            },
            parts,
        )
    }

    pub(crate) fn pair(&mut self, origin: Origin<'a>, [first, second]: [Inferred; 2]) -> Inferred {
        let parts = AtLeastOne {
            first: Some(first),
            more: vec![Some(second)],
        };
        Inferred::Value(Value::Tuple(self.parts(origin, parts)))
    }

    fn parts(&mut self, origin: Origin<'a>, parts: AtLeastOne<Option<Inferred>>) -> TupleSlots {
        let Slots { first, count } = self.added(parts.map(|ty| Argument { origin, ty }));
        TupleSlots {
            first: Slot(first),
            more: Slots {
                first: first + 1,
                count: count - 1,
            },
        }
    }

    pub(crate) fn function(
        &mut self,
        line: usize,
        parameters: Vec<Inferred>,
        result: Option<Inferred>,
    ) -> FunctionSlots {
        let origin = Origin {
            line,
            of: SlotOf::Closure,
        };
        let parameters = parameters.into_iter();
        let parameters = parameters.map(|ty| Argument {
            origin,
            ty: Some(ty),
        });
        let parameters: Vec<_> = parameters.collect();
        FunctionSlots {
            identity: self.identity(Changes::NOTHING),
            parameters: self.added(parameters),
            result: result.map(|ty| self.slot(origin, Some(ty))),
        }
    }

    fn identity(&mut self, changes: Changes) -> Identity {
        self.identities += 1;
        let identity = Identity::Itself(self.identities);
        self.changes.insert(identity, changes);
        identity
    }

    pub(crate) fn iterator(
        &mut self,
        line: usize,
        item: Inferred,
        made_of: &[Inferred],
        asking: Asking,
    ) -> Inferred {
        let of = SlotOf::Iterator;
        let item = self.slot(Origin { line, of }, Some(item));
        let changes = Changes {
            effect: Effect::Nothing,
            captured: made_of.to_vec(),
        };
        let running = Running {
            identity: self.identity(changes),
            asking: self.asked(asking),
        };
        Inferred::Value(Value::Iterator(item, running))
    }

    pub(crate) fn iterator_behind(
        &mut self,
        line: usize,
        item: Inferred,
        asking: Asking,
    ) -> Inferred {
        let of = SlotOf::Iterator;
        let item = self.slot(Origin { line, of }, Some(item));
        let changes = Changes {
            effect: Effect::Behind,
            captured: Vec::new(),
        };
        let running = Running {
            identity: self.identity(changes),
            asking: self.asked(asking),
        };
        Inferred::Value(Value::Iterator(item, running))
    }

    fn asked(&mut self, asking: Asking) -> AskingId {
        self.askings.push(Asked::Is(Box::new(asking)));
        AskingId(self.askings.len() - 1)
    }

    fn last_asking(&self, id: AskingId) -> (AskingId, &Asking) {
        match &self.askings[id.0] {
            Asked::SameAs(other) => self.last_asking(*other),
            Asked::Is(asking) => (id, asking),
        }
    }

    pub(crate) fn asking(&self, running: Running) -> Asking {
        self.last_asking(running.asking).1.clone()
    }

    pub(crate) fn asking_each_time(&mut self, running: Running) -> Asking {
        let (id, asking) = self.last_asking(running.asking);
        let at_both_ends = match self.foreseen.get(id.0) {
            Some(foreseen) => asking.at_both_ends().or(foreseen),
            None => asking.at_both_ends(),
        };
        let asking = asking.clone().with(at_both_ends.clone());
        self.reads.push((id, at_both_ends));
        asking
    }

    pub(crate) fn ask(&mut self, running: Running, order: Order) {
        let (id, asking) = self.last_asking(running.asking);
        let asking = asking.clone().each_end(AtEnd::asked).asked_before(order);
        self.askings[id.0] = Asked::Is(Box::new(asking));
    }

    fn join(&mut self, first: Running, second: Running) -> Result<(), Mismatch> {
        self.same_identity(first.identity, second.identity);
        let [(first, asking), (second, other)] =
            [first, second].map(|running| self.last_asking(running.asking));
        if first == second {
            return Ok(());
        }
        let of_type = |asking: &Asking| {
            let from_end = asking.from_end.as_ref();
            let from_end = from_end.map(|back| (back.size, back.last_by));
            (asking.way, from_end, asking.fused)
        };
        if of_type(asking) != of_type(other) {
            return Err(Mismatch);
        }
        let ran = [
            (asking.for_each, other.for_each),
            (asking.for_skipped, other.for_skipped),
        ];
        let from_end = asking.from_end.as_ref().and(other.from_end.as_ref());
        let ran_from_end = match from_end {
            FromEnd::Never => vec![],
            FromEnd::Asked((back, other)) => vec![
                (back.left_out, other.left_out),
                (back.in_pairs, other.in_pairs),
            ],
        };
        let at_both_ends = asking.at_both_ends().or(&other.at_both_ends());
        let asking = asking.clone().with(at_both_ends);
        self.askings[second.0] = Asked::SameAs(first);
        self.askings[first.0] = Asked::Is(Box::new(asking));
        ran.into_iter()
            .chain(ran_from_end)
            .try_for_each(|ran| match ran {
                (Ran::Nothing, Ran::Nothing) | (Ran::Closure, Ran::Closure) => Ok(()),
                (Ran::Clone(cloned), Ran::Clone(other)) => self.link(cloned, other),
                (Ran::Nothing, Ran::Clone(_) | Ran::Closure)
                | (Ran::Clone(_), Ran::Nothing | Ran::Closure)
                | (Ran::Closure, Ran::Nothing | Ran::Clone(_)) => Err(Mismatch),
            })
    }

    pub(crate) fn joined_after_reads(&self) -> Option<Vec<AtBothEnds>> {
        let at_both_ends = |id| self.last_asking(id).1.at_both_ends();
        let mut reads = self.reads.iter();
        let is_joined = reads.any(|(id, read)| read.or(&at_both_ends(*id)) != *read);
        is_joined.then(|| {
            let ids = (0..self.askings.len()).map(AskingId);
            ids.map(at_both_ends).collect()
        })
    }

    pub(crate) fn changes(&mut self, of: Identity, changes: Changes) {
        let of = self.last_identity(of);
        let known = self.changes.entry(of).or_insert(Changes::NOTHING);
        known.effect = known.effect.max(changes.effect);
        known.captured.extend(changes.captured);
    }

    pub(crate) fn captured_by(&self, identity: Identity) -> &[Inferred] {
        &self.changes[&self.last_identity(identity)].captured
    }

    pub(crate) fn effect(&self, of: Identity) -> Effect {
        let (effect, _) = self.effect_beside((Effect::Nothing, HashSet::new()), of);
        effect
    }

    fn effect_beside(
        &self,
        (known, mut seen): (Effect, HashSet<Identity>),
        of: Identity,
    ) -> (Effect, HashSet<Identity>) {
        let of = self.last_identity(of);
        if !seen.insert(of) {
            return (known, seen);
        }
        let Changes { effect, captured } = &self.changes[&of];
        let captured = captured.iter();
        let captured = captured.filter_map(|ty| match self.behind(*ty).1 {
            Value::Function(slots) => Some(slots.identity),
            Value::Iterator(_, running) => Some(running.identity),
            _ => None,
        });
        captured.fold((known.max(*effect), seen), |known, of| {
            self.effect_beside(known, of)
        })
    }

    pub(crate) fn call(&mut self) -> CallId {
        self.calls += 1;
        CallId(self.calls)
    }

    pub(crate) fn last_identity(&self, identity: Identity) -> Identity {
        let next = self.same_identities.get(&identity);
        next.map_or(identity, |next| self.last_identity(*next))
    }

    pub(crate) fn functions_run_by(&self, ty: Inferred) -> Vec<Identity> {
        let (itself, others) = match self.found(ty) {
            Inferred::Value(Value::Function(slots)) => {
                let itself = self.last_identity(slots.identity);
                (Some(itself), slots.parameters.types().collect())
            }
            Inferred::Value(Value::Iterator(_, running)) => {
                (None, self.captured_by(running.identity).to_vec())
            }
            ty => (None, self.inside(ty)),
        };
        let others = others.into_iter();
        let others = others.flat_map(|ty| self.functions_run_by(ty));
        itself.into_iter().chain(others).collect()
    }

    fn added(&mut self, arguments: impl IntoIterator<Item = Argument<'a>>) -> Slots {
        let first = self.slots.len();
        self.slots.extend(arguments);
        let count = self.slots.len() - first;
        Slots { first, count }
    }

    fn arguments(&mut self, line: usize, of: Of, arguments: Vec<Argument<'a>>) -> Slots {
        let type_arguments = self.added(arguments);
        if type_arguments.count > 0 {
            self.mentions.push(Mention {
                line,
                of,
                type_arguments,
            });
        }
        type_arguments
    }

    pub(crate) fn result(
        &mut self,
        origin: Origin<'a>,
        expected: Option<Inferred>,
    ) -> (Slot, Slot) {
        match expected.map(|ty| self.found(ty)) {
            Some(Inferred::Value(Value::Result(value, error))) => (value, error),
            _ => (self.slot(origin, None), self.slot(origin, None)),
        }
    }

    pub(crate) fn declared<P: Parameter>(
        &mut self,
        line: usize,
        ty: &Type<P>,
        within: Within,
    ) -> Inferred {
        match ty {
            Type::Bool => Inferred::Value(Value::Bool),
            Type::Integer(integer) => Inferred::Value(Value::Integer(*integer)),
            Type::Float(float) => Inferred::Value(Value::Float(*float)),
            Type::Char => Inferred::Value(Value::Char),
            Type::ExitCode => Inferred::Value(Value::ExitCode),
            Type::ParseError(error) => Inferred::Value(Value::ParseError(*error)),
            Type::IntErrorKind => Inferred::Value(Value::IntErrorKind),
            Type::Str => Inferred::Value(Value::Str),
            Type::String => Inferred::Value(Value::String),
            Type::Defined(id, arguments) => {
                let arguments = arguments.iter().map(|ty| self.declared(line, ty, within));
                let arguments = arguments.map(|ty| Argument {
                    origin: Origin {
                        line,
                        of: SlotOf::BuiltIn("<_>"),
                    },
                    ty: Some(ty),
                });
                let arguments = arguments.collect();
                let arguments = self.arguments(line, Of::Type(*id), arguments);
                Inferred::Value(Value::Defined(*id, arguments))
            }
            Type::Object(id) => Inferred::Value(Value::Object(*id)),
            Type::Parameter(parameter) => parameter.declared(self, line, within),
            Type::Reference(to) => {
                let to = self.declared(line, to, within);
                self.reference(line, to)
            }
            Type::MutableReference(to) => {
                let to = self.declared(line, to, within);
                Inferred::MutableReference(self.mutable_reference(line, to))
            }
            Type::Box(inside) => {
                let inside = self.declared(line, inside, within);
                let origin = Origin {
                    line,
                    of: SlotOf::BuiltIn("Box"),
                };
                Inferred::Value(Value::Box(self.slot(origin, Some(inside))))
            }
            Type::Option(inside) => {
                let of = SlotOf::BuiltIn("Option");
                let origin = Origin { line, of };
                let inside = self.declared(line, inside, within);
                Inferred::Value(Value::Option(self.slot(origin, Some(inside))))
            }
            Type::Result(value, error) => {
                let of = SlotOf::BuiltIn("Result");
                let origin = Origin { line, of };
                let [value, error] = [value, error].map(|ty| {
                    let ty = self.declared(line, ty, within);
                    self.slot(origin, Some(ty))
                });
                Inferred::Value(Value::Result(value, error))
            }
            Type::Vec(element) => {
                let element = self.declared(line, element, within);
                let origin = Origin {
                    line,
                    of: SlotOf::BuiltIn("Vec"),
                };
                Inferred::Value(Value::Vec(self.slot(origin, Some(element))))
            }
            Type::Slice(element) => {
                let element = self.declared(line, element, within);
                let origin = Origin {
                    line,
                    of: SlotOf::BuiltIn("[_]"),
                };
                Inferred::Value(Value::Slice(self.slot(origin, Some(element))))
            }
            Type::HashMap(key, value) => {
                let of = SlotOf::BuiltIn("HashMap");
                let types = [key, value].map(|ty| Some(self.declared(line, ty, within)));
                let [key, value] = types.map(|ty| self.slot(Origin { line, of }, ty));
                self.key(line, key);
                Inferred::Value(Value::HashMap(key, value))
            }
            Type::HashSet(member) => {
                let of = SlotOf::BuiltIn("HashSet");
                let member = self.declared(line, member, within);
                let member = self.slot(Origin { line, of }, Some(member));
                self.key(line, member);
                Inferred::Value(Value::HashSet(member))
            }
            Type::Unit => Inferred::UNIT,
            Type::Tuple(parts) => {
                let parts = parts.borrowed();
                let parts = parts.map(|part| Some(self.declared(line, part, within)));
                Inferred::Value(Value::Tuple(self.tuple(line, parts)))
            }
            Type::Function {
                parameters,
                result,
                effect,
            } => {
                let parameters = parameters.iter();
                let parameters = parameters.map(|ty| self.declared(line, ty, within));
                let parameters = parameters.collect();
                let result = result.as_ref();
                let result = result.map(|ty| self.declared(line, ty, within));
                let slots = self.function(line, parameters, result);
                let (effect, captured) = (*effect, Vec::new());
                self.changes(slots.identity, Changes { effect, captured });
                Inferred::Value(Value::Function(slots))
            }
            Type::Iterator(item, effect) => {
                let item = self.declared(line, item, within);
                let of = SlotOf::Iterator;
                let item = self.slot(Origin { line, of }, Some(item));
                let asking = Asking {
                    from_end: FromEnd::Never,
                    ..Way::Stepped.into()
                };
                let (effect, captured) = (*effect, Vec::new());
                let running = Running {
                    identity: self.identity(Changes { effect, captured }),
                    asking: self.asked(asking),
                };
                Inferred::Value(Value::Iterator(item, running))
            }
            Type::Range(kind, end) => {
                let end = self.declared(line, end, within);
                self.range(line, *kind, end)
            }
        }
    }

    pub(super) fn named_function(
        &mut self,
        line: usize,
        (named, function): (NamedFunction, &Type),
        within: Within,
    ) -> Inferred {
        let declared = self.declared(line, function, within);
        if let (Within::Call(_, call), Inferred::Value(Value::Function(slots))) = (within, declared)
        {
            self.same_identity(slots.identity, Identity::Given(call, named));
        }
        declared
    }

    pub(crate) fn found(&self, ty: Inferred) -> Inferred {
        match ty {
            Inferred::Value(Value::Open(slot)) => {
                let argument = self.slots[slot.0].ty;
                argument.map_or(ty, |found| self.found(found))
            }
            Inferred::Value(Value::OpenInteger(unknown)) => {
                let found = finding(&self.integers, unknown);
                Inferred::Value(found.map_or_else(Value::OpenInteger, Value::Integer))
            }
            Inferred::Value(Value::OpenFloat(unknown)) => {
                let found = finding(&self.floats, unknown);
                Inferred::Value(found.map_or_else(Value::OpenFloat, Value::Float))
            }
            ty => ty,
        }
    }

    pub(crate) fn behind(&self, ty: Inferred) -> (usize, Value) {
        match self.found(ty) {
            Inferred::Reference(to) | Inferred::MutableReference(to) => {
                let (references, value) = self.behind(Inferred::Value(Value::Open(to)));
                (references + 1, value)
            }
            Inferred::Value(value) => (0, value),
        }
    }

    pub(crate) fn is_lent(&self, ty: Inferred) -> bool {
        match self.found(ty) {
            Inferred::MutableReference(_) => true,
            Inferred::Reference(to) => self.is_lent(Inferred::Value(Value::Open(to))),
            Inferred::Value(_) => false,
        }
    }

    pub(crate) fn read(&mut self, line: usize, ty: Inferred) -> Inferred {
        match self.found(ty) {
            Inferred::MutableReference(to) => Inferred::Reference(to),
            Inferred::Reference(to) if self.is_lent(ty) => {
                let to = self.read(line, Inferred::Value(Value::Open(to)));
                self.reference(line, to)
            }
            ty => ty,
        }
    }

    pub(crate) fn sized(&self, slot: Slot) -> Option<Inferred> {
        match self.found(Inferred::Value(Value::Open(slot))) {
            Inferred::Value(Value::Str | Value::Slice(_)) => None,
            ty => Some(ty),
        }
    }

    pub(crate) fn sized_behind(&self, ty: Inferred) -> Inferred {
        match self.found(ty) {
            Inferred::Reference(to) | Inferred::MutableReference(to)
                if let Some(ty) = self.sized(to) =>
            {
                self.sized_behind(ty)
            }
            ty => ty,
        }
    }

    pub(crate) fn steps(&self, ty: Inferred) -> Steps {
        match self.found(ty) {
            layer @ (Inferred::Reference(to)
            | Inferred::MutableReference(to)
            | Inferred::Value(Value::Box(to))) => {
                let Steps { layers, value } = self.steps(Inferred::Value(Value::Open(to)));
                let layers = [layer].into_iter().chain(layers).collect();
                Steps { layers, value }
            }
            Inferred::Value(value) => {
                let layers = Vec::new();
                Steps { layers, value }
            }
        }
    }

    pub(crate) fn inside(&self, ty: Inferred) -> Vec<Inferred> {
        let slots = match self.found(ty) {
            Inferred::Reference(inside)
            | Inferred::MutableReference(inside)
            | Inferred::Value(
                Value::Box(inside)
                | Value::Option(inside)
                | Value::Vec(inside)
                | Value::HashSet(inside)
                | Value::Slice(inside)
                | Value::Iterator(inside, _)
                | Value::Range(_, inside),
            ) => vec![inside],
            Inferred::Value(Value::Result(first, second) | Value::HashMap(first, second)) => {
                vec![first, second]
            }
            Inferred::Value(Value::Tuple(parts)) => parts.slots().into_iter().collect(),
            Inferred::Value(Value::Defined(_, arguments)) => arguments.slots().collect(),
            Inferred::Value(_) => Vec::new(),
        };
        let slots = slots.into_iter();
        slots
            .map(|slot| Inferred::Value(Value::Open(slot)))
            .collect()
    }

    pub(crate) fn parse(
        &mut self,
        line: usize,
        (into, error): (Slot, Slot),
    ) -> Result<ParsedId, Mismatch> {
        let id = ParsedId(self.parses.len());
        self.parses.push(Parse { line, into, error });
        self.parses_into_unknown.push(id);
        self.errors_of_parses()?;
        Ok(id)
    }

    pub(crate) fn refused_parse(&self, ParsedId(id): ParsedId) -> Option<Rc<Type>> {
        let into = self.parses[id].into;
        let closed = &mut HashMap::new();
        let into = self.closed(&self.known(None), closed, into, Type::MOST_PARTS);
        into.ok().filter(|into| parsed(into).is_none())
    }

    pub(crate) fn is_error_of_open_parse(&self, slot: Slot) -> bool {
        let slot = self.last(slot);
        let mut open = self.parses_into_unknown.iter();
        open.any(|id| self.last(self.parses[id.0].error) == slot)
    }

    fn errors_of_parses(&mut self) -> Result<(), Mismatch> {
        let parses = std::mem::take(&mut self.parses_into_unknown);
        parses.into_iter().try_for_each(|id| {
            let Parse { into, error, .. } = self.parses[id.0];
            let found = match self.found(Inferred::Value(Value::Open(into))) {
                Inferred::Value(Value::Integer(_) | Value::OpenInteger(_)) => ParseError::Integer,
                Inferred::Value(Value::Float(_) | Value::OpenFloat(_)) => ParseError::Float,
                Inferred::Value(Value::Bool) => ParseError::Bool,
                _ => {
                    self.parses_into_unknown.push(id);
                    return Ok(());
                }
            };
            let error = Inferred::Value(Value::Open(error));
            self.unify(error, Inferred::Value(Value::ParseError(found)))
        })
    }

    pub(crate) fn equate(&mut self, left: Inferred, right: Inferred) -> Result<(), Mismatch> {
        self.unify(left, right)?;
        self.errors_of_parses()
    }

    fn unify(&mut self, left: Inferred, right: Inferred) -> Result<(), Mismatch> {
        match (self.found(left), self.found(right)) {
            (left, right) if left == right => Ok(()),
            (
                Inferred::Value(Value::OpenInteger(left)),
                Inferred::Value(Value::OpenInteger(right)),
            ) => {
                let [older, newer] = [left.0.min(right.0), left.0.max(right.0)];
                self.integers[newer] = Finding::SameAs(Unknown(older, PhantomData));
                Ok(())
            }
            (Inferred::Value(Value::OpenFloat(left)), Inferred::Value(Value::OpenFloat(right))) => {
                let [older, newer] = [left.0.min(right.0), left.0.max(right.0)];
                self.floats[newer] = Finding::SameAs(Unknown(older, PhantomData));
                Ok(())
            }
            (
                Inferred::Value(Value::OpenInteger(unknown)),
                Inferred::Value(Value::Integer(integer)),
            )
            | (
                Inferred::Value(Value::Integer(integer)),
                Inferred::Value(Value::OpenInteger(unknown)),
            ) => {
                self.integers[unknown.0] = Finding::Is(integer);
                Ok(())
            }
            (Inferred::Value(Value::OpenFloat(unknown)), Inferred::Value(Value::Float(float)))
            | (Inferred::Value(Value::Float(float)), Inferred::Value(Value::OpenFloat(unknown))) => {
                self.floats[unknown.0] = Finding::Is(float);
                Ok(())
            }
            (Inferred::Value(Value::Open(left)), Inferred::Value(Value::Open(right))) => {
                self.link(left, right)
            }
            (Inferred::Value(Value::Open(open)), ty) | (ty, Inferred::Value(Value::Open(open))) => {
                self.assign(open, ty)
            }
            (
                Inferred::Value(Value::Iterator(left, first)),
                Inferred::Value(Value::Iterator(right, second)),
            ) => {
                self.join(first, second)?;
                self.link(left, right)
            }
            (left, right) => {
                if let (
                    Inferred::Value(Value::Function(left)),
                    Inferred::Value(Value::Function(right)),
                ) = (left, right)
                {
                    self.same_identity(left.identity, right.identity);
                }
                let mut pairs = left.beside(right).ok_or(Mismatch)?.into_iter();
                pairs.try_for_each(|(left, right)| self.link(left, right))
            }
        }
    }

    fn same_identity(&mut self, left: Identity, right: Identity) {
        let [left, right] = [left, right].map(|identity| self.last_identity(identity));
        if left != right {
            self.same_identities.insert(left, right);
            let changes = self.changes.remove(&left).unwrap_or(Changes::NOTHING);
            self.changes(right, changes);
        }
    }

    pub(crate) fn given_by(
        &self,
        parameters: &[Inferred],
        result: Inferred,
        expected: Inferred,
    ) -> Result<Vec<(Inferred, Inferred)>, Mismatch> {
        let unknown = parameters.iter().flat_map(|ty| self.unknown_in(*ty));
        let unknown: Vec<Slot> = unknown.collect();
        let given = self.expected_inside(result, expected).into_iter().flatten();
        let given = given.filter(|(slot, _)| unknown.contains(slot));
        let given = given.filter_map(|(slot, ty)| match ty {
            Inferred::Value(Value::Str | Value::Slice(_)) => {
                let holders = parameters.iter().flat_map(|ty| self.holders(*ty, slot));
                let holders: Vec<Inferred> = holders.collect();
                let is_only_lent = !holders.is_empty()
                    && holders.into_iter().all(|holder| {
                        matches!(
                            holder,
                            Inferred::Reference(_)
                                | Inferred::MutableReference(_)
                                | Inferred::Value(Value::Box(_))
                        )
                    });
                is_only_lent.then_some(Err(Mismatch))
            }
            ty => Some(Ok((Inferred::Value(Value::Open(slot)), ty))),
        });
        given.collect()
    }

    fn holders(&self, ty: Inferred, slot: Slot) -> Vec<Inferred> {
        let ty = self.found(ty);
        let inside = self.inside(ty).into_iter().map(|ty| self.found(ty));
        let holders = inside.flat_map(|inside| match inside {
            Inferred::Value(Value::Open(found)) if found == slot => vec![ty],
            inside => self.holders(inside, slot),
        });
        holders.collect()
    }

    fn unknown_in(&self, ty: Inferred) -> Vec<Slot> {
        match self.found(ty) {
            Inferred::Value(Value::Open(slot)) => vec![slot],
            ty => {
                let inside = self.inside(ty).into_iter();
                inside.flat_map(|ty| self.unknown_in(ty)).collect()
            }
        }
    }

    fn expected_inside(
        &self,
        result: Inferred,
        expected: Inferred,
    ) -> Option<Vec<(Slot, Inferred)>> {
        match (self.found(result), self.found(expected)) {
            (_, Inferred::Value(Value::Open(_) | Value::Object(_)))
            | (
                Inferred::Value(Value::OpenInteger(_)),
                Inferred::Value(Value::OpenInteger(_) | Value::Integer(_)),
            )
            | (Inferred::Value(Value::Integer(_)), Inferred::Value(Value::OpenInteger(_)))
            | (
                Inferred::Value(Value::OpenFloat(_)),
                Inferred::Value(Value::OpenFloat(_) | Value::Float(_)),
            )
            | (Inferred::Value(Value::Float(_)), Inferred::Value(Value::OpenFloat(_))) => {
                Some(Vec::new())
            }
            (Inferred::Value(Value::Open(parameter)), ty) => Some(vec![(parameter, ty)]),
            (result, expected) => {
                let pairs = result.beside(expected)?.into_iter();
                let pairs = pairs.map(|(result, expected)| {
                    let [result, expected] =
                        [result, expected].map(|slot| Inferred::Value(Value::Open(slot)));
                    self.expected_inside(result, expected)
                });
                Some(pairs.collect::<Option<Vec<_>>>()?.concat())
            }
        }
    }

    fn link(&mut self, left: Slot, right: Slot) -> Result<(), Mismatch> {
        let [left, right] = [left, right].map(|slot| self.last(slot));
        if left == right {
            return Ok(());
        }
        let [older, newer] = [left.min(right), left.max(right)];
        let [older_type, newer_type] =
            [older, newer].map(|slot| self.found(Inferred::Value(Value::Open(slot))));
        self.assign(newer, Inferred::Value(Value::Open(older)))?;
        self.unify(older_type, newer_type)
    }

    fn last(&self, slot: Slot) -> Slot {
        match self.slots[slot.0].ty {
            Some(Inferred::Value(Value::Open(next))) => self.last(next),
            _ => slot,
        }
    }

    fn assign(&mut self, slot: Slot, ty: Inferred) -> Result<(), Mismatch> {
        if self.leads_to(ty, slot) {
            return Err(Mismatch);
        }
        self.slots[slot.0].ty = Some(ty);
        Ok(())
    }

    fn leads_to(&self, ty: Inferred, slot: Slot) -> bool {
        match ty {
            Inferred::Reference(next)
            | Inferred::MutableReference(next)
            | Inferred::Value(Value::Open(next)) => {
                let ty = self.slots[next.0].ty;
                next == slot || ty.is_some_and(|ty| self.leads_to(ty, slot))
            }
            Inferred::Value(_) => false,
        }
    }

    pub(crate) fn solve(
        &self,
        itself: Option<(ParameterId, Type)>,
    ) -> Result<Solution, Unsolved<'a>> {
        let known = self.known(itself);
        let mut closed = HashMap::new();
        let parsed = self.parses.iter().map(|Parse { line, into, .. }| {
            let into = self.closed(&known, &mut closed, *into, Type::MOST_PARTS)?;
            parsed(&into).ok_or(Unsolved::Parsed { line: *line, into })
        });
        let parsed = parsed.collect::<Result<_, _>>()?;
        let slots = (0..self.slots.len()).map(Slot);
        let slots = slots.map(|slot| {
            let ty = self.closed(&known, &mut closed, slot, Type::MOST_PARTS)?;
            let origin = self.slots[slot.0].origin;
            match Kept::of(&ty).filter(|kept| !origin.of.keeps(*kept)) {
                None => Ok(ty),
                Some(Kept::Closure) => Err(Unsolved::Closure(origin)),
                Some(Kept::Iterator) => Err(Unsolved::Iterator(origin)),
                Some(Kept::Lent | Kept::Shown) => Err(Unsolved::MutableReference(origin)),
            }
        });
        let slots = slots.collect::<Result<_, _>>()?;
        Ok(Solution {
            parsed,
            known,
            slots,
        })
    }

    fn known(&self, itself: Option<(ParameterId, Type)>) -> Known {
        let identities = self.same_identities.keys().chain(self.changes.keys());
        let effects = identities.map(|identity| (*identity, self.effect(*identity)));
        Known {
            integers: solved(&self.integers, Integer::FALLBACK),
            floats: solved(&self.floats, Float::FALLBACK),
            effects: effects.collect(),
            itself,
        }
    }

    fn closed(
        &self,
        known: &Known,
        closed: &mut HashMap<Slot, Rc<Type>>,
        slot: Slot,
        layers: usize,
    ) -> Result<Rc<Type>, Unsolved<'a>> {
        if let Some(ty) = closed.get(&slot) {
            return Ok(Rc::clone(ty));
        }
        let Argument { origin, ty } = &self.slots[slot.0];
        let ty = match ty.ok_or(Unsolved::Argument(*origin))? {
            Inferred::Value(Value::Open(same)) => self.closed(known, closed, same, layers)?,
            ty => {
                let too_large = || Unsolved::Size(*origin);
                let layers = match self.sized(slot) {
                    Some(_) => layers.checked_sub(1).ok_or_else(too_large)?,
                    None => layers,
                };
                let ty = ty.closed(known, &mut |slot| self.closed(known, closed, slot, layers))?;
                ty.inside().map_err(|TooManyParts| too_large())?
            }
        };
        closed.insert(slot, Rc::clone(&ty));
        Ok(ty)
    }
}

impl Inferred {
    fn beside(self, other: Self) -> Option<Vec<(Slot, Slot)>> {
        match (self, other) {
            (left, right) if left == right => Some(Vec::new()),
            (Inferred::Reference(left), Inferred::Reference(right))
            | (Inferred::MutableReference(left), Inferred::MutableReference(right))
            | (Inferred::Value(Value::Box(left)), Inferred::Value(Value::Box(right)))
            | (Inferred::Value(Value::Option(left)), Inferred::Value(Value::Option(right)))
            | (Inferred::Value(Value::Vec(left)), Inferred::Value(Value::Vec(right)))
            | (Inferred::Value(Value::HashSet(left)), Inferred::Value(Value::HashSet(right)))
            | (Inferred::Value(Value::Slice(left)), Inferred::Value(Value::Slice(right)))
            | (
                Inferred::Value(Value::Iterator(left, _)),
                Inferred::Value(Value::Iterator(right, _)),
            ) => Some(vec![(left, right)]),
            (
                Inferred::Value(Value::Defined(left, slots)),
                Inferred::Value(Value::Defined(right, others)),
            ) if left == right => Some(slots.slots().zip(others.slots()).collect()),
            (
                Inferred::Value(Value::Range(left, end)),
                Inferred::Value(Value::Range(right, other)),
            ) if left == right => Some(vec![(end, other)]),
            (Inferred::Value(Value::Tuple(parts)), Inferred::Value(Value::Tuple(others)))
                if parts.more.count == others.more.count =>
            {
                Some(parts.slots().into_iter().zip(others.slots()).collect())
            }
            (Inferred::Value(Value::Function(left)), Inferred::Value(Value::Function(right)))
                if left.parameters.count == right.parameters.count
                    && left.result.is_some() == right.result.is_some() =>
            {
                let parameters = left.parameters.slots().zip(right.parameters.slots());
                let results = left.result.into_iter().zip(right.result);
                Some(parameters.chain(results).collect())
            }
            (
                Inferred::Value(Value::Result(value, error)),
                Inferred::Value(Value::Result(other_value, other_error)),
            ) => Some(vec![(value, other_value), (error, other_error)]),
            (
                Inferred::Value(Value::HashMap(key, value)),
                Inferred::Value(Value::HashMap(other_key, other_value)),
            ) => Some(vec![(key, other_key), (value, other_value)]),
            _ => None,
        }
    }

    fn closed<E>(
        self,
        known: &Known,
        slot: &mut impl FnMut(Slot) -> Result<Rc<Type>, E>,
    ) -> Result<Type, E> {
        Ok(match self {
            Inferred::Reference(to) => Type::Reference(slot(to)?),
            Inferred::MutableReference(to) => Type::MutableReference(slot(to)?),
            Inferred::Value(Value::Bool) => Type::Bool,
            Inferred::Value(Value::Integer(integer)) => Type::Integer(integer),
            Inferred::Value(Value::OpenInteger(unknown)) => {
                Type::Integer(known.integers[unknown.0])
            }
            Inferred::Value(Value::Float(float)) => Type::Float(float),
            Inferred::Value(Value::OpenFloat(unknown)) => Type::Float(known.floats[unknown.0]),
            Inferred::Value(Value::Char) => Type::Char,
            Inferred::Value(Value::ExitCode) => Type::ExitCode,
            Inferred::Value(Value::ParseError(error)) => Type::ParseError(error),
            Inferred::Value(Value::IntErrorKind) => Type::IntErrorKind,
            Inferred::Value(Value::Str) => Type::Str,
            Inferred::Value(Value::String) => Type::String,
            Inferred::Value(Value::Defined(id, slots)) => {
                let arguments = slots.slots().map(slot);
                Type::Defined(id, arguments.collect::<Result<_, _>>()?)
            }
            Inferred::Value(Value::Object(id)) => Type::Object(id),
            Inferred::Value(Value::Parameter(id)) => match &known.itself {
                Some((itself, ty)) if *itself == id => ty.clone(),
                _ => Type::Parameter(id),
            },
            Inferred::Value(Value::Box(inside)) => Type::Box(slot(inside)?),
            Inferred::Value(Value::Option(inside)) => Type::Option(slot(inside)?),
            Inferred::Value(Value::Result(value, error)) => {
                Type::Result(slot(value)?, slot(error)?)
            }
            Inferred::Value(Value::Vec(element)) => Type::Vec(slot(element)?),
            Inferred::Value(Value::Slice(element)) => Type::Slice(slot(element)?),
            Inferred::Value(Value::HashMap(key, value)) => Type::HashMap(slot(key)?, slot(value)?),
            Inferred::Value(Value::HashSet(member)) => Type::HashSet(slot(member)?),
            Inferred::Value(Value::Unit) => Type::Unit,
            Inferred::Value(Value::Tuple(slots)) => {
                Type::Tuple(slots.slots().map(slot).transposed()?)
            }
            Inferred::Value(Value::Function(slots)) => Type::Function {
                parameters: slots
                    .parameters
                    .slots()
                    .map(&mut *slot)
                    .collect::<Result<_, _>>()?,
                result: slots.result.map(slot).transpose()?,
                effect: known.effects[&slots.identity],
            },
            Inferred::Value(Value::Iterator(item, running)) => {
                Type::Iterator(slot(item)?, known.effects[&running.identity])
            }
            Inferred::Value(Value::Range(kind, end)) => Type::Range(kind, slot(end)?),
            Inferred::Value(Value::Open(found)) => slot(found)?.as_ref().clone(),
        })
    }
}

impl Solution {
    pub(crate) fn ty(&self, inferred: Inferred) -> Type {
        let slot = &mut |slot: Slot| Ok::<_, Infallible>(Rc::clone(&self.slots[slot.0]));
        let Ok(ty) = inferred.closed(&self.known, slot);
        ty
    }

    pub(crate) fn integer(&self, unknown: Unknown) -> Integer {
        self.known.integers[unknown.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_resolve_with_iterators_that_meet_then_returns_error_if_it_follows_for_any() {
        let inside = |name| Some((1, "iterator inside", name));
        let follows = Some((
            2,
            "take that may give no values over a skip, take, flat_map or flatten before",
            "count",
        ));
        let meetings = [
            "let i = if c { A } else { B };\ni.USE;",
            "(if c { A } else { B })\n.USE;",
            "let i = if let Some(_) = v.first() { A } else { B };\ni.USE;",
            "let i = match n { 1 => A, 2 => A, _ => B };\ni.USE;",
            "let i = loop { if c { break A; } break B; };\ni.USE;",
            "let i; if c { i = A; } else { i = B; }\ni.USE;",
            "let mut i = A; if c { i = B; }\ni.USE;",
            "let mut i = A; let mut j = B; let k = i; i = j; j = k;\ni.USE;",
            "let mut i = A; let r = &mut i; *r = B;\ni.USE;",
            "let mut i = A; let mut f = || { i = B; }; f();\ni.USE;",
            "let i = A; let j = B; let k = if c { i } else { j };\nk.USE;",
            "v.iter().map(|x| { if c { return A; } B })\n.map(|i| i.USE).count();",
        ];
        let meetings_inside = [
            ("for i in vec![A, B] {\ni.USE; }", inside("Vec")),
            ("two(A, B)\n.USE;", inside("T")),
        ];
        let meetings = meetings.map(|meeting| (meeting, None));
        let cases = [
            ("F.take(2)", "F.take(3)", None),
            ("F.take(2)", "F.take(n)", follows),
            ("F.take(0)", "F.take(1)", follows),
            ("v.iter().take(2)", "v.iter().take(n)", None),
            ("v.iter().skip(1)", "v.iter().skip(2)", None),
        ];
        for (meeting, if_alike) in meetings.into_iter().chain(meetings_inside) {
            for (first, second, if_other) in cases {
                for (first, second) in [(first, second), (second, first)] {
                    let body = meeting.replace('A', first).replace('B', second);
                    let body = body.replace("USE", "take(2).count()");
                    let body = body.replace('F', "v.iter().flat_map(g)");
                    let source = format!(
                        "fn two<T>(a: T, b: T) -> T {{ b }} fn g(x: &u8) -> Vec<u8> {{ vec![*x] }} fn f(v: &[u8], c: bool, n: usize) {{ {body} }}"
                    );
                    let refusal = if_other.or(if_alike);
                    let expected = refusal.map(|(line, construct, name)| {
                        let name = name.to_string();
                        let reason = Reason::Meaning { construct, name };
                        Error { line, reason }
                    });
                    let found = resolve(&parse(0, &source).unwrap().items.into());
                    assert_eq!(found.err(), expected, "{body}");
                }
            }
        }
    }

    #[test]
    fn when_equate_with_iterators_that_clone_then_returns_one_type_for_what_they_clone() {
        let [unknown, known] =
            ["a", "v"].map(|from| format!("{from}.iter().cloned().skip(1).map(h)"));
        for (first, second) in [(&unknown, &known), (&known, &unknown)] {
            let source = format!(
                "fn h<T>(x: T) -> u8 {{ 1 }} fn f(v: &[u8], c: bool) {{
                let a = Vec::new(); (if c {{ {first} }} else {{ {second} }}).count(); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[1].locals.iter();
            let found = locals.find(|local| local.name == "a").unwrap();
            let byte = Rc::new(Type::Integer(Integer::U8));
            assert_eq!(found.ty, Type::Vec(byte), "{first} {second}");
        }
    }

    #[test]
    fn when_equate_with_iterators_of_other_adapters_then_returns_mismatch() {
        let cases = [
            ("v.iter()", "v.iter().filter(|x| true)", false),
            ("v.iter()", "v.iter().map(|x| x)", false),
            ("v.iter().cloned()", "v.iter().map(|x| *x)", false),
            ("v.iter().copied()", "v.iter().cloned()", false),
            (
                "v.iter().map_while(|x| Some(x))",
                "v.iter().take_while(|x| true)",
                false,
            ),
            (
                "v.iter().map(|x| x)",
                "v.iter().map(|x| x).skip(1).map(|x| x)",
                false,
            ),
            ("v.iter()", "v.iter().rev()", false),
            ("\"a\".split('a')", "\"a\".split(\"a\")", false),
            ("v.iter()", "w.iter()", true),
            ("v.iter().rev()", "w.iter().rev()", true),
            ("v.iter().cloned()", "w.iter().cloned()", true),
            (
                "v.iter().cloned().skip(1)",
                "w.iter().cloned().skip(2)",
                true,
            ),
        ];
        for (first, second, is_one_type) in cases {
            for (first, second) in [(first, second), (second, first)] {
                let source = format!(
                    "fn f(v: &[u8], c: bool) {{ let mut w = Vec::new(); if c {{ {first} }} else {{\n{second} }}; w.push(1); }}"
                );
                let found = resolve(&parse(0, &source).unwrap().items.into());
                let expected = (!is_one_type).then_some(Error {
                    line: 2,
                    reason: Reason::Types,
                });
                assert_eq!(found.err(), expected, "{first} {second}");
            }
        }
    }

    #[test]
    fn when_equate_with_known_types_then_returns_whether_they_are_equal() {
        let byte = Inferred::Value(Value::Integer(Integer::U8));
        let word = Inferred::Value(Value::Integer(Integer::I32));
        let bool = Inferred::Value(Value::Bool);
        let cases = [
            (bool, bool, Ok(())),
            (byte, byte, Ok(())),
            (byte, word, Err(Mismatch)),
            (byte, bool, Err(Mismatch)),
        ];
        for (left, right, expected) in cases {
            assert_eq!(Unknowns::default().equate(left, right), expected);
        }
    }

    #[test]
    fn when_equate_with_open_float_then_returns_mismatch_for_any_integer() {
        let mut unknowns = Unknowns::default();
        let float = Inferred::Value(unknowns.float(None));
        let integers = [
            Value::OpenInteger(unknowns.integer(None)),
            Value::Integer(Integer::I32),
        ];
        for integer in integers {
            let equated = unknowns.equate(float, Inferred::Value(integer));
            assert_eq!(equated, Err(Mismatch), "{integer:?}");
        }
    }

    #[test]
    fn when_solve_with_linked_floats_then_returns_one_type_beside_the_integers() {
        let known = Inferred::Value(Value::Float(Float::F32));
        let mut unknowns = Unknowns::default();
        let integer = Inferred::Value(Value::OpenInteger(unknowns.integer(None)));
        let [first, second, third, alone] = [(); 4].map(|()| Inferred::Value(unknowns.float(None)));
        for (left, right) in [(second, third), (first, second), (known, third)] {
            unknowns.equate(left, right).unwrap();
        }

        let solution = unknowns.solve(None).unwrap();

        for inferred in [first, second, third, known] {
            assert_eq!(solution.ty(inferred), Type::Float(Float::F32));
        }
        assert_eq!(solution.ty(alone), Type::Float(Float::F64));
        assert_eq!(solution.ty(integer), Type::Integer(Integer::I32));
    }

    #[test]
    fn when_equate_with_integer_and_bool_then_returns_mismatch() {
        let mut unknowns = Unknowns::default();
        let integer = Inferred::Value(Value::OpenInteger(unknowns.integer(None)));
        let equated = unknowns.equate(integer, Inferred::Value(Value::Bool));
        assert_eq!(equated, Err(Mismatch));
    }

    #[test]
    fn when_solve_with_linked_integers_then_returns_one_type_for_all() {
        let known = Inferred::Value(Value::Integer(Integer::I64));
        let mut unknowns = Unknowns::default();
        let [first, second, third] =
            [(); 3].map(|()| Inferred::Value(Value::OpenInteger(unknowns.integer(None))));

        for (left, right) in [(first, second), (second, third), (known, first)] {
            unknowns.equate(left, right).unwrap();
        }

        let solution = unknowns.solve(None).unwrap();

        for inferred in [first, second, third, known] {
            assert_eq!(solution.ty(inferred), Type::Integer(Integer::I64));
        }
    }

    #[test]
    fn when_equate_with_references_then_returns_whether_what_is_behind_is_equal() {
        let cases = [
            (
                Inferred::Value(Value::String),
                Inferred::Value(Value::String),
                Ok(()),
            ),
            (
                Inferred::Value(Value::String),
                Inferred::Value(Value::Bool),
                Err(Mismatch),
            ),
        ];
        let line = RandomState::new().hash_one("line") as usize;
        for (left, right, expected) in cases {
            let mut unknowns = Unknowns::default();
            let [left, right] = [left, right].map(|to| unknowns.reference(line, to));
            assert_eq!(unknowns.equate(left, right), expected);
        }
    }

    #[test]
    fn when_equate_with_types_of_the_library_then_returns_whether_all_arguments_are_equal() {
        let [byte, bool] = [Type::Integer(Integer::U8), Type::Bool].map(Rc::new);
        let option = |inside: &Rc<Type>| Type::Option(Rc::clone(inside));
        let boxed = |inside: &Rc<Type>| Type::Box(Rc::clone(inside));
        let result =
            |value: &Rc<Type>, error: &Rc<Type>| Type::Result(Rc::clone(value), Rc::clone(error));
        let tuple = |parts: &[&Rc<Type>]| {
            AtLeastOne::new(parts.iter().copied().cloned()).map_or(Type::Unit, Type::Tuple)
        };
        let function = |parameters: &[&Rc<Type>], result: Option<&Rc<Type>>| Type::Function {
            parameters: parameters.iter().copied().cloned().collect(),
            result: result.cloned(),
            effect: Effect::Nothing,
        };
        let changing = Type::Function {
            parameters: vec![],
            result: None,
            effect: Effect::Outside,
        };
        let cases = [
            (function(&[&byte], None), function(&[&byte], None), Ok(())),
            (changing, function(&[], None), Ok(())),
            (
                function(&[&byte], None),
                function(&[&bool], None),
                Err(Mismatch),
            ),
            (function(&[&byte], None), function(&[], None), Err(Mismatch)),
            (
                function(&[], Some(&byte)),
                function(&[], Some(&byte)),
                Ok(()),
            ),
            (
                function(&[], Some(&byte)),
                function(&[], Some(&bool)),
                Err(Mismatch),
            ),
            (
                function(&[], Some(&byte)),
                function(&[], None),
                Err(Mismatch),
            ),
            (option(&byte), option(&byte), Ok(())),
            (option(&byte), option(&bool), Err(Mismatch)),
            (boxed(&byte), boxed(&byte), Ok(())),
            (boxed(&byte), boxed(&bool), Err(Mismatch)),
            (boxed(&byte), option(&byte), Err(Mismatch)),
            (option(&byte), result(&byte, &byte), Err(Mismatch)),
            (result(&byte, &bool), result(&byte, &bool), Ok(())),
            (result(&byte, &bool), result(&bool, &bool), Err(Mismatch)),
            (result(&byte, &bool), result(&byte, &byte), Err(Mismatch)),
            (tuple(&[&byte, &bool]), tuple(&[&byte, &bool]), Ok(())),
            (
                tuple(&[&byte, &bool]),
                tuple(&[&byte, &byte]),
                Err(Mismatch),
            ),
            (tuple(&[&byte]), tuple(&[&byte, &byte]), Err(Mismatch)),
            (tuple(&[]), tuple(&[]), Ok(())),
        ];
        let line = RandomState::new().hash_one("line") as usize;
        for (left, right, expected) in cases {
            let mut unknowns = Unknowns::default();
            let types = [&left, &right].map(|ty| unknowns.declared(line, ty, Within::Function));
            let equated = unknowns.equate(types[0], types[1]);
            assert_eq!(equated, expected, "{left:?} {right:?}");
        }
    }

    #[test]
    fn when_equate_with_open_arguments_then_returns_one_type_for_all() {
        let line = RandomState::new().hash_one("line") as usize;
        let origin = Origin {
            line,
            of: SlotOf::BuiltIn("None"),
        };
        let expected = Type::Option(Rc::new(Type::Bool));
        for order in [[0, 1, 2], [2, 1, 0], [1, 2, 0]] {
            let mut unknowns = Unknowns::default();
            let options =
                [(); 3].map(|()| Inferred::Value(Value::Option(unknowns.option(origin, None))));
            let [first, second, third] = order.map(|index| options[index]);
            unknowns.equate(first, second).unwrap();
            unknowns.equate(second, third).unwrap();
            let known = unknowns.declared(line, &expected, Within::Function);
            unknowns.equate(third, known).unwrap();
            let solution = unknowns.solve(None).unwrap();
            for option in options {
                assert_eq!(solution.ty(option), expected, "{order:?}");
            }
        }
    }

    #[test]
    fn when_option_with_expected_type_then_returns_what_is_inside_it() {
        let line = RandomState::new().hash_one("line") as usize;
        let origin = Origin {
            line,
            of: SlotOf::BuiltIn("Some"),
        };
        let mut unknowns = Unknowns::default();
        let expected =
            unknowns.declared(line, &<Type>::Option(Rc::new(Type::Bool)), Within::Function);
        let inside = unknowns.option(origin, Some(expected));
        assert_eq!(Inferred::Value(Value::Option(inside)), expected);
    }

    #[test]
    fn when_equate_with_reference_to_itself_then_returns_mismatch() {
        let line = RandomState::new().hash_one("line") as usize;
        let mut unknowns = Unknowns::default();
        let origin = Origin {
            line,
            of: SlotOf::BuiltIn("None"),
        };
        let open = Inferred::Value(Value::Open(unknowns.option(origin, None)));
        let reference = unknowns.reference(line, open);
        assert_eq!(unknowns.equate(open, reference), Err(Mismatch));
    }

    #[test]
    fn when_solve_with_open_argument_then_returns_its_origin() {
        let line = RandomState::new().hash_one("line") as usize;
        let mut unknowns = Unknowns::default();
        let origin = Origin {
            line,
            of: SlotOf::BuiltIn("Ok"),
        };
        unknowns.result(origin, None);
        assert_eq!(unknowns.solve(None), Err(Unsolved::Argument(origin)));
    }

    #[test]
    fn when_solve_with_type_inside_itself_then_returns_its_origin() {
        let line = RandomState::new().hash_one("line") as usize;
        let mut unknowns = Unknowns::default();
        let origin = Origin {
            line,
            of: SlotOf::BuiltIn("None"),
        };
        let inside = unknowns.option(origin, None);
        let [inside, option] = [Value::Open(inside), Value::Option(inside)].map(Inferred::Value);
        unknowns.equate(inside, option).unwrap();
        assert_eq!(unknowns.solve(None), Err(Unsolved::Size(origin)));
    }

    #[test]
    fn when_solve_with_argument_of_many_parts_then_returns_error_only_above_the_limit() {
        let line = RandomState::new().hash_one("line") as usize;
        let origin = Origin {
            line,
            of: SlotOf::BuiltIn("Some"),
        };
        for (layers, is_solved) in [(128, true), (129, false)] {
            let mut unknowns = Unknowns::default();
            (0..layers).fold(Inferred::Value(Value::Bool), |inside, _| {
                let slot = unknowns.option(origin, None);
                let option = Value::Option(slot);
                unknowns
                    .equate(Inferred::Value(Value::Open(slot)), inside)
                    .unwrap();
                Inferred::Value(option)
            });
            let expected = (!is_solved).then_some(Unsolved::Size(origin));
            assert_eq!(unknowns.solve(None).err(), expected, "{layers}");
        }
    }

    #[test]
    fn when_solve_with_text_known_after_its_many_parts_then_returns_error_only_above_the_limit() {
        let line = RandomState::new().hash_one("line") as usize;
        let origin = Origin {
            line,
            of: SlotOf::BuiltIn("Some"),
        };
        for (layers, is_solved) in [(128, true), (129, false)] {
            let mut unknowns = Unknowns::default();
            let outermost = unknowns.option(origin, None);
            let innermost = (1..layers).fold(outermost, |outside, _| {
                let slot = unknowns.option(origin, None);
                let option = Inferred::Value(Value::Option(slot));
                unknowns
                    .equate(Inferred::Value(Value::Open(outside)), option)
                    .unwrap();
                slot
            });
            let text = unknowns.reference(line, Inferred::Value(Value::Str));
            unknowns
                .equate(Inferred::Value(Value::Open(innermost)), text)
                .unwrap();
            let expected = (!is_solved).then_some(Unsolved::Size(origin));
            assert_eq!(unknowns.solve(None).err(), expected, "{layers}");
        }
    }

    #[test]
    fn when_equate_with_types_that_double_in_size_then_returns_ok() {
        let line = RandomState::new().hash_one("line") as usize;
        let origin = Origin {
            line,
            of: SlotOf::BuiltIn("Ok"),
        };
        let mut unknowns = Unknowns::default();
        let [left, right] = [(); 2].map(|()| {
            (0..100).fold(Inferred::Value(Value::Bool), |inside, _| {
                let (value, error) = unknowns.result(origin, None);
                for slot in [value, error] {
                    let open = Inferred::Value(Value::Open(slot));
                    unknowns.equate(open, inside).unwrap();
                }
                Inferred::Value(Value::Result(value, error))
            })
        });
        assert_eq!(unknowns.equate(left, right), Ok(()));
    }

    #[test]
    fn when_solve_with_declared_type_then_returns_the_same() {
        let byte = Type::Integer(Integer::U8);
        let reference = |to: &Type| Type::Reference(Rc::new(to.clone()));
        let line = RandomState::new().hash_one("line") as usize;
        let option = Type::Option(Rc::new(reference(&byte)));
        let result = Type::Result(Rc::new(option.clone()), Rc::new(Type::Str));
        let tuple = Type::Tuple(AtLeastOne {
            first: Rc::new(option.clone()),
            more: vec![Rc::new(byte.clone())],
        });
        for ty in [
            reference(&byte),
            reference(&reference(&byte)),
            Type::Box(Rc::new(reference(&byte))),
            option,
            result,
            tuple,
            Type::ParseError(ParseError::Bool),
            Type::IntErrorKind,
            Type::Iterator(Rc::new(byte.clone()), Effect::Outside),
            Type::Range(RangeKind::From, Rc::new(byte)),
        ] {
            let mut unknowns = Unknowns::default();
            let declared = unknowns.declared(line, &ty, Within::Function);
            assert_eq!(unknowns.solve(None).unwrap().ty(declared), ty);
        }
    }

    #[test]
    fn when_behind_with_linked_integers_then_returns_their_known_type() {
        let known = Inferred::Value(Value::Integer(Integer::I64));
        let mut unknowns = Unknowns::default();
        let [first, second] =
            [(); 2].map(|()| Inferred::Value(Value::OpenInteger(unknowns.integer(None))));
        unknowns.equate(first, second).unwrap();
        unknowns.equate(known, first).unwrap();
        let found = [first, second].map(|ty| unknowns.behind(ty));
        assert_eq!(found, [(0, Value::Integer(Integer::I64)); 2]);
    }

    #[test]
    fn when_behind_with_open_integer_then_returns_it() {
        let mut unknowns = Unknowns::default();
        let integer = Value::OpenInteger(unknowns.integer(None));
        assert_eq!(unknowns.behind(Inferred::Value(integer)), (0, integer));
    }

    #[test]
    fn when_solve_with_suffix_then_returns_its_type() {
        let mut unknowns = Unknowns::default();
        let integer = unknowns.integer(Some(Integer::U16));
        let solution = unknowns.solve(None).unwrap();
        assert_eq!(solution.integer(integer), Integer::U16);
    }

    #[test]
    fn when_solve_with_integers_left_open_then_returns_i32_for_each() {
        let line = RandomState::new().hash_one("line") as usize;
        let mut unknowns = Unknowns::default();
        let [alone, first, second] =
            [(); 3].map(|()| Inferred::Value(Value::OpenInteger(unknowns.integer(None))));
        unknowns.equate(second, first).unwrap();
        let element = unknowns.vec(line, None);
        let inside = Inferred::Value(Value::Open(element));
        unknowns.equate(inside, second).unwrap();
        let solution = unknowns.solve(None).unwrap();
        for integer in [alone, first, second, inside] {
            assert_eq!(solution.ty(integer), Type::Integer(Integer::I32));
        }
    }

    #[test]
    fn when_equate_with_collections_then_returns_whether_all_arguments_are_equal() {
        let line = RandomState::new().hash_one("line") as usize;
        let [byte, bool] = [Type::Integer(Integer::U8), Type::Bool].map(Rc::new);
        let map = |key: &Rc<Type>, value: &Rc<Type>| Type::HashMap(key.clone(), value.clone());
        let cases = [
            (Type::Vec(byte.clone()), Type::Vec(byte.clone()), Ok(())),
            (
                Type::Vec(byte.clone()),
                Type::Vec(bool.clone()),
                Err(Mismatch),
            ),
            (
                Type::Vec(byte.clone()),
                Type::Slice(byte.clone()),
                Err(Mismatch),
            ),
            (Type::Slice(byte.clone()), Type::Slice(byte.clone()), Ok(())),
            (
                Type::Slice(byte.clone()),
                Type::Slice(bool.clone()),
                Err(Mismatch),
            ),
            (map(&byte, &bool), map(&byte, &bool), Ok(())),
            (map(&byte, &bool), map(&byte, &byte), Err(Mismatch)),
            (map(&byte, &bool), map(&bool, &bool), Err(Mismatch)),
            (
                Type::HashSet(byte.clone()),
                Type::HashSet(byte.clone()),
                Ok(()),
            ),
            (
                Type::HashSet(byte.clone()),
                Type::HashSet(bool.clone()),
                Err(Mismatch),
            ),
            (
                Type::HashSet(byte.clone()),
                map(&byte, &Rc::new(Type::Unit)),
                Err(Mismatch),
            ),
            (
                Type::Range(RangeKind::Excluded, byte.clone()),
                Type::Range(RangeKind::Excluded, byte.clone()),
                Ok(()),
            ),
            (
                Type::Range(RangeKind::Excluded, byte.clone()),
                Type::Range(RangeKind::Excluded, bool.clone()),
                Err(Mismatch),
            ),
            (
                Type::Range(RangeKind::Excluded, byte.clone()),
                Type::Range(RangeKind::Included, byte.clone()),
                Err(Mismatch),
            ),
        ];
        for (left, right, expected) in cases {
            let mut unknowns = Unknowns::default();
            let [first, second] =
                [&left, &right].map(|ty| unknowns.declared(line, ty, Within::Function));
            assert_eq!(
                unknowns.equate(first, second),
                expected,
                "{left:?} {right:?}"
            );
        }
    }

    #[test]
    fn when_collection_with_expected_type_then_returns_what_is_inside_it() {
        let line = RandomState::new().hash_one("line") as usize;
        let mut unknowns = Unknowns::default();
        let element = unknowns.vec(line, None);
        let vec = Inferred::Value(Value::Vec(element));
        assert_eq!(unknowns.vec(line, Some(vec)), element);
        let (key, value) = unknowns.hash_map(line, None);
        let map = Inferred::Value(Value::HashMap(key, value));
        assert_eq!(unknowns.hash_map(line, Some(map)), (key, value));
        let member = unknowns.hash_set(line, None);
        let set = Inferred::Value(Value::HashSet(member));
        assert_eq!(unknowns.hash_set(line, Some(set)), member);
    }

    #[test]
    fn when_lending_known_later_with_tuple_then_returns_it_only_if_it_lends() {
        let cases = [
            ([false, false], None),
            (
                [false, true],
                Some(Lending::Parts(Box::new(AtLeastOne {
                    first: None,
                    more: vec![Some(Lending::Itself)],
                }))),
            ),
        ];
        for (lends, expected) in cases {
            let mut unknowns = Unknowns::default();
            let open = unknowns.open(1);
            let [first, second] = lends.map(|lends| match lends {
                true => Inferred::MutableReference(unknowns.mutable_reference(1, Inferred::UNIT)),
                false => Inferred::UNIT,
            });
            let more = vec![Some(second)];
            let first = Some(first);
            let parts = unknowns.tuple(1, AtLeastOne { first, more });
            let tuple = Inferred::Value(Value::Tuple(parts));
            assert!(unknowns.unify(open, tuple).is_ok());
            let expected = expected.map(|lending| vec![Some(lending)]);
            assert_eq!(unknowns.lending_known_later(), expected);
        }
    }
}
