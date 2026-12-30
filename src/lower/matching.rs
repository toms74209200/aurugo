use std::collections::{HashMap, HashSet};

use crate::at_least_one::AtLeastOne;
use crate::go;
use crate::lower::places::{self, Closing, value_of_a_map};
use crate::lower::statements::Destination;
use crate::lower::{Form, Lifted, Lowering, Named, form, item, member, name_of_value, pointee, ty};
use crate::names::{ExportedName, HelperName, LocalName};
use crate::primitive::{Equality, Limit, Logical, Operator, Ordering, Range};
use crate::program::{
    Arm, Binding, Block, Case, Constant, Constructed, Ends, Expr, Fixed, Inside, Inward, Kind,
    LastArm, LocalId, Number, Pattern, Root, Tried, Type, Usage,
};

enum Selection<'a> {
    Constants(AtLeastOne<ArmOfConstants<'a>>),
    Variants(AtLeastOne<ArmOfVariants<'a>>),
    Conditions,
}

struct ArmOfConstants<'a> {
    constants: AtLeastOne<go::Expr>,
    body: &'a Block<Type>,
}

struct ArmOfVariants<'a> {
    variants: AtLeastOne<go::Instance>,
    bindings: &'a [Binding],
    body: &'a Block<Type>,
}

#[derive(Clone, Copy)]
struct Otherwise<'a> {
    bindings: &'a [Binding],
    body: &'a Block<Type>,
}

impl<'a> Selection<'a> {
    fn new(named: Named<'_>, arms: &'a [Arm<Type>], last: &'a LastArm<Type>) -> Self {
        let unguarded = arms.iter().map(|arm| match &arm.tried {
            Tried::Cases(cases) => Some((cases, &arm.body)),
            Tried::Guarded { .. } => None,
        });
        let last = match &last.pattern {
            Pattern::Cases(cases) => Some(Some((cases, &last.body))),
            Pattern::Anything(_) => None,
        };
        let arms: Option<Vec<_>> = unguarded.chain(last).collect();
        let Some(arms) = arms.and_then(AtLeastOne::new) else {
            return Selection::Conditions;
        };
        let constants = arms.borrowed().try_map(|(cases, body)| {
            let constants = cases.borrowed().try_map(|case| match case {
                Case::Constant(value) => match value.value() {
                    Constant::Float(_) => None,
                    _ => Some(fixed(value, expression)),
                },
                _ => None,
            })?;
            Some(ArmOfConstants { constants, body })
        });
        if let Some(arms) = constants {
            return Selection::Constants(arms);
        }
        let variants = arms.try_map(|(cases, body)| {
            let whole = cases.borrowed().try_map(|case| match case {
                Case::Variant {
                    of,
                    name,
                    bindings,
                    inside,
                } if inside.is_empty() => Some(((of, name), bindings.as_slice())),
                _ => None,
            })?;
            let bindings = match (whole.first, whole.more.as_slice()) {
                ((_, bindings), []) | ((_, bindings @ []), _) => bindings,
                _ => return None,
            };
            Some(ArmOfVariants {
                variants: whole.map(|((of, name), _)| item(named, of, name)),
                bindings,
                body,
            })
        });
        variants.map_or(Selection::Conditions, Selection::Variants)
    }
}

pub(super) struct Assertion {
    subject: go::Expr,
    asserted_on: go::Expr,
    variant: go::Instance,
    value: LocalName,
    used: Used,
    holds: LocalName,
}

enum Used {
    OnlyWhetherItHolds,
    Value,
}

pub(super) struct Assertions {
    made: Vec<Assertion>,
    known: HashMap<ExportedName, Vec<usize>>,
    closing: Closing,
}

impl Assertions {
    fn closing(&self, place: &go::Expr) -> Closing {
        let made = self.made.iter();
        let mut made = made.filter(|made| place.locals().contains(&&made.value));
        match made.next() {
            None => self.closing.clone(),
            Some(Assertion { subject, value, .. }) => {
                let closed = closed(subject, value);
                let after = self.closing(subject).statements();
                Closing::After(closed.into_iter().chain(after).collect())
            }
        }
    }

    pub(super) fn read(&self) -> impl Iterator<Item = &go::Expr> {
        self.made.iter().map(|assertion| &assertion.subject)
    }

    pub(super) fn asserted(self) -> Vec<go::Statement> {
        let made = self.made.into_iter();
        let made = made.map(|assertion| go::Statement::Assert {
            value: match assertion.used {
                Used::Value => Some(assertion.value),
                Used::OnlyWhetherItHolds => None,
            },
            holds: assertion.holds,
            subject: assertion.asserted_on,
            variant: assertion.variant,
        });
        made.collect()
    }
}

pub(super) struct Test {
    parts: AtLeastOne<Part>,
    bindings: Vec<(LocalId, go::Expr)>,
}

enum Part {
    Condition(go::Expr),
    Inside(Box<AtLeastOne<Test>>),
}

impl Part {
    fn conditions(&self) -> AtLeastOne<go::Expr> {
        match self {
            Part::Condition(condition) => AtLeastOne {
                first: condition.clone(),
                more: Vec::new(),
            },
            Part::Inside(tests) => tests.conjunction(),
        }
    }
}

impl Test {
    fn condition(&self) -> go::Expr {
        joined(Logical::And, self.conditions())
    }

    fn conditions(&self) -> AtLeastOne<go::Expr> {
        let conditions = self.parts.borrowed().map(Part::conditions);
        let more = conditions.more.into_iter();
        more.fold(conditions.first, AtLeastOne::followed_by)
    }

    fn inside(&self) -> impl Iterator<Item = &AtLeastOne<Test>> {
        self.parts.iter().filter_map(|part| match part {
            Part::Condition(_) => None,
            Part::Inside(tests) => Some(tests.as_ref()),
        })
    }

    fn bound(&self) -> Vec<LocalId> {
        let bindings = self.bindings.iter().map(|(local, _)| *local);
        let inside = self
            .inside()
            .flat_map(|alternatives| alternatives.first.bound());
        bindings.chain(inside).collect()
    }

    pub(super) fn read(&self) -> Vec<&go::Expr> {
        let bindings = self.bindings.iter().map(|(_, place)| place);
        let parts = self.parts.iter().flat_map(|part| match part {
            Part::Condition(condition) => vec![condition],
            Part::Inside(tests) => tests.iter().flat_map(Test::read).collect(),
        });
        parts.chain(bindings).collect()
    }

    pub(super) fn places(&self) -> Vec<&(LocalId, go::Expr)> {
        let inside = self.inside().flat_map(AtLeastOne::iter);
        let inside = inside.flat_map(Test::places);
        self.bindings.iter().chain(inside).collect()
    }
}

impl AtLeastOne<Test> {
    fn conditions(&self) -> AtLeastOne<go::Expr> {
        self.borrowed().map(Test::condition)
    }

    pub(super) fn conjunction(&self) -> AtLeastOne<go::Expr> {
        if self.more.is_empty() {
            return self.first.conditions();
        }
        AtLeastOne {
            first: joined(Logical::Or, self.conditions()),
            more: Vec::new(),
        }
    }
}

enum Found {
    Anything(Vec<(LocalId, go::Expr)>),
    Cases(AtLeastOne<Test>),
}

impl Found {
    fn places(&self) -> Vec<&(LocalId, go::Expr)> {
        match self {
            Found::Anything(places) => places.iter().collect(),
            Found::Cases(tests) => tests.iter().flat_map(Test::places).collect(),
        }
    }

    fn bound(&self) -> Vec<LocalId> {
        match self {
            Found::Anything(places) => places.iter().map(|(local, _)| *local).collect(),
            Found::Cases(tests) => tests.first.bound(),
        }
    }

    fn read(&self) -> Vec<&go::Expr> {
        match self {
            Found::Anything(places) => places.iter().map(|(_, place)| place).collect(),
            Found::Cases(tests) => tests.iter().flat_map(Test::read).collect(),
        }
    }
}

fn has_one_place_for_each<'a>(places: impl IntoIterator<Item = &'a (LocalId, go::Expr)>) -> bool {
    let mut known = HashMap::new();
    let mut places = places.into_iter();
    places.all(|(local, place)| *known.entry(*local).or_insert(place) == place)
}

enum Tested<'a> {
    Cases(AtLeastOne<Test>),
    Guarded(AtLeastOne<Found>, &'a Expr<Type>),
}

impl Tested<'_> {
    fn read(&self) -> Vec<&go::Expr> {
        match self {
            Tested::Cases(tests) => tests.iter().flat_map(Test::read).collect(),
            Tested::Guarded(tries, _) => tries.iter().flat_map(Found::read).collect(),
        }
    }
}

struct TestedArm<'a> {
    tested: Tested<'a>,
    body: &'a Block<Type>,
}

struct Remaining<'a> {
    found: Found,
    body: &'a Block<Type>,
}

#[derive(Clone, Copy)]
enum Bindings<'t> {
    Declared,
    Always(&'t [(LocalId, go::Expr)]),
    Cases(&'t AtLeastOne<Test>),
    Case(&'t Test),
}

impl<'t> From<&'t Found> for Bindings<'t> {
    fn from(found: &'t Found) -> Self {
        match found {
            Found::Anything(bindings) => Bindings::Always(bindings),
            Found::Cases(tests) => Bindings::Cases(tests),
        }
    }
}

struct InPlace<'t> {
    before: Vec<go::Statement>,
    conditions: AtLeastOne<AtLeastOne<go::Expr>>,
    bindings: Bindings<'t>,
}

impl InPlace<'_> {
    fn alternatives(&self) -> AtLeastOne<go::Expr> {
        let conditions = self.conditions.clone();
        conditions.map(|conditions| joined(Logical::And, conditions))
    }

    fn conjuncts(&self) -> AtLeastOne<go::Expr> {
        match self.conditions.more.is_empty() {
            true => self.conditions.first.clone(),
            false => AtLeastOne::only(joined(Logical::Or, self.alternatives())),
        }
    }
}

enum Way<'t> {
    InPlace(Box<InPlace<'t>>),
    InSteps {
        tries: &'t AtLeastOne<Found>,
        bindings: Bindings<'t>,
        guard: &'t Expr<Type>,
    },
}

pub(super) fn conjuncts(condition: go::Expr) -> AtLeastOne<go::Expr> {
    match condition {
        go::Expr::Binary {
            operator: Operator::Logical(Logical::And),
            left,
            right,
        } => conjuncts(*left).followed_by(AtLeastOne::only(*right)),
        condition => AtLeastOne::only(condition),
    }
}

fn closed(subject: &go::Expr, variant: &LocalName) -> Option<go::Statement> {
    let place = subject.target()?;
    let value = go::Expr::Local(variant.clone());
    Some(go::Statement::Assign { place, value })
}

