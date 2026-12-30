use std::borrow::Borrow;
use std::collections::HashSet;
use std::ops::ControlFlow;

use crate::at_least_one::AtLeastOne;
use crate::decimal::Decimal;
use crate::error::{Error, Reason};
use crate::library::Constructor;
use crate::names::ExportedName;
use crate::primitive::{Float, Integer, Limit, Range, Sign};
use crate::program::{
    Arm, Binding, Case, Constant, Constructed, Control, Ends, Fixed, Inside, Inward, Kind, LastArm,
    Let, LocalId, Number, Pattern, Statement, Storage, Tried, Type,
};
use crate::resolve::flow::{Event, Point};
use crate::resolve::inference::alternatives::leaves;
use crate::resolve::inference::references::{Bound, Holding, Provenance};
use crate::resolve::inference::statements::{End, Evaluated, discarded};
use crate::resolve::inference::{Inference, OpenExpr, OpenField, OpenVariant, positions};
use crate::resolve::names::{NamedItem, Namespace};
use crate::resolve::unknowns::{Inferred, Slot, Solution, Unknown, Unknowns, Value};
use crate::resolve::{self, integer, written_tuple};
use crate::syntax;

#[derive(Clone, Copy)]
enum Mode {
    Owned,
    Borrowed,
    Changing,
}

#[derive(Clone, Copy)]
enum Presence {
    Always,
    InCase,
    InCaseBehindBox,
}

#[derive(Clone, Copy)]
pub(super) struct Matched {
    ty: Inferred,
    mode: Mode,
    presence: Presence,
    provenance: Provenance,
}

impl Matched {
    pub(super) fn new(ty: Inferred) -> Self {
        Matched {
            ty,
            mode: Mode::Owned,
            presence: Presence::Always,
            provenance: Provenance::OWN,
        }
    }

    pub(super) fn from(self, provenance: Provenance) -> Self {
        Matched { provenance, ..self }
    }

    fn behind_references(self, unknowns: &Unknowns) -> Self {
        match unknowns.found(self.ty) {
            Inferred::Reference(_) => {
                let ty = unknowns.sized_behind(self.ty);
                let mode = Mode::Borrowed;
                Matched { ty, mode, ..self }
            }
            Inferred::MutableReference(to) => {
                let ty = Inferred::Value(Value::Open(to));
                let mode = match self.mode {
                    Mode::Owned | Mode::Changing => Mode::Changing,
                    Mode::Borrowed => Mode::Borrowed,
                };
                Matched { ty, mode, ..self }.behind_references(unknowns)
            }
            Inferred::Value(_) => self,
        }
    }

    fn in_case(self) -> Self {
        let presence = match self.presence {
            Presence::Always => Presence::InCase,
            in_case => in_case,
        };
        Matched { presence, ..self }
    }

    fn field(self, field: &OpenField) -> Self {
        let presence = match (self.presence, &field.stored.storage) {
            (Presence::InCase, Storage::Boxed) => Presence::InCaseBehindBox,
            (presence, _) => presence,
        };
        let provenance = match field.stored.storage {
            Storage::Direct => self.provenance,
            Storage::Boxed => self.provenance.held(Holding::Apart),
        };
        Matched {
            ty: field.ty,
            presence,
            provenance,
            ..self
        }
    }
}

pub(super) enum Whole {
    Unnamed,
    Named(LocalId),
    TakenApart,
}

impl Pattern<Inferred> {
    pub(super) fn whole(&self) -> Whole {
        match self {
            Pattern::Anything(bindings) => match &bindings[..] {
                [] => Whole::Unnamed,
                [Binding { path, local }] if path.is_empty() => Whole::Named(*local),
                _ => Whole::TakenApart,
            },
            Pattern::Cases(_) => Whole::TakenApart,
        }
    }

    fn meets(&self, other: &Self) -> bool {
        match (self, other) {
            (Pattern::Anything(_), _) | (_, Pattern::Anything(_)) => true,
            (Pattern::Cases(cases), Pattern::Cases(others)) => cases.meet(others),
        }
    }
}

impl AtLeastOne<Case<Inferred>> {
    fn meet(&self, others: &Self) -> bool {
        let mut cases = self.iter();
        cases.any(|case| others.iter().any(|other| case.meets(other)))
    }
}

impl Case<Inferred> {
    fn floats<F: Copy + PartialOrd>(&self, nearest: impl Fn(&Decimal) -> F) -> Option<Range<F>> {
        match self {
            Case::Constant(value) => match value.value() {
                Constant::Float(value) => Some(Range::only(nearest(value))),
                _ => None,
            },
            Case::Range(Ends::Floats(range)) => {
                Some(range.borrowed().map(|end| nearest(end.value())))
            }
            _ => None,
        }
    }

    fn integers(&self) -> Option<Range<&Number>> {
        match self {
            Case::Constant(value) => match value.value() {
                Constant::Integer(value) => Some(Range::only(value)),
                _ => None,
            },
            Case::Range(Ends::Integers(range)) => Some(range.borrowed().map(Fixed::value)),
            _ => None,
        }
    }

    fn characters(&self) -> Option<Range<&char>> {
        match self {
            Case::Constant(value) => match value.value() {
                Constant::Character(value) => Some(Range::only(value)),
                _ => None,
            },
            Case::Range(Ends::Characters(range)) => Some(range.borrowed().map(Fixed::value)),
            _ => None,
        }
    }

    fn meets(&self, other: &Self) -> bool {
        if let (Some(integers), Some(others)) = (self.integers(), other.integers()) {
            return integers.meets(&others);
        }
        if let (Some(characters), Some(others)) = (self.characters(), other.characters()) {
            return characters.meets(&others);
        }
        let [singles, others] = [self, other].map(|case| case.floats(|value| value.single));
        let [doubles, other_doubles] = [self, other].map(|case| case.floats(|value| value.double));
        if let (Some(singles), Some(others)) = (singles, others)
            && let (Some(doubles), Some(other_doubles)) = (doubles, other_doubles)
        {
            return singles.meets(&others) || doubles.meets(&other_doubles);
        }
        match (self, other) {
            (Case::Constructed(constructed), Case::Constructed(other)) => {
                let payloads = constructed.payload().zip(other.payload());
                constructed.constructor() == other.constructor()
                    && payloads.is_none_or(|(payload, other)| payload.meets(other))
            }
            (
                Case::Variant { name, inside, .. },
                Case::Variant {
                    name: other,
                    inside: others,
                    ..
                },
            ) => name == other && meet_inside(inside.iter(), &others.iter().collect::<Vec<_>>()),
            (Case::Parts { inside, .. }, Case::Parts { inside: others, .. }) => {
                meet_inside(inside.iter(), &others.iter().collect::<Vec<_>>())
            }
            (Case::Constant(constant), Case::Constant(other))
                if constant.value() != other.value() =>
            {
                false
            }
            _ => true,
        }
    }
}

fn meet_inside<'a>(
    mut inside: impl Iterator<Item = &'a Inside<Inferred>>,
    others: &[&Inside<Inferred>],
) -> bool {
    inside.all(|Inside { path, cases }| {
        let mut others = others.iter().filter(|other| other.path == *path);
        others.all(|other| cases.meet(&other.cases))
    })
}

impl<End: Copy + PartialOrd> Range<End> {
    fn only(end: End) -> Self {
        Range::To {
            start: Some(end),
            limit: Limit::Included,
            end,
        }
    }

    fn start(&self) -> Option<End> {
        match self {
            Range::From(start) => Some(*start),
            Range::To { start, .. } => *start,
        }
    }

    fn reaches(&self, start: Option<End>) -> bool {
        match (self, start) {
            (Range::From(_), _) | (_, None) => true,
            (Range::To { limit, end, .. }, Some(start)) => match limit {
                Limit::Included => start <= *end,
                Limit::Excluded => start < *end,
            },
        }
    }

    fn meets(&self, other: &Self) -> bool {
        self.reaches(other.start()) && other.reaches(self.start())
    }
}

struct WrittenArm {
    line: usize,
    alternatives: Alternatives,
    body: Evaluated,
    reads: Vec<LocalId>,
}

pub(super) enum Alternatives {
    Unguarded(Pattern<Inferred>),
    Guarded {
        tries: AtLeastOne<Pattern<Inferred>>,
        guard: Box<OpenExpr>,
    },
}

impl Alternatives {
    fn bindings(&self) -> Vec<LocalId> {
        match self {
            Alternatives::Unguarded(pattern) => pattern.bindings(),
            Alternatives::Guarded { tries, .. } => {
                tries.iter().flat_map(Pattern::bindings).collect()
            }
        }
    }
}

pub(super) struct FloatTest {
    place: Vec<ExportedName>,
    alternatives: AtLeastOne<WrittenFloats>,
    is_alone: bool,
}

#[derive(Clone, Copy)]
enum Zeros {
    Of(Sign),
    OfBothSigns,
}

struct ZeroTest<'a> {
    place: &'a [ExportedName],
    zeros: Zeros,
    first: &'a WrittenFloats,
    is_alone: bool,
}

impl FloatTest {
    fn of_zero(&self, solution: &Solution) -> Option<ZeroTest<'_>> {
        let zeros = self.alternatives.iter();
        let mut zeros = zeros.filter_map(|floats| Some((floats.zero(solution)?, floats)));
        let (sign, first) = zeros.next()?;
        Some(ZeroTest {
            place: &self.place,
            zeros: match zeros.any(|(other, _)| other != sign) {
                true => Zeros::OfBothSigns,
                false => Zeros::Of(sign),
            },
            first,
            is_alone: self.is_alone,
        })
    }
}

impl ZeroTest<'_> {
    fn is_left_out_after(&self, before: &[Self]) -> bool {
        let before = before.iter().filter(|before| before.place == self.place);
        let leaves_out = |before: &Self| match (before.zeros, self.zeros) {
            (Zeros::Of(_) | Zeros::OfBothSigns, Zeros::OfBothSigns) => false,
            (Zeros::OfBothSigns, Zeros::Of(_)) => true,
            (Zeros::Of(before), Zeros::Of(sign)) => before != sign,
        };
        before.clone().any(leaves_out) && !before.clone().any(|before| before.is_alone)
    }
}

struct WrittenFloats {
    line: usize,
    written: String,
    ends: [Decimal; 2],
    ty: Inferred,
}

fn written_float(end: &syntax::RangeEnd) -> Option<String> {
    match end {
        syntax::RangeEnd::Literal(syntax::Literal::Float(float)) => Some(float.written.clone()),
        syntax::RangeEnd::Literal(_) => None,
        syntax::RangeEnd::Path(path) => Some(path.to_string()),
    }
}

impl WrittenFloats {
    fn new(source: &syntax::Pattern, case: &Case<Inferred>, ty: Inferred) -> Option<Self> {
        let written = match &source.form {
            syntax::PatternForm::Literal(syntax::Literal::Float(float)) => float.written.clone(),
            syntax::PatternForm::Path { path, .. } => path.to_string(),
            syntax::PatternForm::Range(Range::To {
                start: Some(start),
                end,
                ..
            }) => format!("{}..={}", written_float(start)?, written_float(end)?),
            _ => return None,
        };
        let ends = match case {
            Case::Constant(value) => match value.value() {
                Constant::Float(value) => [value, value],
                _ => return None,
            },
            Case::Range(Ends::Floats(Range::To {
                start: Some(start),
                end,
                ..
            })) => [start.value(), end.value()],
            _ => return None,
        };
        Some(WrittenFloats {
            line: source.line,
            written,
            ends: ends.map(Decimal::clone),
            ty,
        })
    }

