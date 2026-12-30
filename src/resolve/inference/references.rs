use std::collections::HashSet;

use crate::error::{Error, Reason};
use crate::program::{
    Block, Control, Expr, Kind, Lent, Let, LocalId, Lookup, Place, Root, Statement, Step, Storage,
};
use crate::resolve::inference::matching::Matched;
use crate::resolve::inference::statements::{End, Evaluated, OpenStatement};
use crate::resolve::inference::unsettled::Unsettled;
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Slot, Unknown, Value};

pub(super) type OpenKind = Kind<Inferred, Unknown>;
pub(super) type OpenPlace = Place<Inferred, Unknown>;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Holding {
    InPlace,
    InMap,
    ByCopy,
    Apart,
}

impl Holding {
    pub(super) fn in_place(self, line: usize) -> Result<(), Error> {
        match self {
            Holding::InPlace => Ok(()),
            Holding::InMap => Err(out_of_map(line)),
            Holding::ByCopy | Holding::Apart => Err(staying_too_long(
                line,
                "reference that stays longer than the enum it changes is open",
            )),
        }
    }
}

pub(super) fn out_of_map(line: usize) -> Error {
    staying_too_long(
        line,
        "reference to a value of a HashMap that is returned, stored or the value of a branch",
    )
}

fn is_named(lent: &OpenKind) -> bool {
    match lent {
        Kind::Local(_) | Kind::MutableBorrow(Lent::Place(_)) => true,
        Kind::Dereference(shown) => is_named(&shown.kind),
        _ => false,
    }
}