fn can_be_impossible(case: &Case<Type>) -> bool {
    match case {
        Case::Constant(value) => matches!(value.value(), Constant::Unit(_)),
        Case::Variant { .. } => true,
        Case::Range(_) => false,
        Case::Parts { inside, .. } => {
            let mut cases = inside.iter().flat_map(|inside| inside.cases.iter());
            cases.any(can_be_impossible)
        }
        Case::Constructed(constructed) => {
            let mut inside = constructed
                .payload()
                .into_iter()
                .flat_map(|payload| payload.cases());
            inside.any(can_be_impossible)
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Reading {
    Stored,
    InPlace,
    WhereItStands,
}

#[derive(Clone, Copy)]
pub(super) enum Introduction {
    New,
    Declared,
}

impl Lowering<'_, '_> {
    pub(super) fn matching(
        &mut self,
        subject: &Expr<Type>,
        arms: &[Arm<Type>],
        last: &LastArm<Type>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let selection = Selection::new(self.support.named, arms, last);
        let otherwise = match &last.pattern {
            Pattern::Cases(_) => None,
            Pattern::Anything(bindings) => {
                let body = &last.body;
                Some(Otherwise { bindings, body })
            }
        };
        let patterns = arms.iter().map(|arm| arm.tried.bindings());
        let bound = patterns.chain([last.pattern.bindings()]).flatten();
        let bound: Vec<LocalId> = bound.collect();
        let is_opened = self.is_opened(&bound);
        let (lifted, mut assertions) = self.subject(subject, &bound);
        let lifted = match (&selection, is_opened) {
            (Selection::Constants(_) | Selection::Variants(_), false) => {
                self.switched(&subject.ty, lifted, otherwise)
            }
            (Selection::Conditions, _) | (_, true) => lifted,
        };
        let (before, switch) = match selection {
            Selection::Constants(arms) => {
                let Lifted { before, value } = lifted;
                let switch = self.switching(|lowering| {
                    let cases = arms.into_iter().map(|ArmOfConstants { constants, body }| {
                        (constants, lowering.body(body, destination))
                    });
                    go::Statement::Switch {
                        cases: cases.collect(),
                        otherwise: lowering.otherwise(
                            otherwise,
                            (&value, &assertions),
                            destination,
                        ),
                        subject: value,
                    }
                });
                (before, vec![switch])
            }
            Selection::Variants(arms) => {
                let Lifted { before, value } = lifted;
                let outside = self.scope.enter();
                let variant = self.scope.introduce("variant");
                let is_used = arms.iter().any(|arm| !arm.bindings.is_empty());
                let (cases, otherwise) = self.switching(|lowering| {
                    let cases = arms.into_iter().map(|arm| {
                        let outside = lowering.scope.enter();
                        let closing = || {
                            let closed = closed(&value, &variant).into_iter();
                            let after = assertions.closing.clone().statements();
                            Closing::After(closed.chain(after).collect())
                        };
                        let place = go::Expr::Local(variant.clone());
                        let bindings = arm.bindings.iter().flat_map(|Binding { path, local }| {
                            let value = lowering.reached_by(*local, part(&place, path), closing);
                            lowering.bind(*local, value, Introduction::New)
                        });
                        let bindings: Vec<_> = bindings.collect();
                        let body = lowering.body(arm.body, destination);
                        lowering.scope.leave(outside);
                        (arm.variants, bindings.into_iter().chain(body).collect())
                    });
                    let cases = cases.collect();
                    let subject = (&value, &assertions);
                    (cases, lowering.otherwise(otherwise, subject, destination))
                });
                self.scope.leave(outside);
                let switch = go::Statement::TypeSwitch {
                    name: is_used.then_some(variant),
                    subject: value,
                    cases,
                    otherwise,
                };
                (before, vec![switch])
            }
            Selection::Conditions => {
                let has_lifted_guard = arms.iter().any(|arm| match &arm.tried {
                    Tried::Cases(_) => false,
                    Tried::Guarded { guard, .. } => form(guard) > Form::Expression,
                });
                let reading = match (is_opened, has_lifted_guard) {
                    (true, _) => Reading::WhereItStands,
                    (false, true) => Reading::Stored,
                    (false, false) => Reading::InPlace,
                };
                let Lifted {
                    before,
                    value: place,
                } = self.apart(&subject.ty, lifted, reading);
                let tested = arms.iter().map(|arm| TestedArm {
                    tested: match &arm.tried {
                        Tried::Cases(cases) => {
                            Tested::Cases(self.tests(&mut assertions, cases, &place))
                        }
                        Tried::Guarded { tries, guard } => {
                            let tries = tries.borrowed();
                            let found =
                                tries.map(|pattern| self.found(&mut assertions, pattern, &place));
                            Tested::Guarded(found, guard)
                        }
                    },
                    body: &arm.body,
                });
                let mut tested: Vec<_> = tested.collect();
                let cases = arms.iter().flat_map(|arm| arm.tried.cases());
                let is_complete = !cases.chain(last.pattern.cases()).any(can_be_impossible);
                let body = &last.body;
                let end = match self.found(&mut assertions, &last.pattern, &place) {
                    Found::Cases(tests) if !is_complete => {
                        let last = Tested::Cases(tests);
                        tested.push(TestedArm { tested: last, body });
                        None
                    }
                    found => Some(Remaining { found, body }),
                };
                let read = tested.iter().flat_map(|arm| arm.tested.read());
                let bound = end.iter().flat_map(|end| end.found.places());
                let bound = bound.map(|(_, place)| place);
                let read = read.chain(bound).chain(assertions.read());
                let discard = unread(&place, read).into_iter();
                let tried = match AtLeastOne::new(&tested) {
                    None => {
                        let ended = self.ended(end.as_ref(), destination);
                        vec![go::Statement::Block(discard.chain(ended).collect())]
                    }
                    Some(tested) => {
                        let tried = self.tried(&subject.ty, tested, end.as_ref(), destination);
                        discard.chain(tried).collect()
                    }
                };
                let asserted = assertions.asserted().into_iter();
                (before, asserted.chain(tried).collect())
            }
        };
        before.into_iter().chain(switch).collect()
    }

    fn is_opened(&self, bound: &[LocalId]) -> bool {
        bound.iter().any(|local| self.is_pointer(*local))
    }

    pub(super) fn subject(
        &mut self,
        source: &Expr<Type>,
        bound: &[LocalId],
    ) -> (Lifted, Assertions) {
        let known = HashMap::new();
        let made = Vec::new();
        let Kind::Dereference(operand) = &source.kind else {
            let closing = Closing::After(Vec::new());
            let assertions = Assertions {
                made,
                known,
                closing,
            };
            let lifted = self.value(source);
            if !self.is_after_a_new_target(bound) {
                return (lifted, assertions);
            }
            let ty = &source.ty;
            let (name, before) = self.stored(name_of_value(ty), ty, lifted);
            let value = go::Expr::Local(name);
            return (Lifted { before, value }, assertions);
        };
        let (lifted, closing) = match operand.kind {
            _ if let Some(place) = value_of_a_map(operand) => self.opening(bound, |lowering| {
                lowering.copied_from_map(place, places::Used::Lent)
            }),
            Kind::Local(local) => {
                let after = self.closing(Root::Behind(local)).statements();
                (self.pointee(operand), Closing::After(after))
            }
            _ => {
                let (lifted, after) = self.opening(bound, |lowering| {
                    lowering.with_after(|lowering| lowering.pointee(operand))
                });
                (lifted, Closing::After(after))
            }
        };
        let assertions = Assertions {
            made,
            known,
            closing,
        };
        let has_index = |part: &go::Expr| matches!(part, go::Expr::Index { .. });
        let locals = lifted.value.locals();
        let is_of_program = self.names.iter().any(|(_, name)| locals.contains(&name));
        let is_replaced = is_of_program && self.is_after_a_new_target(bound);
        if !self.is_opened(bound) || !(is_replaced || lifted.value.any(&has_index)) {
            return (lifted, assertions);
        }
        let lifted = Lifted {
            before: lifted.before,
            value: lifted.value.address(),
        };
        let (name, before) = self.stored("value", &operand.ty, lifted);
        let value = go::Expr::Pointee(Box::new(go::Expr::Local(name)));
        (Lifted { before, value }, assertions)
    }

    fn reached_by(
        &mut self,
        local: LocalId,
        place: go::Expr,
        closing: impl FnOnce() -> Closing,
    ) -> go::Expr {
        if let Type::Reference(to) = &self.locals[local.0].ty
            && pointee(to).is_some()
        {
            return place.address();
        }
        if !self.is_pointer(local) {
            return place;
        }
        match closing() {
            closing if closing.stores(&place) => {
                self.closing.insert(local, closing);
                place
            }
            closing => {
                let closing = Closing::After(closing.statements());
                self.closing.insert(local, closing);
                place.address()
            }
        }
    }

    fn places(
        &mut self,
        assertions: &Assertions,
        of: &go::Expr,
        bindings: &[Binding],
    ) -> Vec<(LocalId, go::Expr)> {
        let closing = || assertions.closing(of);
        let places = bindings.iter().map(|Binding { path, local }| {
            let place = self.reached_by(*local, part(of, path), closing);
            (*local, place)
        });
        places.collect()
    }

    pub(super) fn apart(
        &mut self,
        of: &Type,
        Lifted { before, value }: Lifted,
        reading: Reading,
    ) -> Lifted {
        match (value, of) {
            (go::Expr::Struct { item, fields }, Type::Tuple(parts)) => {
                let fields = fields
                    .into_iter()
                    .zip(parts.iter())
                    .map(|((name, value), of)| {
                        let before = Vec::new();
                        let Lifted { before, value } =
                            self.apart(of, Lifted { before, value }, reading);
                        (before, (name, value))
                    });
                let (stored, fields): (Vec<_>, _) = fields.unzip();
                Lifted {
                    before: before
                        .into_iter()
                        .chain(stored.into_iter().flatten())
                        .collect(),
                    value: go::Expr::Struct { item, fields },
                }
            }
            (value, _) if matches!(reading, Reading::WhereItStands) && value.is_place() => {
                Lifted { before, value }
            }
            (value, of) => {
                let lifted = Lifted { before, value };
                let (name, before) = match reading {
                    Reading::Stored => self.stored(name_of_value(of), of, lifted),
                    Reading::InPlace | Reading::WhereItStands => self.local(of, lifted),
                };
                let value = go::Expr::Local(name);
                Lifted { before, value }
            }
        }
    }

    pub(super) fn destructured(
        &mut self,
        pattern: &Pattern<Type>,
        value: &Expr<Type>,
    ) -> Vec<go::Statement> {
        let bound = pattern.bindings();
        let reading = match self.is_opened(&bound) {
            true => Reading::WhereItStands,
            false => Reading::InPlace,
        };
        let (lifted, mut assertions) = self.subject(value, &bound);
        let Lifted {
            before,
            value: whole,
        } = self.apart(&value.ty, lifted, reading);
        let found = self.found(&mut assertions, pattern, &whole);
        let unmet = match &found {
            Found::Cases(tests) if pattern.cases().into_iter().any(can_be_impossible) => {
                let condition = joined(Logical::Or, tests.conditions());
                Some(go::Expr::Not(Box::new(condition)))
            }
            Found::Cases(_) | Found::Anything(_) => None,
        };
        let bound = found.places().into_iter().map(|(_, place)| place);
        let read = bound.chain(&unmet);
        let discard = unread(&whole, read.chain(assertions.read()));
        let bound = match &found {
            Found::Anything(places) => self.always(places, Introduction::New),
            Found::Cases(tests) => self.alternatives(tests, Introduction::New),
        };
        let check = unmet.map(|condition| {
            go::Statement::If(Box::new(go::If {
                condition,
                then: vec![impossible()],
                otherwise: go::Else::Nothing,
            }))
        });
        let before = before.into_iter().chain(discard);
        let checked = assertions.asserted().into_iter().chain(check);
        before.chain(checked).chain(bound).collect()
    }

    fn always(
        &mut self,
        places: &[(LocalId, go::Expr)],
        introduction: Introduction,
    ) -> Vec<go::Statement> {
        let bound = places
            .iter()
            .flat_map(|(local, place)| self.bind(*local, place.clone(), introduction));
        bound.collect()
    }

    fn tried(
        &mut self,
        matched: &Type,
        arms: AtLeastOne<&TestedArm<'_>>,
        end: Option<&Remaining<'_>>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let ways = arms.map(|arm| (self.way(&arm.tested), arm.body));
        let in_place = ways.borrowed().try_map(|(way, body)| match way {
            Way::InPlace(tested) => Some((&**tested, *body)),
            Way::InSteps { .. } => None,
        });
        match in_place {
            Some(arms) => self.in_place(matched, arms, end, destination),
            None => self.one_after_another(&ways, end, destination),
        }
    }

    fn way<'t>(&mut self, tested: &'t Tested<'_>) -> Way<'t> {
        let (tries, guard) = match tested {
            Tested::Cases(tests) => {
                return Way::InPlace(Box::new(InPlace {
                    before: Vec::new(),
                    conditions: tests.borrowed().map(Test::conditions),
                    bindings: Bindings::Cases(tests),
                }));
            }
            Tested::Guarded(tries, guard) => (tries, *guard),
        };
        let bindings = self.bindings_after(tries);
        let declared = match (form(guard), bindings, &tries.first, &tries.more[..]) {
            (
                Form::Expression,
                Bindings::Always(_) | Bindings::Cases(_) | Bindings::Case(_),
                ..,
            ) => Vec::new(),
            (Form::Expression, Bindings::Declared, Found::Cases(tests), []) => self.declared(tests),
            (Form::Expression, Bindings::Declared, ..)
            | (Form::ExpressionAfterStatements | Form::Statements, ..) => {
                return Way::InSteps {
                    tries,
                    bindings,
                    guard,
                };
            }
        };
        let guarded = tries.borrowed().map(|found| {
            self.matched.extend(found.places().into_iter().cloned());
            let Lifted { before, value } = self.value(guard);
            let conditions = match found {
                Found::Anything(_) => conjuncts(value),
                Found::Cases(tests) => tests.conjunction().followed_by(conjuncts(value)),
            };
            (before, conditions)
        });
        let before = guarded.iter().flat_map(|(before, _)| before.clone());
        Way::InPlace(Box::new(InPlace {
            before: declared.into_iter().chain(before).collect(),
            conditions: guarded.map(|(_, conditions)| conditions),
            bindings,
        }))
    }

    fn bindings_after<'t>(&self, tries: &'t AtLeastOne<Found>) -> Bindings<'t> {
        let read = tries.iter().flat_map(Found::places);
        let read = read.filter(|(local, _)| self.locals[local.0].usage != Usage::NeverRead);
        let mut each = tries.iter().map(Found::places);
        if !(each.all(has_one_place_for_each) && has_one_place_for_each(read)) {
            return Bindings::Declared;
        }
        match (&tries.first, &tries.more[..]) {
            (Found::Cases(tests), [_, ..]) => Bindings::Case(&tests.first),
            (found @ (Found::Anything(_) | Found::Cases(_)), _) => found.into(),
        }
    }

    fn in_place(
        &mut self,
        matched: &Type,
        arms: AtLeastOne<(&InPlace<'_>, &Block<Type>)>,
        end: Option<&Remaining<'_>>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let before = arms.iter().flat_map(|(tested, _)| tested.before.clone());
        let before: Vec<_> = before.collect();
        let tried = match name_of_value(matched) {
            "option" | "result" if arms.more.is_empty() => {
                let (tested, body) = arms.first;
                go::Statement::If(Box::new(go::If {
                    condition: joined(Logical::Or, tested.alternatives()),
                    then: self.arm(tested.bindings, body, destination),
                    otherwise: self.ended(end, destination).into(),
                }))
            }
            _ => self.switching(|lowering| {
                let cases = arms.into_iter().map(|(tested, body)| {
                    let body = lowering.arm(tested.bindings, body, destination);
                    (tested.alternatives(), body)
                });
                go::Statement::ConditionSwitch {
                    cases: cases.collect(),
                    otherwise: lowering.ended(end, destination),
                }
            }),
        };
        before.into_iter().chain([tried]).collect()
    }

    fn one_after_another(
        &mut self,
        arms: &AtLeastOne<(Way<'_>, &Block<Type>)>,
        end: Option<&Remaining<'_>>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let name = self.scope.introduce("matched");
        let flag = go::Expr::Local(name.clone());
        let declare = go::Statement::Declare {
            name: name.clone(),
            ty: go::Type::Bool,
        };
        let (ran, untried) = match destination {
            Destination::Return => (None, None),
            Destination::Place(_) | Destination::Discard => {
                let place = go::Target::from(name.clone());
                let value = go::Expr::Bool(true);
                let ran = go::Statement::Assign { place, value };
                (Some(ran), Some(go::Expr::Not(Box::new(flag.clone()))))
            }
        };
        let tried = arms.iter().enumerate().flat_map(|(index, (way, body))| {
            let untried = untried.iter().filter(|_| index > 0).cloned();
            match way {
                Way::InPlace(tested) => {
                    let conditions = untried.chain(tested.conjuncts()).collect();
                    let tried = self.only_if(conditions, |lowering| {
                        let body = lowering.arm(tested.bindings, body, destination);
                        ran.iter().cloned().chain(body).collect()
                    });
                    tested.before.iter().cloned().chain(tried).collect()
                }
                Way::InSteps {
                    tries,
                    bindings,
                    guard,
                } => self.only_if(untried.collect(), |lowering| {
                    let guarded = lowering.in_steps(tries, *bindings, guard, &name);
                    let then = lowering.arm(*bindings, body, destination);
                    let branches = go::Statement::If(Box::new(go::If {
                        condition: flag.clone(),
                        then,
                        otherwise: go::Else::Nothing,
                    }));
                    guarded.into_iter().chain([branches]).collect()
                }),
            }
        });
        let tried: Vec<_> = tried.collect();
        let end = self.ended(end, destination);
        let untried = untried.into_iter().filter(|_| !end.is_empty()).collect();
        let end = self.only_if(untried, |_| end);
        [declare].into_iter().chain(tried).chain(end).collect()
    }

    fn only_if(
        &mut self,
        conditions: Vec<go::Expr>,
        then: impl FnOnce(&mut Self) -> Vec<go::Statement>,
    ) -> Vec<go::Statement> {
        let Some(conditions) = AtLeastOne::new(conditions) else {
            return then(self);
        };
        let outside = self.scope.enter();
        let then = then(self);
        self.scope.leave(outside);
        vec![go::Statement::If(Box::new(go::If {
            condition: joined(Logical::And, conditions),
            then,
            otherwise: go::Else::Nothing,
        }))]
    }

    fn in_steps(
        &mut self,
        tries: &AtLeastOne<Found>,
        bindings: Bindings<'_>,
        guard: &Expr<Type>,
        flag: &LocalName,
    ) -> Vec<go::Statement> {
        let declared = match bindings {
            Bindings::Declared => self.declarations(tries.first.bound()),
            Bindings::Always(_) | Bindings::Cases(_) | Bindings::Case(_) => Vec::new(),
        };
        let place = Destination::Place(flag.clone().into());
        let untried = go::Expr::Not(Box::new(go::Expr::Local(flag.clone())));
        let tried = tries.iter().enumerate().flat_map(|(index, found)| {
            let untried = (index > 0).then(|| untried.clone());
            let conditions: Vec<_> = match found {
                Found::Anything(_) => untried.into_iter().collect(),
                Found::Cases(tests) => untried.into_iter().chain(tests.conjunction()).collect(),
            };
            let deliver = match conditions[..] {
                [] => Lowering::deliver,
                [..] => Lowering::inside_braces,
            };
            self.only_if(conditions, |lowering| {
                let bound = lowering.found_in(found, bindings);
                let names = lowering.names.clone();
                let guarded = deliver(lowering, guard, &place);
                lowering.names = names;
                bound.into_iter().chain(guarded).collect()
            })
        });
        let tried: Vec<_> = tried.collect();
        declared.into_iter().chain(tried).collect()
    }

    fn found_in(&mut self, found: &Found, bindings: Bindings<'_>) -> Vec<go::Statement> {
        match (bindings, found) {
            (Bindings::Always(_) | Bindings::Cases(_) | Bindings::Case(_), found) => {
                self.matched.extend(found.places().into_iter().cloned());
                Vec::new()
            }
            (Bindings::Declared, Found::Anything(places)) => {
                self.always(places, Introduction::Declared)
            }
            (Bindings::Declared, Found::Cases(tests)) => {
                self.alternatives(tests, Introduction::Declared)
            }
        }
    }

    fn declared(&mut self, tests: &AtLeastOne<Test>) -> Vec<go::Statement> {
        let declared = self.declarations(tests.first.bound());
        let branches = tests.borrowed().map(|test| go::If {
            condition: test.condition(),
            then: self.bindings(test, Introduction::Declared),
            otherwise: go::Else::Nothing,
        });
        let more = branches.more.into_iter().rev();
        let otherwise = more.fold(go::Else::Nothing, |otherwise, branch| {
            go::Else::If(Box::new(go::If {
                otherwise,
                ..branch
            }))
        });
        let assigned = go::Statement::If(Box::new(go::If {
            otherwise,
            ..branches.first
        }));
        declared.into_iter().chain([assigned]).collect()
    }

    fn declarations(&mut self, locals: Vec<LocalId>) -> Vec<go::Statement> {
        let declared = locals.into_iter().flat_map(|local| {
            let (name, ty) = self.introduced(local);
            let discard = discard(self.locals[local.0].usage, &name);
            let declare = go::Statement::Declare { name, ty };
            std::iter::once(declare).chain(discard)
        });
        declared.collect()
    }

    fn ended(
        &mut self,
        end: Option<&Remaining<'_>>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        match end {
            Some(Remaining { found, body }) => self.arm(found.into(), body, destination),
            None => vec![impossible()],
        }
    }

    fn arm(
        &mut self,
        bindings: Bindings<'_>,
        body: &Block<Type>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let outside = self.scope.enter();
        let bindings = match bindings {
            Bindings::Declared => Vec::new(),
            Bindings::Always(places) => self.always(places, Introduction::New),
            Bindings::Cases(tests) => self.alternatives(tests, Introduction::New),
            Bindings::Case(test) => self.bindings(test, Introduction::New),
        };
        let body = self.body(body, destination);
        self.scope.leave(outside);
        bindings.into_iter().chain(body).collect()
    }

    fn switched(&mut self, ty: &Type, lifted: Lifted, otherwise: Option<Otherwise<'_>>) -> Lifted {
        let is_bound = otherwise.is_some_and(|otherwise| !otherwise.bindings.is_empty());
        match (&lifted.value, is_bound) {
            (
                go::Expr::Integer { .. }
                | go::Expr::Named(_)
                | go::Expr::Float(_)
                | go::Expr::Character(_)
                | go::Expr::Byte(_)
                | go::Expr::Struct { .. },
                _,
            )
            | (_, true) => {
                let (name, before) = self.local(ty, lifted);
                let value = go::Expr::Local(name);
                Lifted { before, value }
            }
            (_, false) => lifted,
        }
    }

    fn found(
        &mut self,
        assertions: &mut Assertions,
        pattern: &Pattern<Type>,
        subject: &go::Expr,
    ) -> Found {
        match pattern {
            Pattern::Anything(bindings) => {
                Found::Anything(self.places(assertions, subject, bindings))
            }
            Pattern::Cases(cases) => Found::Cases(self.tests(assertions, cases, subject)),
        }
    }

    pub(super) fn tests(
        &mut self,
        assertions: &mut Assertions,
        cases: &AtLeastOne<Case<Type>>,
        subject: &go::Expr,
    ) -> AtLeastOne<Test> {
        let cases = cases.borrowed();
        cases.map(|case| self.test(assertions, case, subject))
    }

    fn test(&mut self, assertions: &mut Assertions, case: &Case<Type>, subject: &go::Expr) -> Test {
        let (variant, bindings, inside) = match case {
            Case::Constant(value) => {
                let condition = match value.value() {
                    Constant::Bool(true) => subject.clone(),
                    Constant::Bool(false) => go::Expr::Not(Box::new(subject.clone())),
                    _ => go::Expr::Binary {
                        operator: Operator::Equality(Equality::Equal),
                        left: Box::new(subject.clone()),
                        right: Box::new(fixed(value, expression)),
                    },
                };
                return Test {
                    parts: AtLeastOne {
                        first: Part::Condition(condition),
                        more: Vec::new(),
                    },
                    bindings: Vec::new(),
                };
            }
            Case::Range(ends) => {
                let range = match ends {
                    Ends::Integers(range) => range.borrowed().map(|end| fixed(end, number)),
                    Ends::Floats(range) => range
                        .borrowed()
                        .map(|end| fixed(end, |end| go::Expr::Float(end.clone()))),
                    Ends::Characters(range) => range
                        .borrowed()
                        .map(|end| fixed(end, |end| go::Expr::Character(*end))),
                };
                return Test {
                    parts: within(subject, range).map(Part::Condition),
                    bindings: Vec::new(),
                };
            }
            Case::Constructed(constructed) => {
                return self.constructed(assertions, constructed, subject);
            }
            Case::Variant {
                of,
                name,
                bindings,
                inside,
            } => (item(self.support.named, of, name), bindings, inside),
            Case::Parts { bindings, inside } => {
                let bindings = self.places(assertions, subject, bindings);
                let parts = inside.borrowed();
                let parts = parts.map(|inside| self.inside(assertions, inside, subject));
                return Test { parts, bindings };
            }
        };
        let used = match bindings.is_empty() && inside.is_empty() {
            true => Used::OnlyWhetherItHolds,
            false => Used::Value,
        };
        let (value, holds) = self.asserted(assertions, variant, subject, used);
        let value = go::Expr::Local(value);
        let inside = inside.iter();
        let inside = inside.map(|inside| self.inside(assertions, inside, &value));
        Test {
            parts: AtLeastOne {
                first: Part::Condition(go::Expr::Local(holds)),
                more: inside.collect(),
            },
            bindings: self.places(assertions, &value, bindings),
        }
    }

    fn inside(
        &mut self,
        assertions: &mut Assertions,
        Inside { path, cases }: &Inside<Type>,
        subject: &go::Expr,
    ) -> Part {
        let subject = part(subject, path);
        Part::Inside(Box::new(self.tests(assertions, cases, &subject)))
    }

    fn constructed(
        &mut self,
        assertions: &mut Assertions,
        constructed: &Constructed<Box<Pattern<Type>>, ()>,
        subject: &go::Expr,
    ) -> Test {
        let member = |member| {
            let receiver = Box::new(subject.clone());
            let field = member;
            go::Expr::Field { receiver, field }
        };
        let not = |flag| go::Expr::Not(Box::new(member(flag)));
        let (condition, payload) = match constructed {
            Constructed::Some(payload) => {
                let value = member(go::Member::Value);
                (member(go::Member::IsSome), Some((payload, value)))
            }
            Constructed::None(()) => (not(go::Member::IsSome), None),
            Constructed::Ok(payload, ()) => {
                let value = member(go::Member::Value);
                (member(go::Member::IsOk), Some((payload, value)))
            }
            Constructed::Err(payload, ()) => {
                let error = member(go::Member::Error);
                (not(go::Member::IsOk), Some((payload, error)))
            }
        };
        let found = payload.map(|(pattern, subject)| self.found(assertions, pattern, &subject));
        let (bindings, inside) = match found {
            None => (Vec::new(), Vec::new()),
            Some(Found::Anything(bindings)) => (bindings, Vec::new()),
            Some(Found::Cases(tests)) => (Vec::new(), vec![Part::Inside(Box::new(tests))]),
        };
        let parts = AtLeastOne {
            first: Part::Condition(condition),
            more: inside,
        };
        Test { parts, bindings }
    }

    fn read_if_any(&mut self, place: &go::Expr) -> go::Expr {
        let is_of_case = |part: &go::Expr| {
            let go::Expr::Field { field, .. } = part else {
                return false;
            };
            matches!(field, go::Member::Value | go::Member::Error)
        };
        match place {
            go::Expr::Field { receiver, field } => go::Expr::Field {
                receiver: Box::new(self.read_if_any(receiver)),
                field: field.clone(),
            },
            go::Expr::Pointee(pointer) if pointer.any(&is_of_case) => {
                let pointer = self.read_if_any(pointer);
                self.helped(HelperName::ValueBehind, None, vec![pointer])
            }
            place => place.clone(),
        }
    }

    fn asserted(
        &mut self,
        assertions: &mut Assertions,
        variant: go::Instance,
        subject: &go::Expr,
        used: Used,
    ) -> (LocalName, LocalName) {
        let next = assertions.made.len();
        let known = assertions.known.entry(variant.name.clone()).or_default();
        let same = known
            .iter()
            .copied()
            .find(|index| assertions.made[*index].subject == *subject);
        let index = same.unwrap_or(next);
        if index == next {
            known.push(next);
            let asserted_on = self.read_if_any(subject);
            assertions.made.push(Assertion {
                subject: subject.clone(),
                asserted_on,
                value: self.scope.introduce(&format!("as{}", variant.name)),
                used: Used::OnlyWhetherItHolds,
                holds: self.scope.introduce(&format!("is{}", variant.name)),
                variant,
            });
        }
        let assertion = &mut assertions.made[index];
        if let Used::Value = used {
            assertion.used = used;
        }
        (assertion.value.clone(), assertion.holds.clone())
    }

    pub(super) fn alternatives(
        &mut self,
        tests: &AtLeastOne<Test>,
        introduction: Introduction,
    ) -> Vec<go::Statement> {
        let first = &tests.first;
        let Some((last, middle)) = tests.more.split_last() else {
            return self.bindings(first, introduction);
        };
        let mut bound = first.bound();
        let declared = match introduction {
            Introduction::New => {
                bound.retain(|local| self.locals[local.0].usage != Usage::NeverRead);
                self.declarations(bound.clone())
            }
            Introduction::Declared => {
                bound.retain(|local| self.names.contains_key(local));
                Vec::new()
            }
        };
        if bound.is_empty() {
            return Vec::new();
        }
        let cases = std::iter::once(first).chain(middle).map(|test| {
            let first = test.condition();
            let more = Vec::new();
            let bindings = self.bindings(test, Introduction::Declared);
            (AtLeastOne { first, more }, bindings)
        });
        let switch = go::Statement::ConditionSwitch {
            cases: cases.collect(),
            otherwise: self.bindings(last, Introduction::Declared),
        };
        declared.into_iter().chain([switch]).collect()
    }

    fn bindings(&mut self, test: &Test, introduction: Introduction) -> Vec<go::Statement> {
        let bindings = test.bindings.iter();
        let bindings =
            bindings.flat_map(|(local, value)| self.bind(*local, value.clone(), introduction));
        let bindings: Vec<_> = bindings.collect();
        let inside = test.inside();
        let inside = inside.flat_map(|tests| self.alternatives(tests, introduction));
        bindings.into_iter().chain(inside).collect()
    }

    pub(super) fn bind(
        &mut self,
        local: LocalId,
        value: go::Expr,
        introduction: Introduction,
    ) -> Vec<go::Statement> {
        match (introduction, self.locals[local.0].usage) {
            (Introduction::New, Usage::NeverRead) => Vec::new(),
            (Introduction::New, usage) => {
                let (name, ty) = self.introduced(local);
                let discard = discard(usage, &name);
                let init = value;
                let bound = go::Statement::Var { name, ty, init };
                std::iter::once(bound).chain(discard).collect()
            }
            (Introduction::Declared, _) => {
                let place = self.names.get(&local).cloned();
                let place = place.into_iter().map(go::Target::from);
                let assign = place.map(|place| go::Statement::Assign {
                    place,
                    value: value.clone(),
                });
                assign.collect()
            }
        }
    }

    pub(super) fn introduced(&mut self, local: LocalId) -> (LocalName, go::Type) {
        let source = &self.locals[local.0];
        let name = self.scope.introduce(&source.name);
        self.named(local, name.clone());
        let held = match (self.closing.get_mut(&local), pointee(&source.ty)) {
            (Some(Closing::Stored { value, .. }), Some(copied)) => {
                *value = go::Expr::Local(name.clone());
                copied
            }
            _ => &source.ty,
        };
        (name, ty(self.support.named, held))
    }

    fn otherwise(
        &mut self,
        otherwise: Option<Otherwise<'_>>,
        (subject, assertions): (&go::Expr, &Assertions),
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let Some(Otherwise { bindings, body }) = otherwise else {
            return vec![impossible()];
        };
        let outside = self.scope.enter();
        let bindings = self.places(assertions, subject, bindings).into_iter();
        let bindings =
            bindings.flat_map(|(local, value)| self.bind(local, value, Introduction::New));
        let bindings: Vec<_> = bindings.collect();
        let body = self.body(body, destination);
        self.scope.leave(outside);
        bindings.into_iter().chain(body).collect()
    }
}

pub(super) fn discard(usage: Usage, name: &LocalName) -> Option<go::Statement> {
    match usage {
        Usage::Read | Usage::NeverRead => None,
        Usage::OnlyChanged => Some(go::Statement::Discard(go::Expr::Local(name.clone()))),
    }
}

pub(super) fn part(of: &go::Expr, path: &[Inward]) -> go::Expr {
    match (of, path) {
        (go::Expr::Struct { fields, .. }, [Inward::Field(field), path @ ..])
            if let Some((_, value)) = fields.iter().find(|(name, _)| *name == field.name) =>
        {
            part(value, path)
        }
        (of, path) => path.iter().fold(of.clone(), |of, step| match step {
            Inward::Field(field) => member(of, field),
            Inward::Behind => go::Expr::Pointee(Box::new(of)),
        }),
    }
}

pub(super) fn unread<'a>(
    place: &go::Expr,
    read: impl Iterator<Item = &'a go::Expr>,
) -> Vec<go::Statement> {
    let read: HashSet<_> = read.flat_map(go::Expr::locals).collect();
    let stored = place.locals().into_iter();
    let unread = stored.filter(|variable| !read.contains(variable));
    let unread = unread.map(|variable| go::Expr::Local(variable.clone()));
    unread.map(go::Statement::Discard).collect()
}

pub(super) fn impossible() -> go::Statement {
    go::Statement::Panic(go::Expr::Text("unreachable".to_string()))
}

pub(super) fn joined(operator: Logical, operands: AtLeastOne<go::Expr>) -> go::Expr {
    let AtLeastOne { first, more } = operands;
    match AtLeastOne::new(more) {
        None => first,
        Some(more) => go::Expr::Joined {
            operator,
            first: Box::new(first),
            more: Box::new(more),
        },
    }
}

pub(super) fn within(subject: &go::Expr, range: Range<go::Expr>) -> AtLeastOne<go::Expr> {
    let compared = |ordering, end| go::Expr::Binary {
        operator: Operator::Ordering(ordering),
        left: Box::new(subject.clone()),
        right: Box::new(end),
    };
    let from = |start| compared(Ordering::GreaterEqual, start);
    let (start, limit, end) = match range {
        Range::From(start) => {
            let (first, more) = (from(start), Vec::new());
            return AtLeastOne { first, more };
        }
        Range::To { start, limit, end } => (start, limit, end),
    };
    let ordering = match limit {
        Limit::Included => Ordering::LessEqual,
        Limit::Excluded => Ordering::Less,
    };
    let end = compared(ordering, end);
    let (first, more) = match start {
        None => (end, Vec::new()),
        Some(start) => (from(start), vec![end]),
    };
    AtLeastOne { first, more }
}

fn fixed<T>(value: &Fixed<T>, expression: impl Fn(&T) -> go::Expr) -> go::Expr {
    match value {
        Fixed::Written(value) => expression(value),
        Fixed::Named(name, _) => go::Expr::Constant(name.as_ref().clone()),
    }
}

fn number(value: &Number) -> go::Expr {
    match *value {
        Number::Digits { sign, magnitude } => go::Expr::Integer { sign, magnitude },
        Number::Byte(value) => go::Expr::Byte(value),
    }
}

pub(super) fn expression(value: &Constant) -> go::Expr {
    match value {
        Constant::Bool(value) => go::Expr::Bool(*value),
        Constant::Integer(value) => number(value),
        Constant::Float(value) => go::Expr::Float(value.clone()),
        Constant::Character(value) => go::Expr::Character(*value),
        Constant::Text(value) => go::Expr::Text(value.clone()),
        Constant::Unit(name) => go::Expr::Constant(name.clone()),
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_matching_with_each_form_of_arms_then_returns_the_switch_for_it() {
        let cases = [
            (
                "a: u8",
                "match a { 0 | 1 => 1, _ => 2 }",
                "switch a {
                case 0, 1:
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "a: bool",
                "match a { true => 1, false => 2 }",
                "switch a {
                case true:
                    return 1
                case false:
                    return 2
                default:
                    panic(\"unreachable\")
                }",
            ),
            (
                "a: &str",
                "match a { \"b\" => 1, _ => 2 }",
                "switch a {
                case \"b\":
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "a: U",
                "match a { U::A => 1, b => 2 }",
                "switch a {
                case UA:
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "a: E",
                "match a { E::A => 1, E::B(b, _) => b, E::C { d } | E::D(d) => 2 }",
                "switch variant := a.(type) {
                case EA:
                    return 1
                case EB:
                    var b uint8 = variant.Field0
                    return b
                case EC, ED:
                    return 2
                default:
                    panic(\"unreachable\")
                }",
            ),
            (
                "a: E",
                "match a { E::B(b, _) => 1, _ => 2 }",
                "switch a.(type) {
                case EB:
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "a: E",
                "match a { E::B(1, _) | E::A => 1, E::B(b, U::A | U::B) => b, _ => 2 }",
                "asEB, isEB := a.(EB)
                _, isEA := a.(EA)
                switch {
                case isEB && asEB.Field0 == 1, isEA:
                    return 1
                case isEB && (asEB.Field1 == UA || asEB.Field1 == UB):
                    var b uint8 = asEB.Field0
                    return b
                default:
                    return 2
                }",
            ),
            (
                "a: E",
                "match a { E::F(true, _) => 1, E::F(false, E::F(_, E::A)) => 2, _ => 3 }",
                "asEF, isEF := a.(EF)
                asEF2, isEF2 := asEF.Field1.(EF)
                _, isEA := asEF2.Field1.(EA)
                switch {
                case isEF && asEF.Field0:
                    return 1
                case isEF && !asEF.Field0 && isEF2 && isEA:
                    return 2
                default:
                    return 3
                }",
            ),
        ];
        for (parameter, body, expected) in cases {
            let source = format!(
                "enum U {{ A, B }}
                enum E {{ A, B(u8, U), C {{ d: u8 }}, D(u8), F(bool, &'static E) }}
                fn f({parameter}) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_library_types_then_returns_tests_of_their_flags() {
        let cases = [
            (
                "a: Option<u8>",
                "match a { Some(b) => b, None => 1 }",
                "if a.some {
                    var b uint8 = a.value
                    return b
                } else {
                    return 1
                }",
            ),
            (
                "a: &Result<Option<u8>, String>",
                "match a { Ok(None) => 1, Ok(Some(b)) => *b, Err(_) => 2 }",
                "switch {
                case a.ok && !a.value.some:
                    return 1
                case a.ok && a.value.some:
                    var b uint8 = a.value.value
                    return b
                default:
                    return 2
                }",
            ),
            (
                "a: Option<bool>",
                "match a { Some(true) | None => 1, Some(false) => 2 }",
                "if a.some && a.value || !a.some {
                    return 1
                } else {
                    return 2
                }",
            ),
            (
                "a: Option<u8>",
                "match a { Some(0 | 1) | None => 1, Some(_) => 2 }",
                "if a.some && (a.value == 0 || a.value == 1) || !a.some {
                    return 1
                } else {
                    return 2
                }",
            ),
            (
                "a: &Option<u8>",
                "match g(a) { Some(b) => *b, None => 1 }",
                "var option Option[uint8] = G(a)
                if option.some {
                    var b uint8 = option.value
                    return b
                } else {
                    return 1
                }",
            ),
            (
                "a: Option<u8>",
                "match a { Some(_) | None => 1 }",
                "{
                    _ = a
                    return 1
                }",
            ),
            (
                "a: Option<u8>",
                "match a { None => 1, b => f(b) }",
                "if !a.some {
                    return 1
                } else {
                    var b Option[uint8] = a
                    return F(b)
                }",
            ),
            (
                "a: Option<E>",
                "match a { Some(E::A(b)) => b, Some(E::B(c)) => c, None => 1 }",
                "asEA, isEA := a.value.(EA)
                asEB, isEB := a.value.(EB)
                switch {
                case a.some && isEA:
                    var b uint8 = asEA.Field0
                    return b
                case a.some && isEB:
                    var c uint8 = asEB.Field0
                    return c
                case !a.some:
                    return 1
                default:
                    panic(\"unreachable\")
                }",
            ),
        ];
        for (parameter, body, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let source = format!(
                "enum E {{ A(u8), B(u8) }} fn f({parameter}) -> u8 {{ {body} }}
                fn g(a: &Option<u8>) -> &Option<u8> {{ a }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_bindings_in_alternatives_then_returns_them_declared_before_a_switch() {
        let cases = [
            (
                "E::A(b, c) | E::B(c, b) => g(*b, *c), E::C(_) => 1",
                "case isEA, isEB:
                    var b uint8
                    var c uint8
                    switch {
                    case isEA:
                        b = asEA.Field0
                        c = asEA.Field1
                    default:
                        c = asEB.Field0
                        b = asEB.Field1
                    }
                    return G(b, c)",
            ),
            (
                "E::C(E::A(b, _) | E::B(_, b)) => *b, _ => 1",
                "case isEC && (isEA || isEB):
                    var b uint8
                    switch {
                    case isEA:
                        b = asEA.Field0
                    default:
                        b = asEB.Field1
                    }
                    return b",
            ),
            (
                "E::A(b, 1) | E::C(E::A(b, _) | E::C(E::B(b, _))) => *b, _ => 1",
                "case isEA && asEA.Field1 == 1, isEC && (isEA2 || isEC2 && isEB):
                    var b uint8
                    switch {
                    case isEA && asEA.Field1 == 1:
                        b = asEA.Field0
                    default:
                        switch {
                        case isEA2:
                            b = asEA2.Field0
                        default:
                            b = asEB.Field0
                        }
                    }
                    return b",
            ),
        ];
        for (arms, expected) in cases {
            let source = format!(
                "enum E {{ A(u8, u8), B(u8, u8), C(&'static E) }}
                fn g(a: u8, b: u8) -> u8 {{ a }}
                fn f(a: &E) -> u8 {{ match a {{ {arms} }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file
                .lines()
                .skip_while(|line| !line.starts_with("\tcase isE"));
            let lines = lines.take_while(|line| !["\tdefault:", "\tcase isEC:"].contains(line));
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{arms}");
        }
    }

    #[test]
    fn when_matching_with_each_subject_then_returns_it_stored_where_go_needs_a_variable() {
        let cases = [
            ("match g(a) { 0 => 1, _ => 2 }", vec!["switch G(a) {"]),
            (
                "match g(a) { 0 => 1, b => b }",
                vec!["var value uint8 = G(a)", "switch value {"],
            ),
            ("match a / 2 { 0 => 1, _ => 2 }", vec!["switch a / 2 {"]),
            (
                "match 5u8 { 0 => 1, _ => a }",
                vec!["var value uint8 = 5", "switch value {"],
            ),
            (
                "match E::A(a) { E::A(_) => 1, _ => 2 }",
                vec!["var value E = EA{Field0: a}", "switch value.(type) {"],
            ),
            ("match h(a) { E::A(_) => 1, _ => 2 }", {
                vec!["switch H(a).(type) {"]
            }),
            (
                "match h(a) { E::A(1) => 1, _ => 2 }",
                vec!["var value E = H(a)", "asEA, isEA := value.(EA)", "switch {"],
            ),
            (
                "match (if a == 1 { a } else { 2 }) { 1 => 1, _ => 2 }",
                vec![
                    "var value uint8",
                    "if a == 1 {",
                    "value = a",
                    "} else {",
                    "value = 2",
                    "}",
                    "switch value {",
                ],
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), B }} fn g(a: u8) -> u8 {{ a }} fn h(a: u8) -> E {{ E::A(a) }}
                fn f(a: u8) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| !line.starts_with("\tcase"));
            let found: Vec<&str> = lines.map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_guard_that_is_an_expression_then_returns_it_joined_to_the_test() {
        let cases = [
            (
                "a: i8",
                "match a { b if b < 0 => 1, 0 => 2, _ => 3 }",
                "switch {
                case a < 0:
                    return 1
                case a == 0:
                    return 2
                default:
                    return 3
                }",
            ),
            (
                "a: E",
                "match a { E::A(b, _) if b > 1 => b, E::A(_, c) => c, E::B => 1 }",
                "asEA, isEA := a.(EA)
                _, isEB := a.(EB)
                switch {
                case isEA && asEA.Field0 > 1:
                    var b uint8 = asEA.Field0
                    return b
                case isEA:
                    var c uint8 = asEA.Field1
                    return c
                case isEB:
                    return 1
                default:
                    panic(\"unreachable\")
                }",
            ),
            (
                "a: E",
                "match a { E::B | E::A(0, _) if g() || g() => 1, _ => 2 }",
                "_, isEB := a.(EB)
                asEA, isEA := a.(EA)
                switch {
                case (isEB || isEA && asEA.Field0 == 0) && (G() || G()):
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "a: Option<u8>",
                "match a { Some(b) if b > 1 && g() => b, _ => 2 }",
                "if a.some && a.value > 1 && G() {
                    var b uint8 = a.value
                    return b
                } else {
                    return 2
                }",
            ),
            (
                "a: Result<u8, u8>",
                "match a { Ok(b) | Err(b) if b > 1 => b, _ => 2 }",
                "var b uint8
                if a.ok {
                    b = a.value
                } else if !a.ok {
                    b = a.err
                }
                if (a.ok || !a.ok) && b > 1 {
                    return b
                } else {
                    return 2
                }",
            ),
        ];
        for (parameter, body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8, u8), B }} fn g() -> bool {{ true }}
                fn f({parameter}) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_guards_that_read_no_part_then_returns_a_discard_of_the_subject() {
        let cases = [
            ("_ if c => 1, _ => 2", "var value uint8 = G()\n\t_ = value"),
            ("_ if c => 1, b => b", "var value uint8 = G()"),
            ("b if b > 1 => 1, _ => 2", "var value uint8 = G()"),
            ("0 => 3, _ if c => 1, _ => 2", "var value uint8 = G()"),
        ];
        for (arms, expected) in cases {
            let source =
                format!("fn g() -> u8 {{ 1 }} fn f(c: bool) -> u8 {{ match g() {{ {arms} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let start = format!("func F(c bool) uint8 {{\n\t{expected}\n\tswitch {{\n");
            assert!(file.contains(&start), "{arms}: {file}");
        }
    }

    #[test]
    fn when_matching_with_guard_that_needs_statements_then_returns_one_arm_after_another() {
        let cases = [
            (
                "(a: u8) -> u8",
                "match a { 0 => 1, 1 if { let b = g(); b } => 2, _ => 3 }",
                "var value uint8 = a
                var matched bool
                if value == 0 {
                    return 1
                }
                if value == 1 {
                    var b bool = G()
                    matched = b
                }
                if matched {
                    return 2
                }
                return 3",
            ),
            (
                "(a: u8) -> u8",
                "match a { b if (if g() { b == 1 } else { b == 2 }) => b, c => c }",
                "var value uint8 = a
                var matched bool
                if G() {
                    matched = value == 1
                } else {
                    matched = value == 2
                }
                if matched {
                    var b uint8 = value
                    return b
                }
                var c uint8 = value
                return c",
            ),
            (
                "(a: u8)",
                "match a {
                    0 => h(1), 1 if { let b = g(); b } => h(2), 2 => h(3),
                    b if { let c = b; c > 5 } => h(b), _ => {}
                }",
                "var value uint8 = a
                var matched bool
                if value == 0 {
                    matched = true
                    H(1)
                }
                if !matched {
                    if value == 1 {
                        var b bool = G()
                        matched = b
                    }
                    if matched {
                        H(2)
                    }
                }
                if !matched && value == 2 {
                    matched = true
                    H(3)
                }
                if !matched {
                    {
                        var c uint8 = value
                        matched = c > 5
                    }
                    if matched {
                        var b uint8 = value
                        H(b)
                    }
                }",
            ),
            (
                "(a: u8) -> u8",
                "let r = match a {
                    b if { let c = g(); c } => b, 1 | 2 => 5, b if b > 3 && b < 9 => 4, _ => 1
                }; r",
                "var r uint8
                var value uint8 = a
                var matched bool
                {
                    var c bool = G()
                    matched = c
                }
                if matched {
                    var b uint8 = value
                    r = b
                }
                if !matched && (value == 1 || value == 2) {
                    matched = true
                    r = 5
                }
                if !matched && value > 3 && value < 9 {
                    matched = true
                    r = 4
                }
                if !matched {
                    r = 1
                }
                return r",
            ),
            (
                "(a: E) -> u8",
                "match a {
                    E::A(1, _) if { let c = g(); c } => return 1,
                    E::A(b, _) => return b, E::B => return 2
                }",
                "var value E = a
                asEA, isEA := value.(EA)
                _, isEB := value.(EB)
                var matched bool
                if isEA && asEA.Field0 == 1 {
                    var c bool = G()
                    matched = c
                }
                if matched {
                    return 1
                }
                if isEA {
                    var b uint8 = asEA.Field0
                    return b
                }
                if isEB {
                    return 2
                }
                panic(\"unreachable\")",
            ),
            (
                "(mut a: u8, mut n: u8)",
                "loop { match a { 1 if { n = 2; true } => break, 3 => continue, _ => a = 1 } }",
                "for {
                    var value uint8 = a
                    var matched bool
                    if value == 1 {
                        n = 2
                        matched = true
                    }
                    if matched {
                        break
                    }
                    if !matched && value == 3 {
                        matched = true
                        continue
                    }
                    if !matched {
                        a = 1
                    }
                }",
            ),
            (
                "(a: Result<u8, u8>, n: u8) -> u8",
                "match a {
                    Ok(b) | Err(b) if { let c = b; c > 1 } => b, Ok(b) | Err(b) if b > n => b, _ => 2
                }",
                "var result Result[uint8, uint8] = a
                var matched bool
                var b2 uint8
                if result.ok || !result.ok {
                    switch {
                    case result.ok:
                        b2 = result.value
                    default:
                        b2 = result.err
                    }
                    var c uint8 = b2
                    matched = c > 1
                }
                if matched {
                    return b2
                }
                var b uint8
                if result.ok {
                    b = result.value
                } else if !result.ok {
                    b = result.err
                }
                if (result.ok || !result.ok) && b > n {
                    return b
                }
                return 2",
            ),
        ];
        for (signature, body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8, u8), B }} fn g() -> bool {{ true }} fn h(a: u8) {{}}
                fn f{signature} {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_guard_that_can_run_again_then_returns_it_for_each_try() {
        let cases = [
            (
                "(a: (u8, u8)) -> u8",
                "match a { (b, 1) | (1, b) if b > 1 => 1, _ => 2 }",
                "switch {
                case a.Field1 == 1 && a.Field0 > 1, a.Field0 == 1 && a.Field1 > 1:
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "(a: (u8, u8)) -> u8",
                "match a { (b, 1 | 2) | (b, _) if g(b) => b, _ => 2 }",
                "switch {
                case (a.Field1 == 1 || a.Field1 == 2) && G(a.Field0), G(a.Field0):
                    var b uint8 = a.Field0
                    return b
                default:
                    return 2
                }",
            ),
            (
                "(a: Option<u8>) -> u8",
                "match a { Some(1) | Some(_) if g(2) => 1, _ => 2 }",
                "if a.some && a.value == 1 && G(2) || a.some && G(2) {
                    return 1
                } else {
                    return 2
                }",
            ),
            (
                "(a: Result<u8, u8>) -> u8",
                "match a { Ok(b) | Err(b) | Ok(b) if g(b) => 1, _ => 2 }",
                "var matched bool
                var b uint8
                if a.ok || !a.ok {
                    switch {
                    case a.ok:
                        b = a.value
                    default:
                        b = a.err
                    }
                    matched = G(b)
                }
                if !matched && a.ok {
                    b = a.value
                    matched = G(b)
                }
                if matched {
                    return 1
                }
                return 2",
            ),
            (
                "(a: f64) -> u8",
                "match a { 1e39 | 1e40 if g(2) => 1, _ => 2 }",
                "switch {
                case a == 1e39 && G(2), a == 1e40 && G(2):
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "(a: (Option<u8>, Option<u8>)) -> u8",
                "match a { (Some(b), _) | (_, Some(b)) if b > 5 => b, (_, Some(b)) => b, _ => 0 }",
                "var matched bool
                var b uint8
                if a.Field0.some {
                    b = a.Field0.value
                    matched = b > 5
                }
                if !matched && a.Field1.some {
                    b = a.Field1.value
                    matched = b > 5
                }
                if matched {
                    return b
                }
                if a.Field1.some {
                    var b2 uint8 = a.Field1.value
                    return b2
                }
                return 0",
            ),
            (
                "(a: (u8, u8)) -> u8",
                "let r = match a { (b, _) | (_, b) if g(b) => b, _ => 0 }; r",
                "var r uint8
                var matched bool
                var b uint8
                b = a.Field0
                matched = G(b)
                if !matched {
                    b = a.Field1
                    matched = G(b)
                }
                if matched {
                    r = b
                }
                if !matched {
                    r = 0
                }
                return r",
            ),
            (
                "(a: (u8, u8), o: Option<u8>)",
                "match a {
                    (1, 1) => {}
                    (b, _) | (_, b) if (if let Some(c) = o && c > b { let d = c; g(d) } else { true }) => {}
                    _ => {}
                }",
                "var value Tuple2[uint8, uint8] = a
                var matched bool
                if value.Field0 == 1 && value.Field1 == 1 {
                    matched = true
                }
                if !matched {
                    if o.some && o.value > value.Field0 {
                        var c uint8 = o.value
                        var d uint8 = c
                        matched = G(d)
                    } else {
                        matched = true
                    }
                    if !matched {
                        if o.some && o.value > value.Field1 {
                            var c uint8 = o.value
                            var d uint8 = c
                            matched = G(d)
                        } else {
                            matched = true
                        }
                    }
                    if matched {
                    }
                }",
            ),
            (
                "(a: u8, mut n: u8) -> u8",
                "match a { 1 | 2 | 1 | _ if { n += 1; n > 2 } => n, _ => 0 }",
                "var value uint8 = a
                var matched bool
                if value == 1 || value == 2 {
                    n = add(n, 1)
                    matched = n > 2
                }
                if !matched && value == 1 {
                    n = add(n, 1)
                    matched = n > 2
                }
                if !matched {
                    n = add(n, 1)
                    matched = n > 2
                }
                if matched {
                    return n
                }
                return 0",
            ),
            (
                "(a: &mut (u8, u8))",
                "match a { (b, _) | (_, b) if *b > 5 => *b = 0, _ => {} }",
                "var matched bool
                var b *uint8
                b = &a.Field0
                matched = *b > 5
                if !matched {
                    b = &a.Field1
                    matched = *b > 5
                }
                if matched {
                    *b = 0
                }",
            ),
            (
                "(a: (u8, u8)) -> bool",
                "matches!(a, (b, 1) | (1, b) if g(b))",
                "switch {
                case a.Field1 == 1 && G(a.Field0), a.Field0 == 1 && G(a.Field1):
                    return true
                default:
                    return false
                }",
            ),
        ];
        for (signature, body, expected) in cases {
            let source = format!("fn g(a: u8) -> bool {{ true }} fn f{signature} {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_struct_patterns_then_returns_tests_of_their_fields() {
        let cases = [
            (
                "a: S",
                "match a { S { b: 1, c: Some(2), .. } => 1, S { b, .. } => b }",
                "switch {
                case a.B == 1 && a.C.some && a.C.value == 2:
                    return 1
                default:
                    var b uint8 = a.B
                    return b
                }",
            ),
            (
                "a: &S",
                "match g(a) { S { b, c: _, t: T(_, d) } => b + d }",
                "var value S = G(a)
                var b uint8 = value.B
                var d uint8 = value.T.Field1
                return add(b, d)",
            ),
            (
                "a: &S",
                "match a { S { b, .. } => 1 }",
                "_ = a
                return 1",
            ),
            (
                "a: E",
                "match a { E::A(T(b, _)) => b, E::B => 1 }",
                "switch variant := a.(type) {
                case EA:
                    var b uint8 = variant.Field0.Field0
                    return b
                case EB:
                    return 1
                default:
                    panic(\"unreachable\")
                }",
            ),
            (
                "a: N",
                "match a { N { n: Some(_), e: E::B } => 1, N { n: Some(N { n: None, .. }), .. } => 2, _ => 3 }",
                "_, isEB := a.E.(EB)
                switch {
                case a.N.Get().some && isEB:
                    return 1
                case a.N.Get().some && !a.N.Get().value.N.Get().some:
                    return 2
                default:
                    return 3
                }",
            ),
            (
                "a: H",
                "match a { H(M { e: E::A(T(1, _)), .. }) => 1, _ => 3 }",
                "asEA, isEA := a.Field0.Get().E.(EA)
                switch {
                case isEA && asEA.Field0.Field0 == 1:
                    return 1
                default:
                    return 3
                }",
            ),
            (
                "a: (u8, Option<u8>)",
                "match a { (0, _) => 1, (b, Some(c)) if b == c => 2, (.., None) => 3, (b, _) => b }",
                "switch {
                case a.Field0 == 0:
                    return 1
                case a.Field1.some && a.Field0 == a.Field1.value:
                    return 2
                case !a.Field1.some:
                    return 3
                default:
                    var b uint8 = a.Field0
                    return b
                }",
            ),
            (
                "a: &(u8, (u8, E))",
                "match a { t @ (1, (b, E::B)) => t.0 + b, (b, _) => *b }",
                "_, isEB := a.Field1.Field1.(EB)
                switch {
                case a.Field0 == 1 && isEB:
                    var t Tuple2[uint8, Tuple2[uint8, E]] = a
                    var b uint8 = a.Field1.Field0
                    return add(t.Field0, b)
                default:
                    var b uint8 = a.Field0
                    return b
                }",
            ),
            (
                "(a, (_, b)): (u8, (u8, u8))",
                "a + b",
                "var a uint8 = value.Field0
                var b uint8 = value.Field1.Field1
                return add(a, b)",
            ),
        ];
        for (parameter, body, expected) in cases {
            let source = format!(
                "struct T(u8, u8); struct S {{ b: u8, c: Option<u8>, t: T }} enum E {{ A(T), B }}
                struct N {{ n: Option<&'static N>, e: E }} struct M {{ h: Option<&'static H>, e: E }}
                struct H(&'static M);
                fn g(a: &S) -> &S {{ a }} fn f({parameter}) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_no_arms_then_returns_the_subject_before_a_panic() {
        let cases = [
            ("match n {}", "_ = n"),
            ("match g() {}", "G()"),
            ("return match n {}", "_ = n"),
        ];
        for (body, evaluated) in cases {
            let source = format!(
                "enum N {{}} fn f(n: N) -> u8 {{ {body} }} fn g() -> N {{ panic!(\"a\") }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected =
                format!("func F(n N) uint8 {{\n\t{evaluated}\n\tpanic(\"unreachable\")\n}}");
            assert!(file.contains(&expected), "{file}");
        }
    }

    #[test]
    fn when_destructured_with_each_pattern_then_returns_the_check_that_go_needs() {
        let cases = [
            (
                "let P { a, .. } = p; a",
                "var a uint8 = p.A
                return a",
            ),
            (
                "let One::A(a) = one; a",
                "asOneA, isOneA := one.(OneA)
                if !isOneA {
                panic(\"unreachable\")
                }
                var a uint8 = asOneA.Field0
                return a",
            ),
            (
                "let (Ok(a) | Err(a)) = r; a",
                "var a uint8
                switch {
                case r.ok:
                a = r.value
                default:
                a = r.err
                }
                return a",
            ),
            (
                "let (Ok(_) | Err(_)) = r; 1",
                "_ = r
                return 1",
            ),
            (
                "let ((One::A(_), true) | (_, false)) = pair; 1",
                "_, isOneA := pair.Field0.(OneA)
                if !(isOneA && pair.Field1 || !pair.Field1) {
                panic(\"unreachable\")
                }
                return 1",
            ),
            (
                "let ((One::A(_), true) | (_, false)) = (one, p.a == 1); 1",
                "var value bool = p.A == 1
                _, isOneA := one.(OneA)
                if !(isOneA && value || !value) {
                panic(\"unreachable\")
                }
                return 1",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct P {{ a: u8, b: u8 }} enum One {{ A(u8) }}
                fn f(p: P, one: One, r: Result<u8, u8>, pair: (One, bool)) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_closure_after_a_new_target_then_returns_a_pointer_to_the_old_one() {
        let cases = [
            (
                "let mut d = { let E::A(n) = o else { return }; move || *n += 1 }; o = h; d();",
                "var d func()
                {
                var value *E = o
                asEA, isEA := (*value).(EA)
                if !isEA {
                return
                }
                var n *uint8 = &asEA.Field0
                d = func() {
                *n = add(*n, 1)
                *value = asEA
                }
                }
                o = h
                d()",
            ),
            (
                "let mut d = { let E::V(n) = o else { return }; move || n[0] = g() }; o = h; d();",
                "var d func()
                {
                var value *E = o
                asEV, isEV := (*value).(EV)
                if !isEV {
                return
                }
                var n *[]uint8 = &asEV.Field0
                d = func() {
                var value2 uint8 = G()
                (*n)[0] = value2
                *value = asEV
                }
                }
                o = h
                d()",
            ),
            (
                "let mut d = { let E::A(n) = &mut p.i.0 else { return }; move || *n += 1 }; p = q; d();",
                "var d func()
                {
                var value *E = &p.I.Field0
                asEA, isEA := (*value).(EA)
                if !isEA {
                return
                }
                var n *uint8 = &asEA.Field0
                d = func() {
                *n = add(*n, 1)
                *value = asEA
                }
                }
                p = q
                d()",
            ),
            (
                "let mut d = { let E::A(n) = &mut *p.b else { return }; move || *n += 1 }; p = q; d();",
                "var d func()
                {
                var value *E = p.B
                asEA, isEA := (*value).(EA)
                if !isEA {
                return
                }
                var n *uint8 = &asEA.Field0
                d = func() {
                *n = add(*n, 1)
                *value = asEA
                }
                }
                p = q
                d()",
            ),
            (
                "if let E::A(n) = &mut p.i.0 { p = q; *n += 1; }",
                "var value *E = &p.I.Field0
                asEA, isEA := (*value).(EA)
                if isEA {
                var n *uint8 = &asEA.Field0
                p = q
                *n = add(*n, 1)
                *value = asEA
                }",
            ),
            (
                "if let E::A(n) = o { let mut d = move || *n += 1; d(); } o = h;",
                "asEA, isEA := (*o).(EA)
                if isEA {
                var n *uint8 = &asEA.Field0
                var d func() = func() {
                *n = add(*n, 1)
                *o = asEA
                }
                d()
                }
                o = h",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), V(Vec<u8>), B }} struct S {{ b: Box<E>, i: Box<(E, u8)> }}
                fn f<'a>(mut o: &'a mut E, h: &'a mut E, mut p: &'a mut S, q: &'a mut S) {{ {body} }} fn g() -> u8 {{ 1 }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_value_of_a_map_after_a_new_target_then_returns_a_change_of_the_old_map() {
        let cases = [
            (
                "let mut d = { let E::A(n) = &mut o.m.get_mut(&1).unwrap().0 else { return }; move || *n += 1 }; o = h; d();",
                "var d func()
                {
                var value map[uint8]Tuple2[E, uint8] = o.M
                var value2 Tuple2[E, uint8] = unwrapOption(getValue(value, 1))
                asEA, isEA := value2.Field0.(EA)
                if !isEA {
                return
                }
                var n *uint8 = &asEA.Field0
                d = func() {
                *n = add(*n, 1)
                value2.Field0 = asEA
                value[1] = value2
                }
                }
                o = h
                d()",
            ),
            (
                "let mut d = { let Some((E::A(n), _)) = o.m.get_mut(&1) else { return }; move || *n += 1 }; o = h; d();",
                "var d func()
                {
                var value map[uint8]Tuple2[E, uint8] = o.M
                var option Option[Tuple2[E, uint8]] = getValue(value, 1)
                asEA, isEA := option.value.Field0.(EA)
                if !(option.some && isEA) {
                return
                }
                var n *uint8 = &asEA.Field0
                d = func() {
                *n = add(*n, 1)
                option.value.Field0 = asEA
                value[1] = option.value
                }
                }
                o = h
                d()",
            ),
            (
                "let mut d = { let v = o.m.get_mut(&1).unwrap(); let E::A(n) = &mut v.0 else { return }; move || *n += 1 }; o = h; d();",
                "var d func()
                {
                var value map[uint8]Tuple2[E, uint8] = o.M
                var v Tuple2[E, uint8] = unwrapOption(getValue(value, 1))
                asEA, isEA := v.Field0.(EA)
                if !isEA {
                return
                }
                var n *uint8 = &asEA.Field0
                d = func() {
                *n = add(*n, 1)
                v.Field0 = asEA
                value[1] = v
                }
                }
                o = h
                d()",
            ),
            (
                "let mut d = { let v = &mut o.m.get_mut(&1).unwrap().0; let E::A(n) = v else { return }; move || *n += 1 }; o = h; d();",
                "var d func()
                {
                var value map[uint8]Tuple2[E, uint8] = o.M
                var value2 Tuple2[E, uint8] = unwrapOption(getValue(value, 1))
                var v *E = &value2.Field0
                asEA, isEA := (*v).(EA)
                if !isEA {
                return
                }
                var n *uint8 = &asEA.Field0
                d = func() {
                *n = add(*n, 1)
                *v = asEA
                value[1] = value2
                }
                }
                o = h
                d()",
            ),
            (
                "let mut d = { let E::A(n) = &mut o.b.get_mut(&1).unwrap().0 else { return }; move || *n += 1 }; o = h; d();",
                "var d func()
                {
                var value *Tuple2[E, uint8] = unwrapOption(getValue(o.B, 1))
                asEA, isEA := value.Field0.(EA)
                if !isEA {
                return
                }
                var n *uint8 = &asEA.Field0
                d = func() {
                *n = add(*n, 1)
                value.Field0 = asEA
                }
                }
                o = h
                d()",
            ),
            (
                "if let E::A(n) = &mut o.m.get_mut(&1).unwrap().0 { *n += 1; } o = h;",
                "var value Tuple2[E, uint8] = unwrapOption(getValue(o.M, 1))
                asEA, isEA := value.Field0.(EA)
                if isEA {
                var n *uint8 = &asEA.Field0
                *n = add(*n, 1)
                value.Field0 = asEA
                o.M[1] = value
                }
                o = h",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; enum E {{ A(u8), B }}
                struct S {{ m: HashMap<u8, (E, u8)>, b: HashMap<u8, Box<(E, u8)>> }}
                fn f<'a>(mut o: &'a mut S, h: &'a mut S) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_binding_that_is_only_changed_then_returns_a_discard_after_it() {
        let cases = [
            (
                "match a { Ok(mut b) => { b = 1; 1 } Err(_) => 2 }",
                "if a.ok {
                    var b uint8 = a.value
                    _ = b
                    b = 1
                    return 1
                } else {
                    return 2
                }",
            ),
            (
                "match a { Ok(mut b) | Err(mut b) => { b = 1; 1 } }",
                "{
                    var b uint8
                    _ = b
                    switch {
                    case a.ok:
                        b = a.value
                    default:
                        b = a.err
                    }
                    b = 1
                    return 1
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: Result<u8, u8>) -> u8 {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_name_before_pattern_then_returns_the_whole_value_in_it() {
        let source = "enum E { A(u8), B, C } fn g(a: E) -> u8 { 1 }
            fn f(a: E) -> u8 {
                match a { b @ E::A(1) => 1, b @ (E::A(_) | E::B) => g(b), _ => 2 }
            }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
	asEA, isEA := a.(EA)
	_, isEB := a.(EB)
	switch {
	case isEA && asEA.Field0 == 1:
		return 1
	case isEA || isEB:
		var b E = a
		return G(b)
	default:
		return 2
	}
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_matching_with_each_range_then_returns_its_comparisons() {
        let cases = [
            ("1..=5", "a >= 1 && a <= 5"),
            ("-1..5", "a >= -1 && a < 5"),
            ("..=5", "a <= 5"),
            ("..5", "a < 5"),
            ("5..", "a >= 5"),
            ("1 | 3..=4 | 7..", "a == 1, a >= 3 && a <= 4, a >= 7"),
        ];
        for (pattern, expected) in cases {
            let source =
                format!("fn f(a: i8) -> bool {{ match a {{ {pattern} => true, _ => false }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\tswitch {{\n\tcase {expected}:\n");
            assert!(file.contains(&expected), "{pattern}: {file}");
        }
    }

    #[test]
    fn when_matching_with_characters_then_returns_them_as_constants_or_ends() {
        let cases = [
            (
                "a",
                "'b' | '\\'' => 1, _ => 2",
                "switch a {\n\tcase 'b', '\\'':\n",
            ),
            (
                "a",
                "'a'..='z' | '_' => 1, _ => 2",
                "switch {\n\tcase a >= 'a' && a <= 'z', a == '_':\n",
            ),
            (
                "'c'",
                "'d' => 1, _ => 2",
                "var value rune = 'c'\n\tswitch value {\n\tcase 'd':\n",
            ),
        ];
        for (subject, arms, expected) in cases {
            let source = format!("fn f(a: char) -> u8 {{ match {subject} {{ {arms} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{arms}: {file}");
        }
    }

    #[test]
    fn when_matching_with_opposite_numbers_then_returns_both() {
        let source = "fn f(a: i8) -> u8 { match a { 5 => 1, -5 => 2, _ => 3 } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "\tcase 5:\n\t\treturn 1\n\tcase -5:\n\t\treturn 2\n";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_matching_with_bytes_then_returns_each_value_once_as_it_is_written_first() {
        let cases = [
            (
                "b'a' | 97 | b'\\n' => 1, 0x61 | 10 | 98 | b'b' => 2, _ => 3",
                "switch a {\n\tcase 'a', '\\n':\n\t\treturn 1\n\tcase 98:\n",
            ),
            (
                "b'a'..=b'z' | b'_' => 1, _ => 2",
                "switch {\n\tcase a >= 'a' && a <= 'z', a == '_':\n",
            ),
            (
                "b'\\x80'..=255 => 1, 1..b'a' => 2, _ => 3",
                "switch {\n\tcase a >= '\\x80' && a <= 255:\n\t\treturn 1\n\tcase a >= 1 && a < 'a':\n",
            ),
        ];
        for (arms, expected) in cases {
            let source = format!("fn f(a: u8) -> u8 {{ match a {{ {arms} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{arms}: {file}");
        }
    }

    #[test]
    fn when_matching_with_floats_then_returns_them_as_conditions() {
        let cases = [
            (
                "a",
                "0.1 | 0.100000001 => 1, _ => 2",
                "switch {\n\tcase a == 0.1, a == 0.100000001:\n",
            ),
            (
                "a",
                "1.5 | 1.5 => 1, _ => 2",
                "switch {\n\tcase a == 1.5:\n",
            ),
            (
                "a",
                "-1e-46 | 1e-46 => 1, _ => 2",
                "switch {\n\tcase a == -1e-46, a == 1e-46:\n",
            ),
            (
                "a",
                "-1.5..=0.0 => 1, 2.5.. => 3, _ => 2",
                "switch {\n\tcase a >= -1.5 && a <= 0.0:\n\t\treturn 1\n\tcase a >= 2.5:\n",
            ),
            (
                "0.1",
                "0.2f32 => 1, _ => 2",
                "var value float32 = 0.1\n\tswitch {\n\tcase value == 0.2:\n",
            ),
        ];
        for (subject, arms, expected) in cases {
            let source = format!("fn f(a: f32) -> u8 {{ match {subject} {{ {arms} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{arms}: {file}");
        }
    }

    #[test]
    fn when_matching_with_let_then_returns_switch_that_assigns_the_variable() {
        let source = "fn f(a: u8) -> u8 { let b = match a { 0 => 1, c => c }; b + a }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
	var b uint8
	switch a {
	case 0:
		b = 1
	default:
		var c uint8 = a
		b = c
	}
	return add(b, a)
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_matching_with_local_named_variant_in_each_arm_then_returns_it_renamed() {
        let source = "enum E { A(u8), B }
            fn f(a: E) -> u8 {
                match a { E::A(variant) => variant, _ => { let variant = 1; variant } }
            }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
	switch variant := a.(type) {
	case EA:
		var variant2 uint8 = variant.Field0
		return variant2
	default:
		var variant2 uint8 = 1
		return variant2
	}
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_matching_with_tuple_literal_then_returns_conditions_on_its_parts() {
        let cases = [
            ("(a, 2u8)", "(0, 1) => 0", "a == 0 && value == 1"),
            (
                "(a, b)",
                "(0, Some(1)) => 0",
                "a == 0 && b.some && b.value == 1",
            ),
            ("(a, (b, a))", "(_, (_, 1)) => 0", "a == 1"),
            ("(a, (b, a))", "(1, (None, _)) => 0", "a == 1 && !b.some"),
            ("((a, b), a)", "((x, _), y) if x == y => 0", "a == a"),
            (
                "(a, b)",
                "(x, Some(y)) if x == y => 0",
                "b.some && a == b.value",
            ),
        ];
        for (subject, arm, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let source = format!(
                "fn f(a: u8, b: Option<u8>) -> u8 {{ match {subject} {{ {arm}, _ => 9 }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(&format!("\tcase {expected}:\n")), "{file}");
        }
    }

    #[test]
    fn when_matching_with_name_of_the_whole_tuple_literal_then_returns_the_tuple() {
        let source = "fn f(a: u8) -> u8 { match (a, a) { (0, _) => 1, t @ (_, b) => t.0 + b } }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
\t\tvar t Tuple2[uint8, uint8] = Tuple2[uint8, uint8]{Field0: a, Field1: a}
\t\tvar b uint8 = a
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_matching_with_part_that_no_arm_reads_then_returns_it_discarded() {
        let source = "fn f(a: u8) -> u8 { match (f(1), f(a)) { (_, 2) => 1, _ => 3 } }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
\tvar value uint8 = F(1)
\tvar value2 uint8 = F(a)
\t_ = value
\tswitch {
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_matching_with_parts_that_an_arm_reads_then_returns_none_discarded() {
        let cases = [
            "(b, 2) => b, _ => 3",
            "(1, 2) if a == 0 => 1, _ => 3",
            "(b, c) if b == 0 => c, _ => 3",
        ];
        for arms in cases {
            let source = format!("fn f(a: u8) -> u8 {{ match (f(1), f(a)) {{ {arms} }} }}");
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = "\tvar value uint8 = F(1)\n\tvar value2 uint8 = F(a)\n\tswitch {\n";
            assert!(file.contains(expected), "{arms} gives {file}");
        }
    }

    #[test]
    fn when_matching_with_guard_of_statements_then_returns_the_parts_stored_before_it() {
        let source = "fn f(mut a: u8, b: u8) -> u8 {
            match (a, b) { (0, _) => 1, (x, _) if { a = 2; a == b } => x, (_, y) => y }
        }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "\tvar value uint8 = a\n\tvar value2 uint8 = b\n\tvar matched bool\n";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_matching_with_names_of_the_translation_then_returns_other_names_for_it() {
        let source = "enum E { A(u8), B(&'static E) }
            fn f(a: E, variant: u8, isEB: u8) -> u8 {
                match a {
                    E::A(b) => match a { E::B(E::A(0)) => variant, E::A(c) => b + isEB, _ => 1 },
                    E::B(_) => 2,
                }
            }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
	switch variant2 := a.(type) {
	case EA:
		var b uint8 = variant2.Field0
		asEB, isEB2 := a.(EB)
		asEA, isEA := asEB.Field0.(EA)
		_, isEA2 := a.(EA)
		switch {
		case isEB2 && isEA && asEA.Field0 == 0:
			return variant
		case isEA2:
			return add(b, isEB)
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_matching_with_changed_bindings_then_returns_the_variant_stored_after_each_change() {
        let cases = [
            (
                "a: &mut E",
                "match a { E::A(b) => { *b = 1; } _ => {} }",
                "switch variant := (*a).(type) {
                case EA:
                    var b *uint8 = &variant.Field0
                    *b = 1
                    *a = variant
                default:
                }",
            ),
            (
                "a: &mut E",
                "match a { E::A(b) => { let c = *b; } _ => {} }",
                "switch variant := (*a).(type) {
                case EA:
                    var b uint8 = variant.Field0
                    var c uint8 = b
                    _ = c
                default:
                }",
            ),
            (
                "a: &mut E",
                "match a { E::A(b) => { let c = g(b); u(b); } c => { *c = E::N; } }",
                "switch variant := (*a).(type) {
                case EA:
                    var b *uint8 = &variant.Field0
                    var value uint8 = G(b)
                    *a = variant
                    var c uint8 = value
                    _ = c
                    U(b)
                    *a = variant
                default:
                    var c *E = a
                    *c = EN{}
                }",
            ),
            (
                "a: &mut E",
                "match a { E::P { b, c: D::L(d, e) } => { w(d, e); u(b); } E::P { c, .. } => { *c = D::O; } _ => {} }",
                "asEP, isEP := (*a).(EP)
                asDL, isDL := asEP.C.(DL)
                switch {
                case isEP && isDL:
                    var b *uint8 = &asEP.B
                    var d *uint8 = &asDL.Field0
                    var e *uint8 = &asDL.Field1
                    W(d, e)
                    asEP.C = asDL
                    *a = asEP
                    U(b)
                    *a = asEP
                case isEP:
                    var c *D = &asEP.C
                    *c = DO{}
                    *a = asEP
                default:
                }",
            ),
            (
                "a: &mut E",
                "match a { E::A(b) if *b > 2 => *b = 0, E::A(b) => { let c = b; *c = 2; } _ => {} }",
                "asEA, isEA := (*a).(EA)
                switch {
                case isEA && asEA.Field0 > 2:
                    var b *uint8 = &asEA.Field0
                    *b = 0
                    *a = asEA
                case isEA:
                    var b *uint8 = &asEA.Field0
                    var c *uint8 = b
                    *c = 2
                    *a = asEA
                default:
                }",
            ),
            (
                "mut a: E",
                "match a { E::A(ref mut b) => *b = 1, b => {} }",
                "switch variant := a.(type) {
                case EA:
                    var b *uint8 = &variant.Field0
                    *b = 1
                    a = variant
                default:
                }",
            ),
            (
                "a: &mut S",
                "match &mut a.e { E::A(b) => { a.n = *b; *b = 2; } _ => {} }",
                "switch variant := a.E.(type) {
                case EA:
                    var b *uint8 = &variant.Field0
                    a.N = *b
                    *b = 2
                    a.E = variant
                default:
                }",
            ),
            (
                "a: &mut E",
                "match k(a) { E::A(b) => *b = 1, _ => {} }",
                "var value *E = K(a)
                switch variant := (*value).(type) {
                case EA:
                    var b *uint8 = &variant.Field0
                    *b = 1
                    *value = variant
                default:
                }",
            ),
            (
                "",
                "match m() { E::A(ref mut b) => { *b = 1; } _ => {} }",
                "var value *E = new(M())
                switch variant := (*value).(type) {
                case EA:
                    var b *uint8 = &variant.Field0
                    *b = 1
                    *value = variant
                default:
                }",
            ),
            (
                "a: &mut Vec<E>, mut b: u8",
                "match &mut a[i(&mut b)] { E::A(c) => { b = 1; *c = 1; } _ => {} }",
                "var value uint = I(&b)
                var value2 *E = &(*a)[value]
                switch variant := (*value2).(type) {
                case EA:
                    var c *uint8 = &variant.Field0
                    b = 1
                    *c = 1
                    *value2 = variant
                default:
                }",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), P {{ b: u8, c: D }}, N }} enum D {{ L(u8, u8), O }} struct S {{ e: E, n: u8 }}
                fn u(a: &mut u8) {{}} fn g(a: &mut u8) -> u8 {{ *a }} fn w(a: &mut u8, b: &mut u8) {{}}
                fn k(a: &mut E) -> &mut E {{ a }} fn i(a: &mut u8) -> usize {{ 0 }} fn m() -> E {{ E::N }}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_changed_bindings_of_library_types_then_returns_pointers_to_their_parts() {
        let cases = [
            (
                "mut a: E",
                "match a { ref mut b => { *b = E::N; } }",
                "var b *E = &a
                *b = EN{}",
            ),
            (
                "a: &mut Result<u8, u8>",
                "match a { Ok(b) => *b = 1, Err(b) => u(b) }",
                "if a.ok {
                    var b *uint8 = &a.value
                    *b = 1
                } else {
                    var b *uint8 = &a.err
                    U(b)
                }",
            ),
            (
                "a: &mut Result<u8, u8>",
                "let (Ok(b) | Err(b)) = a; *b = 1;",
                "var b *uint8
                switch {
                case a.ok:
                    b = &a.value
                default:
                    b = &a.err
                }
                *b = 1",
            ),
            (
                "a: &mut S",
                "let S { e, n, .. } = a; *n += 1; *e = E::A(*n);",
                "var e *E = &a.E
                var n *uint8 = &a.N
                *n = add(*n, 1)
                *e = EA{Field0: *n}",
            ),
            (
                "a: &mut u8",
                "match a { 1 => {} b => *b = 1 }",
                "switch *a {
                case 1:
                default:
                    var b *uint8 = a
                    *b = 1
                }",
            ),
            (
                "a: &mut u8",
                "match a { 1 => {} b => { let c = *b; } }",
                "var value uint8 = *a
                switch value {
                case 1:
                default:
                    var b uint8 = value
                    var c uint8 = b
                    _ = c
                }",
            ),
            (
                "a: &mut u8",
                "let &mut b = a; let c = b;",
                "var b uint8 = *a
                var c uint8 = b
                _ = c",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), N }} struct S {{ e: E, n: u8, o: u8 }} fn u(a: &mut u8) {{}}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_result_of_a_change_then_returns_the_variant_stored_before_its_use() {
        let cases = [
            (
                "a: &mut E",
                "if let E::A(b) = a { g(b); let c = g(b) + g(b); }",
                "asEA, isEA := (*a).(EA)
                if isEA {
                    var b *uint8 = &asEA.Field0
                    G(b)
                    *a = asEA
                    var value uint8 = G(b)
                    *a = asEA
                    var value2 uint8 = G(b)
                    *a = asEA
                    var c uint8 = add(value, value2)
                    _ = c
                }",
            ),
            (
                "a: &mut E, v: &mut Vec<u8>",
                "if let E::A(b) = a { v[0] = g(b); v[1] = *b; }",
                "asEA, isEA := (*a).(EA)
                if isEA {
                    var b *uint8 = &asEA.Field0
                    var value uint8 = G(b)
                    *a = asEA
                    (*v)[0] = value
                    (*v)[1] = *b
                }",
            ),
            (
                "a: &mut E",
                "if let E::A(b) = a { h(b, g(&mut 1)); }",
                "asEA, isEA := (*a).(EA)
                if isEA {
                    var b *uint8 = &asEA.Field0
                    var value uint8 = G(new(uint8(1)))
                    H(b, value)
                    *a = asEA
                }",
            ),
            (
                "a: &mut E",
                "if let E::A(b) = a { if g(b) == 1 { return; } }",
                "asEA, isEA := (*a).(EA)
                if isEA {
                    var b *uint8 = &asEA.Field0
                    var value uint8 = G(b)
                    *a = asEA
                    if value == 1 {
                        return
                    }
                }",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), N }} fn g(a: &mut u8) -> u8 {{ *a }} fn h(a: &mut u8, b: u8) {{}}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_changed_bindings_in_each_other_then_returns_every_variant_stored() {
        let cases = [
            (
                "a: &mut E",
                "match a { E::P { c, .. } => { match c { D::L(d, _) => *d = 1, _ => {} } } _ => {} }",
                "switch variant := (*a).(type) {
                case EP:
                    var c *D = &variant.C
                    switch variant2 := (*c).(type) {
                    case DL:
                        var d *uint8 = &variant2.Field0
                        *d = 1
                        *c = variant2
                        *a = variant
                    default:
                    }
                default:
                }",
            ),
            (
                "a: &mut E",
                "match a { E::B(s) => { let M { d, .. } = s; match d { D::L(k, _) => *k = 1, _ => {} } } _ => {} }",
                "switch variant := (*a).(type) {
                case EB:
                    var s *M = &variant.Field0
                    var d *D = &s.D
                    switch variant2 := (*d).(type) {
                    case DL:
                        var k *uint8 = &variant2.Field0
                        *k = 1
                        *d = variant2
                        *a = variant
                    default:
                    }
                default:
                }",
            ),
            (
                "a: &mut E",
                "match a { E::P { c: D::L(d, _), .. } => *d = 1, _ => {} }",
                "asEP, isEP := (*a).(EP)
                asDL, isDL := asEP.C.(DL)
                switch {
                case isEP && isDL:
                    var d *uint8 = &asDL.Field0
                    *d = 1
                    asEP.C = asDL
                    *a = asEP
                default:
                }",
            ),
            (
                "a: &mut E",
                "if let E::V(b) = a { b.push(1); }",
                "asEV, isEV := (*a).(EV)
                if isEV {
                    var b *[]uint8 = &asEV.Field0
                    *b = append(*b, 1)
                    *a = asEV
                }",
            ),
            (
                "a: &mut E, s: &mut S",
                "match a { E::A(b) => s.k(b), _ => {} }",
                "switch variant := (*a).(type) {
                case EA:
                    var b *uint8 = &variant.Field0
                    s.K(b)
                    *a = variant
                default:
                }",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "enum E {{ B(M), P {{ b: u8, c: D }}, V(Vec<u8>), A(u8), N }} enum D {{ L(u8, u8), O }} struct M {{ n: u8, d: D }} struct S; impl S {{ fn k(&mut self, a: &mut u8) {{}} }}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_box_then_returns_the_variant_stored_only_after_changes_outside_of_it() {
        let cases = [
            (
                "b: Box<X>",
                "let a = match *b { X::A(a) => 1, X::B(n, _) => n };",
                "var a uint8
                switch variant := (*b).(type) {
                case XA:
                a = 1
                case XB:
                var n uint8 = variant.Field0
                a = n
                default:
                panic(\"unreachable\")
                }
                _ = a",
            ),
            (
                "mut b: Box<X>",
                "match &mut *b { X::B(n, _) => *n = 1, X::A(a) => {} }",
                "switch variant := (*b).(type) {
                case XB:
                var n *uint8 = &variant.Field0
                *n = 1
                *b = variant
                case XA:
                default:
                panic(\"unreachable\")
                }",
            ),
            (
                "x: &mut X",
                "match x { X::A(a) => *a = Box::new(X::B(1, Box::new(2))), X::B(n, b) => { *n = 1; **b = 2; } }",
                "switch variant := (*x).(type) {
                case XA:
                var a **X = &variant.Field0
                *a = new(X(XB{Field0: 1, Field1: new(uint8(2))}))
                *x = variant
                case XB:
                var n *uint8 = &variant.Field0
                var b *uint8 = variant.Field1
                *n = 1
                *x = variant
                *b = 2
                default:
                panic(\"unreachable\")
                }",
            ),
            (
                "x: &mut X",
                "match x { X::A(a) => e(a), X::B(n, b) => { w(b); w(n); } }",
                "switch variant := (*x).(type) {
                case XA:
                var a *X = variant.Field0
                E(a)
                case XB:
                var n *uint8 = &variant.Field0
                var b *uint8 = variant.Field1
                W(b)
                W(n)
                *x = variant
                default:
                panic(\"unreachable\")
                }",
            ),
            (
                "x: &mut X",
                "match x { X::A(a) => **a = X::B(1, Box::new(2)), X::B(n, b) => { *n += **b; } }",
                "switch variant := (*x).(type) {
                case XA:
                var a *X = variant.Field0
                *a = XB{Field0: 1, Field1: new(uint8(2))}
                case XB:
                var n *uint8 = &variant.Field0
                var b *uint8 = variant.Field1
                *n = add(*n, *b)
                *x = variant
                default:
                panic(\"unreachable\")
                }",
            ),
            (
                "x: &mut X",
                "match x { X::A(a) => { a.as_mut(); } X::B(n, b) => { let c = b; **c = 1; } }",
                "switch variant := (*x).(type) {
                case XA:
                var a *X = variant.Field0
                _ = a
                case XB:
                var b **uint8 = &variant.Field1
                var c **uint8 = b
                **c = 1
                default:
                panic(\"unreachable\")
                }",
            ),
            (
                "mut a: Vec<Option<Box<u8>>>",
                "match &mut a[0] { Some(b) => **b = 1, None => {} }",
                "var option Option[*uint8] = a[0]
                if option.some {
                var b *uint8 = option.value
                *b = 1
                }",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "enum X {{ A(Box<X>), B(u8, Box<u8>) }} fn e(a: &mut X) {{}} fn w(a: &mut u8) {{}}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_pointer_in_a_pair_then_returns_what_it_points_to() {
        let cases = [
            (
                "for p in v.iter_mut().enumerate() { let (i, x) = p; *x = i as i32; }",
                "for index := range v {
                var value uint = uint(index)
                var value2 *int32 = &v[index]
                var p Tuple2[uint, *int32] = Tuple2[uint, *int32]{Field0: value, Field1: value2}
                var i uint = p.Field0
                var x *int32 = p.Field1
                *x = int32(i)
                }",
            ),
            (
                "for p in v.iter_mut().enumerate() { add(p.1); }",
                "for index := range v {
                var value uint = uint(index)
                var value2 *int32 = &v[index]
                var p Tuple2[uint, *int32] = Tuple2[uint, *int32]{Field0: value, Field1: value2}
                Add(p.Field1)
                }",
            ),
            (
                "for p in g.iter_mut().enumerate() { p.1.push(p.1[0]); p.1[0] = 1; }",
                "for index := range g {
                var value uint = uint(index)
                var value2 *[]int32 = &g[index]
                var p Tuple2[uint, *[]int32] = Tuple2[uint, *[]int32]{Field0: value, Field1: value2}
                {
                var value3 *[]int32 = p.Field1
                *value3 = append(*value3, (*p.Field1)[0])
                }
                {
                var value3 int32 = 1
                var value4 *[]int32 = p.Field1
                (*value4)[0] = value3
                }
                }",
            ),
            (
                "for p in g.iter_mut().enumerate() { for x in p.1.iter_mut() { *x += 1; } }",
                "for index := range g {
                var value uint = uint(index)
                var value2 *[]int32 = &g[index]
                var p Tuple2[uint, *[]int32] = Tuple2[uint, *[]int32]{Field0: value, Field1: value2}
                for index := range *p.Field1 {
                var x *int32 = &(*p.Field1)[index]
                *x = add(*x, 1)
                }
                }",
            ),
            (
                r#"for (x, y) in v.iter_mut().zip(&w) { println!("{x}{y}"); }"#,
                r#"for value := range valuesOf(zipIndexed(iterPointers(v), iterSlice(w))) {
                var x *int32 = value.Field0
                var y int32 = value.Field1
                fmt.Printf("%d%d\n", *x, y)
                }"#,
            ),
            (
                "for p in v.iter_mut().enumerate() { match p { (0, x) => *x = 1, (_, 5) => {} (i, x) => *x = i as i32 } }",
                "for index := range v {
                var value uint = uint(index)
                var value2 *int32 = &v[index]
                var p Tuple2[uint, *int32] = Tuple2[uint, *int32]{Field0: value, Field1: value2}
                switch {
                case p.Field0 == 0:
                var x *int32 = p.Field1
                *x = 1
                case *p.Field1 == 5:
                default:
                var i uint = p.Field0
                var x *int32 = p.Field1
                *x = int32(i)
                }
                }",
            ),
            (
                "for p in v.iter_mut().enumerate() { match p { (i, x) if *x == 3 => *x = i as i32, _ => {} } }",
                "for index := range v {
                var value uint = uint(index)
                var value2 *int32 = &v[index]
                var p Tuple2[uint, *int32] = Tuple2[uint, *int32]{Field0: value, Field1: value2}
                switch {
                case *p.Field1 == 3:
                var i uint = p.Field0
                var x *int32 = p.Field1
                *x = int32(i)
                default:
                }
                }",
            ),
            (
                "for p in o.iter_mut().enumerate() { if let (_, Some(x)) = p { *x += 1; } }",
                "for index := range o {
                var value uint = uint(index)
                var value2 *Option[int32] = &o[index]
                var p Tuple2[uint, *Option[int32]] = Tuple2[uint, *Option[int32]]{Field0: value, Field1: value2}
                if p.Field1.some {
                var x *int32 = &p.Field1.value
                *x = add(*x, 1)
                }
                }",
            ),
            (
                "for (i, o) in o.iter_mut().enumerate() { if let Some(x) = o { *x += 1; } }",
                "for index := range o {
                var o2 *Option[int32] = &o[index]
                if o2.some {
                var x *int32 = &o2.value
                *x = add(*x, 1)
                }
                }",
            ),
            (
                "for p in v.iter_mut().enumerate() { let mut k = p; let mut c = |q| { k = q; *k.1 += 1; *k.1 }; for q in w.iter_mut().enumerate() { let a = h(*q.1, c(q)); } }",
                "for index := range v {
                var value uint = uint(index)
                var value2 *int32 = &v[index]
                var p Tuple2[uint, *int32] = Tuple2[uint, *int32]{Field0: value, Field1: value2}
                var k Tuple2[uint, *int32] = p
                var c func(Tuple2[uint, *int32]) int32 = func(q Tuple2[uint, *int32]) int32 {
                k = q
                {
                var value3 int32 = 1
                var value4 *int32 = k.Field1
                *value4 = add(*value4, value3)
                }
                return *k.Field1
                }
                for index := range w {
                var value3 uint = uint(index)
                var value4 *int32 = &w[index]
                var q Tuple2[uint, *int32] = Tuple2[uint, *int32]{Field0: value3, Field1: value4}
                var value6 int32 = *q.Field1
                var value5 int32 = c(q)
                var a int32 = H(value6, value5)
                _ = a
                }
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn f(mut v: Vec<i32>, mut w: Vec<i32>, mut o: Vec<Option<i32>>, mut g: Vec<Vec<i32>>) {{ {body} }} fn h(a: i32, b: i32) -> i32 {{ a + b }} fn add(x: &mut i32) {{ *x += 1; }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_option_of_an_element_that_changes_then_returns_the_place_behind_it() {
        let cases = [
            (
                "if let Some(E::A(n)) = v.iter_mut().next() { *n = 1; }",
                "var option Option[*E] = iterPointers(*v).Next()
                asEA, isEA := valueBehind(option.value).(EA)
                if option.some && isEA {
                var n *int32 = &asEA.Field0
                *n = 1
                *option.value = asEA
                }",
            ),
            (
                "match v.iter_mut().next() { Some(E::A(n)) if *n > 1 => *n = 0, Some(e) => *e = E::B, None => {} }",
                "var option Option[*E] = iterPointers(*v).Next()
                asEA, isEA := valueBehind(option.value).(EA)
                switch {
                case option.some && isEA && asEA.Field0 > 1:
                var n *int32 = &asEA.Field0
                *n = 0
                *option.value = asEA
                case option.some:
                var e *E = option.value
                *e = EB{}
                case !option.some:
                default:
                panic(\"unreachable\")
                }",
            ),
            (
                "if let Some((i, E::A(n))) = v.iter_mut().enumerate().last() { *n = i as i32; }",
                "var option Option[Tuple2[uint, *E]] = lastIter(enumerateIter(iterPointers(*v)))
                asEA, isEA := valueBehind(option.value.Field1).(EA)
                if option.some && isEA {
                var i uint = option.value.Field0
                var n *int32 = &asEA.Field0
                *n = int32(i)
                *option.value.Field1 = asEA
                }",
            ),
            (
                "if let Ok(E::A(n)) = v.iter_mut().next().ok_or(1) { *n = 1; }",
                "var option Option[*E] = iterPointers(*v).Next()
                var result Result[*E, int32] = okOr(option, int32(1))
                asEA, isEA := valueBehind(result.value).(EA)
                if result.ok && isEA {
                var n *int32 = &asEA.Field0
                *n = 1
                *result.value = asEA
                }",
            ),
            (
                "if let Some(P { e: E::A(n), .. }) = w.iter_mut().next() { *n = 1; }",
                "var option Option[*P] = iterPointers(*w).Next()
                asEA, isEA := valueBehind(option.value).E.(EA)
                if option.some && isEA {
                var n *int32 = &asEA.Field0
                *n = 1
                option.value.E = asEA
                }",
            ),
            (
                "if let Some(P { x, .. }) = w.iter_mut().next() { *x = 1; }",
                "var option Option[*P] = iterPointers(*w).Next()
                if option.some {
                var x *int32 = &option.value.X
                *x = 1
                }",
            ),
            (
                "let mut i = v.iter_mut(); let mut o = i.next(); if let Some(E::A(n)) = o { o = i.next(); *n = 1; } if let Some(e) = o { *e = E::B; }",
                "var i Iterator[*E] = iterPointers(*v)
                var o Option[*E] = i.Next()
                var option Option[*E] = o
                asEA, isEA := valueBehind(option.value).(EA)
                if option.some && isEA {
                var n *int32 = &asEA.Field0
                o = i.Next()
                *n = 1
                *option.value = asEA
                }
                if o.some {
                var e *E = o.value
                *e = EB{}
                }",
            ),
            (
                "let mut i = v.iter_mut().enumerate(); let mut p = i.next().unwrap(); if let (_, E::A(n)) = p { p = i.next().unwrap(); *n = 1; } *p.1 = E::B;",
                "var i Iterator[Tuple2[uint, *E]] = enumerateIter(iterPointers(*v))
                var option Option[Tuple2[uint, *E]] = i.Next()
                var p Tuple2[uint, *E] = unwrapOption(option)
                var value Tuple2[uint, *E] = p
                asEA, isEA := (*value.Field1).(EA)
                if isEA {
                var n *int32 = &asEA.Field0
                var option2 Option[Tuple2[uint, *E]] = i.Next()
                p = unwrapOption(option2)
                *n = 1
                *value.Field1 = asEA
                }
                {
                var value2 E = EB{}
                var value3 *E = p.Field1
                *value3 = value2
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A(i32), B }} struct P {{ e: E, x: i32 }} fn f(v: &mut Vec<E>, w: &mut Vec<P>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_pair_that_gets_a_new_target_then_returns_a_change_of_the_old_one() {
        let cases = [
            (
                "if let (_, E::A(n)) = p { p = q; *n = 1; }",
                "var value5 Tuple2[uint, *E] = p
                asEA, isEA := (*value5.Field1).(EA)
                if isEA {
                var n *int32 = &asEA.Field0
                p = q
                *n = 1
                *value5.Field1 = asEA
                }",
            ),
            (
                "if let E::A(n) = p.1 { p = q; *n = 1; }",
                "var value5 *E = p.Field1
                asEA, isEA := (*value5).(EA)
                if isEA {
                var n *int32 = &asEA.Field0
                p = q
                *n = 1
                *value5 = asEA
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A(i32), B }} fn f(v: &mut Vec<E>, w: &mut Vec<E>) {{ for mut p in v.iter_mut().enumerate() {{ for q in w.iter_mut().enumerate() {{ {body} }} *p.1 = E::B; }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let found: Vec<&str> = file.lines().map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert!(found.join("\n").contains(&expected.join("\n")), "{file}");
        }
    }

    #[test]
    fn when_matching_with_constants_then_returns_their_names_in_the_cases() {
        let cases = [
            (
                "a: u8",
                "match a { LOW => 1, u8::MAX => 2, _ => 3 }",
                "case Low:\ncase 255:",
            ),
            (
                "a: u8",
                "match a { LOW..=5 => 1, ..HIGH => 2, HIGH.. => 3 }",
                { "case a >= Low && a <= 5:\ncase a < High:" },
            ),
            (
                "a: u8",
                "match a { u8::MIN..=LOW => 1, _ => 3 }",
                "case a >= 0 && a <= Low:",
            ),
            (
                "a: char",
                "match a { 'a'..=LETTER => 1, _ => 2 }",
                "case a >= 'a' && a <= Letter:",
            ),
            ("a: &str", "match a { TEXT => 1, _ => 2 }", "case Text:"),
            (
                "a: f64",
                "match a { HALF => 1, PI => 2, ..=HALF => 3, _ => 4 }",
                { "case a == Half:\ncase a == 3.141592653589793:\ncase a <= Half:" },
            ),
            (
                "a: M",
                "match a { FIRST => 1, M::B => 2, _ => 3 }",
                "case First:\ncase MB:",
            ),
            (
                "a: Option<u8>",
                "match a { Some(LOW) => 1, Some(_) => 2, None => 3 }",
                { "case a.some && a.value == Low:\ncase a.some:" },
            ),
            (
                "a: u8",
                "match a { b @ LOW => b, _ => 2 }",
                "case a == Low:",
            ),
            (
                "a: u8",
                "match HIGH { 0..=1 => a, _ => 2 }",
                "case value >= 0 && value <= 1:",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "use std::f64::consts::PI; const LOW: u8 = 1; const HIGH: u8 = 9;
                const LETTER: char = 'x'; const TEXT: &str = \"a\"; const HALF: f64 = 0.5;
                enum M {{ A, B, C }} const FIRST: M = M::A; fn f({parameters}) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let cases = lines
                .map(str::trim)
                .filter(|line| line.starts_with("case "));
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(cases.collect::<Vec<_>>(), expected, "{body}");
        }
    }
}