    fn zero(&self, solution: &Solution) -> Option<Sign> {
        let is_single = solution.ty(self.ty) == Type::Float(Float::F32);
        let [start, end] = self.ends.each_ref().map(|end| match is_single {
            true => f64::from(end.single),
            false => end.double,
        });
        (start == 0.0 && end == 0.0).then(|| match start.is_sign_negative() {
            true => Sign::Negative,
            false => Sign::Positive,
        })
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Repeats {
    #[default]
    Never,
    Unnamed,
    Named,
}

impl AtLeastOne<Pattern<Inferred>> {
    fn tried_before(mut self, next: Pattern<Inferred>) -> Self {
        let last = self.more.last_mut().unwrap_or(&mut self.first);
        match (last, next) {
            (Pattern::Cases(cases), Pattern::Cases(next)) if !cases.meet(&next) => {
                cases.more.extend(next);
            }
            (_, next) => self.more.push(next),
        }
        self
    }
}

#[derive(Default)]
struct Covered {
    constants: HashSet<Constant>,
    constructors: HashSet<Constructor>,
    variants: HashSet<ExportedName>,
}

impl Covered {
    fn has(&self, case: &Case<Inferred>) -> bool {
        match case {
            Case::Constant(value) => self.constants.contains(value.value()),
            Case::Range(_) | Case::Parts { .. } => false,
            Case::Constructed(constructed) => {
                self.constructors.contains(&constructed.constructor())
            }
            Case::Variant { name, .. } => self.variants.contains(name),
        }
    }

    fn add(&mut self, case: &Case<Inferred>) {
        match case {
            Case::Constant(value) => {
                self.constants.insert(value.value().clone());
            }
            Case::Variant { name, inside, .. } if inside.is_empty() => {
                self.variants.insert(name.clone());
            }
            Case::Variant { .. } | Case::Range(_) | Case::Parts { .. } => {}
            Case::Constructed(constructed) => match constructed.payload().map(Box::as_ref) {
                None | Some(Pattern::Anything(_)) => {
                    self.constructors.insert(constructed.constructor());
                }
                Some(Pattern::Cases(_)) => {}
            },
        }
    }

    fn add_new(&mut self, cases: impl IntoIterator<Item = Case<Inferred>>) -> Vec<Case<Inferred>> {
        let new = cases.into_iter().filter(|case| {
            let is_new = !self.has(case);
            self.add(case);
            is_new
        });
        new.collect()
    }
}

struct ReachedArm<P> {
    pattern: P,
    body: Evaluated,
    reads: Vec<LocalId>,
}

type OpenTried = Tried<Inferred, Unknown>;

struct Reached {
    arms: Vec<ReachedArm<OpenTried>>,
    last: ReachedArm<Pattern<Inferred>>,
}

impl Reached {
    fn new(arms: impl IntoIterator<Item = WrittenArm>) -> Option<Self> {
        let start = (Vec::new(), Covered::default());
        let reached = arms
            .into_iter()
            .try_fold(start, |(mut arms, mut covered), arm| {
                let WrittenArm {
                    alternatives,
                    body,
                    reads,
                    ..
                } = arm;
                let tried = match alternatives {
                    Alternatives::Unguarded(pattern @ Pattern::Anything(_)) => {
                        let last = ReachedArm {
                            pattern,
                            body,
                            reads,
                        };
                        return ControlFlow::Break(Reached { arms, last });
                    }
                    Alternatives::Unguarded(Pattern::Cases(cases)) => {
                        AtLeastOne::new(covered.add_new(cases)).map(Tried::Cases)
                    }
                    Alternatives::Guarded { tries, guard } => {
                        let tries = tries.into_iter().filter_map(|pattern| match pattern {
                            Pattern::Anything(bindings) => Some(Pattern::Anything(bindings)),
                            Pattern::Cases(cases) => {
                                let cases = cases.into_iter().filter(|case| !covered.has(case));
                                AtLeastOne::new(cases).map(Pattern::Cases)
                            }
                        });
                        AtLeastOne::new(tries).map(|tries| Tried::Guarded { tries, guard })
                    }
                };
                arms.extend(tried.map(|pattern| ReachedArm {
                    pattern,
                    body,
                    reads,
                }));
                ControlFlow::Continue((arms, covered))
            });
        match reached {
            ControlFlow::Break(reached) => Some(reached),
            ControlFlow::Continue((arms, _)) => Reached::without_last_guards(arms),
        }
    }

    fn without_last_guards(mut arms: Vec<ReachedArm<OpenTried>>) -> Option<Self> {
        let ReachedArm {
            pattern,
            body,
            reads,
        } = arms.pop()?;
        match pattern {
            Tried::Cases(cases) => {
                let pattern = Pattern::Cases(cases);
                let last = ReachedArm {
                    pattern,
                    body,
                    reads,
                };
                Some(Reached { arms, last })
            }
            Tried::Guarded { .. } => Reached::without_last_guards(arms),
        }
    }
}

impl Inference<'_> {
    pub(super) fn matching(
        &mut self,
        line: usize,
        subject: &syntax::Expr,
        arms: &[syntax::Arm],
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let line_of_subject = subject.line;
        let (subject, matched) = self.subject_of(subject, None)?;
        let [first, more @ ..] = arms else {
            return Ok(Evaluated {
                statements: vec![discarded(subject), Statement::Impossible],
                end: End::Never(self.flow.stops()),
            });
        };
        let after = self.flow.point();
        let (first, float_tests) = self.arm(first, matched, after, expected)?;
        let more = more
            .iter()
            .map(|arm| self.arm(arm, matched, after, expected));
        let more: Vec<(WrittenArm, Vec<FloatTest>)> = more.collect::<Result<_, _>>()?;
        self.flow.goes_on_at(after);
        let (more, float_tests_of_more): (Vec<WrittenArm>, Vec<_>) = more.into_iter().unzip();
        let float_tests = [float_tests].into_iter().chain(float_tests_of_more);
        let float_tests = float_tests.flatten().collect();
        self.float_tests_of_matches.push(float_tests);
        let ends = [&first].into_iter().chain(&more);
        let ends: Vec<End<Inferred>> = ends.map(|arm| arm.body.ty()).collect();
        let mut alike = |arm: WrittenArm| {
            let end = self.behind_as_few_layers(arm.line, &ends, arm.body.end)?;
            let body = Evaluated { end, ..arm.body };
            Ok(WrittenArm { body, ..arm })
        };
        let first = alike(first)?;
        let more = more.into_iter().map(alike);
        let more: Vec<WrittenArm> = more.collect::<Result<_, _>>()?;
        let alternatives = [&first]
            .into_iter()
            .chain(&more)
            .map(|arm| &arm.alternatives);
        let bound: Vec<LocalId> = alternatives.flat_map(Alternatives::bindings).collect();
        let subject = self.opened_by(line_of_subject, subject, &bound)?;
        let end = more.iter().try_fold(first.body.ty(), |end, arm| {
            self.joined(arm.line, end, arm.body.ty())
        })?;

        let reached = Reached::new([first].into_iter().chain(more));
        let Some(Reached { arms, last }) = reached else {
            let construct = "guard on every arm of";
            let name = "match".to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        };
        self.reads.extend(last.reads);
        let pattern = match last.pattern {
            pattern @ Pattern::Anything(_) if arms.is_empty() => {
                let bound = match pattern.whole() {
                    Whole::Unnamed => {
                        let local = self.hidden(subject.ty);
                        let init = Some(subject);
                        Statement::Let(Let { local, init })
                    }
                    Whole::Named(_) | Whole::TakenApart => self.bound(pattern, subject),
                };
                let statements = [bound].into_iter().chain(last.body.statements);
                return Ok(Evaluated {
                    statements: statements.collect(),
                    end: last.body.end,
                });
            }
            pattern => pattern,
        };
        let arms = arms.into_iter().map(|arm| {
            self.reads.extend(arm.reads);
            Arm {
                tried: arm.pattern,
                body: arm.body.into(),
            }
        });
        let control = Control::Match {
            subject: Box::new(subject),
            arms: arms.collect(),
            last: LastArm {
                pattern,
                body: last.body.into(),
            },
        };
        Ok(Evaluated::of(control, end))
    }

    fn arm(
        &mut self,
        source: &syntax::Arm,
        subject: Matched,
        after: Point,
        expected: Option<Inferred>,
    ) -> Result<(WrittenArm, Vec<FloatTest>), Error> {
        let outside = self.visible.len();
        let reads_before = std::mem::take(&mut self.reads);
        let guard = source.guard.as_ref();
        let next = self.flow.point();
        self.flow.may_go_to(next);
        let (alternatives, float_tests) = self.guarded(&source.alternatives, guard, subject)?;
        self.flow.may_go_to(next);
        self.only_read_in_guard(outside);
        let body = self.evaluated(&source.value, expected)?;
        self.flow.may_go_to(after);
        self.flow.goes_on_at(next);
        let reads = std::mem::replace(&mut self.reads, reads_before);
        self.visible.truncate(outside);
        let arm = WrittenArm {
            line: source.value.line,
            alternatives,
            body,
            reads,
        };
        Ok((arm, float_tests))
    }

    fn is_same_each_time(&self, guard: &OpenExpr) -> bool {
        match &guard.kind {
            Kind::Bool(_)
            | Kind::Integer { .. }
            | Kind::Float(_)
            | Kind::Character(_)
            | Kind::Byte(_)
            | Kind::Text(_)
            | Kind::Local(_)
            | Kind::Unit(_)
            | Kind::Constant(_) => true,
            Kind::Borrow(operand)
            | Kind::Dereference(operand)
            | Kind::Unboxed(operand)
            | Kind::Not(operand)
            | Kind::Negative(operand)
            | Kind::Cast(operand)
            | Kind::Field {
                receiver: operand, ..
            } => self.is_same_each_time(operand),
            Kind::Arithmetic { left, right, .. } => {
                self.is_same_each_time(left) && self.is_same_each_time(right)
            }
            Kind::Binary { left, right, .. } => {
                let (_, compared) = self.unknowns.behind(left.ty);
                let runs_no_code = matches!(
                    compared,
                    Value::Bool
                        | Value::Integer(_)
                        | Value::OpenInteger(_)
                        | Value::Float(_)
                        | Value::OpenFloat(_)
                        | Value::Char
                        | Value::Str
                        | Value::String
                );
                runs_no_code && self.is_same_each_time(left) && self.is_same_each_time(right)
            }
            _ => false,
        }
    }

    pub(super) fn only_read_in_guard(&mut self, outside: usize) {
        let bound = &self.visible[outside..];
        self.read_in_guards
            .extend(self.reads.iter().filter(|read| bound.contains(read)));
        self.reads.retain(|read| !bound.contains(read));
    }

    pub(super) fn guarded(
        &mut self,
        alternatives: &AtLeastOne<syntax::Pattern>,
        guard: Option<&syntax::Expr>,
        subject: Matched,
    ) -> Result<(Alternatives, Vec<FloatTest>), Error> {
        let outside = self.visible.len();
        self.repeats = guard.map(|_| Repeats::default());
        let pattern = self.pattern(alternatives, subject, outside)?;
        let float_tests = std::mem::take(&mut self.float_tests);
        let repeats = self.repeats.take();
        let Some((guard, repeats)) = guard.zip(repeats) else {
            return Ok((Alternatives::Unguarded(pattern), float_tests));
        };
        let start = self.flow.point();
        self.flow.goes_to(start);
        let guard = Box::new(self.typed(guard, Inferred::Value(Value::Bool))?);
        let runs_once = match repeats {
            Repeats::Never => true,
            Repeats::Unnamed => self.is_same_each_time(&guard),
            Repeats::Named => false,
        };
        let float_tests = float_tests.into_iter().flat_map(|test| {
            let alternatives = match runs_once {
                true => vec![test.alternatives],
                false => test
                    .alternatives
                    .map(AtLeastOne::only)
                    .into_iter()
                    .collect(),
            };
            let place = test.place;
            alternatives.into_iter().map(move |alternatives| FloatTest {
                place: place.clone(),
                alternatives,
                is_alone: false,
            })
        });
        let float_tests = float_tests.collect();
        if runs_once {
            let tries = AtLeastOne::only(pattern);
            return Ok((Alternatives::Guarded { tries, guard }, float_tests));
        }
        self.flow.may_go_to(start);
        let bound = self.bound.len();
        let tried = leaves(alternatives).map(|leaf| self.alternative(&leaf, subject, outside));
        let tried = tried.transposed()?;
        self.bound.truncate(bound);
        self.float_tests.clear();
        let more = tried.more.into_iter();
        let tries = more.fold(AtLeastOne::only(tried.first), AtLeastOne::tried_before);
        Ok((Alternatives::Guarded { tries, guard }, float_tests))
    }

    pub(super) fn refused_zero(&self, solution: &Solution) -> Option<Error> {
        self.float_tests_of_matches.iter().find_map(|tests| {
            let zeros = tests.iter().filter_map(|test| test.of_zero(solution));
            let zeros: Vec<ZeroTest> = zeros.collect();
            let mut positions = zeros.iter().enumerate();
            let refused =
                positions.find(|(position, zero)| zero.is_left_out_after(&zeros[..*position]));
            let (_, ZeroTest { first, .. }) = refused?;
            let construct = "zero after a zero of the other sign at the same place";
            let name = first.written.clone();
            let reason = Reason::Meaning { construct, name };
            let line = first.line;
            Some(Error { line, reason })
        })
    }

    pub(super) fn pattern(
        &mut self,
        alternatives: &AtLeastOne<impl Borrow<syntax::Pattern>>,
        matched: Matched,
        outside: usize,
    ) -> Result<Pattern<Inferred>, Error> {
        let tests_before = self.float_tests.len();
        let first = self.alternative(alternatives.first.borrow(), matched, outside)?;
        let mut more = alternatives.more.iter().map(Borrow::borrow);
        let pattern = more.try_fold(first, |found, alternative| {
            let next = self.alternative(alternative, matched, outside)?;
            if let Some(repeats) = &mut self.repeats
                && found.meets(&next)
            {
                let more = match next.bindings().is_empty() {
                    true => Repeats::Unnamed,
                    false => Repeats::Named,
                };
                *repeats = (*repeats).max(more);
            }
            match (found, next) {
                (Pattern::Cases(cases), Pattern::Cases(next)) => {
                    Ok(Pattern::Cases(cases.followed_by(next)))
                }
                (Pattern::Anything(bindings), _) => Ok(Pattern::Anything(bindings)),
                (Pattern::Cases(cases), Pattern::Anything(bindings)) => {
                    let is_same = |binding| {
                        let mut cases = cases.iter();
                        cases.all(|case| {
                            matches!(case, Case::Parts { bindings, .. } if bindings.contains(binding))
                        })
                    };
                    let moved = bindings.iter().find(|binding| !is_same(binding));
                    match moved.filter(|_| self.repeats.is_none()) {
                        None => Ok(Pattern::Anything(bindings)),
                        Some(binding) => {
                            let construct = "another place in the last alternative for";
                            let name = self.locals[binding.local.0].0.clone();
                            let reason = Reason::Meaning { construct, name };
                            let line = alternative.line;
                            Err(Error { line, reason })
                        }
                    }
                }
            }
        })?;
        let tested = self.float_tests.split_off(tests_before);
        if let (Pattern::Anything(_), None) = (&pattern, self.repeats) {
            return Ok(pattern);
        }
        let (here, inside): (Vec<_>, Vec<_>) =
            tested.into_iter().partition(|test| test.place.is_empty());
        let here = here.into_iter().flat_map(|test| test.alternatives);
        let here = AtLeastOne::new(here).map(|alternatives| FloatTest {
            place: Vec::new(),
            alternatives,
            is_alone: true,
        });
        self.float_tests.extend(here.into_iter().chain(inside));
        Ok(pattern)
    }

    pub(super) fn alternative(
        &mut self,
        source: &syntax::Pattern,
        matched: Matched,
        outside: usize,
    ) -> Result<Pattern<Inferred>, Error> {
        let line = source.line;
        let unsupported = |construct, name: &str| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        };
        let behind = matched.behind_references(&self.unknowns);
        let expected = behind.ty;
        let (value, case) = match &source.form {
            syntax::PatternForm::Wildcard => return Ok(Pattern::Anything(Vec::new())),
            syntax::PatternForm::Grouped(alternatives) => {
                return self.pattern(alternatives, matched, outside);
            }
            syntax::PatternForm::Reference(inside) => {
                let (ty, mode) = match self.unknowns.found(matched.ty) {
                    Inferred::Reference(slot) => (Inferred::Value(Value::Open(slot)), Mode::Owned),
                    Inferred::Value(_) | Inferred::MutableReference(_) => {
                        let ty = self.unknowns.open(line);
                        let reference = self.unknowns.reference(line, ty);
                        self.same(line, matched.ty, reference)?;
                        (ty, Mode::Owned)
                    }
                };
                let behind = Matched {
                    ty,
                    mode,
                    ..matched
                };
                self.copied_from_behind(line, ty);
                return self.alternative(inside, behind, outside);
            }
            syntax::PatternForm::MutableReference(inside) => {
                let ty = self.unknowns.open(line);
                let reference = self.unknowns.mutable_reference(line, ty);
                self.same(line, matched.ty, Inferred::MutableReference(reference))?;
                let mode = Mode::Owned;
                let behind = Matched {
                    ty,
                    mode,
                    ..matched
                };
                return self.alternative(inside, behind, outside);
            }
            syntax::PatternForm::Captured {
                capture,
                name,
                inside,
            } => {
                let path = Vec::new();
                let local = self.captured_by((line, name), *capture, matched, outside)?;
                let whole = Binding { path, local };
                return Ok(match self.alternative(inside, matched, outside)? {
                    Pattern::Anything(bindings) => {
                        Pattern::Anything([whole].into_iter().chain(bindings).collect())
                    }
                    Pattern::Cases(cases) => {
                        let path = Vec::new();
                        let cases = Box::new(cases);
                        let parts = Case::Parts {
                            bindings: vec![whole],
                            inside: AtLeastOne::only(Inside { path, cases }),
                        };
                        Pattern::Cases(AtLeastOne::only(parts))
                    }
                });
            }
            syntax::PatternForm::Binding(name) => {
                let is_case = match self.types().named(Namespace::Values, &[name]) {
                    NamedItem::Library(library) => Constructor::new(&library).is_some(),
                    NamedItem::Variant(..)
                    | NamedItem::Defined(_)
                    | NamedItem::Constant(_)
                    | NamedItem::ConstantOfBlock(_)
                    | NamedItem::LibraryConstant(..)
                    | NamedItem::IntErrorKind(_) => true,
                    NamedItem::Module(_)
                    | NamedItem::Trait(_)
                    | NamedItem::Function(_)
                    | NamedItem::LibraryFunction(_) => false,
                };
                if is_case {
                    let text = name.clone();
                    let path = syntax::Path::from(syntax::Name { line, text });
                    let fields = syntax::Fields::Unit;
                    let form = syntax::PatternForm::Path { path, fields };
                    return self.alternative(&syntax::Pattern { line, form }, matched, outside);
                }
                let path = Vec::new();
                let capture = syntax::Capture::Itself;
                let local = self.captured_by((line, name), capture, matched, outside)?;
                return Ok(Pattern::Anything(vec![Binding { path, local }]));
            }
            syntax::PatternForm::Tuple(written) => {
                let parts = written.iter().filter_map(|listed| match listed {
                    syntax::Listed::Field(_) => Some(None),
                    syntax::Listed::Rest => None,
                });
                let slots = match (self.unknowns.found(expected), AtLeastOne::new(parts)) {
                    (Inferred::Value(Value::Tuple(slots)), _) => slots,
                    (_, None) => {
                        self.coerce(line, Inferred::UNIT, expected)?;
                        return Ok(Pattern::Anything(Vec::new()));
                    }
                    (_, Some(parts)) => {
                        let slots = self.unknowns.tuple(line, parts);
                        let ty = Inferred::Value(Value::Tuple(slots));
                        self.coerce(line, ty, expected)?;
                        slots
                    }
                };
                let declared = positions(slots);
                let written = in_order(line, &written_tuple(declared.len()), &declared, written)?;
                let (bindings, inside) = self.fields_of(written, behind, outside)?;
                return Ok(match AtLeastOne::new(inside) {
                    None => Pattern::Anything(bindings),
                    Some(inside) => {
                        Pattern::Cases(AtLeastOne::only(Case::Parts { bindings, inside }))
                    }
                });
            }
            syntax::PatternForm::Bool(value) => (
                Value::Bool,
                Case::Constant(Fixed::Written(Constant::Bool(*value))),
            ),
            syntax::PatternForm::Literal(literal) => {
                let (ty, value) = self.literal(line, literal)?;
                (ty, Case::Constant(Fixed::Written(value)))
            }
            syntax::PatternForm::Range(range) => {
                let (ty, range) = self.range(line, range)?;
                (ty, Case::Range(range))
            }
            syntax::PatternForm::Text(value) => {
                let value = Fixed::Written(Constant::Text(value.clone()));
                (Value::Str, Case::Constant(value))
            }
            syntax::PatternForm::Path {
                path,
                fields: syntax::Fields::Unit,
            } if let Some((ty, value)) = self.known(line, path)? => (ty, Case::Constant(value)),
            syntax::PatternForm::Path { path, fields } => {
                let namespace = match fields {
                    syntax::Fields::Named(_) => Namespace::Types,
                    syntax::Fields::Unit | syntax::Fields::Tuple(_) => Namespace::Values,
                };
                let built = self.built(line, (namespace, path), Some(expected))?;
                let Some((ty, variant)) = built else {
                    let construct = match path.of {
                        Some(_) => "path",
                        None => "pattern",
                    };
                    return unsupported(construct, &path.to_string());
                };
                let written = |declared| match fields {
                    syntax::Fields::Named(written) => with_names(declared, written),
                    syntax::Fields::Tuple(written) => {
                        in_order(line, &path.last.name.text, declared, written)
                    }
                    syntax::Fields::Unit => in_order(line, &path.last.name.text, declared, &[]),
                };
                let case = match variant {
                    OpenVariant::Unit(name) => {
                        written(&[])?;
                        Case::Constant(Fixed::Written(Constant::Unit(name)))
                    }
                    OpenVariant::Struct(_, declared) => {
                        self.coerce(line, Inferred::Value(ty), expected)?;
                        let (bindings, inside) =
                            self.fields_of(written(&declared)?, behind, outside)?;
                        return Ok(match AtLeastOne::new(inside) {
                            None => Pattern::Anything(bindings),
                            Some(inside) => {
                                Pattern::Cases(AtLeastOne::only(Case::Parts { bindings, inside }))
                            }
                        });
                    }
                    OpenVariant::WithFields(name, declared) => {
                        if let Presence::InCaseBehindBox = behind.presence {
                            let construct =
                                "pattern of an enum behind a struct that contains itself";
                            return unsupported(construct, &path.to_string());
                        }
                        let written = written(&declared)?;
                        let behind = behind.in_case();
                        let provenance = behind.provenance.held(self.holding(ty));
                        let behind = behind.from(provenance);
                        let tests_before = self.float_tests.len();
                        let (bindings, inside) = self.fields_of(written, behind, outside)?;
                        for test in &mut self.float_tests[tests_before..] {
                            test.place.push(name.clone());
                        }
                        Case::Variant {
                            of: Inferred::Value(ty),
                            name,
                            bindings,
                            inside,
                        }
                    }
                    OpenVariant::Constructed(constructed) => {
                        let written = match fields {
                            syntax::Fields::Unit => &[][..],
                            syntax::Fields::Tuple(written) => written,
                            syntax::Fields::Named(written) => match written.first() {
                                None => &[][..],
                                Some(syntax::Listed::Rest) => &[syntax::Listed::Rest],
                                Some(syntax::Listed::Field((name, _))) => {
                                    let line = name.line;
                                    let construct = "field";
                                    let name = name.text.clone();
                                    let reason = Reason::Meaning { construct, name };
                                    return Err(Error { line, reason });
                                }
                            },
                        };
                        self.construction_pattern(line, constructed, written, behind, outside)?
                    }
                };
                (ty, case)
            }
        };
        let floats = WrittenFloats::new(source, &case, Inferred::Value(value));
        self.float_tests.extend(floats.map(|floats| FloatTest {
            place: Vec::new(),
            alternatives: AtLeastOne::only(floats),
            is_alone: true,
        }));
        let ty = match value {
            Value::Str => self.unknowns.reference(line, Inferred::Value(Value::Str)),
            value => Inferred::Value(value),
        };
        self.coerce(line, ty, expected)?;
        Ok(Pattern::Cases(AtLeastOne::only(case)))
    }