fn staying_too_long(line: usize, construct: &'static str) -> Error {
    let name = "&mut".to_string();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

#[derive(Clone, Copy)]
pub(super) enum Source {
    Own(Option<LocalId>),
    BehindPart(Option<LocalId>),
    Behind(LocalId),
    InBoxBehind(LocalId),
}

impl Source {
    fn root(self) -> Option<LocalId> {
        match self {
            Source::Behind(local) => Some(local),
            Source::InBoxBehind(_) | Source::BehindPart(_) | Source::Own(_) => None,
        }
    }

    fn reference(self) -> Option<LocalId> {
        match self {
            Source::Behind(local) | Source::InBoxBehind(local) => Some(local),
            Source::BehindPart(_) | Source::Own(_) => None,
        }
    }

    fn local(self) -> Option<LocalId> {
        match self {
            Source::Own(local) | Source::BehindPart(local) => local,
            Source::Behind(local) | Source::InBoxBehind(local) => Some(local),
        }
    }

    fn pointer(self) -> Option<LocalId> {
        match self {
            Source::Own(_) => None,
            Source::BehindPart(_) | Source::Behind(_) | Source::InBoxBehind(_) => self.local(),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Provenance {
    source: Source,
    pub(super) holding: Holding,
}

impl Provenance {
    pub(super) const OWN: Self = Provenance {
        source: Source::Own(None),
        holding: Holding::InPlace,
    };

    pub(super) fn behind_part(self) -> Self {
        Provenance {
            source: Source::BehindPart(self.source.local()),
            holding: Holding::InPlace,
        }
    }

    pub(super) fn held(self, holding: Holding) -> Self {
        Provenance {
            holding: self.holding.max(holding),
            ..self
        }
    }

    fn in_box(self) -> Self {
        let source = self.source.reference();
        Provenance {
            source: source.map_or(Source::Own(None), Source::InBoxBehind),
            holding: Holding::InPlace,
        }
    }
}

pub(super) struct Bound {
    pub(super) line: usize,
    pub(super) local: LocalId,
    pub(super) reference: Slot,
    pub(super) provenance: Provenance,
}

pub(super) fn dereference(to: Slot, operand: OpenExpr) -> OpenExpr {
    Expr {
        ty: Inferred::Value(Value::Open(to)),
        kind: Kind::Dereference(Box::new(operand)),
    }
}

pub(super) fn unboxed(inside: Slot, operand: OpenExpr) -> OpenExpr {
    Expr {
        ty: Inferred::Value(Value::Open(inside)),
        kind: Kind::Unboxed(Box::new(operand)),
    }
}

pub(super) fn is_temporary(expr: &OpenExpr) -> bool {
    match &expr.kind {
        Kind::Dereference(operand) => matches!(operand.kind, Kind::MutableBorrow(Lent::Value(_))),
        Kind::Local(_) => false,
        Kind::Unboxed(receiver)
        | Kind::Field { receiver, .. }
        | Kind::Lookup {
            lookup: Lookup::Element,
            receiver,
            ..
        }
        | Kind::Part { receiver, .. } => is_temporary(receiver),
        _ => true,
    }
}

fn last_value(block: &Block<Inferred, Unknown>) -> Vec<&OpenExpr> {
    let value = block.value.as_deref().into_iter();
    value.flat_map(last_values).collect()
}

pub(super) fn last_values(expr: &OpenExpr) -> Vec<&OpenExpr> {
    match &expr.kind {
        Kind::Control(Control::Block(block)) => last_value(block),
        Kind::Control(Control::If {
            then, otherwise, ..
        }) => [then, otherwise].into_iter().flat_map(last_value).collect(),
        Kind::Control(Control::Match { arms, last, .. }) => {
            let bodies = arms.iter().map(|arm| &arm.body).chain([&last.body]);
            bodies.flat_map(last_value).collect()
        }
        _ => vec![expr],
    }
}

impl Inference<'_> {
    fn provenance_of_local(&self, local: LocalId) -> Provenance {
        let copied = self.copied.get(&local);
        Provenance {
            source: Source::Behind(local),
            holding: copied.map_or(Holding::InPlace, |copied| copied.holding),
        }
    }

    pub(super) fn provenance_of_place(&self, place: &OpenPlace) -> Provenance {
        let steps = place.steps.iter().rev();
        let mut after_boxes = steps.take_while(|step| !matches!(step, Step::Unboxed(_)));
        let is_in_map = after_boxes.any(|step| matches!(step, Step::Value { .. }));
        match (place.root, is_in_map) {
            (Root::Behind(local), true) => Provenance {
                source: Source::Behind(local),
                holding: Holding::InMap,
            },
            (Root::Itself(_), true) => Provenance::OWN.held(Holding::InMap),
            (Root::Behind(local), false) if place.is_in_box() => {
                self.provenance_of_local(local).in_box()
            }
            (Root::Behind(local), false) => self.provenance_of_local(local),
            (Root::Itself(_), false) => Provenance::OWN,
        }
    }

    pub(super) fn provenance(&self, expr: &OpenExpr) -> Provenance {
        match &expr.kind {
            Kind::MutableBorrow(Lent::Place(place)) => self.provenance_of_place(place),
            Kind::Dereference(operand) => match operand.kind {
                Kind::Local(local) => self.provenance_of_local(local),
                Kind::Field { .. } if self.is_mutable(operand.ty) => {
                    self.provenance(operand).behind_part()
                }
                _ => self.provenance(operand),
            },
            Kind::Local(local) => Provenance {
                source: Source::Own(Some(*local)),
                holding: Holding::InPlace,
            },
            Kind::Field { receiver, .. }
            | Kind::Lookup { receiver, .. }
            | Kind::Part { receiver, .. } => self.provenance(receiver),
            Kind::Unboxed(operand) => self.provenance(operand).in_box(),
            _ => Provenance::OWN,
        }
    }

    pub(super) fn leaving(&self, line: usize, value: &OpenExpr) -> Result<(), Error> {
        if !self.is_mutable(value.ty) {
            return Ok(());
        }
        let mut values = last_values(value).into_iter();
        values.try_for_each(|value| self.provenance(value).holding.in_place(line))
    }

    pub(super) fn staying(&self, line: usize, value: &OpenExpr) -> Result<(), Error> {
        match value.kind {
            Kind::Control(_) => self.leaving(line, value),
            _ => Ok(()),
        }
    }

    pub(super) fn is_mutable(&self, ty: Inferred) -> bool {
        matches!(self.unknowns.found(ty), Inferred::MutableReference(_))
    }

    pub(super) fn lent(&mut self, line: usize, place: OpenPlace, to: Inferred) -> OpenExpr {
        self.replaced(&place);
        self.borrowed.push(place.root.local());
        Expr {
            ty: Inferred::MutableReference(self.unknowns.mutable_reference(line, to)),
            kind: Kind::MutableBorrow(Lent::Place(place)),
        }
    }

    pub(super) fn reborrowed(&mut self, local: LocalId, ty: Inferred) -> OpenExpr {
        let steps = Vec::new();
        let root = Root::Behind(local);
        let place = Place { root, steps };
        self.replaced(&place);
        self.borrowed.push(local);
        let kind = Kind::MutableBorrow(Lent::Place(place));
        Expr { ty, kind }
    }

    pub(super) fn borrow(
        &mut self,
        (line, written): (usize, &str),
        operand: OpenExpr,
    ) -> Result<OpenExpr, Error> {
        let ty = operand.ty;
        let unsupported = |construct| {
            let name = written.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        if self.is_mutable(ty) {
            return Err(unsupported("operator on a reference"));
        }
        let unsupported_type = match self.unknowns.found(ty) {
            Inferred::Value(Value::Object(_)) => Some("dyn"),
            Inferred::Value(Value::Str) => Some("str"),
            _ => None,
        };
        if let Some(name) = unsupported_type {
            let construct = "mutable reference to";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        if is_temporary(&operand) {
            return Ok(Expr {
                ty: Inferred::MutableReference(self.unknowns.mutable_reference(line, ty)),
                kind: Kind::MutableBorrow(Lent::Value(Box::new(operand))),
            });
        }
        let place = self.changed(operand);
        let place = place.ok_or_else(|| unsupported("target of the operator"))?;
        let is_unboxed = |step: &_| matches!(step, Step::Unboxed(_));
        let mut steps = place.steps.rsplit(is_unboxed).take(1).flatten();
        let is_boxed =
            |step: &_| matches!(step, Step::Field(field, _) if field.storage == Storage::Boxed);
        if steps.any(is_boxed) {
            return Err(unsupported(
                "reference to a field through which a struct contains itself",
            ));
        }
        Ok(self.lent(line, place, ty))
    }

    fn behind_mutable(&self, ty: Inferred) -> Option<Inferred> {
        match self.unknowns.found(ty) {
            Inferred::MutableReference(to) => {
                Some(self.unknowns.found(Inferred::Value(Value::Open(to))))
            }
            Inferred::Reference(_) | Inferred::Value(_) => None,
        }
    }

    pub(super) fn element_lent(&self, ty: Inferred) -> Option<Slot> {
        match self.behind_mutable(ty)? {
            Inferred::Value(Value::Vec(element) | Value::Slice(element)) => Some(element),
            _ => None,
        }
    }

    pub(super) fn elements_lent(&self, found: Inferred, expected: Inferred) -> Option<Slot> {
        match (self.behind_mutable(found)?, self.behind_mutable(expected)?) {
            (Inferred::Value(Value::Vec(element)), Inferred::Value(Value::Slice(_))) => {
                Some(element)
            }
            _ => None,
        }
    }

    pub(super) fn as_slice(&mut self, line: usize, element: Slot, vec: OpenExpr) -> OpenExpr {
        let slice = Inferred::Value(Value::Slice(element));
        let ty = Inferred::MutableReference(self.unknowns.mutable_reference(line, slice));
        let kind = match vec.kind {
            kind @ Kind::MutableBorrow(_) => kind,
            kind => {
                let vec = Expr { ty: vec.ty, kind };
                Kind::MutableBorrow(Lent::Value(Box::new(self.behind(vec.into()))))
            }
        };
        Expr { ty, kind }
    }

    pub(super) fn behind(&self, unsettled: Unsettled) -> OpenExpr {
        let ty = unsettled.expr().ty;
        match self.unknowns.found(ty) {
            Inferred::MutableReference(to) => dereference(to, unsettled.itself()),
            Inferred::Reference(to) if self.unknowns.is_lent(ty) => {
                self.behind(dereference(to, unsettled.itself()).into())
            }
            Inferred::Reference(_) | Inferred::Value(_) => unsettled.itself(),
        }
    }

    pub(super) fn behind_boxes(&self, left: usize, expr: OpenExpr) -> OpenExpr {
        let has_more = self.unknowns.steps(expr.ty).boxes() > left;
        match self.unknowns.found(expr.ty) {
            Inferred::Reference(to) | Inferred::MutableReference(to) if has_more => {
                self.behind_boxes(left, dereference(to, expr))
            }
            Inferred::Value(Value::Box(inside)) if has_more => {
                self.behind_boxes(left, unboxed(inside, expr))
            }
            _ => expr,
        }
    }

    pub(super) fn innermost(&self, expr: OpenExpr) -> OpenExpr {
        self.behind(self.behind_boxes(0, expr).into())
    }

    pub(super) fn is_behind_more_boxes(&self, found: Inferred, expected: Inferred) -> bool {
        let steps = self.unknowns.steps(expected);
        !matches!(steps.value, Value::Open(_))
            && !matches!(self.unknowns.found(found), Inferred::Value(_))
            && self.unknowns.steps(found).boxes() > steps.boxes()
    }

    pub(super) fn is_shown_beside_shared(&self, found: Inferred, expected: Inferred) -> bool {
        let (Inferred::Reference(_), Inferred::Reference(to)) =
            (self.unknowns.found(found), self.unknowns.found(expected))
        else {
            return false;
        };
        let to = self.unknowns.found(Inferred::Value(Value::Open(to)));
        self.unknowns.is_lent(found)
            && matches!(to, Inferred::Value(value) if !matches!(value, Value::Open(_)))
    }

    pub(super) fn behind_fewer_layers(
        &mut self,
        line: usize,
        expr: OpenExpr,
        expected: Inferred,
    ) -> Result<OpenExpr, Error> {
        if !self.is_behind_more_boxes(expr.ty, expected) {
            return Ok(match self.is_shown_beside_shared(expr.ty, expected) {
                true => self.as_shared(line, expr.into()),
                false => expr,
            });
        }
        let left = self.unknowns.steps(expected).boxes();
        let inside = self.behind_boxes(left, expr);
        if !self.is_mutable(expected) {
            return Ok(self.shared(line, inside));
        }
        if is_temporary(&inside) {
            return self.borrow((line, "&mut"), inside);
        }
        let (statements, inside) = self.rooted(line, inside)?;
        let lent = self.borrow((line, "&mut"), inside)?;
        if statements.is_empty() {
            return Ok(lent);
        }
        let ty = lent.ty;
        let end = End::Value(lent);
        let block = Control::Block(Evaluated { statements, end }.into());
        let kind = Kind::Control(block);
        Ok(Expr { ty, kind })
    }

    pub(super) fn behind_as_few_layers(
        &mut self,
        line: usize,
        branches: &[End<Inferred>],
        end: End<OpenExpr>,
    ) -> Result<End<OpenExpr>, Error> {
        let types = branches.iter().filter_map(|branch| match branch {
            End::Value(ty) => Some(*ty),
            End::Unit | End::Never(_) => None,
        });
        let fewest =
            types.min_by_key(|ty| (self.unknowns.steps(*ty).boxes(), self.unknowns.is_lent(*ty)));
        Ok(match (end, fewest) {
            (End::Value(value), Some(fewest)) => {
                End::Value(self.behind_fewer_layers(line, value, fewest)?)
            }
            (end, _) => end,
        })
    }

    pub(super) fn rooted(
        &mut self,
        line: usize,
        Expr { ty, kind }: OpenExpr,
    ) -> Result<(Vec<OpenStatement>, OpenExpr), Error> {
        let (before, kind) = match kind {
            Kind::Dereference(operand)
                if self.is_mutable(operand.ty) && !is_named(&operand.kind) =>
            {
                self.staying(line, &operand)?;
                let ty = operand.ty;
                let (stored, kind) = self.stored(*operand);
                let operand = Box::new(Expr { ty, kind });
                (vec![stored], Kind::Dereference(operand))
            }
            Kind::Unboxed(operand) => {
                let (before, operand) = self.rooted(line, *operand)?;
                (before, Kind::Unboxed(Box::new(operand)))
            }
            Kind::Field { receiver, field } => {
                let (before, receiver) = self.rooted(line, *receiver)?;
                let receiver = Box::new(receiver);
                (before, Kind::Field { receiver, field })
            }
            Kind::Lookup {
                lookup: Lookup::Element,
                receiver,
                sought,
            } => {
                let (before, receiver) = self.rooted(line, *receiver)?;
                let kind = Kind::Lookup {
                    lookup: Lookup::Element,
                    receiver: Box::new(receiver),
                    sought,
                };
                (before, kind)
            }
            Kind::Part { of, receiver, cut } => {
                let (before, receiver) = self.rooted(line, *receiver)?;
                let receiver = Box::new(receiver);
                (before, Kind::Part { of, receiver, cut })
            }
            kind => (Vec::new(), kind),
        };
        Ok((before, Expr { ty, kind }))
    }

    pub(super) fn on(
        &mut self,
        line: usize,
        receiver: OpenExpr,
        call: impl FnOnce(&mut Self, OpenExpr) -> Result<Evaluated, Error>,
    ) -> Result<Evaluated, Error> {
        let (before, receiver) = self.rooted(line, receiver)?;
        let changes_before = self.changes.len();
        let called = call(self, receiver)?;
        if let Some(Root::Behind(local)) = called.changed().map(|place| place.root) {
            let construct = "argument that replaces the reference";
            self.still_behind((line, construct), local, changes_before)?;
        }
        Ok(Evaluated {
            statements: before.into_iter().chain(called.statements).collect(),
            end: called.end,
        })
    }

    pub(super) fn still_behind(
        &self,
        (line, construct): (usize, &'static str),
        reference: LocalId,
        changes_before: usize,
    ) -> Result<(), Error> {
        if !self.changes[changes_before..].contains(&Root::Itself(reference)) {
            return Ok(());
        }
        let name = self.locals[reference.0].0.clone();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    pub(super) fn stored(&mut self, value: OpenExpr) -> (OpenStatement, OpenKind) {
        let local = self.hidden(value.ty);
        self.reads.push(local);
        let init = Some(value);
        (Statement::Let(Let { local, init }), Kind::Local(local))
    }

    pub(super) fn as_shared(&mut self, line: usize, unsettled: Unsettled) -> OpenExpr {
        match self.unknowns.is_lent(unsettled.expr().ty) {
            true => {
                let behind = self.behind(unsettled);
                self.shared(line, behind)
            }
            false => unsettled.itself(),
        }
    }

    pub(super) fn shared(&mut self, line: usize, operand: OpenExpr) -> OpenExpr {
        Expr {
            ty: self.unknowns.reference(line, operand.ty),
            kind: Kind::Borrow(Box::new(operand)),
        }
    }

    pub(super) fn subject(
        &self,
        line: usize,
        value: Unsettled,
        ty: Inferred,
    ) -> Result<(OpenExpr, Matched), Error> {
        self.staying(line, value.expr())?;
        let value = self.behind(value);
        let matched = Matched::new(ty).from(self.provenance(&value));
        Ok((value, matched))
    }

    pub(super) fn opened_by(
        &mut self,
        line: usize,
        value: OpenExpr,
        bound: &[LocalId],
    ) -> Result<OpenExpr, Error> {
        let is_behind_part =
            |provenance: Provenance| matches!(provenance.source, Source::BehindPart(_));
        let is_itself_behind_part = is_behind_part(self.provenance(&value));
        let mut changeable = self
            .bound
            .iter()
            .filter(|binding| is_itself_behind_part || !is_behind_part(binding.provenance));
        if !changeable.any(|binding| bound.contains(&binding.local)) {
            return Ok(value);
        }
        let ty = value.ty;
        if let Kind::Dereference(operand) = &value.kind
            && self.behind_mutable(operand.ty) == Some(self.unknowns.found(ty))
        {
            return Ok(value);
        }
        let borrowed = self.borrow((line, "ref mut"), value)?;
        let kind = Kind::Dereference(Box::new(borrowed));
        Ok(Expr { ty, kind })
    }

    pub(super) fn bound_through(&self, local: LocalId) -> impl Iterator<Item = LocalId> {
        std::iter::successors(Some(local), |local| {
            let bound = self.bound.iter().find(|bound| bound.local == *local)?;
            bound.provenance.source.reference()
        })
    }

    pub(super) fn opened_through(&self, local: LocalId) -> impl Iterator<Item = LocalId> {
        std::iter::successors(Some(local), |local| self.copied.get(local)?.source.root())
    }

    pub(super) fn opened_behind(&self, local: LocalId) -> Option<LocalId> {
        self.copied.get(&local)?.source.pointer()
    }

    pub(super) fn reassigned(
        &mut self,
        line: usize,
        place: &OpenPlace,
        value: &OpenExpr,
    ) -> Result<(), Error> {
        self.leaving(line, value)?;
        let Root::Itself(local) = place.root else {
            return Ok(());
        };
        let holding = |other: &LocalId| Some(self.copied.get(other)?.holding);
        let captured = self.captured.iter().map(|captured| &captured.copied.of);
        let captured = captured.filter(|other| holding(other) == Some(Holding::InMap));
        let mut used = self.visible.iter().chain(captured);
        let used = used.find_map(|other| {
            let holding = holding(other)?;
            let mut opened = self.opened_through(*other);
            opened.any(|through| through == local).then_some(holding)
        });
        let construct = match used {
            None | Some(Holding::InPlace) => {
                self.stays_open(local);
                return Ok(());
            }
            Some(Holding::InMap) => {
                "new reference while a value of a HashMap behind the old one is in use for"
            }
            Some(Holding::ByCopy | Holding::Apart) => {
                "new reference while the enum behind the old one is open for"
            }
        };
        let name = self.locals[local.0].0.clone();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    fn stays_open(&mut self, reference: LocalId) {
        let visible = self.visible.iter();
        let opened = visible.flat_map(|local| self.opened_through(*local));
        let opened = opened.filter(|local| self.opened_behind(*local) == Some(reference));
        let opened: Vec<_> = opened.collect();
        self.still_open.extend(opened);
    }

    pub(super) fn only_read(&self) -> Result<HashSet<Slot>, Error> {
        let bound = self.bound.iter().rev();
        let changed = bound.fold(self.replaced_behind.clone(), |mut changed, bound| {
            if changed.contains(&bound.local) {
                changed.extend(bound.provenance.source.root());
            }
            changed
        });
        let is_changed = |bound: &&Bound| changed.contains(&bound.local);
        let mut bound = self.bound.iter().filter(is_changed);
        let refused = bound.find_map(|bound| {
            let of_same = self.bound.iter().filter(|other| other.local == bound.local);
            let construct = match bound.provenance.holding {
                Holding::Apart => {
                    "change through a pattern inside an enum of one variant or a struct that contains itself of"
                }
                Holding::ByCopy if of_same.count() > 1 => {
                    "change through alternatives of an enum of"
                }
                Holding::InPlace | Holding::InMap | Holding::ByCopy => return None,
            };
            let line = bound.line;
            let name = self.locals[bound.local.0].0.clone();
            let reason = Reason::Meaning { construct, name };
            Some(Error { line, reason })
        });
        if let Some(refused) = refused {
            return Err(refused);
        }
        let read = self.bound.iter().filter(|bound| !is_changed(bound));
        Ok(read.map(|bound| bound.reference).collect())
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::program::Type;
    use crate::resolve::resolve;

    #[test]
    fn when_on_with_an_argument_that_replaces_a_reference_then_returns_its_line_if_it_is_changed() {
        let cases = [
            ("m\n.push({ m = o; 1 });", Some("m")),
            ("m\n.swap({ m = o; 0 }, 1);", Some("m")),
            ("m\n.remove({ m = o; 0 });", Some("m")),
            ("(*m)\n.extend({ m = o; vec![1] });", Some("m")),
            ("m[1..]\n.swap({ m = o; 0 }, 1);", Some("m")),
            (
                "m[0..]\n.swap(0, if o[0] == 1 { m = o; 1 } else { 0 });",
                Some("m"),
            ),
            ("t.v\n.push({ t = p; 1 });", Some("t")),
            ("t.b[0]\n.push({ t = p; 1 });", Some("t")),
            ("t.s\n.push({ t = p; 'a' });", Some("t")),
            ("t.s\n.push_str({ t = p; \"a\" });", Some("t")),
            ("t.s\n.insert({ t = p; 0 }, 'a');", Some("t")),
            ("t.s\n.remove({ t = p; 0 });", Some("t")),
            ("t.m\n.insert({ t = p; 0 }, 1);", Some("t")),
            ("t.m\n.remove(&{ t = p; 0 });", Some("t")),
            ("t\n.grow({ t = p; 1 });", Some("t")),
            ("t\n.shrink({ t = p; 1 });", Some("t")),
            ("\nT::grow(t, { t = p; 1 });", Some("t")),
            ("t\n.len({ t = p; 1 });", None),
            ("m\n.contains(&{ m = o; 1 });", None),
            ("t.n\n.pow({ t.n = 2; t = p; 1 });", None),
            ("m\n.push({ t = p; 1 });", None),
            ("t.v\n.push({ t.n = 2; 1 });", None),
            ("m = o; m\n.push(1);", None),
            ("m\n.push(1); m = o;", None),
            ("let mut q = vec![0]; q\n.push({ m = o; 1 });", None),
        ];
        for (body, name) in cases {
            let source = format!(
                "use std::collections::HashMap; struct T {{ v: Vec<u8>, b: Vec<Vec<u8>>, s: String, m: HashMap<u8, u8>, n: u8 }}
                impl T {{ fn grow(&mut self, a: u8) {{}} fn shrink(&mut self, a: u8) -> u8 {{ a }} fn len(&self, a: u8) -> u8 {{ a }} }}
                fn f<'a>(mut m: &'a mut Vec<u8>, o: &'a mut Vec<u8>, mut t: &'a mut T, p: &'a mut T) {{ {body} }}"
            );
            let expected = name.map(|name| {
                let construct = "argument that replaces the reference";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 4, reason }
            });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_leaving_with_reference_into_an_open_enum_then_returns_it_with_its_line() {
        let cases = [
            "if let E::A(b) = g {\nd = b; }",
            "if let E::A(b) = g { let e = b;\nd = e; }",
            "\nlet e = match g { E::A(b) => b, _ => d };",
            "\nlet e = if c { d } else { match g { E::A(b) => b, _ => d } };",
            "if let E::A(b) = g { let e = loop { break\n&mut *b; }; }",
            "if let E::A(b) = g { let e =\nt(b); }",
            "if let E::A(b) = g {\nu(if c { b } else { d }); }",
            "if let E::A(b) = g {\nu({ let e = 1; b }); }",
            "if let E::A(b) = g {\n*(if c { b } else { d }) = 1; }",
            "if let E::A(b) = g { match\nif c { b } else { d } { e => *e = 1 } }",
            "if let E::B(b) = g { let e =\nb.x(); }",
            "\nlet e = match g { E::N => d, E::B(_) => d, E::A(b) => b };",
            "let k = |v: &mut u8| {}; if let E::A(b) = g {\nk(if c { b } else { d }); }",
            "let k = |v: &'a mut u8| -> &'a mut u8 { v }; if let E::A(b) = g { let e =\nk(b); }",
            "if let E::A(b) = g { match *b { ref mut e =>\nd = e } }",
            "if let E::B(b) = g { match b.n { ref mut e =>\nd = e } }",
            "if let E::B(b) = g { match b.v[..1][0] { ref mut e =>\nd = e } }",
            "let k = |h: &'a mut E| -> &'a mut u8 { if let E::A(b) = h {\nreturn b; } panic!() };",
        ];
        for body in cases {
            let source = format!(
                "enum E {{ A(u8), B(S), N }} struct S {{ n: u8, v: Vec<u8> }} impl S {{ fn x(&mut self) -> &mut u8 {{ &mut self.n }} }}
                fn u(a: &mut u8) {{}} fn t(a: &mut u8) -> &mut u8 {{ a }}
                fn f<'a>(c: bool, mut d: &'a mut u8, g: &'a mut E) {{ {body} }}"
            );
            let construct = "reference that stays longer than the enum it changes is open";
            let name = "&mut".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 4, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_reassigned_with_open_enum_behind_it_then_returns_the_name() {
        let cases = [
            (
                "e",
                "if let E::A(b) = g { let mut e = b; *e = 1;\ne = d; *e = 2; }",
            ),
            (
                "h",
                "let mut h = a; if let E::A(b) = h { *b = 1;\nh = g; *h = E::N; }",
            ),
        ];
        for (name, body) in cases {
            let source = format!(
                "enum E {{ A(u8), N }} fn f(a: &mut E, d: &mut u8, g: &mut E) {{ {body} }}"
            );
            let construct = "new reference while the enum behind the old one is open for";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_reassigned_with_nothing_open_behind_it_then_returns_a_program() {
        let cases = [
            "if let E::A(b) = a { *b = 1; } a = d;",
            "if let E::A(b) = a { let mut c = || *b += 1; c(); } a = d;",
            "{ let b = m.entry(1).or_insert(2); *b = 1; } m = n;",
            "if let Some(b) = m.get_mut(&1) { *b = 1; } m = n;",
        ];
        for body in cases {
            let source = format!(
                "use std::collections::HashMap; enum E {{ A(u8), N }} fn f<'a>(mut a: &'a mut E, d: &'a mut E, mut m: &'a mut HashMap<u8, u8>, n: &'a mut HashMap<u8, u8>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{body}: {program:?}");
        }
    }

    #[test]
    fn when_reassigned_with_value_of_a_map_behind_it_then_returns_the_name() {
        let cases = [
            ("a", "let b = a.entry(1).or_insert(2);\na = c; *b = 1;"),
            ("a", "let b = a.entry(1).or_insert(2);\na = c;"),
            (
                "a",
                "let b = a.entry(1).or_insert(2); { let b = 1;\na = c; } *b = 1;",
            ),
            (
                "a",
                "let mut b; { let e = a.entry(1).or_insert(2); b = move || *e += 1; }\na = c; b();",
            ),
            (
                "d",
                "let mut b; { let e = d.get_mut(&1).unwrap(); let n = &mut e.n; b = move || *n += 1; }\nd = g; b();",
            ),
            ("a", "if let Some(b) = a.get_mut(&1) {\na = c; *b = 1; }"),
            (
                "d",
                "let b = &mut d.get_mut(&1).unwrap().n; if e {\nd = g; } else { *b = 1; }",
            ),
            (
                "d",
                "let S { n: b } = d.entry(1).or_insert(S { n: 1 });\nd = g; *b = 1;",
            ),
        ];
        for (name, body) in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ n: u8 }} fn f<'a>(mut a: &'a mut HashMap<u8, u8>, c: &'a mut HashMap<u8, u8>, mut d: &'a mut HashMap<u8, S>, g: &'a mut HashMap<u8, S>, e: bool) {{ {body} }}"
            );
            let construct =
                "new reference while a value of a HashMap behind the old one is in use for";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_borrow_with_unsupported_operand_then_returns_construct_with_its_line() {
        let cases = [
            ("operator on a reference", "&", "a: &mut u8", "let b =\n&a;"),
            (
                "operator on a reference",
                "&mut",
                "mut a: &mut u8",
                "let b =\n&mut a;",
            ),
            (
                "target of the operator",
                "&mut",
                "a: &mut S",
                "let b =\n&mut k(a).n;",
            ),
            (
                "target of the operator",
                "&mut",
                "a: &u8",
                "let b =\n&mut *a;",
            ),
            (
                "target of the operator",
                "ref mut",
                "a: &mut Vec<S>",
                "for b in a.iter_mut().enumerate() { match\nb.1.n { ref mut c => *c = 1 } }",
            ),
            (
                "target of the operator",
                "ref mut",
                "a: &mut Vec<Box<E>>",
                "for b in a.iter_mut().enumerate() { match\n**b.1 { E::A(ref mut c) => *c = 1, E::B => {} } }",
            ),
            (
                "target of the operator",
                "=",
                "a: &mut S",
                "let mut b = 1; (\n*t(&mut a.n), b) = (1, 2);",
            ),
            (
                "reference to a field through which a struct contains itself",
                "&mut",
                "a: &mut L",
                "let b =\n&mut a.n;",
            ),
            (
                "reference to a field through which a struct contains itself",
                "&mut",
                "a: &mut L",
                "let b =\n&mut a.n.m;",
            ),
            (
                "reference to a field through which a struct contains itself",
                "&mut",
                "a: &mut Box<L>",
                "let b =\n&mut a.n.m;",
            ),
        ];
        for (construct, name, parameters, body) in cases {
            let source = format!(
                "struct M {{ l: Option<&'static L>, m: u8 }} struct L {{ n: M }} enum E {{ A(u8), B }}
                struct S {{ n: u8 }} fn t(a: &mut u8) -> &mut u8 {{ a }} fn k(s: &mut S) -> &mut S {{ s }}
                fn f({parameters}) {{ {body} }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 4, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_as_slice_with_vector_then_returns_a_program_for_each_place_with_a_type() {
        let cases = [
            "u(&mut v)",
            "u(m)",
            "u(b)",
            "u(&mut **b)",
            "u(&mut t.v)",
            "u(&mut w[0])",
            "u(k(m))",
            "u(&mut vec![1])",
            "let a: &mut [u8] = m;",
            "let a: &mut [u8] = b;",
            "let a: &mut [u8] = if c { m } else { &mut v };",
            "let a: &mut [u8] = match c { true => m, false => &mut v[1..] };",
            "let a: &mut [u8] = { m };",
            "let a: &mut [u8] = loop { break m; };",
            "let mut a: &mut [u8] = &mut v; a = m;",
            "let mut a = &mut v[..]; a = m;",
            "let a; if c { a = &mut v[..]; } else { a = m; }",
            "let k = |a: &mut [u8]| a[0] = 1; k(m); k(&mut v);",
            "let k = |a: &'a mut Vec<u8>| -> &'a mut [u8] { a }; k(m);",
            "let k = |a: &'a mut Vec<u8>| -> &'a mut [u8] { return a; }; k(m);",
            "t.u(m)",
            "T::s(&mut v)",
            "g(m)",
            "g::<u8>(&mut v)",
            "p(|a| a.reverse(), m)",
        ];
        for body in cases {
            let source = format!(
                "struct T {{ v: Vec<u8> }} impl T {{ fn u(&self, a: &mut [u8]) {{}} fn s(a: &mut [u8]) {{}} }}
                fn u(a: &mut [u8]) {{}} fn k(a: &mut Vec<u8>) -> &mut Vec<u8> {{ a }} fn g<X: Clone>(a: &mut [X]) {{}}
                fn p(f: impl Fn(&mut [u8]), a: &mut Vec<u8>) {{ f(a); }}
                fn f<'a>(c: bool, mut v: Vec<u8>, m: &'a mut Vec<u8>, b: &'a mut Box<Vec<u8>>, mut t: T, mut w: Vec<Vec<u8>>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{body}: {program:?}");
        }
    }

    #[test]
    fn when_borrow_with_open_type_behind_the_expected_one_then_returns_a_program() {
        let cases = [
            "let a: &_ = \"a\"; let b: &str = a;",
            "let a: &_ = &v[..]; let b: &[u8] = a;",
            "let a: &mut _ = &mut v[..]; let b: &mut [u8] = a;",
            "let a = |b: &_| b == \"a\"; a(\"b\");",
        ];
        for body in cases {
            let source = format!("fn f(mut v: Vec<u8>) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{body}: {program:?}");
        }
    }

    #[test]
    fn when_as_slice_with_type_that_only_another_value_has_then_returns_its_line() {
        let cases = [
            "let a =\nif c { &mut v[..] } else { m };",
            "let a =\nif c { m } else { &mut v[..] };",
            "let a = match c { true => &mut v[..],\nfalse => m };",
            "let a = loop { if c { break &mut v[..]; } break\nm; };",
        ];
        for body in cases {
            let source = format!("fn f(c: bool, mut v: Vec<u8>, m: &mut Vec<u8>) {{ {body} }}");
            let construct = "mutable reference to a slice beside one to";
            let name = "Vec".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_only_read_with_change_that_no_copy_can_store_back_then_returns_the_name() {
        let alternatives = "change through alternatives of an enum of";
        let one_variant = "change through a pattern inside an enum of one variant or a struct that contains itself of";
        let cases = [
            (
                alternatives,
                "b",
                "a: &mut (E, u8)",
                "let ((\nE::A(b), _) | (E::N, b)) = a; *b = 1;",
            ),
            (
                alternatives,
                "b",
                "a: &mut (E, u8)",
                "let ((E::N, b) | (\nE::A(b), _)) = a; *b = 1;",
            ),
            (one_variant, "b", "a: &mut O", "let\nO::A(b) = a; *b = 1;"),
            (
                one_variant,
                "b",
                "a: &mut O",
                "let\nO::A(b) = a; let c = b; *c = 1;",
            ),
            (
                one_variant,
                "m",
                "a: &mut L",
                "let L { n: M {\nm, .. } } = a; *m = 1;",
            ),
            (one_variant, "n", "a: &mut L", "let L {\nn } = a; n.m = 1;"),
        ];
        for (construct, name, parameters, body) in cases {
            let source = format!(
                "enum E {{ A(u8), N }} enum O {{ A(u8) }} struct M {{ l: Option<&'static L>, m: u8 }} struct L {{ n: M }}
                fn f({parameters}) {{ {body} }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 3, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_only_read_with_each_use_then_returns_the_type_of_the_binding() {
        let cases = [
            ("*b = 1;", true),
            ("*b += 1;", true),
            ("u(b);", true),
            ("u(&mut *b);", true),
            ("let c = b; *c = 1;", true),
            ("let c = &mut *b; *c = 1;", true),
            ("let mut c = || *b = 1; c();", true),
            ("match b { 1 => {} c => *c = 1 }", true),
            ("let c = *b;", false),
            ("let c = *b == 1;", false),
            ("match b { 1 => {} c => { *c == 1; } }", false),
            ("r(b);", false),
            ("", false),
        ];
        for (body, is_changed) in cases {
            for (ty, pattern) in [
                ("E", "E::A(b)"),
                ("Option<u8>", "Some(b)"),
                ("(u8, bool)", "(b, true)"),
            ] {
                let source = format!(
                    "enum E {{ A(u8), N }} fn f(a: &mut {ty}) {{ if let {pattern} = a {{ {body} }} }}
                    fn u(a: &mut u8) {{}} fn r(a: &u8) {{}}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
                let found = &program.functions[0].locals[1].ty;
                let is_mutable = matches!(found, Type::MutableReference(_));
                assert_eq!(is_mutable, is_changed, "{pattern} {body}");
            }
        }
    }

    #[test]
    fn when_unsettled_with_each_use_then_returns_whether_it_changes_the_binding() {
        let cases = [
            ("let c = *b == *d;", false),
            ("let c = b.clone();", false),
            ("let c = (*b).clone();", false),
            ("let c = b.n;", false),
            ("let c = b.v[0];", false),
            ("let c = b.v.len();", false),
            ("let c = b.p();", false),
            ("let c = (*b).p();", false),
            ("let c = S::p(b);", false),
            ("let c = b == d;", false),
            ("let c = d == b;", false),
            ("let c = |e| e == b; c(d);", false),
            ("let c: &S = b;", false),
            ("let S { n, .. } = b;", false),
            ("let S { n, .. }: &mut S = b;", false),
            ("let S { n: 1, .. } = b else { return; };", false),
            ("if let S { n: 1, .. } = b {}", false),
            ("let c = matches!(b, S { n: 1, .. });", false),
            ("match b { S { n: 1, .. } => {} _ => {} }", false),
            ("r(b);", false),
            ("let c = |e: &S| {}; c(b);", false),
            ("b.q();", true),
            ("S::q(b);", true),
            ("u(b);", true),
            ("let c = |e: &mut S| {}; c(b);", true),
            ("let c = b;", true),
            ("let c: &mut S = b;", true),
            ("let S { n, .. } = b; *n = 1;", true),
            ("let 1 = k else { u(b); return; };", true),
            ("let 1 = *k else { b.q(); return; };", true),
        ];
        for (body, is_changed) in cases {
            let source = format!(
                "#[derive(Clone, PartialEq)] struct S {{ n: u8, v: Vec<u8> }}
                impl S {{ fn p(&self) -> u8 {{ 1 }} fn q(&mut self) {{}} }} enum E {{ A(S), N }}
                fn u(a: &mut S) {{}} fn r(a: &S) {{}}
                fn f(a: &mut E, d: &mut S, k: &mut u8) {{ if let E::A(b) = a {{ {body} }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions.last().unwrap().locals.iter();
            let found = locals.find(|local| local.name == "b").unwrap();
            let is_mutable = matches!(found.ty, Type::MutableReference(_));
            assert_eq!(is_mutable, is_changed, "{body}");
        }
    }

    #[test]
    fn when_unsettled_with_each_type_then_returns_a_binding_that_is_only_read() {
        let cases = [
            ("usize", "let c = m.get(b);"),
            ("usize", "let c = format!(\"{b}\");"),
            ("usize", "let c = v[*b];"),
            ("String", "t(b);"),
            ("Vec<u8>", "s(b);"),
        ];
        for (ty, body) in cases {
            let source = format!(
                "enum E {{ A({ty}), N }} fn t(a: &str) {{}} fn s(a: &[u8]) {{}}
                fn f(a: &mut E, m: &std::collections::HashMap<usize, u8>, v: &[u8]) {{
                    if let E::A(b) = a {{ {body} }}
                }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions.last().unwrap().locals.iter();
            let found = locals.find(|local| local.name == "b").unwrap();
            assert!(matches!(found.ty, Type::Reference(_)), "{body}");
        }
    }

    #[test]
    fn when_as_shared_with_each_place_that_expects_a_shared_one_then_returns_program() {
        let cases = [
            "let b: &str = t;",
            "let b: &String = t;",
            "let b: &[u8] = v;",
            "let b: &Vec<u8> = v;",
            "g(t);",
            "h(v);",
            "let b = &*t; g(b);",
            "t == \"a\" && *t == \"a\";",
            "*n + 1 < *n * 2;",
        ];
        for body in cases {
            let source = format!(
                "fn g(a: &str) {{}} fn h(a: &[u8]) {{}}
                fn f(t: &mut String, v: &mut Vec<u8>, n: &mut u8) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{body}: {program:?}");
        }
    }

    #[test]
    fn when_opened_by_with_changes_only_in_the_arms_then_returns_the_subject_itself() {
        let cases = [
            (
                "match *a { 1 => { match b { Some(c) => *c = 1, _ => {} } } _ => {} }",
                true,
            ),
            (
                "match *a { 1 => { if let Some(c) = b { *c = 1; } } _ => {} }",
                true,
            ),
            ("match *a { ref mut c => *c = 1 }", false),
            ("if let ref mut c = *a { *c = 1; }", false),
            ("let ref mut c = *a; *c = 1;", false),
            ("let (ref mut c) = *a else { return; }; *c = 1;", false),
        ];
        for (body, is_resolved) in cases {
            let source = format!("fn f(a: &u8, b: &mut Option<u8>) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_resolved, "{body}: {program:?}");
        }
    }

    #[test]
    fn when_behind_fewer_layers_with_each_reference_then_returns_program_only_for_the_type_expected()
     {
        let cases = [
            ("let c: &u8 = &a;", true),
            ("let c: &u8 = &b.a;", true),
            ("let c: &Box<u8> = &a;", true),
            (
                "let c: &u8 = &d; let e: &Box<u8> = &d; let g: &Box<Box<u8>> = &d;",
                true,
            ),
            ("let c: &mut u8 = &mut a;", true),
            ("let c: &mut u8 = b.a.as_mut();", true),
            ("let c: &str = &t; let e: &[u8] = &v;", true),
            ("let c: &mut S = b;", true),
            ("let c = g(&a); let e: Box<u8> = c;", true),
            ("let c: &u8 = a;", false),
            ("let c: u8 = &a;", false),
            ("let c: &bool = &a;", false),
            ("let c: &Box<bool> = &a;", false),
            ("let c: &Box<Box<u8>> = &a;", false),
            ("let c: &mut bool = &mut a;", false),
            ("let c: u8 = a;", false),
            ("let c: Box<u8> = &a;", false),
            ("let c: Box<u8> = 1;", false),
        ];
        for (body, is_resolved) in cases {
            let source = format!(
                "struct S {{ a: Box<u8> }}
                fn g<T: Clone>(a: &T) -> T {{ a.clone() }}
                fn f(mut a: Box<u8>, b: &mut Box<S>, d: Box<Box<u8>>, t: Box<String>, v: Box<Vec<u8>>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_resolved, "{body}: {program:?}");
        }
    }

    #[test]
    fn when_only_read_with_change_behind_a_box_then_returns_a_binding_only_read_itself() {
        let cases = [
            ("**b = 1;", false),
            ("**b += 1;", false),
            ("u(b);", false),
            ("let c = &mut **b; *c = 1;", false),
            ("let c = b; **c = 1;", true),
            ("*b = Box::new(1);", true),
            ("w(b);", true),
            ("let c = b; *c = Box::new(1);", true),
        ];
        for (body, is_changed) in cases {
            let source = format!(
                "enum E {{ A(Box<u8>), N }} fn f(a: &mut E) {{ if let E::A(b) = a {{ {body} }} }}
                fn u(a: &mut u8) {{}} fn w(a: &mut Box<u8>) {{}}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[0].locals[1].ty;
            let is_mutable = matches!(found, Type::MutableReference(_));
            assert_eq!(is_mutable, is_changed, "{body}");
        }
    }

    #[test]
    fn when_borrow_with_temporary_box_then_returns_program() {
        let cases = [
            "u(&mut Box::new(1));",
            "let b = &mut *Box::new(1); *b = 2;",
            "let O::A(b) = a; **b = 1;",
            "let L { n } = l; n.m = 1;",
            "let b = &mut *t.p.1; *b = 1;",
        ];
        for body in cases {
            let source = format!(
                "enum O {{ A(Box<u8>) }} struct M {{ l: Option<&'static L>, m: u8 }} struct L {{ n: Box<M> }}
                struct T {{ p: (Option<&'static T>, Box<u8>) }}
                fn u(a: &mut u8) {{}} fn f(a: &mut O, l: &mut L, t: &mut T) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.err(), None, "{body}");
        }
    }
}