    fn holding(&self, value: Value) -> Holding {
        match value {
            Value::Defined(id, _)
                if let resolve::Inside::Variants(variants) =
                    &self.items.declarations[id.0].inside
                    && variants.len() > 1 =>
            {
                Holding::ByCopy
            }
            _ => Holding::Apart,
        }
    }

    fn captured_by(
        &mut self,
        (line, name): (usize, &str),
        capture: syntax::Capture,
        matched: Matched,
        outside: usize,
    ) -> Result<LocalId, Error> {
        if matched.provenance.holding == Holding::InMap
            && let Inferred::Value(Value::Option(inside)) = self.unknowns.found(matched.ty)
            && self.is_mutable(Inferred::Value(Value::Open(inside)))
        {
            let construct = "mutable reference inside";
            let name = "Option".to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        let to = match (capture, matched.mode) {
            (syntax::Capture::MutableReference, _) | (syntax::Capture::Itself, Mode::Changing) => {
                matched.ty
            }
            (syntax::Capture::Itself, Mode::Borrowed) | (syntax::Capture::Reference, _) => {
                let ty = match matched.ty {
                    Inferred::Value(Value::Open(slot)) => Inferred::Reference(slot),
                    ty => self.unknowns.reference(line, ty),
                };
                return self.introduce(line, name, ty, outside);
            }
            (syntax::Capture::Itself, Mode::Owned) | (syntax::Capture::Value, _) => {
                match self.unknowns.found(matched.ty) {
                    Inferred::MutableReference(to) => Inferred::Value(Value::Open(to)),
                    _ => return self.introduce(line, name, matched.ty, outside),
                }
            }
        };
        let reference = self.unknowns.mutable_reference(line, to);
        let ty = Inferred::MutableReference(reference);
        let local = self.introduce(line, name, ty, outside)?;
        let provenance = matched.provenance;
        self.bound.push(Bound {
            line,
            local,
            reference,
            provenance,
        });
        if provenance.holding > Holding::InPlace {
            self.copied.insert(local, provenance);
        }
        Ok(local)
    }

    fn number(&mut self, line: usize, source: &syntax::Number) -> Result<(Value, Number), Error> {
        let suffix = source.suffix.as_ref().map(|suffix| {
            integer(suffix).ok_or_else(|| {
                let construct = "type";
                let name = suffix.clone();
                let reason = Reason::Meaning { construct, name };
                Error { line, reason }
            })
        });
        let ty = self.unknowns.integer(suffix.transpose()?);
        let magnitude = source.magnitude;
        let sign = match magnitude {
            0 => Sign::Positive,
            _ => source.sign,
        };
        Ok((Value::OpenInteger(ty), Number::Digits { sign, magnitude }))
    }

    fn known(
        &mut self,
        line: usize,
        path: &syntax::Path,
    ) -> Result<Option<(Value, Fixed<Constant>)>, Error> {
        let Some(constant) = self.constant(line, path)? else {
            return Ok(None);
        };
        let value = self.values.known(&constant.kind).ok_or_else(|| {
            let construct = "constant in a pattern";
            let name = path.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        })?;
        let (_, ty) = self.unknowns.behind(constant.ty);
        let value = match constant.kind {
            Kind::Constant(name) => Fixed::Named(Box::new(name), value),
            _ => Fixed::Written(value),
        };
        Ok(Some((ty, value)))
    }

    fn literal(
        &mut self,
        line: usize,
        source: &syntax::Literal,
    ) -> Result<(Value, Constant), Error> {
        Ok(match source {
            syntax::Literal::Integer(number) => {
                let (ty, number) = self.number(line, number)?;
                (ty, Constant::Integer(number))
            }
            syntax::Literal::Float(syntax::Float { value, suffix, .. }) => {
                let ty = self.open_float(line, suffix.as_ref())?;
                (ty, Constant::Float(value.clone()))
            }
            syntax::Literal::Character(character) => (Value::Char, Constant::Character(*character)),
            syntax::Literal::Byte(value) => {
                let number = Number::Byte(*value);
                (Value::Integer(Integer::U8), Constant::Integer(number))
            }
        })
    }

    fn range(
        &mut self,
        line: usize,
        source: &Range<syntax::RangeEnd>,
    ) -> Result<(Value, Ends), Error> {
        let ends = source.try_map(|end| match end {
            syntax::RangeEnd::Literal(literal) => {
                let (ty, value) = self.literal(line, literal)?;
                Ok((ty, Fixed::Written(value)))
            }
            syntax::RangeEnd::Path(path) => self.known(line, path)?.ok_or_else(|| {
                let construct = "end of a range in a pattern";
                let name = path.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line, reason }
            }),
        })?;
        let (Range::From((_, end)) | Range::To { end: (_, end), .. }) = &ends;
        Ok(match end.value() {
            Constant::Integer(_) => {
                let ty = Value::OpenInteger(self.unknowns.integer(None));
                let ends = self.ends(line, ty, &ends, |end| match end {
                    Constant::Integer(number) => Some(*number),
                    _ => None,
                });
                (ty, Ends::Integers(ends?))
            }
            Constant::Float(_) => {
                let ty = self.open_float(line, None)?;
                let ends = self.ends(line, ty, &ends, |end| match end {
                    Constant::Float(value) => Some(value.clone()),
                    _ => None,
                });
                (ty, Ends::Floats(ends?))
            }
            Constant::Character(_) => {
                let ends = self.ends(line, Value::Char, &ends, |end| match end {
                    Constant::Character(character) => Some(*character),
                    _ => None,
                });
                (Value::Char, Ends::Characters(ends?))
            }
            Constant::Bool(_) | Constant::Text(_) | Constant::Unit(_) => {
                let reason = Reason::Types;
                return Err(Error { line, reason });
            }
        })
    }

    fn ends<End>(
        &mut self,
        line: usize,
        ty: Value,
        ends: &Range<(Value, Fixed<Constant>)>,
        known: impl Fn(&Constant) -> Option<End>,
    ) -> Result<Range<Fixed<End>>, Error> {
        ends.try_map(|(of_end, end)| {
            let reason = Reason::Types;
            let end = end.try_map(&known).ok_or(Error { line, reason })?;
            self.coerce(line, Inferred::Value(*of_end), Inferred::Value(ty))?;
            Ok(end)
        })
    }

    fn construction_pattern(
        &mut self,
        line: usize,
        constructed: Constructed<Slot, Slot>,
        written: &[syntax::Listed<AtLeastOne<syntax::Pattern>>],
        behind: Matched,
        outside: usize,
    ) -> Result<Case<Inferred>, Error> {
        let name = constructed.constructor().name();
        let declared: Vec<&Slot> = constructed.payload().into_iter().collect();
        let written = in_order(line, name, &declared, written)?;
        let pattern = match written.first() {
            None => Pattern::Anything(Vec::new()),
            Some((slot, alternatives)) => {
                let payload = Matched {
                    ty: Inferred::Value(Value::Open(***slot)),
                    ..behind.in_case()
                };
                let tests_before = self.float_tests.len();
                let pattern = self.pattern_of_part(payload, alternatives, outside)?;
                for test in &mut self.float_tests[tests_before..] {
                    test.place.push(ExportedName::from(name));
                }
                pattern
            }
        };
        Ok(Case::Constructed(
            constructed.map(|_| Box::new(pattern), |_| ()),
        ))
    }

    fn pattern_of_part(
        &mut self,
        part: Matched,
        alternatives: &AtLeastOne<syntax::Pattern>,
        outside: usize,
    ) -> Result<Pattern<Inferred>, Error> {
        let is_pointer = match self.unknowns.found(part.ty) {
            Inferred::MutableReference(to) => {
                self.unknowns.sized(to).is_some() && part.provenance.holding != Holding::InMap
            }
            Inferred::Reference(_) | Inferred::Value(_) => false,
        };
        if !is_pointer {
            return self.pattern(alternatives, part, outside);
        }
        let part = part.from(part.provenance.behind_part());
        let pattern = self.pattern(alternatives, part, outside)?;
        if let Whole::Named(local) = pattern.whole() {
            self.replaced_behind.insert(local);
        }
        Ok(match pattern {
            Pattern::Anything(bindings) => {
                let bindings = bindings.into_iter().map(|Binding { path, local }| {
                    let path = [Inward::Behind].into_iter().chain(path).collect();
                    Binding { path, local }
                });
                Pattern::Anything(bindings.collect())
            }
            Pattern::Cases(cases) => {
                let path = vec![Inward::Behind];
                let cases = Box::new(cases);
                let bindings = Vec::new();
                let inside = AtLeastOne::only(Inside { path, cases });
                Pattern::Cases(AtLeastOne::only(Case::Parts { bindings, inside }))
            }
        })
    }

    fn fields_of(
        &mut self,
        written: Written<'_>,
        behind: Matched,
        outside: usize,
    ) -> Result<(Vec<Binding>, Vec<Inside<Inferred>>), Error> {
        let tests_before = self.float_tests.len();
        let patterns = written.into_iter().map(|(field, alternatives)| {
            let tests_before = self.float_tests.len();
            let pattern = self.pattern_of_part(behind.field(field), alternatives, outside)?;
            for test in &mut self.float_tests[tests_before..] {
                test.place.push(field.stored.name.clone());
            }
            Ok((Inward::Field(field.stored.clone()), pattern))
        });
        let patterns: Vec<_> = patterns.collect::<Result<_, _>>()?;
        let start = (Vec::new(), Vec::new());
        let patterns = patterns.into_iter();
        let (bindings, inside) =
            patterns.fold(start, |(mut bindings, mut inside), (field, pattern)| {
                match pattern {
                    Pattern::Anything(found) => {
                        bindings.extend(found.into_iter().map(|binding| Binding {
                            path: [field.clone()].into_iter().chain(binding.path).collect(),
                            local: binding.local,
                        }));
                    }
                    Pattern::Cases(cases) => {
                        let path = vec![field];
                        let cases = Box::new(cases);
                        inside.push(Inside { path, cases });
                    }
                }
                (bindings, inside)
            });
        if inside.len() > 1 {
            for test in &mut self.float_tests[tests_before..] {
                test.is_alone = false;
            }
        }
        Ok((bindings, inside))
    }

    fn introduce(
        &mut self,
        line: usize,
        name: &str,
        ty: Inferred,
        outside: usize,
    ) -> Result<LocalId, Error> {
        let mut bound = self.visible[outside..].iter();
        let bound = bound.find(|id| self.locals[id.0].0 == name).copied();
        if let Some(local) = bound {
            self.coerce(line, ty, self.locals[local.0].1)?;
            return Ok(local);
        }
        let local = LocalId(self.locals.len());
        self.locals.push((name.to_string(), ty));
        self.visible.push(local);
        self.flow.takes(Event::NewValue { of: local });
        Ok(local)
    }
}

pub(super) type Written<'a, T = OpenField> = Vec<(&'a T, &'a AtLeastOne<syntax::Pattern>)>;

pub(super) fn in_order<'a, T>(
    line: usize,
    variant: &str,
    declared: &'a [T],
    written: &'a [syntax::Listed<AtLeastOne<syntax::Pattern>>],
) -> Result<Written<'a, T>, Error> {
    let given = |listed: &'a [syntax::Listed<AtLeastOne<syntax::Pattern>>]| {
        let given = listed.iter().filter_map(|listed| match listed {
            syntax::Listed::Field(inside) => Some(inside),
            syntax::Listed::Rest => None,
        });
        given.collect::<Vec<_>>()
    };
    let is_rest = |listed| matches!(listed, &syntax::Listed::Rest);
    let rest = written.iter().position(is_rest);
    let (start, end) = written.split_at(rest.unwrap_or(written.len()));
    let (start, end) = (given(start), given(end));
    let omitted = declared.len().checked_sub(start.len() + end.len());
    match (rest, omitted) {
        (Some(_), Some(omitted)) | (None, Some(omitted @ 0)) => {
            let declared_at_end = declared.iter().skip(start.len() + omitted);
            let start = declared.iter().zip(start);
            Ok(start.chain(declared_at_end.zip(end)).collect())
        }
        (None, Some(_)) | (_, None) => Err(Error {
            line,
            reason: Reason::Meaning {
                construct: "number of fields for",
                name: variant.to_string(),
            },
        }),
    }
}

fn with_names<'a>(
    declared: &'a [OpenField],
    written: &'a [syntax::Listed<(syntax::Name, AtLeastOne<syntax::Pattern>)>],
) -> Result<Written<'a>, Error> {
    let given = written.iter().filter_map(|listed| match listed {
        syntax::Listed::Field(field) => Some(field),
        syntax::Listed::Rest => None,
    });
    let found = given.map(|(name, inside)| {
        let mut declared = declared.iter();
        let field = declared.find(|field| field.rust_name == name.text);
        let field = field.ok_or_else(|| Error {
            line: name.line,
            reason: Reason::Meaning {
                construct: "field",
                name: name.text.clone(),
            },
        })?;
        Ok((field, inside))
    });
    found.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;
    use crate::primitive::Integer;
    use crate::program::Invoked;
    use crate::program::{
        Block, Call, Callee, Expr, Function, Kind, StoredField, Type, TypeId, Usage,
    };
    use crate::resolve::resolve;
    use std::rc::Rc;

    #[test]
    fn when_matching_with_each_pattern_then_returns_the_cases_it_covers() {
        let name = |text: &str| ExportedName::from(text);
        let integer = |sign, magnitude| {
            Case::Constant(Fixed::Written(Constant::Integer(Number::Digits {
                sign,
                magnitude,
            })))
        };
        let at = |magnitude| {
            Fixed::Written(Number::Digits {
                sign: Sign::Positive,
                magnitude,
            })
        };
        let to = |start, limit, end| {
            let range = Range::To { start, limit, end };
            Case::Range(Ends::Integers(range))
        };
        let character = |value| Case::Constant(Fixed::Written(Constant::Character(value)));
        let bool = |value| Case::Constant(Fixed::Written(Constant::Bool(value)));
        let text = |value: &str| Case::Constant(Fixed::Written(Constant::Text(value.to_string())));
        let unit = |text| Case::Constant(Fixed::Written(Constant::Unit(name(text))));
        let variant = |text, inside| Case::Variant {
            of: Type::Defined(TypeId(1), vec![]),
            name: name(text),
            bindings: vec![],
            inside,
        };
        let one = || integer(Sign::Positive, 1);
        let two = || integer(Sign::Positive, 2);
        let at_field = |text: &str| {
            vec![Inward::Field(StoredField {
                name: name(text),
                storage: Storage::Direct,
            })]
        };
        let field = |text, case| Inside {
            path: at_field(text),
            cases: Box::new(AtLeastOne::only(case)),
        };
        let either = |first, second| AtLeastOne {
            first,
            more: vec![second],
        };
        let cases = [
            ("i8", "1", AtLeastOne::only(one())),
            ("i8", "-1i8", AtLeastOne::only(integer(Sign::Negative, 1))),
            ("i8", "-0", AtLeastOne::only(integer(Sign::Positive, 0))),
            ("i8", "1 | 2", either(one(), two())),
            (
                "i8",
                "1..=2",
                AtLeastOne::only(to(Some(at(1)), Limit::Included, at(2))),
            ),
            (
                "i8",
                "-0..2",
                AtLeastOne::only(to(Some(at(0)), Limit::Excluded, at(2))),
            ),
            (
                "i8",
                "..=2i8",
                AtLeastOne::only(to(None, Limit::Included, at(2))),
            ),
            ("&i8", "1..", {
                AtLeastOne::only(Case::Range(Ends::Integers(Range::From(at(1)))))
            }),
            (
                "char",
                "'a' | '\\n'",
                either(character('a'), character('\n')),
            ),
            ("char", "'a'..", {
                AtLeastOne::only(Case::Range(Ends::Characters(Range::From(Fixed::Written(
                    'a',
                )))))
            }),
            ("bool", "true", AtLeastOne::only(bool(true))),
            ("&str", "\"a\"", AtLeastOne::only(text("a"))),
            ("U", "U::A", AtLeastOne::only(unit("UA"))),
            ("U", "U::B()", AtLeastOne::only(unit("UB"))),
            ("U", "U::A {} | U::B(..)", either(unit("UA"), unit("UB"))),
            ("&U", "U::A", AtLeastOne::only(unit("UA"))),
            ("E", "E::A", AtLeastOne::only(variant("EA", vec![]))),
            ("E", "E::A(..)", AtLeastOne::only(variant("EA", vec![]))),
            ("E", "E::B { .. }", AtLeastOne::only(variant("EB", vec![]))),
            (
                "E",
                "E::B(_, _, _)",
                AtLeastOne::only(variant("EB", vec![])),
            ),
            (
                "E",
                "E::B(_, _ | 1, _)",
                AtLeastOne::only(variant("EB", vec![])),
            ),
            ("&E", "E::B(1, _, _)", {
                AtLeastOne::only(variant("EB", vec![field("Field0", one())]))
            }),
            ("E", "E::B(1, ..)", {
                AtLeastOne::only(variant("EB", vec![field("Field0", one())]))
            }),
            ("E", "E::B(.., 1)", {
                AtLeastOne::only(variant("EB", vec![field("Field2", one())]))
            }),
            ("E", "E::B(.., 1, _)", {
                AtLeastOne::only(variant("EB", vec![field("Field1", one())]))
            }),
            ("E", "E::B(1, .., 2)", {
                let inside = vec![field("Field0", one()), field("Field2", two())];
                AtLeastOne::only(variant("EB", inside))
            }),
            ("E", "E::B(1, _, .., 2)", {
                let inside = vec![field("Field0", one()), field("Field2", two())];
                AtLeastOne::only(variant("EB", inside))
            }),
            ("E", "E::C { d: E::A, c: U::A | U::B }", {
                let units = Inside {
                    path: at_field("C"),
                    cases: Box::new(either(unit("UA"), unit("UB"))),
                };
                let inside = vec![field("D", variant("EA", vec![])), units];
                AtLeastOne::only(variant("EC", inside))
            }),
        ];
        for (ty, pattern, expected) in cases {
            let source = format!(
                "enum U {{ A, B() }} enum E {{ A, B(i8, i8, i8), C {{ c: U, d: &'static E }} }}
                fn f(a: {ty}) -> bool {{ match a {{ {pattern} => true, _ => false }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[0].body.value.as_ref().unwrap().kind;
            let is_expected = matches!(
                found,
                Kind::Control(Control::Match { arms, .. }) if arms[0].tried == Tried::Cases(expected)
            );
            assert!(is_expected, "{pattern}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_each_pattern_of_the_library_then_returns_the_cases_it_covers() {
        let one = || {
            let sign = Sign::Positive;
            let magnitude = 1;
            let first = Case::Constant(Fixed::Written(Constant::Integer(Number::Digits {
                sign,
                magnitude,
            })));
            let more = vec![];
            Box::new(Pattern::Cases(AtLeastOne { first, more }))
        };
        let anything = || Box::new(Pattern::Anything(vec![]));
        let cases = [
            ("Option<u8>", "None", Constructed::None(())),
            ("&Option<u8>", "None", Constructed::None(())),
            ("Option<u8>", "Option::None", Constructed::None(())),
            ("Option<u8>", "Option::None {}", Constructed::None(())),
            ("Option<u8>", "Some(..)", Constructed::Some(anything())),
            (
                "Option<u8>",
                "Option::Some { .. }",
                Constructed::Some(anything()),
            ),
            (
                "Result<bool, u8>",
                "Result::Ok(_)",
                Constructed::Ok(anything(), ()),
            ),
            ("Option<u8>", "Some(1)", Constructed::Some(one())),
            (
                "Result<bool, u8>",
                "Result::Err(1)",
                Constructed::Err(one(), ()),
            ),
            ("&Result<Option<u8>, u8>", "Ok(Some(_))", {
                let first = Case::Constructed(Constructed::Some(anything()));
                let more = vec![];
                let some = Pattern::Cases(AtLeastOne { first, more });
                Constructed::Ok(Box::new(some), ())
            }),
        ];
        for (ty, pattern, expected) in cases {
            let source =
                format!("fn f(a: {ty}) -> bool {{ match a {{ {pattern} => true, _ => false }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[0].body.value.as_ref().unwrap().kind;
            let is_expected = matches!(
                found,
                Kind::Control(Control::Match { arms, .. }) if arms[0].tried.cases() == [&Case::Constructed(expected)]
            );
            assert!(is_expected, "{pattern}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_binding_in_library_pattern_then_returns_its_type() {
        let byte = Type::Integer(Integer::U8);
        let borrowed = |ty: &Type| Type::Reference(Rc::new(ty.clone()));
        let cases = [
            ("Option<u8>", "Some(b)", byte.clone()),
            ("&Option<u8>", "Some(b)", borrowed(&byte)),
            ("Option<Option<u8>>", "Some(Some(b))", byte.clone()),
            ("Option<&Option<u8>>", "Some(Some(b))", borrowed(&byte)),
            ("&Option<&str>", "Some(b)", borrowed(&borrowed(&Type::Str))),
            ("Result<u8, bool>", "Err(b)", Type::Bool),
            ("&Result<u8, String>", "Err(b)", borrowed(&Type::String)),
            ("Option<u8>", "b", Type::Option(Rc::new(byte.clone()))),
        ];
        for (ty, pattern, expected) in cases {
            let source =
                format!("fn f(a: {ty}) -> bool {{ match a {{ {pattern} => true, _ => false }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].locals[1].ty, expected, "{pattern}");
        }
    }

    #[test]
    fn when_matching_with_value_of_open_type_then_returns_the_type_of_its_later_use() {
        let source =
            "fn f(a: u8) -> bool { match None { Some(b) => Some(b) == Some(a), _ => true } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        assert_eq!(
            program.functions[0].locals[1].ty,
            Type::Integer(Integer::U8)
        );
    }

    #[test]
    fn when_matching_with_binding_then_returns_reference_for_what_is_behind_one() {
        let byte = Type::Integer(Integer::U8);
        let of_enum = Type::Defined(TypeId(0), Vec::new());
        let borrowed = |ty: &Type| Type::Reference(Rc::new(ty.clone()));
        let cases = [
            ("E", "b", of_enum.clone()),
            ("&E", "b", borrowed(&of_enum)),
            ("E", "E::A(b, ..)", byte.clone()),
            ("&E", "E::A(b, ..)", borrowed(&byte)),
            ("&E", "E::B { b }", borrowed(&Type::Bool)),
            ("&E", "E::C(b)", borrowed(&Type::String)),
            ("E", "E::A(_, b)", borrowed(&of_enum)),
            ("&E", "E::A(_, b)", borrowed(&borrowed(&of_enum))),
            ("E", "E::A(_, E::A(b, _))", borrowed(&byte)),
            ("&E", "E::A(_, E::A(_, b))", {
                borrowed(&borrowed(&of_enum))
            }),
        ];
        for (ty, pattern, expected) in cases {
            let source = format!(
                "enum E {{ A(u8, &'static E), B {{ b: bool }}, C(String) }}
                fn f(a: {ty}) -> bool {{ match a {{ {pattern} => true, _ => false }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(
                program.functions[0].locals[1].ty, expected,
                "{ty} {pattern}"
            );
        }
    }

    #[test]
    fn when_matching_with_binding_to_reference_then_returns_program() {
        for (field, body) in [
            ("&'static E", "match b { E::B => true, _ => false }"),
            ("&'static E", "g(b) && b == b && *b == &E::B && **b == E::B"),
            ("&'static E", "g(match a { E::A(c) => b, E::B => &E::B })"),
            (
                "&'static str",
                "match b { \"c\" => b.is_empty(), _ => false }",
            ),
            ("&'static str", "h(b) && b == b && *b == \"c\""),
            ("&'static str", "b == &c && &c == b"),
            ("&'static String", "h(b) && h(*b) && **b == \"c\""),
        ] {
            let source = format!(
                "#[derive(PartialEq)] enum E {{ A({field}), B }}
                fn g(a: &E) -> bool {{ true }} fn h(a: &str) -> bool {{ true }}
                fn f(a: &E, c: String) -> bool {{ match a {{ E::A(b) => {body}, E::B => false }} }}"
            );
            assert!(
                resolve(&parse(0, &source).unwrap().items.into()).is_ok(),
                "{body}"
            );
        }
    }

    #[test]
    fn when_matching_with_references_to_values_then_returns_the_result_of_operators_as_values() {
        let byte = Type::Integer(Integer::I8);
        let borrowed = |ty: &Type| Type::Reference(Rc::new(ty.clone()));
        let cases = [
            ("b + 1", byte.clone()),
            ("1 + b", byte.clone()),
            ("b * b", byte.clone()),
            ("-b", byte.clone()),
            ("*b", byte.clone()),
            ("b", borrowed(&byte)),
            ("!c", Type::Bool),
            ("*c", Type::Bool),
            ("b < b", Type::Bool),
            ("c == c", Type::Bool),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A(i8, bool) }}
                fn f(a: &E) -> bool {{ match a {{ E::A(b, c) => {{ let d = {body}; true }} }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].locals[3].ty, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_name_in_many_alternatives_then_returns_one_local() {
        let source = "enum E { A(u8, u8), B { b: u8, c: u8 } }
            fn g(a: u8, b: u8) -> u8 { a }
            fn f(a: E) -> u8 { match a { E::A(b, c) | E::B { c, b } => g(b, c) } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let Function { locals, body, .. } = &program.functions[1];
        let local = |local| Expr {
            ty: Type::Integer(Integer::U8),
            kind: Kind::Local(LocalId(local)),
        };
        let names: Vec<&str> = locals.iter().map(|local| local.name.as_str()).collect();
        assert_eq!(names, ["a", "b", "c"]);
        let variant = |name, fields: [(&str, usize); 2]| Case::Variant {
            of: Type::Defined(TypeId(0), vec![]),
            name: ExportedName::from(name),
            bindings: fields
                .map(|(name, local)| Binding {
                    path: vec![Inward::Field(StoredField {
                        name: ExportedName::from(name),
                        storage: Storage::Direct,
                    })],
                    local: LocalId(local),
                })
                .into(),
            inside: vec![],
        };
        let expected = LastArm {
            pattern: Pattern::Cases(AtLeastOne {
                first: variant("EA", [("Field0", 1), ("Field1", 2)]),
                more: vec![variant("EB", [("C", 2), ("B", 1)])],
            }),
            body: Block {
                statements: vec![],
                value: Some(Box::new(Expr {
                    ty: Type::Integer(Integer::U8),
                    kind: Kind::Call(Call {
                        callee: Callee::Function(Invoked::Plain(ExportedName::from("g"))),
                        arguments: vec![local(1), local(2)],
                    }),
                })),
            },
        };
        let found = &body.value.as_ref().unwrap().kind;
        let is_expected =
            matches!(found, Kind::Control(Control::Match { last, .. }) if *last == expected);
        assert!(is_expected, "{found:?}");
    }

    #[test]
    fn when_matching_with_binding_that_is_never_read_then_returns_only_the_others() {
        let source = "enum E { A(u8, u8), B(&'static E) }
            fn f(a: E) -> u8 {
                match a { E::A(b, c) => b, E::B(E::A(d, e)) => *e, other => 1 }
            }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let at_field = |field| {
            vec![Inward::Field(StoredField {
                name: ExportedName::from(field),
                storage: Storage::Direct,
            })]
        };
        let variant = |name, field, local, inside| Case::Variant {
            of: Type::Defined(TypeId(0), vec![]),
            name: ExportedName::from(name),
            bindings: vec![Binding {
                path: at_field(field),
                local: LocalId(local),
            }],
            inside,
        };
        let expected = [
            variant("EA", "Field0", 1, vec![]),
            Case::Variant {
                of: Type::Defined(TypeId(0), vec![]),
                name: ExportedName::from("EB"),
                bindings: vec![],
                inside: vec![Inside {
                    path: at_field("Field0"),
                    cases: Box::new(AtLeastOne {
                        first: variant("EA", "Field1", 4, vec![]),
                        more: vec![],
                    }),
                }],
            },
        ];
        let found = &program.functions[0].body.value.as_ref().unwrap().kind;
        let is_expected = matches!(
            found,
            Kind::Control(Control::Match { arms, last: LastArm { pattern: Pattern::Anything(none), .. }, .. })
                if none.is_empty() && arms.iter().flat_map(|arm| arm.tried.cases()).eq(&expected)
        );
        assert!(is_expected, "{found:?}");
    }

    #[test]
    fn when_matching_with_binding_named_as_local_then_returns_the_local_after_the_arm() {
        let source = "fn f(a: u8, b: u8) -> u8 { let c = match b { 0 => 1, a => a }; a }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let Block { statements, value } = &program.functions[0].body;
        let local = |local| {
            Some(Box::new(Expr {
                ty: Type::Integer(Integer::U8),
                kind: Kind::Local(LocalId(local)),
            }))
        };
        assert!(matches!(
            &statements[..],
            [Statement::Let(Let {
                init: Some(Expr {
                    kind: Kind::Control(Control::Match { last: LastArm { body, .. }, .. }),
                    ..
                }),
                ..
            })] if body.value == local(2)
        ));
        assert_eq!(*value, local(0));
    }

    #[test]
    fn when_matching_with_arms_that_cannot_be_reached_then_returns_the_others() {
        let cases = [
            ("E", "E::A => 0, E::A => 1, _ => 2", vec![0, 2]),
            ("E", "E::B(_) => 0, E::B(1) => 1, _ => 2", vec![0, 2]),
            (
                "E",
                "E::B(1) => 0, E::B(b) => 1, E::B(_) => 2, _ => 3",
                vec![0, 1, 3],
            ),
            ("E", "E::B(1) => 0, E::B(1) => 1, _ => 2", vec![0, 1, 2]),
            ("E", "E::A => 0, _ => 1, E::B(_) => 2", vec![0, 1]),
            ("E", "E::A => 0, b => 1, _ => 2", vec![0, 1]),
            ("i8", "0 => 0, -0 => 1, 1 => 2, _ => 3", vec![0, 2, 3]),
            ("i8", "0 => 0, 0 | 1 => 1, _ => 2", vec![0, 1, 2]),
            ("&str", "\"\" => 0, \"\" => 1, _ => 2", vec![0, 2]),
            ("bool", "true => 0, true => 1, false => 2", vec![0, 2]),
        ];
        for (ty, arms, expected) in cases {
            let source =
                format!("enum E {{ A, B(u8) }} fn f(a: {ty}) -> u8 {{ match a {{ {arms} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = expected.into_iter().map(|magnitude| Kind::Integer {
                ty: Integer::U8,
                sign: Sign::Positive,
                magnitude,
            });
            let expected: Vec<Kind<Type>> = expected.collect();
            let found = &program.functions[0].body.value.as_ref().unwrap().kind;
            let is_expected = matches!(
                found,
                Kind::Control(Control::Match { arms, last, .. }) if arms.iter().map(|arm| &arm.body).chain([&last.body]).map(|body| &body.value.as_ref().unwrap().kind).eq(&expected)
            );
            assert!(is_expected, "{arms}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_alternative_of_earlier_arm_then_returns_it_once() {
        let source = "fn f(a: u8) -> u8 { match a { 0 | 1 => 0, 1 | 2 | 2 => 1, _ => 2 } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let two = Case::Constant(Fixed::Written(Constant::Integer(Number::Digits {
            sign: Sign::Positive,
            magnitude: 2,
        })));
        assert!(matches!(
            &program.functions[0].body.value.as_ref().unwrap().kind,
            Kind::Control(Control::Match { arms, .. }) if arms[1].tried.cases() == [&two]
        ));
    }

    #[test]
    fn when_matching_with_guards_then_returns_the_arms_after_them_too() {
        let cases = [
            ("0 if b => 0, 0 => 1, 0 if b => 2, _ => 3", vec![0, 1, 3]),
            ("_ if b => 0, _ => 1, _ if b => 2", vec![0, 1]),
            ("c if b => 0, 1 | 2 if b => 1, _ => 2", vec![0, 1, 2]),
        ];
        for (arms, expected) in cases {
            let source = format!("fn f(a: u8, b: bool) -> u8 {{ match a {{ {arms} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[0].body.value.as_ref().unwrap().kind;
            let expected = expected.into_iter().map(|magnitude| Kind::Integer {
                ty: Integer::U8,
                sign: Sign::Positive,
                magnitude,
            });
            let expected: Vec<Kind<Type>> = expected.collect();
            let is_expected = matches!(
                found,
                Kind::Control(Control::Match { arms, last, .. }) if arms.iter().map(|arm| &arm.body).chain([&last.body]).map(|body| &body.value.as_ref().unwrap().kind).eq(&expected)
            );
            assert!(is_expected, "{arms}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_guards_after_every_value_then_returns_the_arms_before_them() {
        let source = "fn f(a: bool, b: bool) -> u8 {
            match a { true => 0, false => 1, true if b => 2, _ if b => 3 }
        }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let found = &program.functions[0].body.value.as_ref().unwrap().kind;
        let no = Case::Constant(Fixed::Written(Constant::Bool(false)));
        assert!(
            matches!(
                found,
                Kind::Control(Control::Match { arms, last, .. }) if arms.len() == 1 && last.pattern.cases() == [&no]
            ),
            "{found:?}"
        );
    }

    #[test]
    fn when_matching_with_binding_read_only_in_guard_then_returns_it_as_never_read() {
        let cases = [
            ("c if c > 1 => 0, _ => 1", Usage::NeverRead),
            ("c if c > 1 => c, _ => 1", Usage::Read),
            ("c if true => c, _ => 1", Usage::Read),
        ];
        for (arms, expected) in cases {
            let source = format!("fn f(a: u8) -> u8 {{ match a {{ {arms} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let Function { locals, body, .. } = &program.functions[0];
            assert_eq!(locals[1].usage, expected, "{arms}");
            let path = vec![];
            let local = LocalId(1);
            let bound = Pattern::Anything(vec![Binding { path, local }]);
            assert!(
                matches!(
                    &body.value.as_ref().unwrap().kind,
                    Kind::Control(Control::Match { arms, .. })
                        if matches!(&arms[0].tried, Tried::Guarded { tries, .. } if *tries == AtLeastOne::only(bound))
                ),
                "{arms}"
            );
        }
    }

    #[test]
    fn when_matching_with_guard_that_is_never_reached_then_returns_no_binding_only_it_reads() {
        let programs = ["_ => 0", "_ => 0, _ if c > 1 => 1"].map(|arms| {
            let source = format!(
                "fn f(a: Option<u8>, b: u8) -> u8 {{
                    match a {{ Some(c) => match b {{ {arms} }}, None => 2 }}
                }}"
            );
            resolve(&parse(0, &source).unwrap().items.into()).unwrap()
        });
        assert_eq!(programs[0], programs[1]);
    }

    #[test]
    fn when_matching_with_guard_that_runs_once_after_alternatives_then_returns_one_try() {
        let cases = [
            ("u8", "0 | 1 if g()"),
            ("u8", "0 | _ if b && !b && 1 + 2 == 3"),
            ("u8", "K | 2 if g()"),
            ("u8", "0 | _ if K == 1"),
            ("&str", "\"a\" | \"b\" if g()"),
            ("u8", "0 | _ if *c == 1"),
            ("Option<u8>", "Some(1) | None if g()"),
            ("Option<u8>", "Some(1) | Some(2) if g()"),
            ("Option<u8>", "Some(c) if c == 1 && g()"),
            ("E", "E::A(1, c) | E::A(2, c) if c == 1 && g()"),
            ("E", "E::A(1, 2) | E::A(1, 3) if g()"),
            ("E", "E::A(1 | 2, 2 | 3) if g()"),
            ("E", "E::A(c, 1 | _) if c == 1"),
            ("E", "E::B | E::A(..) if g()"),
            ("S", "S(1, c) | S(2, c) if c == 1 && g()"),
            ("S", "S(1, 1) | S(_, 2) if g()"),
            ("u8", "0 | 1..=3 | 4..6 | 6.. if g()"),
            ("u8", "..2 | 2 if g()"),
            ("i8", "..=-3 | -2..=-1 | 0 if g()"),
            ("char", "'a' | 'b'..='c' | 'd'.. if g()"),
            ("char", "'a' | _ if a != 'b'"),
            ("f64", "1.5 | 2.5 | -1.5 if g()"),
            ("f32", "..=0.1 | 0.3..0.5 | 0.7 | 1.0.. if g()"),
            ("f64", "0.1 | _ if a != 0.5"),
            ("f64", "-1e-45 | 1e-45 if g()"),
            ("f64", "..1.0 | 1.0..2.0 | 2.0 if g()"),
            ("f64", "0.0 | -0.0 if b"),
            ("u8", "0 | _ if 1 == 2 || a < 3 || &a != &4"),
            ("f64", "0.5 | _ if 1.5 < 2.5"),
            ("char", "'a' | _ if \"a\" == \"b\" || d == \"b\""),
        ];
        for (ty, arm) in cases {
            let source = format!(
                "struct S(u8, u8); enum E {{ A(u8, u8), B }} fn g() -> bool {{ true }}
                const K: u8 = 1; fn f(a: {ty}, b: bool, c: Box<u8>, d: String) -> bool {{ match a {{ {arm} => true, _ => false }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[1].body.value.as_ref().unwrap().kind;
            let is_expected = matches!(
                found,
                Kind::Control(Control::Match { arms, .. })
                    if matches!(&arms[..], [Arm { tried: Tried::Guarded { tries, .. }, .. }]
                        if tries.more.is_empty())
            );
            assert!(is_expected, "{arm}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_guard_that_can_run_twice_then_returns_the_cases_of_each_try() {
        let cases = [
            ("u8", "0 | 0 if g()", vec![1, 1]),
            ("u8", "1 | K if g()", vec![1, 1]),
            ("&str", "\"a\" | \"a\" if g()", vec![1, 1]),
            ("u8", "0 | _ if b && !g()", vec![1, 0]),
            ("u8", "0 | _ if g() && b", vec![1, 0]),
            ("u8", "0 | 0 | 0 | 1 if g()", vec![1, 1, 2]),
            ("H", "H(1) | _ if b && a == a", vec![1, 0]),
            ("H", "H(1) | _ if &a != &a", vec![1, 0]),
            ("(H, u8)", "(_, 1) | _ if a == a", vec![1, 0]),
            ("u8", "_ | 0 | 1 | 2 if g()", vec![0, 3]),
            ("u8", "0 | 1 | 1 | 2 | 0 if g()", vec![2, 3]),
            ("Option<u8>", "Some(1) | Some(_) if g()", vec![1, 1]),
            ("Option<u8>", "None | None if g()", vec![1, 1]),
            ("Option<u8>", "Some(1 | 1) if g()", vec![1, 1]),
            ("E", "E::A(1, _) | E::A(_, 1) if g()", vec![1, 1]),
            ("E", "E::A(1 | _, 3 | _) if g()", vec![1, 1, 1, 1]),
            ("S", "S(1 | _, 3 | _) if g()", vec![1, 1, 1, 0]),
            ("S", "S(1, _) | S(_, 1) if g()", vec![1, 1]),
            ("S", "S(1, 1) | S(_, 1 | 2) if g()", vec![1, 2]),
            ("u8", "1..=3 | 3 if g()", vec![1, 1]),
            ("u8", "3 | 3.. if g()", vec![1, 1]),
            ("u8", "..=3 | 3.. if g()", vec![1, 1]),
            ("u8", "1.. | 3.. if g()", vec![1, 1]),
            ("u8", "..1 | ..=9 if g()", vec![1, 1]),
            ("i8", "-5..=-2 | -3 if g()", vec![1, 1]),
            ("i8", "-1 | -1..5 if g()", vec![1, 1]),
            ("char", "'b' | 'a'..='c' if g()", vec![1, 1]),
            ("char", "'a'..='c' | 'c'.. if g()", vec![1, 1]),
            ("f64", "0.1 | 0.0..=1.0 if g()", vec![1, 1]),
            ("f64", "0.0 | -0.0..1.0 | ..=0.0 if g()", vec![1, 1, 1]),
            ("f64", "0.0 | _ if g()", vec![1, 0]),
            ("f64", "1e39 | 1e40 if g()", vec![1, 1]),
            ("f64", "1e-46 | 1e-47 if g()", vec![1, 1]),
            ("f64", "0.0 | -1.0..=-0.0 if g()", vec![1, 1]),
            ("f64", "0.0 | 1e-46 | -1e-46..=1e-47 if g()", vec![1, 1, 1]),
            ("f32", "0.0 | 1e-45 | 0.0..=1e-45 if g()", vec![2, 1]),
            ("f32", "0.1 | 0.100000001 if g()", vec![1, 1]),
            ("f32", "..0.1 | 0.09999999999.. if g()", vec![1, 1]),
            ("f32", "..=0.1 | 0.10000000001.. if g()", vec![1, 1]),
            (
                "f64",
                "1.00000005960464477538 | 1.00000005960464477540 if g()",
                vec![1, 1],
            ),
            ("E", "E::A(c, _) | E::A(_, c) if c == 1", vec![1, 1]),
            ("S", "S(c, 1) | S(1, c) if c == 1", vec![1, 1]),
            ("S", "S(1, c) | S(c, _) if c == 1", vec![1, 0]),
            (
                "(S, u8)",
                "(S(1, c) | S(c, 1), 1 | 1) if c == 1",
                vec![1, 1, 1, 1],
            ),
            (
                "N",
                "N::A(c) | N::B(S(c, _) | S(_, c)) if c == 1",
                vec![2, 1],
            ),
            (
                "N",
                "N::A(c) | N::B(S(c, 1) | S(1, c)) if c == 1",
                vec![2, 1],
            ),
            (
                "N",
                "N::A(c) | N::C(E::A(c, _) | E::A(_, c)) if c == 1",
                vec![2, 1],
            ),
            (
                "N",
                "N::A(c) | N::D(Some(c @ 1) | Some(c)) if c == 1",
                vec![2, 1],
            ),
            (
                "N",
                "N::A(c) | N::D(Some(c @ 1 | c @ 1..)) if c == 1",
                vec![2, 1],
            ),
            ("N", "N::D(d @ Some(c) | d @ Some(c)) if c == 1", vec![1, 1]),
            ("N", "N::B(S(1, _) | S(_, 1)) | N::A(_) if g()", vec![1, 2]),
        ];
        for (ty, arm, expected) in cases {
            let source = format!(
                "struct S(u8, u8); enum E {{ A(u8, u8), B }} fn g() -> bool {{ true }}
                enum N {{ A(u8), B(S), C(E), D(Option<u8>) }} struct H(u8);
                impl PartialEq for H {{ fn eq(&self, other: &H) -> bool {{ true }} }}
                const K: u8 = 1; fn f(a: {ty}, b: bool) -> bool {{ match a {{ {arm} => true, _ => false }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program
                .functions
                .last()
                .unwrap()
                .body
                .value
                .as_ref()
                .unwrap()
                .kind;
            let is_expected = matches!(
                found,
                Kind::Control(Control::Match { arms, .. })
                    if matches!(&arms[..], [Arm { tried: Tried::Guarded { tries, .. }, .. }]
                        if tries.iter().map(|pattern| pattern.cases().len()).eq(expected))
            );
            assert!(is_expected, "{arm}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_guard_after_covered_cases_then_returns_only_the_tries_left() {
        let cases = [
            ("0 => 1, 0 | 0 | 1 if g() => 2, _ => 3", vec![1]),
            ("0 => 1, 1 | 0 | 1 | _ if g() => 2, _ => 3", vec![1, 1, 0]),
        ];
        for (arms, expected) in cases {
            let source =
                format!("fn g() -> bool {{ true }} fn f(a: u8) -> u8 {{ match a {{ {arms} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[1].body.value.as_ref().unwrap().kind;
            let is_expected = matches!(
                found,
                Kind::Control(Control::Match { arms, .. })
                    if matches!(&arms[1].tried, Tried::Guarded { tries, .. }
                        if tries.iter().map(|pattern| pattern.cases().len()).eq(expected))
            );
            assert!(is_expected, "{arms}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_zero_after_a_zero_of_the_other_sign_then_returns_its_line() {
        let cases = [
            ("(f64, u8)", "(0.0, 1) => 1,\n(-0.0, _) => 2", 4, "-0.0"),
            ("(f64, u8)", "(-0.0, 1)\n| (0E5, _) => 1", 4, "0E5"),
            (
                "(f64, u8)",
                "(0.0, 1) => 1, (1.5\n| 0.0, 2) => 1,\n(-0.0, _) => 2",
                5,
                "-0.0",
            ),
            (
                "(f64, u8)",
                "(0.0 | -0.0, 1) => 1,\n(0.0, _) => 2",
                4,
                "0.0",
            ),
            (
                "(f64, u8)",
                "(-0.0..=0.0, 1) => 1,\n(0.0, _) => 2",
                4,
                "0.0",
            ),
            (
                "(f64, u8)",
                "(0.0, 1) => 1,\n(-0.0..=0.0, _) => 2",
                4,
                "-0.0..=0.0",
            ),
            (
                "(f32, u8)",
                "(0.0, 1) => 1,\n(-7e-46f32, _) => 2",
                4,
                "-7e-46f32",
            ),
            (
                "(f32, u8)",
                "(-1e-46, 1) => 1,\n(1e-46, _) => 2",
                4,
                "1e-46",
            ),
            (
                "((f64, u8), u8)",
                "((0.0, 1)\n| (-0.0, _), 1) => 1",
                4,
                "-0.0",
            ),
            (
                "S",
                "S { a: 0.0, b: 1 } => 1,\nS { a: -0.0, .. } => 2",
                4,
                "-0.0",
            ),
            ("E", "E::A(0.0, 1) => 1,\nE::A(-0.0, _) => 2", 4, "-0.0"),
            (
                "Option<(f64, u8)>",
                "Some((0.0, 1)) => 1,\nSome((-0.0, _)) => 2",
                4,
                "-0.0",
            ),
            ("E", "E::A(0.0, 1)\n| E::A(-0.0, _) => 1", 4, "-0.0"),
            (
                "Option<(f64, u8)>",
                "Some((0.0, 1))\n| Some((-0.0, _)) => 1",
                4,
                "-0.0",
            ),
            (
                "(f64, u8)",
                "(0.0 | _, 1) => 1, (0.0, 2) => 2,\n(-0.0, _) => 2",
                4,
                "-0.0",
            ),
            ("f64", "0.0 if b => 1,\n-0.0 => 2", 4, "-0.0"),
            ("f64", "0.0\n| -0.0 if g() => 1", 4, "-0.0"),
            ("f64", "0.0\n| -0.0\n| _ if g() => 1", 4, "-0.0"),
            (
                "(f64, u8)",
                "(0.0, c)\n| (1.5, c)\n| (-0.0, c) if c == 1 => 1",
                5,
                "-0.0",
            ),
        ];
        for (ty, arms, line, written) in cases {
            let source = format!(
                "struct S {{ a: f64, b: u8 }} enum E {{ A(f64, u8), B }}
                fn g() -> bool {{ true }}
                fn f(a: {ty}, b: bool) -> u8 {{ match a {{ {arms}, _ => 3 }} }}"
            );
            let construct = "zero after a zero of the other sign at the same place";
            let name = written.to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line, reason }), "{arms}");
        }
    }

    #[test]
    fn when_matching_with_zeros_that_are_all_tested_then_returns_the_match() {
        let cases = [
            ("(f64, u8)", "(0.0, 1) => 1, (0.0, _) => 2"),
            ("(f64, u8)", "(-0.0, 1) => 1, (-0.0, _) => 2"),
            ("(f64, u8)", "(0.0..=-0.0, 1) => 1, (0.0, _) => 2"),
            ("(f64, u8)", "(0.0..=1.0, 1) => 1, (-0.0, _) => 2"),
            ("(f64, u8)", "(-1.0..=0.0, 1) => 1, (0.0, _) => 2"),
            ("(f64, u8)", "(..=0.0, 1) => 1, (-0.0, _) => 2"),
            ("(f64, u8)", "(-7e-46, 1) => 1, (0.0, _) => 2"),
            ("(f64, f64)", "(0.0, 1.0) => 1, (_, -0.0) => 2"),
            ("(f64, f64)", "(0.0, -0.0) => 1"),
            ("E", "E::A(0.0, 1) => 1, E::B(-0.0, _) => 2"),
            (
                "Result<(f64, u8), (f64, u8)>",
                "Ok((0.0, 1)) => 1, Err((-0.0, _)) => 2",
            ),
            ("f64", "0.0 => 1, -0.0 => 2"),
            ("f64", "0.0 | -0.0 => 1"),
            ("(f64, u8)", "(0.0, _) => 1, (-0.0, 1) => 2"),
            ("Option<f64>", "Some(0.0) => 1, Some(-0.0) => 2"),
            ("(f64, u8)", "(0.0 | -0.0, 1) => 1"),
            ("(f64, u8)", "(0.0, _) | (-0.0, 1) => 1"),
            ("(f64, u8)", "(0.0, 1) => 1, (-0.0 | 0.0, _) => 2"),
            ("(f64, u8)", "(0.0 | _, 1) => 1, (-0.0, _) => 2"),
            ("f64", "0.0 | -0.0 if b => 1"),
            ("f64", "0.0 | 0.0 if g() => 1"),
            ("f64", "0.0 | _ | 0E5 if g() => 1"),
            ("(f64, f64)", "(0.0, -0.0) | _ if g() => 1"),
            (
                "(f64, u8)",
                "(0.0, 1) => match a { (-0.0, _) => 1, _ => 2 }",
            ),
            (
                "(f64, u8)",
                "(0.0, 1 | 1) if g() => match a { (-0.0, _) => 1, _ => 2 }",
            ),
        ];
        for (ty, arms) in cases {
            let source = format!(
                "enum E {{ A(f64, u8), B(f64, u8) }} fn g() -> bool {{ true }}
                fn f(a: {ty}, b: bool) -> u8 {{ match a {{ {arms}, _ => 3 }} }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let program = found.unwrap_or_else(|error| panic!("{arms}: {error:?}"));
            let found = &program.functions[1].body.value.as_ref().unwrap().kind;
            let is_match = matches!(found, Kind::Control(Control::Match { .. }));
            assert!(is_match, "{arms}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_float_of_later_type_then_returns_error_only_for_zeros_of_that_type() {
        let reason = Reason::Meaning {
            construct: "zero after a zero of the other sign at the same place",
            name: "-1e-47".to_string(),
        };
        let cases = [
            ("single(a)", Some(Error { line: 3, reason })),
            ("double(a)", None),
            ("true", None),
        ];
        for (later, expected) in cases {
            let source = format!(
                "fn single(a: f32) -> bool {{ true }} fn double(a: f64) -> bool {{ true }}
                fn f() -> bool {{ let a = 1.0; let found = match a {{ 1e-46
                | -1e-47 if double(1.0) => true, _ => false }}; found && {later} }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{later}");
        }
    }

    #[test]
    fn when_matching_with_changed_name_beside_repeats_then_returns_it_at_one_place_of_the_enum() {
        let source = "enum E { A(u8), B } fn g() -> bool { true }
            fn f(a: &mut (E, u8)) { match a { (E::A(b), 1 | _) if g() => *b = 1, _ => {} } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let to = Rc::new(Type::Integer(Integer::U8));
        let locals = &program.functions[1].locals;
        assert_eq!(locals[1].ty, Type::MutableReference(to));
    }

    #[test]
    fn when_matching_with_nested_alternatives_that_bind_nothing_then_returns_one_try() {
        let cases = [
            "N::A(c) | N::B(S(1 | 2, c)) if c == 1",
            "N::A(c) | N::B(S(1 | 1, c)) if c == 1",
            "N::A(c) | N::B(S(c @ (1 | _), _)) if c == 1",
            "N::A(c) | N::B(S(c, 1) | S(c, 2)) if c == 1",
        ];
        for arm in cases {
            let source = format!(
                "struct S(u8, u8); enum N {{ A(u8), B(S) }}
                fn f(a: N) -> bool {{ match a {{ {arm} => true, _ => false }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[0].body.value.as_ref().unwrap().kind;
            let is_expected = matches!(
                found,
                Kind::Control(Control::Match { arms, .. })
                    if matches!(&arms[..], [Arm { tried: Tried::Guarded { tries, .. }, .. }]
                        if tries.more.is_empty())
            );
            assert!(is_expected, "{arm}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_guard_on_every_arm_then_returns_the_line_of_the_match() {
        let source = "fn f(a: u8, b: bool) -> u8 {\nmatch a {\n0 if b => 1, _ if b => 2 } }";
        let expected = Error {
            line: 2,
            reason: Reason::Meaning {
                construct: "guard on every arm of",
                name: "match".to_string(),
            },
        };
        assert_eq!(
            resolve(&parse(0, source).unwrap().items.into()),
            Err(expected)
        );
    }

    #[test]
    fn when_matching_with_guard_of_other_type_then_returns_its_line() {
        let source = "fn f(a: u8) -> u8 { match a { b if\nb => 1, _ => 2 } }";
        let line = 2;
        let reason = Reason::Types;
        assert_eq!(
            resolve(&parse(0, source).unwrap().items.into()),
            Err(Error { line, reason })
        );
    }

    #[test]
    fn when_matching_with_locals_then_returns_as_read_only_those_in_arms_that_can_be_reached() {
        let cases = [
            ("0 => b, _ => 1", Usage::Read),
            ("0 => 1, _ => b", Usage::Read),
            ("_ => 1, 0 => b", Usage::NeverRead),
            ("0 => 1, 0 => b, _ => 2", Usage::NeverRead),
            ("0 => b, 0 => b, _ => 2", Usage::Read),
        ];
        for (arms, expected) in cases {
            let source = format!("fn f(a: u8, b: u8) -> u8 {{ match a {{ {arms} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].locals[1].usage, expected, "{arms}");
        }
    }

    #[test]
    fn when_matching_with_only_one_arm_for_every_value_then_returns_let_before_its_value() {
        let cases = [("b", "b"), ("_", "value")];
        for (pattern, name) in cases {
            let source = format!("fn f(a: u8) -> bool {{ match a {{ {pattern} => true }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let Function { locals, body, .. } = &program.functions[0];
            let expected = Block {
                statements: vec![Statement::Let(Let {
                    local: LocalId(1),
                    init: Some(Expr {
                        ty: Type::Integer(Integer::U8),
                        kind: Kind::Local(LocalId(0)),
                    }),
                })],
                value: Some(Box::new(Expr {
                    ty: Type::Bool,
                    kind: Kind::Bool(true),
                })),
            };
            assert_eq!(*body, expected, "{pattern}");
            assert_eq!(locals[1].name, name);
        }
    }

    #[test]
    fn when_matching_with_integers_as_values_then_returns_one_type_for_all_arms() {
        let source = "fn f(a: u8) -> u8 { let b = match a { 1 => 2, _ => match a { _ => 3 } }; b }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let locals = program.functions[0].locals.iter();
        let types: Vec<&Type> = locals.map(|local| &local.ty).collect();
        assert_eq!(types, [&Type::Integer(Integer::U8); 3]);
    }

    #[test]
    fn when_matching_with_pattern_of_struct_then_returns_the_fields_it_tests() {
        let one = || {
            let sign = Sign::Positive;
            let magnitude = 1;
            Case::Constant(Fixed::Written(Constant::Integer(Number::Digits {
                sign,
                magnitude,
            })))
        };
        let at_field = |name: &str| {
            vec![Inward::Field(StoredField {
                name: ExportedName::from(name),
                storage: Storage::Direct,
            })]
        };
        let inside = |name, case| Inside {
            path: at_field(name),
            cases: Box::new(AtLeastOne {
                first: case,
                more: vec![],
            }),
        };
        let parts = |bindings, first, more| Case::Parts {
            bindings,
            inside: AtLeastOne { first, more },
        };
        let bound = |name| {
            let path = at_field(name);
            let local = LocalId(1);
            vec![Binding { path, local }]
        };
        let cases = [
            (
                "S",
                "S(1, ..)",
                parts(vec![], inside("Field0", one()), vec![]),
            ),
            ("&S", "S(b, 1)", {
                parts(bound("Field0"), inside("Field1", one()), vec![])
            }),
            ("S", "S { 1: 1, .. }", {
                parts(vec![], inside("Field1", one()), vec![])
            }),
            ("N", "N { b: 1, c: S(1, b) }", {
                let binding = Binding {
                    path: [at_field("C"), at_field("Field1")].concat(),
                    local: LocalId(1),
                };
                let within = Case::Parts {
                    bindings: vec![Binding {
                        path: at_field("Field1"),
                        ..binding
                    }],
                    inside: AtLeastOne {
                        first: inside("Field0", one()),
                        more: vec![],
                    },
                };
                parts(vec![], inside("B", one()), vec![inside("C", within)])
            }),
            ("N", "N { c: S(_, b), b: 1 }", {
                let bindings = vec![Binding {
                    path: [at_field("C"), at_field("Field1")].concat(),
                    local: LocalId(1),
                }];
                parts(bindings, inside("B", one()), vec![])
            }),
        ];
        for (ty, pattern, expected) in cases {
            let source = format!(
                "struct S(u8, u8); struct N {{ b: u8, c: S }}
                fn f(a: {ty}) -> bool {{ match a {{ {pattern} => {{ {} true }} _ => false }} }}",
                match pattern.contains("b)") || pattern.contains("(b") {
                    true => "b + 1;",
                    false => "",
                }
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[0].body.value.as_ref().unwrap().kind;
            let is_expected = matches!(
                found,
                Kind::Control(Control::Match { arms, .. }) if arms[0].tried.cases() == [&expected]
            );
            assert!(is_expected, "{pattern}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_struct_pattern_that_always_matches_then_returns_its_parts_before_the_value()
     {
        let source = "struct S(u8, u8); fn f(a: S) -> u8 { match a { S(b, _) => b } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let expected = Statement::Destructure {
            pattern: Pattern::Anything(vec![Binding {
                path: vec![Inward::Field(StoredField {
                    name: ExportedName::from("Field0"),
                    storage: Storage::Direct,
                })],
                local: LocalId(1),
            }]),
            value: Expr {
                ty: Type::Defined(TypeId(0), vec![]),
                kind: Kind::Local(LocalId(0)),
            },
        };
        assert_eq!(program.functions[0].body.statements, [expected]);
    }

    #[test]
    fn when_matching_with_struct_pattern_after_alternatives_then_returns_the_name_at_one_place_only()
     {
        let cases = [
            ("S(1, b) | S(_, b)", true),
            ("S(1, _) | S(_, _)", true),
            ("S(b, _) | S(1, b)", true),
            ("S(1, b) | S(b, _)", false),
            ("S(1, b) | S(b, 1) | S(_, b)", false),
        ];
        for (pattern, is_supported) in cases {
            let source =
                format!("struct S(u8, u8); fn f(a: S) -> u8 {{ match a {{\n{pattern} => b }} }}");
            let source = match pattern.contains('b') {
                true => source,
                false => source.replace("=> b", "=> 1"),
            };
            let line = 2;
            let reason = Reason::Meaning {
                construct: "another place in the last alternative for",
                name: "b".to_string(),
            };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let expected = match is_supported {
                true => Ok(()),
                false => Err(Error { line, reason }),
            };
            assert_eq!(found.map(|_| ()), expected, "{pattern}");
        }
    }

    #[test]
    fn when_matching_with_enum_behind_struct_in_itself_then_returns_the_line_if_it_can_be_absent() {
        let cases = [
            ("S { t: E::A(1), .. }", true),
            ("S { s: Some(S { t: E::A(1), .. }), .. }", true),
            (
                "S { s: Some(S { s: Some(S { t: E::B, .. }), .. }), .. }",
                false,
            ),
            ("S { s: Some(S { s: Some(S { u: 1, .. }), .. }), .. }", true),
            ("S { s: Some(S { s: Some(_), .. }), .. }", true),
        ];
        for (pattern, is_supported) in cases {
            let source = format!(
                "enum E {{ A(u8), B }} struct S {{ s: Option<&'static S>, t: E, u: u8 }}
                fn f(a: &S) -> bool {{ match a {{\n{pattern} => true, _ => false }} }}"
            );
            let line = 3;
            let reason = Reason::Meaning {
                construct: "pattern of an enum behind a struct that contains itself",
                name: "E::B".to_string(),
            };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let expected = match is_supported {
                true => Ok(()),
                false => Err(Error { line, reason }),
            };
            assert_eq!(found.map(|_| ()), expected, "{pattern}");
        }
    }

    #[test]
    fn when_matching_with_name_that_has_no_fields_then_returns_it_with_its_line() {
        let cases = [("E(b)", "E"), ("g(b)", "g"), ("X { b }", "X")];
        for (pattern, name) in cases {
            let source = format!(
                "enum E {{ A }} fn g(a: u8) {{}} fn f(a: E) -> u8 {{ match a {{\n{pattern} => 1 }} }}"
            );
            let line = 2;
            let reason = Reason::Meaning {
                construct: "pattern",
                name: name.to_string(),
            };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(Error { line, reason }),
                "{pattern}"
            );
        }
    }

    #[test]
    fn when_matching_with_name_before_pattern_then_returns_both_at_one_place() {
        let integer = |magnitude| {
            let sign = Sign::Positive;
            Case::Constant(Fixed::Written(Constant::Integer(Number::Digits {
                sign,
                magnitude,
            })))
        };
        let binding = |local| Binding {
            path: vec![],
            local: LocalId(local),
        };
        let named = |local, cases| Case::Parts {
            bindings: vec![binding(local)],
            inside: AtLeastOne::only(Inside {
                path: vec![],
                cases: Box::new(cases),
            }),
        };
        let cases = [
            (
                "b @ 1",
                Pattern::Cases(AtLeastOne::only(named(1, AtLeastOne::only(integer(1))))),
            ),
            ("b @ (1 | 2)", {
                let first = integer(1);
                let more = vec![integer(2)];
                Pattern::Cases(AtLeastOne::only(named(1, AtLeastOne { first, more })))
            }),
            ("b @ 1 | b @ 2", {
                let first = named(1, AtLeastOne::only(integer(1)));
                let more = vec![named(1, AtLeastOne::only(integer(2)))];
                Pattern::Cases(AtLeastOne { first, more })
            }),
            ("b @ c @ 1", {
                Pattern::Cases(AtLeastOne::only(named(
                    1,
                    AtLeastOne::only(named(2, AtLeastOne::only(integer(1)))),
                )))
            }),
            ("b @ _", Pattern::Anything(vec![binding(1)])),
            ("b @ c", Pattern::Anything(vec![binding(1), binding(2)])),
            ("mut b", Pattern::Anything(vec![binding(1)])),
            ("(ref b)", Pattern::Anything(vec![binding(1)])),
        ];
        for (pattern, expected) in cases {
            let body = match pattern.contains('c') {
                true => "b == c",
                false => "b == b",
            };
            let source = format!(
                "fn f(a: u8) -> bool {{ match a {{ {pattern} if true => {body}, _ => false }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[0].body.value.as_ref().unwrap().kind;
            let is_expected = matches!(
                found,
                Kind::Control(Control::Match { arms, .. })
                    if matches!(&arms[0].tried, Tried::Guarded { tries, .. } if *tries == AtLeastOne::only(expected))
            );
            assert!(is_expected, "{pattern}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_each_capture_then_returns_the_type_of_its_name() {
        let byte = Type::Integer(Integer::U8);
        let of_struct = Type::Defined(TypeId(0), vec![]);
        let borrowed = |ty: &Type| Type::Reference(Rc::new(ty.clone()));
        let cases = [
            ("S", "mut b", of_struct.clone()),
            ("S", "ref b", borrowed(&of_struct)),
            ("S", "b @ S(..)", of_struct.clone()),
            ("&S", "b @ S(..)", borrowed(&of_struct)),
            ("&S", "S(b @ 1, _)", borrowed(&byte)),
            ("&S", "S(mut b, _)", byte.clone()),
            ("&S", "S(ref b, _)", borrowed(&byte)),
            ("&S", "&S(b, _)", byte.clone()),
            ("&S", "&S(ref b, _)", borrowed(&byte)),
            ("&S", "&S(_, b)", borrowed(&byte)),
            ("&S", "&S(_, &b)", byte.clone()),
            ("&S", "&(ref b)", borrowed(&of_struct)),
            ("&S", "b @ &S(1, _)", borrowed(&of_struct)),
            ("&str", "&ref b", borrowed(&Type::Str)),
            ("&str", "b @ &_", borrowed(&Type::Str)),
            (
                "&[u8]",
                "&ref b",
                borrowed(&Type::Slice(Rc::new(byte.clone()))),
            ),
        ];
        for (ty, pattern, expected) in cases {
            let source = format!(
                "struct S(u8, &'static u8);
                fn f(a: {ty}) -> bool {{ match a {{ {pattern} => true, _ => false }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(
                program.functions[0].locals[1].ty, expected,
                "{ty} {pattern}"
            );
        }
    }

    #[test]
    fn when_matching_with_reference_pattern_on_open_type_then_returns_the_type_of_its_later_use() {
        let source = "fn f(a: &u8) -> bool {
            match None { Some(&b) => Some(&b) == Some(a), _ => true }
        }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let byte = Type::Integer(Integer::U8);
        assert_eq!(program.functions[0].locals[1].ty, byte);
    }

    #[test]
    fn when_matching_with_binding_that_is_only_changed_then_returns_it_as_such() {
        let cases = [
            ("mut b => { b = 1; 1 }", Usage::OnlyChanged),
            ("mut b => { b = 1; b }", Usage::Read),
            ("mut b => 1", Usage::NeverRead),
        ];
        for (arm, expected) in cases {
            let source = format!("fn f(a: u8) -> u8 {{ match a {{ 0 => 0, {arm} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].locals[1].usage, expected, "{arm}");
        }
    }

    #[test]
    fn when_matching_with_tuple_pattern_then_returns_the_type_of_each_name() {
        let byte = || Type::Integer(Integer::U8);
        let reference = |to| Type::Reference(Rc::new(to));
        let cases = [
            ("(u8, bool)", "(b, c)", vec![byte(), Type::Bool]),
            ("(u8, bool)", "(.., b)", vec![Type::Bool]),
            ("(u8, char, bool)", "(b, .., c)", vec![byte(), Type::Bool]),
            ("&(u8, bool)", "(b, _)", vec![reference(byte())]),
            ("&(u8, bool)", "&(b, _)", vec![byte()]),
            ("(u8, bool)", "(ref b, _)", vec![reference(byte())]),
            ("((u8,), bool)", "((b,), _)", vec![byte()]),
        ];
        for (ty, pattern, expected) in cases {
            let source = format!("fn f(a: {ty}) {{ match a {{ {pattern} => {{}} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let locals = program.functions[0].locals[1..].iter();
            let found: Vec<Type> = locals.map(|local| local.ty.clone()).collect();
            assert_eq!(found, expected, "{pattern} for {ty}");
        }
    }

    #[test]
    fn when_matching_with_tuple_pattern_on_open_type_then_returns_the_types_of_its_parts() {
        let source =
            "fn f(a: u8) { let t = None; match t { Some((b, true)) => b == a, _ => true }; t; }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let first = Rc::new(Type::Integer(Integer::U8));
        let more = vec![Rc::new(Type::Bool)];
        let expected = Type::Option(Rc::new(Type::Tuple(AtLeastOne { first, more })));
        assert_eq!(program.functions[0].locals[1].ty, expected);
    }

    #[test]
    fn when_matching_with_unit_pattern_on_open_type_then_returns_the_unit_type() {
        let source = "fn f() { let t = None; match t { Some(()) => {} None => {} } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let expected = Type::Option(Rc::new(Type::Unit));
        assert_eq!(program.functions[0].locals[0].ty, expected);
    }

    #[test]
    fn when_matching_with_other_types_then_returns_the_line_of_the_first() {
        let cases = [
            ("true => 1,\n_ => 2", 2),
            ("0 => 1,\n_ => true", 3),
            ("0 => b,\n_ => true", 3),
            ("0 => true,\n_ => b", 3),
            ("0 => 1,\n\"a\" => 2", 3),
            ("0 => 1,\nE::A(_) => 2", 3),
            ("0u8 => 1,\n1i8 => 2", 3),
            ("0 => 1,\n1..2i8 => 2", 3),
            ("0 => 1,\n&1 => 2", 3),
            ("0 => 1,\n1i8.. => 2", 3),
            ("0 => 1,\n1u8..=2i8 => 2", 3),
            ("0 => 1,\n'a' => 2", 3),
            ("0 => 1,\n'a'.. => 2", 3),
            ("0 => 1,\n'a'..=2 => 2", 3),
            ("0 => 1,\n1.5 => 2", 3),
            ("0 => 1,\n1.5.. => 2", 3),
            ("0 => 1,\n1.5..=2 => 2", 3),
            ("0 => 1,\n1.5f32..=2f64 => 2", 3),
            ("0 => 1,\n'a'..=1.5 => 2", 3),
            ("0 => 1,\n1..='b' => 2", 3),
            ("0 => 1,\n'a'..=b'b' => 2", 3),
            ("0 => 1,\nb'a'..='b' => 2", 3),
            ("0 => 1,\nb'a'..=1.5 => 2", 3),
            ("0 => 1,\nb'a'..=98i8 => 2", 3),
            ("0 => 1,\nNone => 2", 3),
            ("0 => 1,\nOk(_) => 2", 3),
            ("0 => 1,\n(_, _) => 2", 3),
            ("0 => 1,\n(..) => 2", 3),
        ];
        for (arms, line) in cases {
            let source = format!(
                "enum E {{ A(u8) }} fn f(a: u8, b: &String) -> u8 {{ match a {{\n{arms}\n}} }}"
            );
            let reason = Reason::Types;
            let expected = Error { line, reason };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{arms}"
            );
        }
    }

    #[test]
    fn when_matching_with_mutable_reference_then_returns_the_type_of_each_changed_name() {
        let byte = Type::Integer(Integer::U8);
        let of_struct = Type::Defined(TypeId(0), vec![]);
        let mutable = |ty: &Type| Type::MutableReference(Rc::new(ty.clone()));
        let borrowed = |ty: &Type| Type::Reference(Rc::new(ty.clone()));
        let cases = [
            ("&mut S", "b", "*b = d;", mutable(&of_struct)),
            ("&mut S", "S(b, _)", "*b = 1;", mutable(&byte)),
            ("&mut S", "S(_, b)", "*b = &1;", mutable(&borrowed(&byte))),
            ("&mut S", "S(ref mut b, _)", "*b = 1;", mutable(&byte)),
            ("&mut S", "S(ref b, _)", "", borrowed(&byte)),
            ("&mut S", "S(mut b, _)", "b = 1;", byte.clone()),
            ("&mut S", "b @ S(..)", "*b = d;", mutable(&of_struct)),
            ("&mut S", "&mut S(b, _)", "", byte.clone()),
            ("&mut S", "&mut S(ref mut b, _)", "*b = 1;", mutable(&byte)),
            ("&mut S", "S(_, &b)", "", byte.clone()),
            ("&mut Option<&S>", "Some(S(b, _))", "", borrowed(&byte)),
            ("S", "ref mut b", "*b = d;", mutable(&of_struct)),
            ("S", "S(ref mut b, _)", "*b = 1;", mutable(&byte)),
            (
                "&mut &str",
                "b",
                "*b = \"\";",
                mutable(&borrowed(&Type::Str)),
            ),
        ];
        for (ty, pattern, body, expected) in cases {
            let source = format!(
                "struct S(u8, &'static u8);
                fn f(a: {ty}, d: S) {{ match a {{ {pattern} => {{ {body} }} _ => {{}} }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(
                program.functions[0].locals[2].ty, expected,
                "{ty} {pattern}"
            );
        }
    }

    #[test]
    fn when_matching_with_mutable_reference_pattern_on_open_type_then_returns_its_later_type() {
        let source = "fn f(a: &mut u8) { let c = |&mut b| { b; }; c(a); }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let mut locals = program.functions[0].locals.iter();
        let found = locals.find(|local| local.name == "b").unwrap();
        assert_eq!(found.ty, Type::Integer(Integer::U8));
    }

    #[test]
    fn when_matching_with_pattern_of_a_mutable_reference_on_other_type_then_returns_its_line() {
        for (ty, pattern) in [("u8", "&mut b"), ("&u8", "&mut b"), ("&mut u8", "&b")] {
            let source = format!("fn f(a: {ty}) {{ match a {{\n{pattern} => {{}} }} }}");
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{pattern} for {ty}"
            );
        }
    }

    #[test]
    fn when_matching_with_constant_without_a_known_value_then_returns_it_with_its_line() {
        let cases = [
            ("P", "A", "constant in a pattern", "A"),
            (
                "f64",
                "f64::INFINITY",
                "constant in a pattern",
                "f64::INFINITY",
            ),
            ("f64", "HALF", "constant in a pattern", "HALF"),
            ("f64", "0.0..=HALF", "constant in a pattern", "HALF"),
            (
                "u8",
                "0..=MISSING",
                "end of a range in a pattern",
                "MISSING",
            ),
        ];
        for (ty, pattern, construct, name) in cases {
            let source = format!(
                "#[derive(PartialEq)] struct P(u8); const A: P = P(1); const HALF: f64 = 1.0 / 2.0;
                fn f(a: {ty}) -> bool {{ matches!(a,\n{pattern}) }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Error { line: 3, reason };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(expected), "{pattern}");
        }
    }

    #[test]
    fn when_matching_with_range_up_to_text_then_returns_types_with_its_line() {
        let source = "const A: &str = \"a\"; fn f(a: &str) -> bool { matches!(a,\n..=A) }";
        let reason = Reason::Types;
        let expected = Error { line: 2, reason };
        let found = resolve(&parse(0, source).unwrap().items.into());
        assert_eq!(found, Err(expected));
    }

    #[test]
    fn when_matching_with_zero_beside_a_constant_that_is_zero_then_returns_the_second_as_written() {
        let cases = [
            ("(-0.0, 1) | (ZERO, _)", Some("ZERO")),
            ("(ZERO..=0.0, 1) | (-0.0, _)", Some("-0.0")),
            ("(-0.0, 1) | (ZERO..=ZERO, _)", Some("ZERO..=ZERO")),
            ("(0.0, 1) | (ZERO, _)", None),
            ("(-0.0, 1) | (ONE, _)", None),
        ];
        for (pattern, name) in cases {
            let source = format!(
                "const ZERO: f64 = 0.0; const ONE: f64 = 1.0;
                fn f(a: (f64, u8)) -> bool {{ match a {{\n{pattern} => true, _ => false }} }}"
            );
            let expected = name.map(|name| Error {
                line: 3,
                reason: Reason::Meaning {
                    construct: "zero after a zero of the other sign at the same place",
                    name: name.to_string(),
                },
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{pattern}");
        }
    }
}
