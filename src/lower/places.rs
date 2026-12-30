use std::slice;

use crate::at_least_one::AtLeastOne;
use crate::go;
use crate::lower::changes::Moment;
use crate::lower::collections::{used_by, values};
use crate::lower::generics::Applied;
use crate::lower::parts::elements_between;
use crate::lower::statements::Destination;
use crate::lower::{
    Lifted, Lowering, boxed, converted, inside_box, member, name_of_value, pointee, ty,
};
use crate::names::{HelperName, LocalName};
use crate::primitive::{Arithmetic, Cut, Integer};
use crate::program::{
    Access, Change, ChangedBy, ChangingCall, Expr, Inserted, Kind, Lent, LocalId, Place, Position,
    Root, Step, Storage, StoredField, Taking, Type,
};

enum Evaluated<'a> {
    Field(&'a StoredField, &'a Type),
    Element(Read),
    Part(Cut<Read>),
    Unboxed(&'a Type),
    Value(Entry<'a>),
}

struct Entry<'a> {
    key: (&'a Type, Read),
    access: Access<(&'a Type, Read)>,
    value: &'a Type,
}

struct Read {
    lifted: Lifted,
    read_at: Moment,
}

impl Read {
    fn calls(&self) -> bool {
        !self.lifted.before.is_empty() || self.lifted.value.runs_before_indexes()
    }
}

impl Evaluated<'_> {
    fn calls(&self) -> bool {
        match self {
            Evaluated::Field(..) | Evaluated::Unboxed(_) => false,
            Evaluated::Element(index) => index.calls(),
            Evaluated::Part(Cut::From(start)) => start.calls() || start.lifted.value.has_effect(),
            Evaluated::Part(Cut::Between(ends, _)) => ends.iter().any(Read::calls),
            Evaluated::Value(Entry { key, access, .. }) => {
                let (_, key) = key;
                key.calls() || access.arguments().any(|(_, read)| read.calls())
            }
        }
    }
}

#[derive(Clone)]
pub(super) enum Closing {
    After(Vec<go::Statement>),
    Stored {
        place: Box<go::Target>,
        value: go::Expr,
    },
}

impl Closing {
    pub(super) fn stores(&self, place: &go::Expr) -> bool {
        match self {
            Closing::After(_) => false,
            Closing::Stored { value, .. } => value == place,
        }
    }

    pub(super) fn statements(self) -> Vec<go::Statement> {
        match self {
            Closing::After(statements) => statements,
            Closing::Stored { place, value } => {
                let place = *place;
                vec![go::Statement::Assign { place, value }]
            }
        }
    }
}

pub(super) fn value_of_a_map(source: &Expr<Type>) -> Option<&Place<Type>> {
    let place = source.lent_by_map()?;
    matches!(place.steps.last(), Some(Step::Value { .. })).then_some(place)
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Used<'a> {
    Read,
    Replaced,
    Appended,
    Calculated,
    InPlace,
    Opened,
    Lent,
    Named(&'a LocalName),
}

impl Used<'_> {
    fn after(more: &[Step<Type>], (value, used): (&Type, Self)) -> Self {
        let mut steps = more.iter();
        let is_shared = steps.any(|step| match step {
            Step::Element(_) | Step::Part(_) | Step::Unboxed(_) | Step::Value { .. } => true,
            Step::Field(..) => false,
        });
        let changed = match more.last() {
            Some(Step::Field(_, field)) => field,
            _ => value,
        };
        match (used, more) {
            _ if is_shared => Used::InPlace,
            (Used::Opened, _) if changed.key().is_some() => Used::InPlace,
            (Used::InPlace, _) => Used::InPlace,
            (used, []) => used,
            (Used::Lent, [_, ..]) => Used::Lent,
            (_, [_, ..]) => Used::Opened,
        }
    }
}

enum Origin {
    Ready(go::Expr),
    Made(go::Expr),
    Unwrapped(Option<go::Expr>),
    IfAny,
    Present,
}

impl Origin {
    fn lifted(access: Access<Lifted>) -> (Vec<Lifted>, Vec<go::Statement>, Self) {
        let unmodified = Vec::new();
        match access {
            Access::Entry {
                modified_by,
                inserted: Inserted::Value(Lifted { before, value }),
            } => (modified_by, before, Origin::Ready(value)),
            Access::Entry {
                modified_by,
                inserted: Inserted::MadeBy(Lifted { before, value }),
            } => (modified_by, before, Origin::made(value)),
            Access::Unwrapped(Some(Lifted { before, value })) => {
                (unmodified, before, Origin::Unwrapped(Some(value)))
            }
            Access::Unwrapped(None) => (unmodified, Vec::new(), Origin::Unwrapped(None)),
            Access::IfAny => (unmodified, Vec::new(), Origin::IfAny),
            Access::Present => (unmodified, Vec::new(), Origin::Present),
        }
    }

    fn made(function: go::Expr) -> Self {
        match function.only_returned() {
            Some(value) if value.is_silent() => Origin::Ready(value.clone()),
            Some(value) if let Some(called) = value.called_alone() => {
                Origin::Made(go::Expr::Item(called.clone()))
            }
            Some(_) | None => Origin::Made(function),
        }
    }

    fn unread(&self, used: Used, before_next: &[go::Statement]) -> Option<Vec<go::Statement>> {
        let Origin::Ready(value) = self else {
            return None;
        };
        match used {
            Used::Replaced if value.is_silent() => {
                let is_read = !value.locals().is_empty();
                let read = is_read.then(|| go::Statement::Discard(value.clone()));
                Some(read.into_iter().collect())
            }
            Used::Appended | Used::Calculated if value.is_zero() && before_next.is_empty() => {
                Some(Vec::new())
            }
            Used::Read
            | Used::Replaced
            | Used::Appended
            | Used::Calculated
            | Used::InPlace
            | Used::Opened
            | Used::Lent
            | Used::Named(_) => None,
        }
    }
}

#[derive(Clone, Copy)]
enum Again {
    InTheStatement,
    Later,
}

#[derive(Clone, Copy)]
enum Next {
    Calls,
    Reads,
}

enum Settled<'a> {
    Field(&'a StoredField, &'a Type),
    Element(go::Expr),
    Part(go::Cut),
    Unboxed(&'a Type),
    Value { key: go::Expr, read: go::Expr },
}

impl Settled<'_> {
    fn is_in_place(&self) -> bool {
        match self {
            Settled::Field(field, _) => field.storage == Storage::Direct,
            Settled::Element(index) => !index.runs_before_indexes(),
            Settled::Part(_) | Settled::Value { .. } => false,
            Settled::Unboxed(_) => true,
        }
    }
}

struct Start {
    target: go::Target,
    closing: Closing,
}

struct Reached<'a> {
    before: Vec<go::Statement>,
    start: Start,
    steps: Vec<Settled<'a>>,
}

impl Reached<'_> {
    fn read(&self) -> go::Expr {
        let start = go::Expr::from(&self.start.target);
        self.steps.iter().fold(start, |receiver, step| match step {
            Settled::Field(field, _) => member(receiver, field),
            Settled::Unboxed(inside) => inside_box(inside, receiver),
            Settled::Element(index) => go::Expr::Index {
                receiver: Box::new(receiver),
                index: Box::new(index.clone()),
            },
            Settled::Part(cut) => cut.clone().part_of(receiver),
            Settled::Value { read, .. } => read.clone(),
        })
    }

    fn first_read(&self) -> Option<go::Expr> {
        match self.steps.last() {
            Some(Settled::Value { read, .. }) => Some(read.clone()),
            Some(
                Settled::Field(..) | Settled::Element(_) | Settled::Part(_) | Settled::Unboxed(_),
            )
            | None => None,
        }
    }
}

struct Opened {
    before: Vec<go::Statement>,
    target: go::Target,
    after: Vec<go::Statement>,
}

impl Opened {
    fn with_after(self, mut more: Vec<go::Statement>) -> Self {
        more.retain(|stored| !self.after.contains(stored));
        let after = self.after.into_iter().chain(more).collect();
        Opened { after, ..self }
    }
}

pub(super) struct Taken {
    pub(super) lifted: Lifted,
    pub(super) after: Vec<go::Statement>,
}

impl Lowering<'_, '_> {
    pub(super) fn assign(&mut self, place: &Place<Type>, value: &Expr<Type>) -> Vec<go::Statement> {
        let started = self.changes.now();
        let steps = self.evaluated(place);
        let reached = self.reached((place, Used::Replaced), steps, Vec::new(), &[]);
        let mut steps = reached.steps.iter();
        let is_shared = self.is_shared(&go::Expr::from(&reached.start.target));
        let is_in_place = steps.all(|step| {
            let is_shared = match step {
                Settled::Field(..) | Settled::Part(_) | Settled::Value { .. } => false,
                Settled::Unboxed(_) => is_shared,
                Settled::Element(index) => is_shared || self.is_shared(index),
            };
            step.is_in_place() && !is_shared
        });
        let statements = if is_in_place && reached.before.is_empty() {
            let opened = self.opened(reached.start, reached.steps);
            let delivered = self.deliver(value, &Destination::Place(opened.target));
            delivered.into_iter().chain(opened.after).collect()
        } else {
            let lifted = self.value(value);
            let Lifted { before, value } =
                self.before_place((place, &reached), &value.ty, lifted, started);
            let stored = self.store(reached.start, reached.steps, value);
            let before = before.into_iter().chain(reached.before);
            before.chain(stored).collect()
        };
        self.changed(place.root);
        statements
    }

    pub(super) fn calculate(
        &mut self,
        (place, ty): (&Place<Type>, &Type),
        operator: Arithmetic,
        value: &Expr<Type>,
    ) -> Vec<go::Statement> {
        let used = match ty {
            Type::String => Used::Appended,
            _ => Used::Calculated,
        };
        let (before, reached, value) = match (ty, &value.ty) {
            (Type::String, _) | (_, Type::Reference(_) | Type::Parameter(_)) => {
                let steps = self.evaluated(place);
                let Lifted { before, value } = self.value(value);
                let next = slice::from_ref(&value);
                let reached = self.reached((place, used), steps, before, next);
                (
                    Vec::new(),
                    self.without_calls(reached, Again::InTheStatement),
                    value,
                )
            }
            _ => {
                let lifted = self.value(value);
                let read_at = self.changes.now();
                let steps = self.evaluated(place);
                let reached = self.reached((place, used), steps, Vec::new(), &[]);
                let reached = self.without_calls(reached, Again::InTheStatement);
                let Lifted { before, value } =
                    self.before_place((place, &reached), &value.ty, lifted, read_at);
                (before, reached, value)
            }
        };
        self.changed(place.root);
        let stored = match ty {
            Type::String => {
                let opened = self.opened(reached.start, reached.steps);
                let place = opened.target;
                let appended = go::Statement::Append { place, value };
                let before = opened.before.into_iter().chain([appended]);
                before.chain(opened.after).collect()
            }
            _ => {
                let read = reached.read();
                let value = self.calculation(operator, ty, [read, value]);
                self.store(reached.start, reached.steps, value)
            }
        };
        let before = before.into_iter().chain(reached.before);
        before.chain(stored).collect()
    }

    pub(super) fn change(
        &mut self,
        place: &Place<Type>,
        change: &Change<Type>,
    ) -> Vec<go::Statement> {
        let (before, opened, changed) = match change {
            Change::Library(method) => {
                let steps = self.evaluated(place);
                let ((before, method), after) =
                    self.with_after(|lowering| lowering.arguments(method));
                let used = used_by(&method);
                let reached = self.reached((place, used), steps, before, values(&method));
                let reached = match used == Used::Calculated {
                    true => self.without_calls(reached, Again::InTheStatement),
                    false => reached,
                };
                let first_read = reached.first_read();
                let opened = self.opened(reached.start, reached.steps);
                let read = first_read.unwrap_or_else(|| go::Expr::from(&opened.target));
                let changed = self.changed_by(method, opened.target.clone(), read);
                let opened = opened.with_after(after);
                (reached.before, opened, vec![changed])
            }
            Change::Dedup { element } => {
                let steps = self.evaluated(place);
                let reached = self.reached((place, Used::Calculated), steps, Vec::new(), &[]);
                let reached = self.without_calls(reached, Again::InTheStatement);
                self.changed(place.root);
                let value = self.deduplicated(element, reached.read());
                let stored = self.store(reached.start, reached.steps, value);
                return reached.before.into_iter().chain(stored).collect();
            }
            Change::Call(call) => {
                let (before, opened, callee, arguments) = self.changing(place, call);
                let changed = go::Statement::Call { callee, arguments };
                (before, opened, vec![changed])
            }
            Change::ValueIfAny { key, by } => self.modified_if_any(place, key, by),
        };
        self.changed(place.root);
        let before = before.into_iter().chain(opened.before);
        before.chain(changed).chain(opened.after).collect()
    }

    pub(super) fn taken(&mut self, place: &Place<Type>, taking: &Taking<Type>) -> Taken {
        let (before, opened, callee, arguments) = match taking {
            Taking::Library(method) => {
                let steps = self.evaluated(place);
                let (before, method) = self.arguments(method);
                let next = values(&method);
                let reached = self.reached((place, Used::Opened), steps, before, next);
                let opened = self.opened(reached.start, reached.steps);
                let (callee, arguments) = self.taken_by(method, &opened.target);
                (reached.before, opened, callee, arguments)
            }
            Taking::Call(call) => self.changing(place, call),
        };
        self.changed(place.root);
        Taken {
            lifted: Lifted {
                before: before.into_iter().chain(opened.before).collect(),
                value: go::Expr::Call { callee, arguments },
            },
            after: opened.after,
        }
    }

    pub(super) fn value_of(&mut self, local: LocalId) -> go::Expr {
        let value = match self.matched.get(&local) {
            Some(place) if !self.names.contains_key(&local) => place.clone(),
            _ => {
                self.read.insert(local);
                go::Expr::Local(self.names[&local].clone())
            }
        };
        self.changes.using(&value);
        value
    }

    pub(super) fn value_behind(&mut self, local: LocalId) -> go::Expr {
        let value = self.value_of(local);
        match (self.is_pointer(local), value) {
            (true, go::Expr::Pointer(place)) => *place,
            (true, pointer) => go::Expr::Pointee(Box::new(pointer)),
            (false, value) => value,
        }
    }

    pub(super) fn is_pointer(&self, local: LocalId) -> bool {
        pointee(&self.locals[local.0].ty).is_some()
            && !self.values.contains(&local)
            && !self.is_copy(local)
    }

    pub(super) fn is_copy(&self, local: LocalId) -> bool {
        matches!(self.closing.get(&local), Some(Closing::Stored { .. }))
    }

    pub(super) fn root(&self, root: Root) -> go::Target {
        let variable = go::Target::Variable(self.names[&root.local()].clone());
        match root {
            Root::Behind(local) if self.is_pointer(local) => {
                go::Target::Pointee(Box::new(variable))
            }
            Root::Behind(_) | Root::Itself(_) => variable,
        }
    }

    fn changed(&mut self, root: Root) {
        self.lent_from(root);
        self.changes.add_behind_pointers();
    }

    fn lent_from(&mut self, root: Root) {
        let local = root.local();
        self.changes.add(self.names[&local].clone());
        if let Root::Behind(local) = root {
            self.read.insert(local);
        }
    }

    pub(super) fn pointee(&mut self, operand: &Expr<Type>) -> Lifted {
        if let Kind::Local(local) = operand.kind {
            return Lifted {
                before: Vec::new(),
                value: self.value_behind(local),
            };
        }
        let lifted = self.value(operand);
        match (pointee(&operand.ty), lifted.value) {
            (Some(_), go::Expr::Pointer(place)) => Lifted {
                before: lifted.before,
                value: *place,
            },
            (Some(_), value) if value.is_path() => Lifted {
                before: lifted.before,
                value: go::Expr::Pointee(Box::new(value)),
            },
            (Some(_), value) => {
                let before = lifted.before;
                let (name, before) = self.local(&operand.ty, Lifted { before, value });
                let value = go::Expr::Pointee(Box::new(go::Expr::Local(name)));
                Lifted { before, value }
            }
            (None, value) => Lifted {
                before: lifted.before,
                value,
            },
        }
    }

    pub(super) fn lent(&mut self, ty: &Type, lent: &Lent<Type>) -> Lifted {
        let pointee = pointee(ty);
        let place = match (lent, pointee) {
            (Lent::Place(place), _) => place,
            (Lent::Value(source), Some(_)) => return self.allocated(source),
            (Lent::Value(source), None) => return self.value(source),
        };
        let steps = self.evaluated(place);
        let reached = self.reached((place, Used::Lent), steps, Vec::new(), &[]);
        let opened = self.opened(reached.start, reached.steps);
        self.lent_from(place.root);
        self.after.retain(|stored| !opened.after.contains(stored));
        self.after.extend(opened.after);
        Lifted {
            before: reached.before.into_iter().chain(opened.before).collect(),
            value: match pointee {
                Some(_) => go::Expr::from(&opened.target).address(),
                None => go::Expr::from(&opened.target),
            },
        }
    }

    pub(super) fn copied_from_map(
        &mut self,
        place: &Place<Type>,
        used: Used<'_>,
    ) -> (Lifted, Closing) {
        let steps = self.evaluated(place);
        let reached = self.reached((place, used), steps, Vec::new(), &[]);
        self.changed(place.root);
        let value = reached.read();
        let before = reached.before;
        (Lifted { before, value }, reached.start.closing)
    }

    pub(super) fn value_of_map(&mut self, place: &Place<Type>) -> Lifted {
        let steps = self.evaluated(place);
        let reached = self.reached((place, Used::Read), steps, Vec::new(), &[]);
        self.changed(place.root);
        Lifted {
            value: reached.read(),
            before: reached.before,
        }
    }

    pub(super) fn allocated(&mut self, source: &Expr<Type>) -> Lifted {
        let Lifted { before, value } = self.value(source);
        let value = converted(value, ty(self.support.named, &source.ty));
        let value = go::Expr::Call {
            callee: go::Callee::New,
            arguments: vec![value],
        };
        Lifted { before, value }
    }

    pub(super) fn is_after_a_new_target(&self, bound: &[LocalId]) -> bool {
        let mut bound = bound.iter();
        bound.any(|local| self.locals[local.0].changed_by == ChangedBy::AfterANewTarget)
    }

    pub(super) fn opening<T>(
        &mut self,
        bound: &[LocalId],
        build: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let keeps_maps = self.is_after_a_new_target(bound);
        let outside = std::mem::replace(&mut self.keeps_maps, keeps_maps);
        let built = build(self);
        self.keeps_maps = outside;
        built
    }

    pub(super) fn with_after<T>(
        &mut self,
        build: impl FnOnce(&mut Self) -> T,
    ) -> (T, Vec<go::Statement>) {
        let outside = std::mem::take(&mut self.after);
        let built = build(self);
        (built, std::mem::replace(&mut self.after, outside))
    }

    pub(super) fn closing(&self, root: Root) -> Closing {
        let closing = match root {
            Root::Itself(_) => None,
            Root::Behind(local) => self.closing.get(&local).cloned(),
        };
        closing.unwrap_or(Closing::After(Vec::new()))
    }

    fn start(&self, place: &Place<Type>, used: Used<'_>) -> Start {
        let ty = &self.locals[place.root.local().0].ty;
        let behind = pointee(ty).unwrap_or(ty);
        let closing = match (
            self.closing(place.root),
            Used::after(&place.steps, (behind, used)),
        ) {
            (Closing::Stored { .. }, Used::InPlace) => Closing::After(Vec::new()),
            (closing, _) => closing,
        };
        let target = self.root(place.root);
        Start { target, closing }
    }

    fn changing(
        &mut self,
        place: &Place<Type>,
        call: &ChangingCall<Type>,
    ) -> (Vec<go::Statement>, Opened, go::Callee, Vec<go::Expr>) {
        let steps = self.evaluated(place);
        let ((before, arguments), after) =
            self.with_after(|lowering| lowering.operands(&call.arguments));
        let reached = self.reached((place, Used::Opened), steps, before, &arguments);
        let opened = self.opened(reached.start, reached.steps);
        let Applied {
            item: method,
            functions,
        } = self.applied(&call.method, &arguments);
        let target = go::Expr::from(&opened.target);
        let (callee, first) = match call.position {
            Position::BeforeName => {
                let receiver = Box::new(match place.steps.last() {
                    Some(Step::Unboxed(inside)) => self.called_on(inside, target),
                    _ => target,
                });
                (go::Callee::Method { receiver, method }, None)
            }
            Position::FirstParameter => (go::Callee::Item(method), Some(target.address())),
        };
        let arguments = first.into_iter().chain(arguments).chain(functions);
        let opened = opened.with_after(after);
        (reached.before, opened, callee, arguments.collect())
    }

    fn before_place(
        &mut self,
        (place, reached): (&Place<Type>, &Reached<'_>),
        ty: &Type,
        value: Lifted,
        read_at: Moment,
    ) -> Lifted {
        let mut steps = reached.steps.iter();
        let has_index = steps.any(|step| match step {
            Settled::Element(_) | Settled::Part(_) => true,
            Settled::Field(..) | Settled::Unboxed(_) | Settled::Value { .. } => false,
        });
        let root = go::Expr::from(&reached.start.target);
        let is_read_later = has_index || place.is_in_map() || self.is_shared(&root);
        match is_read_later && value.value.has_effect() {
            true => {
                let (name, before) = self.local(ty, value);
                let value = go::Expr::Local(name);
                Lifted { before, value }
            }
            false => self.kept(ty, value, read_at),
        }
    }

    fn evaluated_before_next(&mut self, source: &Expr<Type>) -> Read {
        let outside = self.scope.enter();
        let lifted = self.value(source);
        self.scope.none_changes_since(&outside);
        let read_at = self.changes.now();
        Read { lifted, read_at }
    }

    fn evaluated<'a>(&mut self, place: &'a Place<Type>) -> Vec<Evaluated<'a>> {
        let mut index = |source: &Expr<Type>| self.evaluated_before_next(source);
        let steps = place.steps.iter().map(|step| match step {
            Step::Field(field, ty) => Evaluated::Field(field, ty),
            Step::Element(source) => Evaluated::Element(index(source)),
            Step::Part(cut) => Evaluated::Part(match cut {
                Cut::From(start) => Cut::From(index(start)),
                Cut::Between(ends, limit) => {
                    let ends = ends.each_ref().map(|end| index(end));
                    Cut::Between(ends, *limit)
                }
            }),
            Step::Unboxed(inside) => Evaluated::Unboxed(inside),
            Step::Value { key, access, ty } => {
                let key = (&key.ty, index(key));
                let access = access.borrowed();
                let access = access.map(|argument| (&argument.ty, index(argument)));
                let value = ty;
                Evaluated::Value(Entry { key, access, value })
            }
        });
        steps.collect()
    }

    fn before_next(
        &mut self,
        (rust_name, ty): (&str, &Type),
        Read { lifted, read_at }: Read,
        next: Next,
    ) -> Lifted {
        let outside = self.scope.enter();
        let lifted = self.kept(ty, lifted, read_at);
        let lifted = match next {
            Next::Calls if lifted.value.has_effect() => {
                let (name, before) = self.stored(rust_name, ty, lifted);
                let value = go::Expr::Local(name);
                Lifted { before, value }
            }
            Next::Calls | Next::Reads => lifted,
        };
        self.scope.none_changes_since(&outside);
        lifted
    }

    fn reached<'a, 'b>(
        &mut self,
        (place, used): (&Place<Type>, Used<'_>),
        steps: Vec<Evaluated<'a>>,
        before_next: Vec<go::Statement>,
        next: impl IntoIterator<Item = &'b go::Expr>,
    ) -> Reached<'a> {
        let calls = next.into_iter().any(go::Expr::runs_before_indexes);
        let last_call = match !before_next.is_empty() || calls {
            true => Some(steps.len()),
            false => steps.iter().rposition(Evaluated::calls),
        };
        let start = Reached {
            before: Vec::new(),
            start: self.start(place, used),
            steps: Vec::new(),
        };
        let usize = Type::Integer(Integer::Usize);
        let index = ("index", &usize);
        let steps = steps.into_iter().zip(1..);
        let reached = steps.fold(start, |mut reached, (step, count)| {
            let is_before_call = last_call.is_some_and(|last| count <= last);
            let next = match is_before_call {
                true => Next::Calls,
                false => Next::Reads,
            };
            let (before, step) = match step {
                Evaluated::Field(field, ty) => {
                    reached.steps.push(Settled::Field(field, ty));
                    return reached;
                }
                Evaluated::Unboxed(inside) => {
                    reached.steps.push(Settled::Unboxed(inside));
                    return reached;
                }
                Evaluated::Value(entry) => {
                    let used = Used::after(&place.steps[count..], (entry.value, used));
                    return self.entered(reached, entry, used, &before_next);
                }
                Evaluated::Element(element) => {
                    let element = self.before_next(index, element, next);
                    (element.before, Settled::Element(self.index(element.value)))
                }
                Evaluated::Part(Cut::From(start)) => {
                    let start = self.before_next(index, start, next);
                    let cut = go::Cut::From(self.index(start.value));
                    (start.before, Settled::Part(cut))
                }
                Evaluated::Part(Cut::Between([start, end], limit)) => {
                    let after_start = match end.calls() {
                        true => Next::Calls,
                        false => next,
                    };
                    let start = self.before_next(index, start, after_start);
                    let end = self.before_next(index, end, next);
                    let helper = elements_between(limit);
                    self.support.helpers.insert(helper);
                    let cut = go::Cut::By(helper, Box::new([start.value, end.value]));
                    let before = start.before.into_iter().chain(end.before);
                    (before.collect(), Settled::Part(cut))
                }
            };
            reached.steps.push(step);
            let check = is_before_call.then(|| go::Statement::Discard(reached.read()));
            reached.before.extend(before.into_iter().chain(check));
            reached
        });
        Reached {
            before: reached.before.into_iter().chain(before_next).collect(),
            ..reached
        }
    }

    fn entered<'a>(
        &mut self,
        reached: Reached<'a>,
        entry: Entry<'a>,
        used: Used<'_>,
        before_next: &[go::Statement],
    ) -> Reached<'a> {
        let Entry { key, access, value } = entry;
        let (of, key) = key;
        let next = match access.arguments().any(|(_, argument)| argument.calls()) {
            true => Next::Calls,
            false => Next::Reads,
        };
        let key = self.before_next(("key", of), key, next);
        let access = access.map(|(ty, Read { lifted, read_at })| self.kept(ty, lifted, read_at));
        let (modified_by, before_origin, origin) = Origin::lifted(access);
        let unread = origin.unread(used, before_next);
        let is_named_once = modified_by.is_empty()
            && match used {
                Used::Read | Used::InPlace => true,
                Used::Replaced => unread.is_some(),
                Used::Appended | Used::Calculated | Used::Opened | Used::Lent | Used::Named(_) => {
                    false
                }
            };
        let again = match used {
            Used::Lent | Used::Named(_) => Again::Later,
            Used::Read
            | Used::Replaced
            | Used::Appended
            | Used::Calculated
            | Used::InPlace
            | Used::Opened => Again::InTheStatement,
        };
        let (mut reached, key) = match is_named_once {
            true => (reached, key),
            false => (
                self.without_calls(reached, again),
                self.once((of, key), again),
            ),
        };
        reached.before.extend(key.before);
        let key = key.value;
        let modified = self.modified(&reached.read(), &key, modified_by);
        reached.before.extend(modified);
        reached.before.extend(before_origin);
        if let Some(unread) = unread {
            reached.before.extend(unread);
            reached.steps.push(Settled::Element(key));
            return reached;
        }
        let is_apart = match used {
            Used::InPlace | Used::Opened | Used::Lent | Used::Named(_) => {
                return self.copied(reached, (of, key), (value, origin), used);
            }
            Used::Replaced | Used::Appended => true,
            Used::Read | Used::Calculated => !before_next.is_empty(),
        };
        let read = self.out_of_map(reached.read(), (of, key.clone()), (value, origin));
        reached.steps.push(match is_apart {
            true => {
                let read = Destination::Discard.receive(read, ty(self.support.named, value));
                reached.before.push(read);
                Settled::Element(key)
            }
            false => Settled::Value { key, read },
        });
        reached
    }

    fn modified(
        &mut self,
        map: &go::Expr,
        key: &go::Expr,
        by: impl IntoIterator<Item = Lifted>,
    ) -> Vec<go::Statement> {
        let by = by.into_iter().flat_map(|Lifted { before, value }| {
            let arguments = vec![map.clone(), key.clone(), value];
            let callee = self.helper(HelperName::ModifyValue, None);
            let modified = go::Statement::Call { callee, arguments };
            before.into_iter().chain([modified])
        });
        by.collect()
    }

    fn modified_if_any(
        &mut self,
        place: &Place<Type>,
        source: &Expr<Type>,
        by: &AtLeastOne<Expr<Type>>,
    ) -> (Vec<go::Statement>, Opened, Vec<go::Statement>) {
        let of = &source.ty;
        let steps = self.evaluated(place);
        let key = self.evaluated_before_next(source);
        let AtLeastOne { first, more } = by.borrowed().map(|by| self.evaluated_before_next(by));
        let key = self.before_next(("key", of), key, Next::Reads);
        let Lifted { before, value: key } = self.once((of, key), Again::InTheStatement);
        let first = first.lifted;
        let before = before.into_iter().chain(first.before).collect();
        let next = [&first.value];
        let reached = self.reached((place, Used::InPlace), steps, before, next);
        let reached = self.without_calls(reached, Again::InTheStatement);
        let opened = self.opened(reached.start, reached.steps);
        let first = Lifted {
            before: Vec::new(),
            value: first.value,
        };
        let more = more.into_iter().map(|read| read.lifted);
        let by = [first].into_iter().chain(more);
        let modified = self.modified(&go::Expr::from(&opened.target), &key, by);
        (reached.before, opened, modified)
    }

    fn copied<'a>(
        &mut self,
        reached: Reached<'a>,
        (of, key): (&Type, go::Expr),
        (ty, origin): (&Type, Origin),
        used: Used<'_>,
    ) -> Reached<'a> {
        let opened = self.opened(reached.start, reached.steps);
        let is_option = matches!(origin, Origin::IfAny);
        let is_stored_later = matches!(used, Used::Lent | Used::Named(_));
        let (target, before_map) = match is_stored_later && self.keeps_maps {
            true => {
                let inside = match ty {
                    Type::Option(inside) if is_option => inside,
                    ty => ty,
                };
                let of_map = Type::HashMap(of.clone().into(), inside.clone().into());
                let value = go::Expr::from(&opened.target);
                let before = opened.before;
                let map = Lifted { before, value };
                let (name, before) = self.stored(name_of_value(&of_map), &of_map, map);
                (name.into(), before)
            }
            false => (opened.target, opened.before),
        };
        let map = go::Expr::from(&target);
        let init = self.out_of_map(map, (of, key.clone()), (ty, origin));
        let name = match used {
            Used::Named(name) => name.clone(),
            Used::Read
            | Used::Replaced
            | Used::Appended
            | Used::Calculated
            | Used::InPlace
            | Used::Opened
            | Used::Lent => self.scope.introduce(name_of_value(ty)),
        };
        let copied = go::Statement::Var {
            name: name.clone(),
            ty: self::ty(self.support.named, ty),
            init,
        };
        let place = go::Target::Element {
            of: Box::new(target),
            index: key,
        };
        let copy = go::Expr::Local(name.clone());
        let stored = Closing::Stored {
            place: Box::new(place),
            value: match is_option {
                true => go::Expr::Field {
                    receiver: Box::new(copy),
                    field: go::Member::Value,
                },
                false => copy,
            },
        };
        let closing = match used {
            Used::Lent | Used::Named(_) => stored,
            Used::Opened => {
                let stored = stored.statements().into_iter();
                Closing::After(stored.chain(opened.after).collect())
            }
            Used::Read | Used::Replaced | Used::Appended | Used::Calculated | Used::InPlace => {
                Closing::After(opened.after)
            }
        };
        let before = reached.before.into_iter().chain(before_map);
        Reached {
            before: before.chain([copied]).collect(),
            start: Start {
                target: name.into(),
                closing,
            },
            steps: Vec::new(),
        }
    }

    fn may_differ(&self, value: &go::Expr, again: Again) -> bool {
        match again {
            Again::InTheStatement => false,
            Again::Later => !value.stays_same(&|name| self.scope.may_change(name)),
        }
    }

    fn once(&mut self, (of, key): (&Type, Lifted), again: Again) -> Lifted {
        let is_simple = key.value.is_path() || key.value.is_constant();
        if is_simple && !self.may_differ(&key.value, again) {
            return key;
        }
        let (name, before) = self.stored("key", of, key);
        let value = go::Expr::Local(name);
        Lifted { before, value }
    }

    fn out_of_map(
        &mut self,
        map: go::Expr,
        (of, key): (&Type, go::Expr),
        (ty, origin): (&Type, Origin),
    ) -> go::Expr {
        let key = self.generic(of, key);
        let (helper, argument) = match origin {
            Origin::Ready(value) => (HelperName::OrInsert, self.generic(ty, value)),
            Origin::Made(function) => (HelperName::OrInsertWith, function),
            Origin::IfAny => return self.helped(HelperName::GetValue, None, vec![map, key]),
            Origin::Present => {
                return go::Expr::Index {
                    receiver: Box::new(map),
                    index: Box::new(key),
                };
            }
            Origin::Unwrapped(message) => {
                let option = self.helped(HelperName::GetValue, None, vec![map, key]);
                let helper = match message {
                    None => HelperName::UnwrapOption,
                    Some(_) => HelperName::ExpectOption,
                };
                let arguments = [option].into_iter().chain(message).collect();
                return self.helped(helper, None, arguments);
            }
        };
        self.helped(helper, None, vec![map, key, argument])
    }

    fn without_calls<'a>(&mut self, reached: Reached<'a>, again: Again) -> Reached<'a> {
        let start = Reached {
            before: reached.before,
            start: reached.start,
            steps: Vec::new(),
        };
        let steps = reached.steps.into_iter();
        steps.fold(start, |mut reached, step| {
            let mut once = |value: go::Expr| {
                if !value.calls() && !self.may_differ(&value, again) {
                    return value;
                }
                let before = Vec::new();
                let usize = Type::Integer(Integer::Usize);
                let (name, before) = self.stored("index", &usize, Lifted { before, value });
                reached.before.extend(before);
                go::Expr::Local(name)
            };
            let step = match step {
                Settled::Element(value) => Settled::Element(once(value)),
                Settled::Part(cut) => Settled::Part(cut.map(once)),
                step @ (Settled::Field(..) | Settled::Unboxed(_) | Settled::Value { .. }) => step,
            };
            reached.steps.push(step);
            reached
        })
    }

    fn opened(&mut self, Start { target, closing }: Start, steps: Vec<Settled<'_>>) -> Opened {
        let start = Opened {
            before: Vec::new(),
            target,
            after: closing.statements(),
        };
        steps.into_iter().fold(start, |mut opened, step| {
            let (field, ty) = match step {
                Settled::Element(index) | Settled::Value { key: index, .. } => {
                    let of = Box::new(opened.target);
                    let target = go::Target::Element { of, index };
                    return Opened { target, ..opened };
                }
                Settled::Part(cut) => {
                    let of = Box::new(opened.target);
                    let target = go::Target::Part { of, cut };
                    return Opened { target, ..opened };
                }
                Settled::Unboxed(inside) => {
                    return Opened {
                        target: match inside {
                            Type::Object(_) => opened.target,
                            _ => go::Target::Pointee(Box::new(opened.target)),
                        },
                        after: Vec::new(),
                        ..opened
                    };
                }
                Settled::Field(field, ty) => (field, ty),
            };
            let place = go::Target::Field {
                of: Box::new(opened.target),
                field: go::Member::Exported(field.name.clone()),
            };
            match field.storage {
                Storage::Direct => Opened {
                    target: place,
                    ..opened
                },
                Storage::Boxed => {
                    let lifted = Lifted {
                        before: Vec::new(),
                        value: go::Expr::Unboxed(Box::new(go::Expr::from(&place))),
                    };
                    let (name, opening) = self.stored(name_of_value(ty), ty, lifted);
                    let value = boxed(go::Expr::Local(name.clone()));
                    opened.before.extend(opening);
                    let closing = [go::Statement::Assign { place, value }];
                    Opened {
                        before: opened.before,
                        target: name.into(),
                        after: closing.into_iter().chain(opened.after).collect(),
                    }
                }
            }
        })
    }

    fn store(
        &mut self,
        start: Start,
        mut steps: Vec<Settled<'_>>,
        value: go::Expr,
    ) -> Vec<go::Statement> {
        let into_box = steps.pop_if(
            |step| matches!(step, Settled::Field(field, _) if field.storage == Storage::Boxed),
        );
        let opened = self.opened(start, steps);
        let (place, value) = match into_box {
            Some(Settled::Field(field, _)) => {
                let of = Box::new(opened.target);
                let field = go::Member::Exported(field.name.clone());
                (go::Target::Field { of, field }, boxed(value))
            }
            _ => (opened.target, value),
        };
        let stored = go::Statement::Assign { place, value };
        let before = opened.before.into_iter().chain([stored]);
        before.chain(opened.after).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::{ExportedName, PackageName};
    use crate::parse::parse;
    use crate::primitive::Integer;
    use crate::program::{
        Call, Callee, Expr, Invoked, Kind, Lent, LocalId, Place, Root, Statement, Step, Storage,
        StoredField, Type, TypeId,
    };
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};
    use std::rc::Rc;

    #[test]
    fn when_assign_with_index_then_returns_the_value_before_it() {
        let cases = [
            ("v[a][1] = 2", "v[a][1] = 2"),
            ("v[0] = vec![a]", "v[0] = []uint{a}"),
            ("v[a][1] = c(a)", "v[a][1] = C(a)"),
            (
                "v[c(a)][1] = v[1][a]",
                "var value uint = v[1][a]
                v[C(a)][1] = value",
            ),
            (
                "v[{ a = 1; a }][0] = a",
                "var value2 uint = a
                var value uint
                {
                a = 1
                value = a
                }
                v[value][0] = value2",
            ),
            (
                "v[0][{ a = 1; a }] = 5",
                "_ = v[0]
                var value uint
                {
                a = 1
                value = a
                }
                v[0][value] = 5",
            ),
            (
                "v[{ a = 1; a }][0] = v[1][1]",
                "var value2 uint = v[1][1]
                var value uint
                {
                a = 1
                value = a
                }
                v[value][0] = value2",
            ),
            (
                "v[0][1] = if a == 1 { 2 } else { return }",
                "if a == 1 {
                v[0][1] = 2
                } else {
                return
                }",
            ),
            (
                "v[c(a)][1] = if a == 1 { 2 } else { 3 }",
                "var value uint
                if a == 1 {
                value = 2
                } else {
                value = 3
                }
                v[C(a)][1] = value",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn c(a: usize) -> usize {{ a }} fn f(mut v: Vec<Vec<usize>>, w: Vec<usize>, mut a: usize) {{ {body} }}"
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
    fn when_calculate_with_index_then_returns_it_read_once() {
        let cases = [
            ("v[a][1] += 2", "v[a][1] = add(v[a][1], 2)"),
            (
                "for b in &w { v[c(a)][1] += b; }",
                "for _, b := range w {
                var index uint = C(a)
                v[index][1] = add(v[index][1], b)
                }",
            ),
            (
                "v[c(a)][1] -= a",
                "var index uint = C(a)
                v[index][1] = sub(v[index][1], a)",
            ),
            (
                "v[a][c(a)] *= c(1)",
                "var value uint = C(1)
                _ = v[a]
                var index uint = C(a)
                v[a][index] = mul(v[a][index], value)",
            ),
            (
                "v[0][{ a = 1; a }] += a",
                "var value2 uint = a
                _ = v[0]
                var value uint
                {
                a = 1
                value = a
                }
                v[0][value] = add(v[0][value], value2)",
            ),
            (
                "v[a][1] += v[a][0]",
                "var value uint = v[a][0]
                v[a][1] = add(v[a][1], value)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn c(a: usize) -> usize {{ a }} fn f(mut v: Vec<Vec<usize>>, w: Vec<usize>, mut a: usize) {{ {body} }}"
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
    fn when_calculate_with_string_then_returns_the_place_before_the_text() {
        let cases = [
            ("t += \"a\"", "t += \"a\""),
            ("t += &t.clone()", "t += t"),
            ("t += &(b.to_string() + b)", "t += b + b"),
            ("v[0] += b", "v[0] += b"),
            ("s.t.push_str(b)", "s.T += b"),
            ("s.t.push('b')", "s.T += \"b\""),
            (
                "v[c(a)].push(a as u8 as char)",
                "var index uint = C(a)
                v[index] += string(rune(uint8(a)))",
            ),
            (
                "v[c(a)] += d(b)",
                "var index uint = C(a)
                _ = v[index]
                v[index] += D(b)",
            ),
            (
                "v[a].push_str(if a == 0 { b } else { return })",
                "_ = v[a]
                var value string
                if a == 0 {
                value = b
                } else {
                return
                }
                v[a] += value",
            ),
            (
                "s.e.t += b",
                "var value E = s.E.Get()
                value.T += b
                s.E = NewBox(value)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct E {{ d: Option<&'static S>, t: String }} struct S {{ t: String, e: E }}
                fn c(a: usize) -> usize {{ a }} fn d(b: &str) -> &str {{ b }}
                fn f(mut t: String, mut v: Vec<String>, mut s: S, a: usize, b: &str) {{ {body} }}"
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
    fn when_calculate_with_a_type_parameter_then_returns_the_place_before_the_value() {
        let cases = [
            ("v[1] += a", "(*v)[1] = add((*v)[1], a)"),
            (
                "v[c(1)] += d(a)",
                "var index uint = C(1)
                _ = (*v)[index]
                (*v)[index] = add((*v)[index], D(a))",
            ),
            (
                "*e(v) += d(a)",
                "var value *T = E(v)
                *value = add(*value, D(a))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::ops::AddAssign; fn c(a: usize) -> usize {{ a }} fn d<T>(a: T) -> T {{ a }} fn e<T>(a: &mut Vec<T>) -> &mut T {{ &mut a[0] }}
                fn f<T: AddAssign>(v: &mut Vec<T>, a: T) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F["));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_change_with_place_then_returns_the_statement_of_go() {
        let cases = [
            ("v[0].push(a);", "v[0] = append(v[0], a)"),
            (
                "v[c(a)].push(1);",
                "var index uint = C(a)
                v[index] = append(v[index], 1)",
            ),
            (
                "v[c(a)].push(c(2));",
                "var index uint = C(a)
                _ = v[index]
                v[index] = append(v[index], C(2))",
            ),
            ("v.push(vec![]);", "v = append(v, []uint{})"),
            (
                "v[0].push({ a = 1; a });",
                "_ = v[0]
                var value uint
                {
                a = 1
                value = a
                }
                v[0] = append(v[0], value)",
            ),
            (
                "v[a].push({ a = 1; a });",
                "var value2 uint = a
                _ = v[value2]
                var value uint
                {
                a = 1
                value = a
                }
                v[value2] = append(v[value2], value)",
            ),
            ("m.insert(a, 1);", "m[a] = 1"),
            (
                "m.insert(a, { a = 1; a });",
                "var value2 uint = a
                var value uint
                {
                a = 1
                value = a
                }
                m[value2] = value",
            ),
            (
                "n[c(1)].insert(c(a), c(3));",
                "var index uint = C(1)
                _ = n[index]
                n[index][C(a)] = C(3)",
            ),
            ("m.remove(&a);", "delete(m, a)"),
            ("m.remove(&c(1));", "delete(m, C(1))"),
            ("n[a].remove(&1);", "delete(n[a], 1)"),
            ("v[a].clear();", "v[a] = []uint{}"),
            ("m.clear();", "m = map[uint]uint{}"),
            ("t.clear();", "t = \"\""),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn c(a: usize) -> usize {{ a }} fn f(mut v: Vec<Vec<usize>>, mut m: HashMap<usize, usize>, mut n: Vec<HashMap<usize, usize>>, mut a: usize, mut t: String) {{ {body} }}"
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
    fn when_change_with_letter_made_uppercase_then_returns_it_read_and_stored() {
        let cases = [
            ("c.make_ascii_uppercase();", "c = toASCIIUppercase(c)"),
            ("c.make_ascii_lowercase();", "c = toASCIILowercase(c)"),
            ("r.make_ascii_uppercase();", "*r = toASCIIUppercase(*r)"),
            ("(*r).make_ascii_uppercase();", "*r = toASCIIUppercase(*r)"),
            (
                "v[a].make_ascii_uppercase();",
                "v[a] = toASCIIUppercase(v[a])",
            ),
            (
                "v[d(a)].make_ascii_uppercase();",
                "var index uint = D(a)
                v[index] = toASCIIUppercase(v[index])",
            ),
            (
                "s.e.c.make_ascii_uppercase();",
                "var value E = s.E.Get()
                value.C = toASCIIUppercase(value.C)
                s.E = NewBox(value)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct E {{ d: Option<&'static S>, c: char }} struct S {{ e: E }}
                fn d(a: usize) -> usize {{ a }}
                fn f(mut c: char, r: &mut char, mut v: Vec<u8>, mut s: S, a: usize) {{ {body} }}"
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
    fn when_taken_with_place_then_returns_the_helper_that_changes_it() {
        let cases = [
            (
                "let b = v.pop();",
                "var b Option[[]uint] = popLast(&v)
                _ = b",
            ),
            (
                "let b = v[c(a)].pop();",
                "var b Option[uint] = popLast(&v[C(a)])
                _ = b",
            ),
            (
                "let b = m.insert(a, 1);",
                "var b Option[uint] = insertValue(m, a, 1)
                _ = b",
            ),
            (
                "let b = m.insert(c(a), { a = 1; a });",
                "var value uint = C(a)
                var value2 uint
                {
                a = 1
                value2 = a
                }
                var b Option[uint] = insertValue(m, value, value2)
                _ = b",
            ),
            (
                "let b = m.remove(&a);",
                "var b Option[uint] = removeKey(m, a)
                _ = b",
            ),
            (
                "let b = e.insert(1, E::B(2));",
                "var b Option[E] = insertValue(e, 1, E(EB{Field0: 2}))
                _ = b",
            ),
            ("v.pop();", "popLast(&v)"),
            (
                "match m.remove(&1) { Some(b) => a = b, None => a = 1 }",
                "var option Option[uint] = removeKey(m, 1)
                if option.some {
                var b uint = option.value
                a = b
                } else {
                a = 1
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn c(a: usize) -> usize {{ a }} enum E {{ A, B(u8) }} fn f(mut v: Vec<Vec<usize>>, mut m: HashMap<usize, usize>, mut e: HashMap<u8, E>, mut a: usize) {{ {body} }}"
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
    fn when_changing_with_place_then_returns_the_call_through_a_pointer() {
        let cases = [
            ("s.add(1);", "s.Add(1)"),
            ("s.next(1);", "s.Next(1)"),
            ("let b = s.next(1);", "var b uint = s.Next(1)\n_ = b"),
            ("s.a = s.next(1);", "s.A = s.Next(1)"),
            ("v[a].add(1);", "v[a].Add(1)"),
            (
                "v[a].add(c(1));",
                "_ = v[a]
                v[a].Add(C(1))",
            ),
            (
                "t.s.add(t.e.next());",
                "var value uint = ENext(&t.E)\nt.S.Add(value)",
            ),
            ("e.next();", "ENext(&e)"),
            (
                "s.a = s.a + s.next(s.a);",
                "var value2 uint = s.A
                var value uint = s.Next(s.A)
                s.A = add(value2, value)",
            ),
            (
                "w[s.a] = s.next(1);",
                "var value uint = s.Next(1)
                w[s.A] = value",
            ),
            ("w[a] = s.next(1);", "w[a] = s.Next(1)"),
            (
                "s.l[0] = s.next(1);",
                "var value uint = s.Next(1)
                s.L[0] = value",
            ),
            (
                "w[s.a] = if a == 1 { s.next(1) } else { t.s.next(2) };",
                "if a == 1 {
                var value uint = s.Next(1)
                w[s.A] = value
                } else {
                w[s.A] = t.S.Next(2)
                }",
            ),
            (
                "w[s.a] = match a { 1 => s.next(1), _ => 2 };",
                "switch a {
                case 1:
                var value uint = s.Next(1)
                w[s.A] = value
                default:
                w[s.A] = 2
                }",
            ),
            (
                "w[s.a] = { s.add(1); s.next(1) };",
                "{
                s.Add(1)
                var value uint = s.Next(1)
                w[s.A] = value
                }",
            ),
            (
                "w[s.a] = loop { break s.next(1); };",
                "for {
                var value uint = s.Next(1)
                w[s.A] = value
                break
                }",
            ),
            (
                "o[w.len()] = w.pop();",
                "var option Option[uint] = popLast(&w)
                o[uint(len(w))] = option",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct S {{ a: usize, l: Vec<usize> }} enum E {{ A(usize), B }} struct T {{ s: S, e: E }}
                impl S {{ fn add(&mut self, b: usize) {{ self.a = b; }} fn next(&mut self, b: usize) -> usize {{ b }} }}
                impl E {{ fn next(&mut self) -> usize {{ 1 }} }}
                fn c(a: usize) -> usize {{ a }}
                fn g(a: usize, b: usize, c: usize) {{}}
                fn f(mut s: S, mut e: E, mut t: T, mut v: Vec<S>, mut w: Vec<usize>, mut o: Vec<Option<usize>>, mut a: usize) {{ {body} }}"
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
    fn when_changing_with_reads_beside_it_then_returns_them_on_their_side_of_the_call() {
        let cases = [
            (
                "s.a = c(s.next(1)) + s.a;",
                "var value uint = s.Next(1)
                s.A = add(C(value), s.A)",
            ),
            (
                "g(s.a, s.next(1), s.l[0]);",
                "var value2 uint = s.A
                var value uint = s.Next(1)
                G(value2, value, s.L[0])",
            ),
            (
                "w = vec![s.l[0], s.next(1), s.a];",
                "var value uint = s.L[0]
                var value2 uint = s.Next(1)
                w = []uint{value, value2, s.A}",
            ),
            (
                "s = S { a: s.a, l: vec![s.next(1)] };",
                "var value2 uint = s.A
                var value uint = s.Next(1)
                s = S{A: value2, L: []uint{value}}",
            ),
            (
                "a = w[s.next(1)] + s.l[0];",
                "var value uint = s.Next(1)
                a = add(w[value], s.L[0])",
            ),
            (
                "a = s.l[s.a] - s.next(1);",
                "var value uint = s.L[s.A]
                var value2 uint = s.Next(1)
                a = sub(value, value2)",
            ),
            (
                "if s.a == s.next(1) {}",
                "var value2 uint = s.A
                var value uint = s.Next(1)
                if value2 == value {
                }",
            ),
            (
                "if s.a == 1 && s.next(1) == s.a {}",
                "var value bool
                if s.A == 1 {
                var value2 uint = s.Next(1)
                value = value2 == s.A
                } else {
                value = false
                }
                if value {
                }",
            ),
            (
                "while s.next(1) < s.a {}",
                "for {
                var value uint = s.Next(1)
                if !(value < s.A) {
                break
                }
                }",
            ),
            (
                "match s.next(s.a) { 1 => a = s.a, _ => {} }",
                "var value uint = s.Next(s.A)
                switch value {
                case 1:
                a = s.A
                default:
                }",
            ),
            (
                "for i in s.a..s.next(1) {}",
                "var value2 uint = s.A
                var value uint = s.Next(1)
                for i := value2; i < value; i++ {
                }",
            ),
            (
                "w[s.next(1)] = s.a;",
                "var value2 uint = s.A
                var value uint = s.Next(1)
                w[value] = value2",
            ),
            (
                "s.l[s.a] += s.next(1);",
                "var value uint = s.Next(1)
                s.L[s.A] = add(s.L[s.A], value)",
            ),
            (
                "w.push(s.a - s.next(2));",
                "var value2 uint = s.A
                var value uint = s.Next(2)
                w = append(w, sub(value2, value))",
            ),
            (
                "s.add(s.a + t.s.next(s.a));",
                "var value uint = t.S.Next(s.A)
                s.Add(add(s.A, value))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct S {{ a: usize, l: Vec<usize> }} struct T {{ s: S }}
                impl S {{ fn add(&mut self, b: usize) {{ self.a = b; }} fn next(&mut self, b: usize) -> usize {{ b }} }}
                fn c(a: usize) -> usize {{ a }}
                fn g(a: usize, b: usize, c: usize) {{}}
                fn f(mut s: S, mut t: T, mut w: Vec<usize>, mut a: usize) {{ {body} }}"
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
    fn when_changing_with_own_receiver_then_returns_the_pointer_itself() {
        let cases = [
            (
                "struct S { a: u8 }",
                "self.a = 1",
                "func (self *S) F() {",
                "self.A = 1",
            ),
            (
                "struct S { a: u8 }",
                "self.f()",
                "func (self *S) F() {",
                "self.F()",
            ),
            (
                "struct S { a: u8 }",
                "(*self).f()",
                "func (self *S) F() {",
                "self.F()",
            ),
            (
                "struct S { a: u8 }",
                "g(self)",
                "func (self *S) F() {",
                "G(*self)",
            ),
            (
                "enum S { A }",
                "*self = S::A",
                "func (self *S) F() {",
                "*self = SA",
            ),
            (
                "enum S { A(u8) }",
                "self.f()",
                "func SF(self *S) {",
                "SF(self)",
            ),
            (
                "enum S { A(u8) }",
                "*self = S::A(1)",
                "func SF(self *S) {",
                "*self = SA{Field0: 1}",
            ),
        ];
        for (definition, body, head, expected) in cases {
            let source =
                format!("{definition} impl S {{ fn f(&mut self) {{ {body}; }} }} fn g(s: &S) {{}}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| *line != head).skip(1);
            let lines = lines.take_while(|line| *line != "}").map(str::trim);
            assert_eq!(lines.collect::<Vec<_>>(), [expected], "{source}");
        }
    }

    #[test]
    fn when_opened_with_boxed_fields_then_returns_a_new_box_after_the_change() {
        let cases = [
            (
                "h.t.v.push(1);",
                "var value T = h.T.Get()
                value.V = append(value.V, 1)
                h.T = NewBox(value)",
            ),
            (
                "h.t.v[0] = 1",
                "var value T = h.T.Get()
                value.V[0] = 1
                h.T = NewBox(value)",
            ),
            (
                "h.t.v[0] += a",
                "var value T = h.T.Get()
                value.V[0] = add(h.T.Get().V[0], a)
                h.T = NewBox(value)",
            ),
            (
                "let b = h.t.v.pop();",
                "var value T = h.T.Get()
                var option Option[uint8] = popLast(&value.V)
                h.T = NewBox(value)
                var b Option[uint8] = option
                _ = b",
            ),
            (
                "l[0].t.v[1] = 2",
                "var value T = l[0].T.Get()
                value.V[1] = 2
                l[0].T = NewBox(value)",
            ),
            (
                "l[0].t.v.push({ a = 1; a });",
                "_ = l[0]
                var value uint8
                {
                a = 1
                value = a
                }
                var value2 T = l[0].T.Get()
                value2.V = append(value2.V, value)
                l[0].T = NewBox(value2)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct T {{ h: Option<&'static H>, v: Vec<u8> }} struct H {{ t: T }} fn f(mut h: H, mut l: Vec<H>, mut a: u8) {{ {body} }}"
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
    fn when_operands_with_change_after_an_element_then_returns_the_element_read_before_it() {
        let cases = [
            ("g(v[0], c(1));", "G(elementAt(v, 0), C(1))"),
            ("g(v[0], a);", "G(v[0], a)"),
            (
                "g(v[0], { v[0] = 1; a });",
                "var value uint = v[0]
                var value2 uint
                {
                v[0] = 1
                value2 = a
                }
                G(value, value2)",
            ),
            (
                "g(v.len(), { v.push(1); a });",
                "var value2 uint = uint(len(v))
                var value uint
                {
                v = append(v, 1)
                value = a
                }
                G(value2, value)",
            ),
            (
                "g(m.len(), { m.remove(&1); a });",
                "var value uint = uint(len(m))
                var value2 uint
                {
                delete(m, 1)
                value2 = a
                }
                G(value, value2)",
            ),
            (
                "v[0] == c(1) && a == 1;",
                "_ = elementAt(v, 0) == C(1) && a == 1",
            ),
            ("vec![v[0], c(1)];", "_ = []uint{elementAt(v, 0), C(1)}"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn c(a: usize) -> usize {{ a }} fn g(a: usize, b: usize) -> bool {{ true }} fn f(mut v: Vec<usize>, mut m: HashMap<usize, usize>, mut a: usize) {{ {body} }}"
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
    fn when_lent_with_each_operand_then_returns_the_address_of_it() {
        let cases = [
            ("mut a: u8", "u(&mut a);", "U(&a)"),
            ("mut s: S", "u(&mut s.n);", "U(&s.N)"),
            ("a: &mut u8", "u(a);", "U(a)"),
            ("a: &mut u8", "u(&mut *a);", "U(a)"),
            ("s: &mut S", "u(&mut s.v[1]);", "U(&s.V[1])"),
            ("", "u(&mut 1);", "U(new(uint8(1)))"),
            ("", "k(&mut E::A(1));", "K(new(E(EA{Field0: 1})))"),
            (
                "mut a: u8, mut v: Vec<u8>",
                "u(&mut v[i(&mut a)]);",
                "var value uint = I(&a)
                U(&v[value])",
            ),
            (
                "mut a: u8, mut b: u8, v: &mut Vec<u8>",
                "w(g(&mut a), &mut v[i(&mut b)]);",
                "var value uint8 = G(&a)
                var value2 uint = I(&b)
                W(value, &(*v)[value2])",
            ),
            (
                "mut a: u8, mut b: u8",
                "let mut p = &mut a; p = &mut b; *p = 1;",
                "var p *uint8 = &a
                p = &b
                *p = 1",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "struct S {{ n: u8, v: Vec<u8> }} enum E {{ A(u8) }}
                fn g(a: &mut u8) -> u8 {{ *a }} fn u(a: &mut u8) {{}}
                fn i(a: &mut u8) -> usize {{ 0 }} fn k(a: &mut E) {{}} fn w(a: u8, b: &mut u8) {{}}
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
    fn when_root_with_mutable_reference_then_returns_what_it_points_to() {
        let cases = [
            (
                "s: &mut S",
                "s.n = 1; s.n += s.v[0]; s.v.push(2); s.t.push('a'); s.v.pop();",
                "s.N = 1
                s.N = add(s.N, s.V[0])
                s.V = append(s.V, 2)
                s.T += \"a\"
                popLast(&s.V)",
            ),
            (
                "v: &mut Vec<u8>",
                "v[0] = 1; v.push(v[0]); v.pop();",
                "(*v)[0] = 1
                *v = append(*v, (*v)[0])
                popLast(v)",
            ),
            (
                "a: &mut u8, b: &mut u8",
                "*a = *b; *a += *b;",
                "*a = *b
                *a = add(*a, *b)",
            ),
            (
                "a: &mut u8, b: &mut u8",
                "if a == b { *a = 1; }",
                "if *a == *b {
                *a = 1
                }",
            ),
            ("a: &mut E", "*a = E::A(2);", "*a = EA{Field0: 2}"),
            (
                "a: &mut String",
                "let b = a.clone(); *a = b;",
                "var b string = *a
                *a = b",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "struct S {{ n: u8, t: String, v: Vec<u8> }} enum E {{ A(u8) }}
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
    fn when_root_with_returned_reference_then_returns_it_stored_in_the_order_of_rust() {
        let cases = [
            (
                "s: &mut S",
                "*s.x() = r();",
                "{
                    var value uint8 = R()
                    var value2 *uint8 = s.X()
                    *value2 = value
                }",
            ),
            (
                "s: &mut S",
                "*s.x() += 1;",
                "{
                    var value uint8 = 1
                    var value2 *uint8 = s.X()
                    *value2 = add(*value2, value)
                }",
            ),
            (
                "s: &mut S",
                "*q(s) += d();",
                "{
                    var value *string = Q(s)
                    *value += D()
                }",
            ),
            (
                "s: &mut S",
                "s.z()[0] = 1;",
                "{
                    var value uint8 = 1
                    var value2 *[]uint8 = s.Z()
                    (*value2)[0] = value
                }",
            ),
            (
                "s: &mut S",
                "s.y().n += 1;",
                "{
                    var value uint8 = 1
                    var value2 *S = s.Y()
                    value2.N = add(value2.N, value)
                }",
            ),
            (
                "s: &mut S",
                "s.y().z().push(2);",
                "{
                    var value *[]uint8
                    {
                        var value2 *S = s.Y()
                        value = value2.Z()
                    }
                    *value = append(*value, 2)
                }",
            ),
            (
                "s: &mut S",
                "S::x(s.y());",
                "{
                    var value *S = s.Y()
                    value.X()
                }",
            ),
            (
                "s: &mut S",
                "let a = *S::x(s);",
                "var value *uint8 = s.X()
                var a uint8 = *value
                _ = a",
            ),
            (
                "s: &mut S",
                "p(s.x());",
                "var value *uint8 = s.X()
                P(*value)",
            ),
            ("mut v: Vec<u8>", "(&mut v).push(1);", "v = append(v, 1)"),
            (
                "v: &mut Vec<u8>",
                "w(&mut v[0], r());",
                "var value *uint8 = &(*v)[0]
                W(value, R())",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "struct S {{ n: u8, t: String, v: Vec<u8> }} fn r() -> u8 {{ 1 }} fn d() -> &'static str {{ \"\" }}
                impl S {{ fn x(&mut self) -> &mut u8 {{ &mut self.n }} fn y(&mut self) -> &mut S {{ self }} fn z(&mut self) -> &mut Vec<u8> {{ &mut self.v }} }}
                fn w(a: &mut u8, b: u8) {{}} fn p(a: &u8) {{}} fn q(s: &mut S) -> &mut String {{ &mut s.t }}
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
    fn when_value_with_a_new_reference_read_at_once_then_returns_the_value() {
        let cases = [
            (
                "",
                "let a = t(g(1), &mut k(2));",
                "var a uint = T(G(1), K(2))
                _ = a",
            ),
            (
                "",
                "let a = k(1) == *&mut k(2);",
                "var a bool = K(1) == K(2)
                _ = a",
            ),
            (
                "",
                "let a = k(1) + &mut k(2) + { &mut k(3) };",
                "var a string = K(1) + K(2) + K(3)
                _ = a",
            ),
            (
                "",
                "let a = g(1) < *&mut 2;",
                "var a bool = G(1) < 2
                _ = a",
            ),
            (
                "a: bool",
                "let b = a && *&mut g(1) == 2;",
                "var b bool = a && G(1) == 2
                _ = b",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "fn g(a: u8) -> usize {{ a as usize }} fn k(a: u8) -> String {{ a.to_string() }}
                fn t(a: usize, b: &str) -> usize {{ a + b.len() }}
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
    fn when_operands_with_a_place_that_needs_statements_then_returns_what_is_before_it_first() {
        let cases = [
            (
                "mut v: Vec<u8>",
                "u(g(1), &mut v[g(2)]);",
                "U(G(1), &v[G(2)])",
            ),
            (
                "mut v: Vec<Vec<u8>>, i: usize",
                "u(g(1), &mut v[i][i]);",
                "U(G(1), &v[i][i])",
            ),
            (
                "mut v: Vec<Vec<u8>>, i: usize",
                "u(g(1), &mut v[i][g(2)]);",
                "var value uint = G(1)
                _ = v[i]
                U(value, &v[i][G(2)])",
            ),
            (
                "mut v: Vec<Vec<u8>>, i: usize",
                "u(g(1), &mut v[g(2)][i]);",
                "U(G(1), &v[G(2)][i])",
            ),
            (
                "mut v: Vec<Vec<u8>>",
                "u(g(1), &mut v[g(2)][g(3)]);",
                "var value uint = G(1)
                var index uint = G(2)
                _ = v[index]
                U(value, &v[index][G(3)])",
            ),
            (
                "mut v: Vec<u8>, i: usize",
                "w(g(1), &mut v[i..g(2)]);",
                "W(G(1), sliceOf(v, i, G(2)))",
            ),
            (
                "mut v: Vec<u8>",
                "w(g(1), &mut v[g(2)..g(3)]);",
                "var value uint = G(1)
                var index uint = G(2)
                W(value, sliceOf(v, index, G(3)))",
            ),
            (
                "mut s: Box<S>",
                "w(g(1), &mut s.v[g(2)..]);",
                "W(G(1), s.V[G(2):])",
            ),
            (
                "mut b: B",
                "u(g(1), &mut *b.c.n);",
                "var value uint = G(1)
                var value2 C = b.C.Get()
                U(value, value2.N)",
            ),
            (
                "mut v: Vec<u8>, i: usize",
                "u(g(1), &mut v[i..][g(2)]);",
                "var value uint = G(1)
                _ = v[i:]
                U(value, &v[i:][G(2)])",
            ),
            (
                "mut m: HashMap<String, u8>",
                "let a = r(g(1), *m.get_mut(&k(2)).unwrap());",
                "var a uint = R(G(1), unwrapOption(getValue(m, K(2))))
                _ = a",
            ),
            (
                "mut m: HashMap<String, u8>",
                "let a = r(g(1), *m.get_mut(&k(2)).expect(&k(3)));",
                "var value uint = G(1)
                var key string = K(2)
                var a uint = R(value, expectOption(getValue(m, key), K(3)))
                _ = a",
            ),
            (
                "mut v: Vec<HashMap<String, u8>>, i: usize",
                "let a = r(g(1), *v[i].get_mut(&k(2)).unwrap());",
                "var value uint = G(1)
                _ = v[i]
                var a uint = R(value, unwrapOption(getValue(v[i], K(2))))
                _ = a",
            ),
            (
                "mut v: Vec<HashMap<String, u8>>, i: usize, b: bool",
                "let a = b && *v[i].get_mut(&k(2)).unwrap() == 1;",
                "var a bool
                if b {
                _ = v[i]
                a = unwrapOption(getValue(v[i], K(2))) == 1
                } else {
                a = false
                }
                _ = a",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ v: Vec<u8> }} struct C {{ b: Option<&'static B>, n: Box<u8> }} struct B {{ c: C }}
                fn g(a: u8) -> usize {{ a as usize }} fn k(a: u8) -> String {{ a.to_string() }}
                fn r(a: usize, b: u8) -> usize {{ a + b as usize }}
                fn u(a: usize, b: &mut u8) {{ *b = a as u8; }} fn w(a: usize, b: &mut [u8]) {{ b[a] = 1; }}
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
    fn when_lent_with_boxed_field_then_returns_the_new_box_after_the_call() {
        let source = "struct M { l: Option<&'static L>, m: u8 } struct L { n: M }
            fn u(a: &mut u8) {} fn f(a: &mut L) {}";
        let mut program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let of_m = Type::Defined(TypeId(0), Vec::new());
        let steps = [
            ("n", Storage::Boxed, of_m),
            ("m", Storage::Direct, Type::Integer(Integer::U8)),
        ];
        let steps = steps.map(|(name, storage, ty)| {
            let name = ExportedName::from(name);
            Step::Field(StoredField { name, storage }, ty)
        });
        let place = Place {
            root: Root::Behind(LocalId(0)),
            steps: steps.into(),
        };
        let argument = Expr {
            ty: Type::MutableReference(Rc::new(Type::Integer(Integer::U8))),
            kind: Kind::MutableBorrow(Lent::Place(place)),
        };
        let called = Invoked::Plain(program.functions[0].name.clone());
        program.functions[1].body.statements = vec![Statement::Call(Call {
            callee: Callee::Function(called),
            arguments: vec![argument],
        })];
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
        let lines = lines.skip(1).take_while(|line| *line != "}");
        let found: Vec<&str> = lines.map(str::trim).collect();
        let expected = [
            "var value M = a.N.Get()",
            "U(&value.M)",
            "a.N = NewBox(value)",
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn when_change_with_box_then_returns_it_where_the_pointer_points_to() {
        let cases = [
            (
                "mut a: Box<S>, b: &mut Box<S>",
                "a.j(); b.j(); u(&mut a); u(b); u(&mut *b); u(a.as_mut()); v(&mut a); v(b);",
                "a.J()
                (*b).J()
                U(a)
                U(*b)
                U(*b)
                U(a)
                V(&a)
                V(b)",
            ),
            (
                "mut a: Box<S>, b: &mut Box<S>",
                "a.n = 1; b.n = 2; *a.b = 3; *b.b += 4; b.b = Box::new(5); w(&mut b.b); w(&mut b.c.0); *b.c.0 = 6;",
                "a.N = 1
                (*b).N = 2
                *a.B = 3
                *(*b).B = add(*(*b).B, 4)
                (*b).B = new(uint8(5))
                W((*b).B)
                W((*b).C.Field0)
                *(*b).C.Field0 = 6",
            ),
            (
                "mut a: Box<S>, b: &mut Box<S>, c: S, d: S",
                "*b = a; a = Box::new(c); **b = d;",
                "*b = a
                a = new(c)
                **b = d",
            ),
            (
                "a: &mut S, b: &mut Box<S>",
                "x(a.i(), &mut *b); l(b).j(); l(b).b = Box::new(1);",
                "X(a.I(), *b)
                {
                var value **S = L(b)
                (*value).J()
                }
                {
                var value *uint8 = new(uint8(1))
                var value2 **S = L(b)
                (*value2).B = value
                }",
            ),
            (
                "mut a: Vec<Box<u8>>, mut b: Box<Vec<u8>>",
                "*a[0] = 1; b[0] = 2; b.push(b[1]); *a[1] += b[0]; b.clear();",
                "*a[0] = 1
                (*b)[0] = 2
                *b = append(*b, (*b)[1])
                var value uint8 = (*b)[0]
                *a[1] = add(*a[1], value)
                *b = []uint8{}",
            ),
            (
                "mut a: Box<u8>, mut b: Box<u8>",
                "*b = w(&mut a); *b = w(&mut b) + *b; let c = *b + w(&mut b);",
                "*b = W(a)
                var value uint8 = W(b)
                *b = add(value, *b)
                var value3 uint8 = *b
                var value2 uint8 = W(b)
                var c uint8 = add(value3, value2)
                _ = c",
            ),
            (
                "mut a: Box<u8>, mut b: Box<u8>",
                "let mut c = || { a = Box::new(2); 1 }; *b = c();",
                "var c func() uint8 = func() uint8 {
                a = new(uint8(2))
                return 1
                }
                *b = c()",
            ),
            (
                "mut a: Box<u8>",
                "let mut c = || { a = Box::new(2); 1 }; c(); *a = w(&mut 1);",
                "var c func() int32 = func() int32 {
                a = new(uint8(2))
                return 1
                }
                _ = c()
                var value uint8 = W(new(uint8(1)))
                *a = value",
            ),
            (
                "mut a: Box<S>",
                "let b = &mut a.b; **b = 1; let c = &mut *a; c.n = 2; let d = &mut c.c; *d.0 = 3;",
                "var b **uint8 = &a.B
                **b = 1
                var c *S = a
                c.N = 2
                var d *Tuple2[*uint8, uint8] = &c.C
                *d.Field0 = 3",
            ),
            (
                "mut a: Box<u8>",
                "let mut b = move || { *a += 1; *a }; b();",
                "var a2 *uint8 = a
                var b func() uint8 = func() uint8 {
                *a2 = add(*a2, 1)
                return *a2
                }
                _ = b()",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "struct S {{ n: u8, b: Box<u8>, c: (Box<u8>, u8) }} impl S {{ fn i(&self) -> u8 {{ 1 }} fn j(&mut self) {{}} }}
                fn u(a: &mut S) {{}} fn v(a: &mut Box<S>) {{}} fn w(a: &mut u8) -> u8 {{ *a }}
                fn x(a: u8, b: &mut S) {{}} fn l(a: &mut Box<S>) -> &mut Box<S> {{ a }}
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
    fn when_reached_with_entry_and_a_return_after_it_then_returns_the_entry_made_before_the_return()
    {
        let cases = [
            (
                "*m.entry(a).or_insert(0) += o(1)?",
                "var option Option[uint8] = O(1)
                if !option.some {
                return None[uint8]()
                }
                m[a] = add(m[a], option.value)
                return None[uint8]()",
            ),
            (
                "*m.entry(a).or_insert(0) += &o(1)?",
                "orInsert(m, a, 0)
                var option Option[uint8] = O(1)
                if !option.some {
                return None[uint8]()
                }
                m[a] = add(m[a], option.value)
                return None[uint8]()",
            ),
            (
                "*m.entry(a).or_insert(0) = o(1)?",
                "var option Option[uint8] = O(1)
                if !option.some {
                return None[uint8]()
                }
                m[a] = option.value
                return None[uint8]()",
            ),
            (
                "v.entry(a).or_default().push(o(1)?)",
                "orInsert(v, a, []uint8{})
                var option Option[uint8] = O(1)
                if !option.some {
                return None[uint8]()
                }
                v[a] = append(v[a], option.value)
                return None[uint8]()",
            ),
            (
                "*m.get_mut(&a).unwrap() += &o(1)?",
                "unwrapOption(getValue(m, a))
                var option Option[uint8] = O(1)
                if !option.some {
                return None[uint8]()
                }
                m[a] = add(m[a], option.value)
                return None[uint8]()",
            ),
            (
                "*t.entry(a).or_default() += p(1)?",
                "orInsert(t, a, \"\")
                var option Option[string] = P(1)
                if !option.some {
                return None[uint8]()
                }
                t[a] += option.value
                return None[uint8]()",
            ),
            (
                "s.entry(a).or_default().n += &o(1)?",
                "var value S = orInsert(s, a, S{N: 0})
                var option Option[uint8] = O(1)
                if !option.some {
                return None[uint8]()
                }
                value.N = add(value.N, option.value)
                s[a] = value
                return None[uint8]()",
            ),
            (
                "*m.entry(o(1)?).or_insert(o(2)?) += 1",
                "var option Option[uint8] = O(1)
                if !option.some {
                return None[uint8]()
                }
                var option2 Option[uint8] = O(2)
                if !option2.some {
                return None[uint8]()
                }
                m[option.value] = add(orInsert(m, option.value, option2.value), 1)
                return None[uint8]()",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Default)] struct S {{ n: u8 }} fn o(a: u8) -> Option<u8> {{ Some(a) }} fn p(a: u8) -> Option<&'static str> {{ Some(\"a\") }}
                fn f(mut m: HashMap<u8, u8>, mut s: HashMap<u8, S>, mut v: HashMap<u8, Vec<u8>>, mut t: HashMap<u8, String>, a: u8) -> Option<u8> {{ {body}; None }}"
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
    fn when_calculate_with_entry_then_returns_the_value_read_and_stored() {
        let cases = [
            ("*m.entry(a).or_insert(0) += 1", "m[a] = add(m[a], 1)"),
            ("*m.entry(a).or_default() -= a", "m[a] = sub(m[a], a)"),
            ("*m.entry(a).or_insert(5) += 1", "m[a] = add(orInsert(m, a, 5), 1)"),
            ("*m.entry(a).or_insert_with(|| 5) += 1", "m[a] = add(orInsert(m, a, 5), 1)"),
            ("*m.entry(a).or_insert_with(|| c(1)) += 1", "m[a] = add(orInsertWith(m, a, func() uint8 { return C(1) }), 1)"),
            ("*m.get_mut(&a).unwrap() += 1", "m[a] = add(unwrapOption(getValue(m, a)), 1)"),
            ("*m.get_mut(&a).expect(\"a\") += 1", "m[a] = add(expectOption(getValue(m, a), \"a\"), 1)"),
            ("*m.entry(c(1)).or_insert(0) += 1", "var key uint8 = C(1)
                m[key] = add(m[key], 1)"),
            ("*m.entry(c(1)).or_insert(c(2)) += c(3)", "var value uint8 = C(3)
                var key uint8 = C(1)
                m[key] = add(orInsert(m, key, C(2)), value)"),
            ("*p.entry(K { x: a }).or_insert(0) += 1", "var key K = K{X: a}
                p[key] = add(p[key], 1)"),
            ("*w[i(0)].entry(c(1)).or_insert(0) += c(3)", "var value uint8 = C(3)
                var index uint = I(0)
                _ = w[index]
                var key uint8 = C(1)
                w[index][key] = add(w[index][key], value)"),
            ("*m.entry({ a = 1; a }).or_insert(a) += a", "var value2 uint8 = a
                var value uint8
                {
                a = 1
                value = a
                }
                m[value] = add(orInsert(m, value, a), value2)"),
            ("*m.entry(a).or_insert(0) += x", "m[a] = add(m[a], x)"),
            ("*t.entry(\"a\".to_string()).or_default() += \"b\"", "t[\"a\"] += \"b\""),
            ("*t.entry(\"a\".to_string()).or_insert(\"c\".to_string()) += \"b\"", "orInsert(t, \"a\", \"c\")
                t[\"a\"] += \"b\""),
            ("t.get_mut(\"a\").unwrap().push('b')", "unwrapOption(getValue(t, \"a\"))
                t[\"a\"] += \"b\""),
            ("*n.entry(a).or_default().entry(1).or_insert(0) += 1", "var value map[uint8]uint8 = orInsert(n, a, map[uint8]uint8{})
                value[1] = add(value[1], 1)"),
            ("s.entry(a).or_default().n += c(1)", "var value2 uint8 = C(1)
                var value S = orInsert(s, a, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}, L: None[*S](), B: new(uint8(0))})
                value.N = add(value.N, value2)
                s[a] = value"),
            ("s.entry(a).or_insert_with(|| S { n: c(1), ..Default::default() }).n += 1", "var value S = orInsertWith(s, a, func() S {
                var value uint8 = C(1)
                var value2 S = S{N: 0, V: []uint8{}, M: map[uint8]uint8{}, L: None[*S](), B: new(uint8(0))}
                return S{N: value, V: value2.V, M: value2.M, L: value2.L, B: value2.B}
                })
                value.N = add(value.N, 1)
                s[a] = value"),
            ("*s.get_mut(&a).unwrap().b += 1", "var value S = unwrapOption(getValue(s, a))
                *value.B = add(*value.B, 1)"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Default)] struct S {{ n: u8, v: Vec<u8>, m: HashMap<u8, u8>, l: Option<Box<S>>, b: Box<u8> }}
                impl S {{ fn up(&mut self, n: u8) -> u8 {{ self.n += n; self.n }} }} struct H {{ n: u8 }} impl Default for H {{ fn default() -> Self {{ H {{ n: 1 }} }} }}
                #[derive(PartialEq, Eq, Hash)] struct K {{ x: u8 }} fn c(a: u8) -> u8 {{ a }} fn i(a: usize) -> usize {{ a }}
                fn f(mut m: HashMap<u8, u8>, mut s: HashMap<u8, S>, mut v: HashMap<u8, Vec<u8>>, mut t: HashMap<String, String>, mut n: HashMap<u8, HashMap<u8, u8>>, mut h: HashMap<u8, H>, mut w: Vec<HashMap<u8, u8>>, mut p: HashMap<K, u8>, mut a: u8, x: &u8) {{ {body}; }}"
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
    fn when_assign_with_entry_then_returns_the_entry_made_before_it_only_if_it_has_an_effect() {
        let cases = [
            ("*m.entry(a).or_insert(1) = 2", "m[a] = 2"),
            ("*m.entry(1).or_insert(a) = 2", "_ = a
                m[1] = 2"),
            ("*m.entry(a).or_insert(c(1)) = c(2)", "var value uint8 = C(2)
                orInsert(m, a, C(1))
                m[a] = value"),
            ("*m.entry(a).or_insert_with(|| 3) = 2", "m[a] = 2"),
            ("*m.entry(a).or_insert_with(|| c(3)) = 2", "orInsertWith(m, a, func() uint8 { return C(3) })
                m[a] = 2"),
            ("*h.entry(a).or_default() = H { n: 2 }", "orInsertWith(h, a, HDefault)
                h[a] = H{N: 2}"),
            ("*m.get_mut(&a).unwrap() = 2", "unwrapOption(getValue(m, a))
                m[a] = 2"),
            ("*m.entry(c(1)).or_default() = c(2)", "var value uint8 = C(2)
                m[C(1)] = value"),
            ("*v.entry(a).or_insert(Vec::with_capacity(5)) = vec![1]", "orInsert(v, a, make([]uint8, 0, 5))
                v[a] = []uint8{1}"),
            ("s.entry(a).or_default().n = m.len() as u8", "var value2 uint8 = uint8(uint(len(m)))
                var value S = orInsert(s, a, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}, L: None[*S](), B: new(uint8(0))})
                value.N = value2
                s[a] = value"),
            ("v.entry(a).or_default()[i(0)] = c(1)", "var value2 uint8 = C(1)
                var value []uint8 = orInsert(v, a, []uint8{})
                value[I(0)] = value2"),
            ("s.entry(a).or_default().l = None", "var value S = orInsert(s, a, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}, L: None[*S](), B: new(uint8(0))})
                value.L = None[*S]()
                s[a] = value"),
            ("*s.entry(a).or_default().m.entry(1).or_insert(3) = a", "var value S = orInsert(s, a, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}, L: None[*S](), B: new(uint8(0))})
                value.M[1] = a"),
            ("v.entry(a).or_default().clear()", "v[a] = []uint8{}"),
            ("v.get_mut(&a).unwrap().clear()", "unwrapOption(getValue(v, a))
                v[a] = []uint8{}"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Default)] struct S {{ n: u8, v: Vec<u8>, m: HashMap<u8, u8>, l: Option<Box<S>>, b: Box<u8> }}
                impl S {{ fn up(&mut self, n: u8) -> u8 {{ self.n += n; self.n }} }} struct H {{ n: u8 }} impl Default for H {{ fn default() -> Self {{ H {{ n: 1 }} }} }}
                #[derive(PartialEq, Eq, Hash)] struct K {{ x: u8 }} fn c(a: u8) -> u8 {{ a }} fn i(a: usize) -> usize {{ a }}
                fn f(mut m: HashMap<u8, u8>, mut s: HashMap<u8, S>, mut v: HashMap<u8, Vec<u8>>, mut t: HashMap<String, String>, mut n: HashMap<u8, HashMap<u8, u8>>, mut h: HashMap<u8, H>, mut w: Vec<HashMap<u8, u8>>, mut p: HashMap<K, u8>, mut a: u8, x: &u8) {{ {body}; }}"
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
    fn when_change_with_entry_then_returns_the_value_stored_only_if_go_copies_it() {
        let cases = [
            ("v.entry(a).or_default().push(1)", "v[a] = append(v[a], 1)"),
            ("v.entry(a).or_insert(vec![1]).push(c(1))", "v[a] = append(orInsert(v, a, []uint8{1}), C(1))"),
            ("v.get_mut(&a).unwrap().extend(vec![1])", "v[a] = append(unwrapOption(getValue(v, a)), []uint8{1}...)"),
            ("v.entry(a).or_default().extend_from_slice(&vec![1])", "v[a] = append(v[a], []uint8{1}...)"),
            ("v.entry(a).or_default().insert(0, 1)", "var value []uint8 = orInsert(v, a, []uint8{})
                insertElement(&value, 0, 1)
                v[a] = value"),
            ("v.entry(a).or_default().truncate(1)", "var value []uint8 = orInsert(v, a, []uint8{})
                truncateSlice(&value, 1)
                v[a] = value"),
            ("v.entry(a).or_default().retain(|b| *b > 1)", "var value []uint8 = orInsert(v, a, []uint8{})
                retainElements(&value, func(b uint8) bool { return b > 1 })
                v[a] = value"),
            ("v.entry(a).or_default().reverse()", "var value []uint8 = orInsert(v, a, []uint8{})
                slices.Reverse(value)"),
            ("v.entry(a).or_default().swap(0, 1)", "var value []uint8 = orInsert(v, a, []uint8{})
                swapElements(value, 0, 1)"),
            ("v.entry(a).or_default()[1..].reverse()", "var value []uint8 = orInsert(v, a, []uint8{})
                slices.Reverse(value[1:])"),
            ("m.entry(a).or_insert(0).make_ascii_uppercase()", "m[a] = toASCIIUppercase(m[a])"),
            ("t.entry(\"a\".to_string()).or_default().insert(0, 'b')", "var value string = orInsert(t, \"a\", \"\")
                insertText(&value, 0, \"b\")
                t[\"a\"] = value"),
            ("n.entry(a).or_default().insert(1, 2)", "var value map[uint8]uint8 = orInsert(n, a, map[uint8]uint8{})
                value[1] = 2"),
            ("n.entry(a).or_default().remove(&1)", "var value map[uint8]uint8 = orInsert(n, a, map[uint8]uint8{})
                delete(value, 1)"),
            ("s.entry(a).or_default().m.insert(1, 2)", "var value S = orInsert(s, a, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}, L: None[*S](), B: new(uint8(0))})
                value.M[1] = 2"),
            ("s.entry(a).or_default().v.push(1)", "var value S = orInsert(s, a, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}, L: None[*S](), B: new(uint8(0))})
                value.V = append(value.V, 1)
                s[a] = value"),
            ("s.entry(a).or_default().v.reverse()", "var value S = orInsert(s, a, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}, L: None[*S](), B: new(uint8(0))})
                slices.Reverse(value.V)"),
            ("s.get_mut(&a).unwrap().up(1)", "var value S = unwrapOption(getValue(s, a))
                var value2 uint8 = value.Up(1)
                s[a] = value
                _ = value2"),
            ("h.entry(a).or_default().n += 1", "var value H = orInsertWith(h, a, HDefault)
                value.N = add(value.N, 1)
                h[a] = value"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Default)] struct S {{ n: u8, v: Vec<u8>, m: HashMap<u8, u8>, l: Option<Box<S>>, b: Box<u8> }}
                impl S {{ fn up(&mut self, n: u8) -> u8 {{ self.n += n; self.n }} }} struct H {{ n: u8 }} impl Default for H {{ fn default() -> Self {{ H {{ n: 1 }} }} }}
                #[derive(PartialEq, Eq, Hash)] struct K {{ x: u8 }} fn c(a: u8) -> u8 {{ a }} fn i(a: usize) -> usize {{ a }}
                fn f(mut m: HashMap<u8, u8>, mut s: HashMap<u8, S>, mut v: HashMap<u8, Vec<u8>>, mut t: HashMap<String, String>, mut n: HashMap<u8, HashMap<u8, u8>>, mut h: HashMap<u8, H>, mut w: Vec<HashMap<u8, u8>>, mut p: HashMap<K, u8>, mut a: u8, x: &u8) {{ {body}; }}"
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
    fn when_value_of_map_with_each_use_then_returns_it_read_in_its_place() {
        let cases = [
            (
                "let b = *m.entry(a).or_insert(0)",
                "var b uint8 = orInsert(m, a, 0)
                _ = b",
            ),
            ("m.entry(a).or_insert(1)", "orInsert(m, a, 1)"),
            (
                "m.entry(a).or_insert_with(|| c(2))",
                "orInsertWith(m, a, func() uint8 { return C(2) })",
            ),
            ("h.entry(a).or_default()", "orInsertWith(h, a, HDefault)"),
            (
                "let b = *m.get_mut(&a).unwrap()",
                "var b uint8 = unwrapOption(getValue(m, a))
                _ = b",
            ),
            ("m.get_mut(&a).unwrap()", "unwrapOption(getValue(m, a))"),
            (
                "let b = c(*m.get_mut(&a).unwrap()) + *m.entry(a).or_insert(1)",
                "var value uint8 = C(unwrapOption(getValue(m, a)))
                var value2 uint8 = orInsert(m, a, 1)
                var b uint8 = add(value, value2)
                _ = b",
            ),
            (
                "let b = *n.get_mut(&a).unwrap().get_mut(&1).unwrap()",
                "var value map[uint8]uint8 = unwrapOption(getValue(n, a))
                var b uint8 = unwrapOption(getValue(value, 1))
                _ = b",
            ),
            (
                "let b = v.entry(a).or_default().pop()",
                "var value []uint8 = orInsert(v, a, []uint8{})
                var option Option[uint8] = popLast(&value)
                v[a] = value
                var b Option[uint8] = option
                _ = b",
            ),
            (
                "let b = v.entry(a).or_default().len()",
                "var value []uint8 = orInsert(v, a, []uint8{})
                var b uint = uint(len(value))
                _ = b",
            ),
            (
                "let b = n.entry(a).or_default().insert(1, 2)",
                "var value map[uint8]uint8 = orInsert(n, a, map[uint8]uint8{})
                var b Option[uint8] = insertValue(value, 1, 2)
                _ = b",
            ),
            (
                "let b = s.get_mut(&a).unwrap().up(1)",
                "var value S = unwrapOption(getValue(s, a))
                var value2 uint8 = value.Up(1)
                s[a] = value
                var b uint8 = value2
                _ = b",
            ),
            (
                "let b: &u8 = m.entry(a).or_insert(1)",
                "var value uint8 = orInsert(m, a, 1)
                var b uint8 = value
                _ = b",
            ),
            (
                "let b = a == 1 && *m.entry(a).or_insert(1) == 1",
                "var b bool
                if a == 1 {
                var value uint8 = orInsert(m, a, 1)
                b = value == 1
                } else {
                b = false
                }
                _ = b",
            ),
            (
                "let b = *w[0].entry(c(1)).or_insert(c(2))",
                "_ = w[0]
                var key uint8 = C(1)
                var b uint8 = orInsert(w[0], key, C(2))
                _ = b",
            ),
            (
                "match *m.entry(a).or_insert(1) { 1 => {} _ => {} }",
                "var value uint8 = orInsert(m, a, 1)
                switch value {
                case 1:
                default:
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Default)] struct S {{ n: u8, v: Vec<u8>, m: HashMap<u8, u8>, l: Option<Box<S>>, b: Box<u8> }}
                impl S {{ fn up(&mut self, n: u8) -> u8 {{ self.n += n; self.n }} }} struct H {{ n: u8 }} impl Default for H {{ fn default() -> Self {{ H {{ n: 1 }} }} }}
                #[derive(PartialEq, Eq, Hash)] struct K {{ x: u8 }} fn c(a: u8) -> u8 {{ a }} fn i(a: usize) -> usize {{ a }}
                fn f(mut m: HashMap<u8, u8>, mut s: HashMap<u8, S>, mut v: HashMap<u8, Vec<u8>>, mut t: HashMap<String, String>, mut n: HashMap<u8, HashMap<u8, u8>>, mut h: HashMap<u8, H>, mut w: Vec<HashMap<u8, u8>>, mut p: HashMap<K, u8>, mut a: u8, x: &u8) {{ {body}; }}"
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
    fn when_origin_with_each_default_then_returns_it_left_out_only_if_go_reads_the_same() {
        let cases = [
            (
                "*b.entry(1).or_insert(false) |= true",
                "b[1] = b[1] || true",
            ),
            (
                "*b.entry(1).or_insert(true) &= true",
                "b[1] = orInsert(b, 1, true) && true",
            ),
            ("*d.entry(1).or_insert(0.0) += 1.5", "d[1] = d[1] + 1.5"),
            (
                "*d.entry(1).or_insert(-0.0) += 1.5",
                "d[1] = orInsert(d, 1, -itself[float64](0.0)) + 1.5",
            ),
            (
                "*d.entry(1).or_insert(0.5) += 1.5",
                "d[1] = orInsert(d, 1, 0.5) + 1.5",
            ),
            (
                "*t.entry(1).or_insert(String::new()) += \"a\"",
                "t[1] += \"a\"",
            ),
            (
                "h.entry(1).or_insert('\\0').make_ascii_lowercase()",
                "h[1] = toASCIILowercase(orInsert(h, 1, '\\u0000'))",
            ),
            (
                "v.entry(1).or_insert(vec![]).push(1)",
                "v[1] = append(v[1], 1)",
            ),
            (
                "v.entry(1).or_insert(vec![a]).push(1)",
                "v[1] = append(orInsert(v, 1, []uint8{a}), 1)",
            ),
            (
                "v.entry(1).or_insert_with(Vec::new).push(1)",
                "v[1] = append(v[1], 1)",
            ),
            (
                "*m.entry(1).or_insert_with(|| { c(1); 2 }) += 1",
                "m[1] = add(orInsertWith(m, 1, func() uint8 {
                C(1)
                return 2
                }), 1)",
            ),
            (
                "let g = || 2; *m.entry(1).or_insert_with(g) += 1",
                "var g func() uint8 = func() uint8 { return 2 }
                m[1] = add(orInsertWith(m, 1, g), 1)",
            ),
            (
                "*m.entry(1).or_insert_with(|| w[a as usize]) += 1",
                "m[1] = add(orInsertWith(m, 1, func() uint8 { return w[uint(a)] }), 1)",
            ),
            (
                "*m.entry(1).or_insert_with(|| g(&a)) += 1",
                "m[1] = add(orInsertWith(m, 1, func() uint8 { return G(a, itself[uint8]) }), 1)",
            ),
            (
                "*m.entry(1).or_insert(a / 2) += 1",
                "m[1] = add(orInsert(m, 1, a/2), 1)",
            ),
            (
                "*m.entry(w[0]).or_insert(0) += 1",
                "var key uint8 = w[0]
                m[key] = add(m[key], 1)",
            ),
            (
                "*m.entry(a + 1).or_insert(0) += 1",
                "var key uint8 = add(a, 1)
                m[key] = add(m[key], 1)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn c(a: u8) -> u8 {{ a }} fn g<T: Clone>(a: &T) -> T {{ a.clone() }}
                fn f(mut m: HashMap<u8, u8>, mut b: HashMap<u8, bool>, mut d: HashMap<u8, f64>, mut t: HashMap<u8, String>, mut h: HashMap<u8, char>, mut v: HashMap<u8, Vec<u8>>, w: Vec<u8>, a: u8) {{ {body}; }}"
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
    fn when_reached_with_calls_around_the_entry_then_returns_each_of_them_once() {
        let cases = [
            (
                "*m.get_mut(&c(1)).unwrap() = 3",
                "var key uint8 = C(1)
                unwrapOption(getValue(m, key))
                m[key] = 3",
            ),
            (
                "let x = *m.entry(c(1)).or_insert(0)",
                "var x uint8 = orInsert(m, C(1), 0)
                _ = x",
            ),
            (
                "*m.entry(c(1)).or_insert(0) += 3",
                "var key uint8 = C(1)
                m[key] = add(m[key], 3)",
            ),
            (
                "*a[i].entry(1).or_insert(c(2)) += 1",
                "_ = a[i]
                a[i][1] = add(orInsert(a[i], 1, C(2)), 1)",
            ),
            (
                "let x = *a[i].entry(1).or_insert(c(2))",
                "_ = a[i]
                var x uint8 = orInsert(a[i], 1, C(2))
                _ = x",
            ),
            (
                "let x = *a[i].entry(c(1)).or_insert(2)",
                "_ = a[i]
                var x uint8 = orInsert(a[i], C(1), 2)
                _ = x",
            ),
            (
                "l.n.v.entry(1).or_default().insert(0, 1)",
                "var value M = l.N.Get()
                var value2 []uint8 = orInsert(value.V, 1, []uint8{})
                insertElement(&value2, 0, 1)
                value.V[1] = value2
                l.N = NewBox(value)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn c(a: u8) -> u8 {{ a }} struct M {{ l: Option<&'static L>, v: HashMap<u8, Vec<u8>> }} struct L {{ n: M }}
                fn f(mut m: HashMap<u8, u8>, mut a: Vec<HashMap<u8, u8>>, mut l: L, i: usize) {{ {body}; }}"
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
    fn when_value_of_map_with_and_modify_then_returns_each_change_in_the_order_of_rust() {
        let cases = [
            (
                "m.entry(1).and_modify(g).or_insert(2)",
                "modifyValue(m, 1, G)
                orInsert(m, 1, 2)",
            ),
            ("m.entry(1).and_modify(g)", "modifyValue(m, 1, G)"),
            (
                "m.entry(c(1)).and_modify(g).and_modify(h).and_modify(h)",
                "var key uint8 = C(1)
                modifyValue(m, key, G)
                modifyValue(m, key, H)
                modifyValue(m, key, H)",
            ),
            (
                "*m.entry(c(1)).and_modify(g).or_default() += c(3)",
                "var value uint8 = C(3)
                var key uint8 = C(1)
                modifyValue(m, key, G)
                m[key] = add(m[key], value)",
            ),
            (
                "*m.entry(1).and_modify(g).or_insert(c(2)) = 3",
                "modifyValue(m, 1, G)
                orInsert(m, 1, C(2))
                m[1] = 3",
            ),
            (
                "let x = m.entry(1).and_modify(g).or_insert_with(d); *x = 3",
                "modifyValue(m, 1, G)
                var x uint8 = orInsertWith(m, 1, D)
                x = 3
                m[1] = x",
            ),
            (
                "a[i].entry(k).and_modify(|x| { i = 1; k = *x; }).or_insert(k)",
                "var value uint = i
                var value2 uint8 = k
                modifyValue(a[value], value2, func(x *uint8) {
                i = 1
                k = *x
                })
                orInsert(a[value], value2, k)",
            ),
            (
                "a[i].entry(k).and_modify(|x| { i = 1; k = *x; })",
                "var value2 uint = i
                _ = a[value2]
                var value uint8 = k
                modifyValue(a[value2], value, func(x *uint8) {
                i = 1
                k = *x
                })",
            ),
            (
                "a[c(1) as usize].entry(1).and_modify(g).and_modify(h)",
                "var index uint = uint(C(1))
                modifyValue(a[index], 1, G)
                modifyValue(a[index], 1, H)",
            ),
            (
                "m.entry(1).and_modify(g).and_modify(h).or_insert(2)",
                "modifyValue(m, 1, G)
                modifyValue(m, 1, H)
                orInsert(m, 1, 2)",
            ),
            (
                "o.entry(1).and_modify(|x| if let Some(n) = x { *n = 3; })",
                "modifyValue(o, 1, func(x *Option[uint8]) {
                if x.some {
                var n *uint8 = &x.value
                *n = 3
                }
                })",
            ),
            (
                "o.entry(1).and_modify(|x| if let Some(n) = x { *n = 3; }).or_insert(None)",
                "modifyValue(o, 1, func(x *Option[uint8]) {
                if x.some {
                var n *uint8 = &x.value
                *n = 3
                }
                })
                orInsert(o, 1, None[uint8]())",
            ),
            (
                "m.entry(match r { Some(n) => n, None => 0 }).and_modify(g)",
                "var value uint8
                if r.some {
                var n uint8 = r.value
                value = n
                } else {
                value = 0
                }
                modifyValue(m, value, G)",
            ),
            (
                "let x = *m.entry(1).and_modify({ i = 2; g }).or_insert(2)",
                "var value func(*uint8)
                {
                i = 2
                value = G
                }
                modifyValue(m, 1, value)
                var x uint8 = orInsert(m, 1, 2)
                _ = x",
            ),
            (
                "let x = *m.entry(1).and_modify(g).or_insert({ i = 2; 3 })",
                "modifyValue(m, 1, G)
                var value uint8
                {
                i = 2
                value = 3
                }
                var x uint8 = orInsert(m, 1, value)
                _ = x",
            ),
            (
                "*a[i].entry(1).and_modify({ i = 2; g }).or_insert(2) += 1",
                "var value2 uint = i
                _ = a[value2]
                var value func(*uint8)
                {
                i = 2
                value = G
                }
                modifyValue(a[value2], 1, value)
                a[value2][1] = add(orInsert(a[value2], 1, 2), 1)",
            ),
            (
                "*a[i].entry(1).and_modify(g).or_insert(c(2)) += 1",
                "_ = a[i]
                modifyValue(a[i], 1, G)
                a[i][1] = add(orInsert(a[i], 1, C(2)), 1)",
            ),
            (
                "e.entry(E::A).and_modify(g)",
                "var key E = EA{}
                modifyValue(e, key, G)",
            ),
            (
                "a[i].entry(1).and_modify({ i = 2; g })",
                "var value2 uint = i
                _ = a[value2]
                var value func(*uint8)
                {
                i = 2
                value = G
                }
                modifyValue(a[value2], 1, value)",
            ),
            (
                "a[i].entry(k).and_modify({ k = 2; g })",
                "_ = a[i]
                var value2 uint8 = k
                var value func(*uint8)
                {
                k = 2
                value = G
                }
                modifyValue(a[i], value2, value)",
            ),
            ("m.entry(k).and_modify(g)", "modifyValue(m, k, G)"),
            ("a[i].entry(k).and_modify(g)", "modifyValue(a[i], k, G)"),
            (
                "m.entry(c(1)).and_modify({ i = 2; g })",
                "var key uint8 = C(1)
                var value func(*uint8)
                {
                i = 2
                value = G
                }
                modifyValue(m, key, value)",
            ),
            (
                "m.entry(c(1)).and_modify({ i = 2; g }).or_insert(2)",
                "var key uint8 = C(1)
                var value func(*uint8)
                {
                i = 2
                value = G
                }
                modifyValue(m, key, value)
                orInsert(m, key, 2)",
            ),
            (
                "q.entry(1).or_default().entry(2).and_modify(g)",
                "var value map[uint8]uint8 = orInsert(q, 1, map[uint8]uint8{})
                modifyValue(value, 2, G)",
            ),
            (
                "q.get_mut(&1).unwrap().entry(2).and_modify(g).or_insert(3)",
                "var value map[uint8]uint8 = unwrapOption(getValue(q, 1))
                modifyValue(value, 2, G)
                orInsert(value, 2, 3)",
            ),
            (
                "let x = (m[&1], { m.entry(1).and_modify(g); 1 })",
                "var value uint8 = valueAt(m, 1)
                var value2 int32
                {
                modifyValue(m, 1, G)
                value2 = 1
                }
                var x Tuple2[uint8, int32] = Tuple2[uint8, int32]{Field0: value, Field1: value2}
                _ = x",
            ),
            (
                "t.entry(1).and_modify(2).and_modify(3).or_insert(4)",
                "t.Entry(1).AndModify(2).AndModify(3).OrInsert(4)",
            ),
            (
                "t.entry(1).and_modify(2).and_modify(3)",
                "t.Entry(1).AndModify(2).AndModify(3)",
            ),
            ("t.entry(1).and_modify(2)", "t.Entry(1).AndModify(2)"),
            (
                "m.entry(k).and_modify(g); k = 2",
                "modifyValue(m, k, G)
                k = 2",
            ),
            (
                "a[i].entry(1).and_modify(g); i = 2",
                "modifyValue(a[i], 1, G)
                i = 2",
            ),
            (
                "a[m.len()].entry(1).and_modify({ m.entry(2).and_modify(g); h })",
                "var value2 uint = uint(len(m))
                _ = a[value2]
                var value func(*uint8)
                {
                modifyValue(m, 2, G)
                value = H
                }
                modifyValue(a[value2], 1, value)",
            ),
            (
                "m.entry(1).and_modify({ i = 2; g }).and_modify({ i = 3; h }).or_insert(4)",
                "var value func(*uint8)
                {
                i = 2
                value = G
                }
                modifyValue(m, 1, value)
                var value2 func(*uint8)
                {
                i = 3
                value2 = H
                }
                modifyValue(m, 1, value2)
                orInsert(m, 1, 4)",
            ),
            (
                "m.entry(1).and_modify({ i = 2; g }).and_modify({ i = 3; h })",
                "var value func(*uint8)
                {
                i = 2
                value = G
                }
                modifyValue(m, 1, value)
                var value2 func(*uint8)
                {
                i = 3
                value2 = H
                }
                modifyValue(m, 1, value2)",
            ),
            (
                "let x = b && *m.entry(1).and_modify(g).or_insert(2) == 3",
                "var x bool
                if b {
                modifyValue(m, 1, G)
                var value uint8 = orInsert(m, 1, 2)
                x = value == 3
                } else {
                x = false
                }
                _ = x",
            ),
            (
                "m.entry(1).and_modify(g).or_insert({ i = 2; 3 })",
                "modifyValue(m, 1, G)
                var value uint8
                {
                i = 2
                value = 3
                }
                orInsert(m, 1, value)",
            ),
            (
                "let x = *m.entry(k + 1).and_modify(g).or_insert(2)",
                "var key uint8 = add(k, 1)
                modifyValue(m, key, G)
                var x uint8 = orInsert(m, key, 2)
                _ = x",
            ),
            (
                "let x = *a[c(1) as usize].entry(1).and_modify(g).or_insert(2)",
                "var index uint = uint(C(1))
                modifyValue(a[index], 1, G)
                var x uint8 = orInsert(a[index], 1, 2)
                _ = x",
            ),
            (
                "l.n.v.entry(1).and_modify(g)",
                "var value M = l.N.Get()
                modifyValue(value.V, 1, G)
                l.N = NewBox(value)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(PartialEq, Eq, Hash)] enum E {{ A, B(u8) }} fn c(a: u8) -> u8 {{ a }} fn d() -> u8 {{ 1 }} fn g(a: &mut u8) {{}} fn h(a: &mut u8) {{}}
                struct M {{ l: Option<&'static L>, v: HashMap<u8, u8> }} struct L {{ n: M }}
                struct T; impl T {{ fn entry(&self, a: u8) -> T {{ T }} fn and_modify(&self, a: u8) -> T {{ T }} fn or_insert(&self, a: u8) {{}} }}
                fn f(mut m: HashMap<u8, u8>, mut a: Vec<HashMap<u8, u8>>, mut l: L, mut i: usize, mut k: u8, b: bool, mut o: HashMap<u8, Option<u8>>, mut e: HashMap<E, u8>, mut q: HashMap<u8, HashMap<u8, u8>>, r: Option<u8>, t: T) {{ {body}; }}"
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
    fn when_value_of_map_with_box_changed_after_it_then_returns_a_copy_of_the_content() {
        let source = "use std::collections::HashMap; fn g(a: &mut Box<u8>) {}
            fn f(mut m: HashMap<u8, Box<u8>>) -> (u8, u8) { (**m.entry(1).or_default(), **m.entry(1).and_modify(g).or_default()) }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
        let lines = lines.skip(1).take_while(|line| *line != "}");
        let found: Vec<&str> = lines.map(str::trim).collect();
        let expected = [
            "var value *uint8 = orInsert(m, 1, new(uint8(0)))",
            "var value3 uint8 = *value",
            "modifyValue(m, 1, G)",
            "var value2 *uint8 = orInsert(m, 1, new(uint8(0)))",
            "return Tuple2[uint8, uint8]{Field0: value3, Field1: *value2}",
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn when_value_of_map_with_statements_beside_it_then_returns_them_in_the_order_of_rust() {
        let cases = [
            ("let x = b && *n.entry(1).or_default().get_mut(&2).unwrap() == 3", "var x bool
                if b {
                var value map[uint8]uint8 = orInsert(n, 1, map[uint8]uint8{})
                x = unwrapOption(getValue(value, 2)) == 3
                } else {
                x = false
                }
                _ = x"),
            ("let x = b && *m.get_mut(&v.pop().unwrap()).unwrap() == 3", "var x bool
                if b {
                var option Option[uint8] = popLast(&v)
                x = unwrapOption(getValue(m, unwrapOption(option))) == 3
                } else {
                x = false
                }
                _ = x"),
            ("let x = b && *m.get_mut(&1).expect(&format!(\"{:?}\", v.pop())) == 3", "var x bool
                if b {
                var option Option[uint8] = popLast(&v)
                x = expectOption(getValue(m, 1), debugOptions(debugInteger[uint8])(option, debugFormat{})) == 3
                } else {
                x = false
                }
                _ = x"),
            ("let x = b && *m.get_mut(&1).unwrap() == 3", "var x bool = b && unwrapOption(getValue(m, 1)) == 3
                _ = x"),
            ("let x = b && *m.entry(1).or_insert(2) == 3", "var x bool
                if b {
                var value uint8 = orInsert(m, 1, 2)
                x = value == 3
                } else {
                x = false
                }
                _ = x"),
            ("*m.entry(1).or_insert(k) += &{ k += 1; k }", "var value2 uint8 = k
                orInsert(m, 1, value2)
                var value uint8
                {
                k = add(k, 1)
                value = k
                }
                m[1] = add(m[1], value)"),
            ("*m.entry(1).or_insert(k) = { k += 1; k }", "var value uint8
                {
                k = add(k, 1)
                value = k
                }
                _ = k
                m[1] = value"),
            ("v[i] = *m.entry(1).or_insert_with(|| { i += 1; 2 })", "var value uint8 = orInsertWith(m, 1, func() uint8 {
                i = add(i, 1)
                return 2
                })
                v[i] = value"),
            ("if let Some(p) = o { let x = *p.entry(1).or_insert(2); }", "if o.some {
                var p *map[uint8]uint8 = &o.value
                var x uint8 = orInsert(*p, 1, 2)
                _ = x
                }"),
            ("let x = e.entry(E::A).or_insert(E::B(1)).clone()", "var value E = orInsert(e, E(EA{}), E(EB{Field0: 1}))
                var x E = value
                _ = x"),
            ("m.entry(1).or_insert_with(g::<u8>)", "orInsertWith(m, 1, func() uint8 { return G[uint8]() })"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Clone, PartialEq, Eq, Hash)] enum E {{ A, B(u8) }} fn g<T>() -> u8 {{ 1 }}
                fn f(mut m: HashMap<u8, u8>, mut n: HashMap<u8, HashMap<u8, u8>>, mut e: HashMap<E, E>, o: &mut Option<HashMap<u8, u8>>, mut v: Vec<u8>, b: bool, mut k: u8, mut i: usize) {{ {body}; }}"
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
    fn when_let_with_value_of_a_map_then_returns_a_copy_stored_after_each_change() {
        let cases = [
            (
                "let c = m.entry(a).or_insert(0); *c += 1; *c = 2",
                "var c uint8 = orInsert(m, a, 0)
                c = add(c, 1)
                m[a] = c
                c = 2
                m[a] = c",
            ),
            (
                "let c = r.entry(1).or_insert(0); *c += 1",
                "var c uint8 = orInsert(*r, 1, 0)
                c = add(c, 1)
                (*r)[1] = c",
            ),
            (
                "let c = m.get_mut(x).unwrap(); *c += 1",
                "var c uint8 = unwrapOption(getValue(m, x))
                c = add(c, 1)
                m[x] = c",
            ),
            (
                "let c = m.entry(a).or_insert(0)",
                "var c uint8 = orInsert(m, a, 0)
                _ = c",
            ),
            (
                "let c = m.entry(k).or_insert(0); k += 1; *c = k",
                "var key uint8 = k
                var c uint8 = orInsert(m, key, 0)
                k = add(k, 1)
                c = k
                m[key] = c",
            ),
            (
                "let c = w[i].entry(a + 1).or_insert(0); i += 1; *c = 1",
                "_ = w[i]
                var index uint = i
                var key uint8 = add(a, 1)
                var c uint8 = orInsert(w[index], key, 0)
                i = add(i, 1)
                c = 1
                w[index][key] = c",
            ),
            (
                "let c = w[a as usize].entry(a).or_insert(0); *c = 1",
                "var c uint8 = orInsert(w[uint(a)], a, 0)
                c = 1
                w[uint(a)][a] = c",
            ),
            (
                "let c = l.n.v.entry(1).or_insert(0); *c = 1",
                "var value M = l.N.Get()
                var c uint8 = orInsert(value.V, 1, 0)
                c = 1
                value.V[1] = c",
            ),
            (
                "let c = v.entry(a).or_default(); c.push(1); c[0] = 2; c.reverse()",
                "var c []uint8 = orInsert(v, a, []uint8{})
                c = append(c, 1)
                v[a] = c
                c[0] = 2
                slices.Reverse(c)",
            ),
            (
                "let c = v.entry(a).or_default(); let d = &mut c[0]; *d = 1",
                "var c []uint8 = orInsert(v, a, []uint8{})
                var d *uint8 = &c[0]
                *d = 1",
            ),
            (
                "let c = n.entry(a).or_default(); c.insert(1, 2); *c = HashMap::new(); let d = c.entry(3).or_insert(4); *d += 1",
                "var c map[uint8]uint8 = orInsert(n, a, map[uint8]uint8{})
                c[1] = 2
                c = map[uint8]uint8{}
                n[a] = c
                var d uint8 = orInsert(c, 3, 4)
                d = add(d, 1)
                c[3] = d",
            ),
            (
                "let c = s.entry(a).or_default(); c.n = 1; c.up(); c.m.insert(1, 2); let d = &mut c.v; d.push(3)",
                "var c S = orInsert(s, a, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}})
                c.N = 1
                s[a] = c
                c.Up()
                s[a] = c
                c.M[1] = 2
                var d *[]uint8 = &c.V
                *d = append(*d, 3)
                s[a] = c",
            ),
            (
                "let c = &mut s.entry(a).or_default().v; c.push(1)",
                "var value S = orInsert(s, a, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}})
                var c *[]uint8 = &value.V
                *c = append(*c, 1)
                s[a] = value",
            ),
            (
                "let c = &mut v.entry(a).or_default()[1..]; c[0] = 1",
                "var value []uint8 = orInsert(v, a, []uint8{})
                var c []uint8 = value[1:]
                c[0] = 1",
            ),
            (
                "let c = m.entry(a).or_insert(0); let d = c; *d += 1",
                "var c uint8 = orInsert(m, a, 0)
                var d *uint8 = &c
                *d = add(*d, 1)
                m[a] = c",
            ),
            (
                "let c = b.entry(a).or_insert(Box::new(1)); **c += 1; *c = Box::new(2)",
                "var c *uint8 = orInsert(b, a, new(uint8(1)))
                *c = add(*c, 1)
                c = new(uint8(2))
                b[a] = c",
            ),
            (
                "let c = e.entry(a).or_insert(E::B); if let E::A(d) = c { *d += 1; } *c = E::B",
                "var c E = orInsert(e, a, E(EB{}))
                asEA, isEA := c.(EA)
                if isEA {
                var d *uint8 = &asEA.Field0
                *d = add(*d, 1)
                c = asEA
                e[a] = c
                }
                c = EB{}
                e[a] = c",
            ),
            (
                "match e.get_mut(&a).unwrap() { E::A(d) => *d += 1, E::B => {} }",
                "var value E = unwrapOption(getValue(e, a))
                switch variant := value.(type) {
                case EA:
                var d *uint8 = &variant.Field0
                *d = add(*d, 1)
                value = variant
                e[a] = value
                case EB:
                default:
                panic(\"unreachable\")
                }",
            ),
            (
                "let S { n: d, .. } = s.entry(a).or_default(); *d = 1",
                "var value S = orInsert(s, a, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}})
                var d *uint8 = &value.N
                *d = 1
                s[a] = value",
            ),
            (
                "let c: &u8 = m.entry(a).or_insert(0); let d = *c",
                "var value uint8 = orInsert(m, a, 0)
                var c uint8 = value
                var d uint8 = c
                _ = d",
            ),
            (
                "let c = m.entry(a).or_insert(0); let d = o.unwrap() + { *c += 1; *c }",
                "var c uint8 = orInsert(m, a, 0)
                var value uint8 = unwrapOption(o)
                var value2 uint8
                {
                c = add(c, 1)
                m[a] = c
                value2 = c
                }
                var d uint8 = add(value, value2)
                _ = d",
            ),
            (
                "let c = m.entry(a).or_insert(0); let mut g = move |z: u8| *c += z; g(1)",
                "var c uint8 = orInsert(m, a, 0)
                var g func(uint8) = func(z uint8) {
                c = add(c, z)
                m[a] = c
                }
                g(1)",
            ),
            (
                "let c = &mut s.entry(k).or_default().n; k += 1; *c += 1",
                "var key uint8 = k
                var value S = orInsert(s, key, S{N: 0, V: []uint8{}, M: map[uint8]uint8{}})
                var c *uint8 = &value.N
                k = add(k, 1)
                *c = add(*c, 1)
                s[key] = value",
            ),
            (
                "let mut g = move || { let c = m.entry(k).or_insert(0); k += 1; *c = k; }; g()",
                "var m2 map[uint8]uint8 = m
                var k2 uint8 = k
                var g func() = func() {
                var key uint8 = k2
                var c uint8 = orInsert(m2, key, 0)
                k2 = add(k2, 1)
                c = k2
                m2[key] = c
                }
                g()",
            ),
            (
                "if let O::V(d) = y { d.entry(a).or_default()[0] = 1; }",
                "asOV, isOV := (*y).(OV)
                if isOV {
                var d *map[uint8][]uint8 = &asOV.Field0
                var value []uint8 = orInsert(*d, a, []uint8{})
                value[0] = 1
                *y = asOV
                }",
            ),
            (
                "if let O::V(d) = y { let c = d.entry(a).or_default(); c[0] = 1; c.push(2); }",
                "asOV, isOV := (*y).(OV)
                if isOV {
                var d *map[uint8][]uint8 = &asOV.Field0
                var c []uint8 = orInsert(*d, a, []uint8{})
                c[0] = 1
                c = append(c, 2)
                (*d)[a] = c
                }",
            ),
            (
                "let y = &p; let c = m.entry(y.0).or_insert(0); p.0 = 7; *c += 1",
                "var y2 *Tuple2[uint8, uint] = p
                var key uint8 = y2.Field0
                var c uint8 = orInsert(m, key, 0)
                p.Field0 = 7
                c = add(c, 1)
                m[key] = c",
            ),
            (
                "let y = &b[&1]; let c = m.entry(**y).or_insert(0); *c += 1",
                "var y2 *uint8 = valueAt(b, 1)
                var key uint8 = *y2
                var c uint8 = orInsert(m, key, 0)
                c = add(c, 1)
                m[key] = c",
            ),
            (
                "let y = &p; let c = w[y.1].entry(1).or_insert(0); p.1 = 7; *c += 1",
                "var y2 *Tuple2[uint8, uint] = p
                var index uint = y2.Field1
                var c uint8 = orInsert(w[index], 1, 0)
                p.Field1 = 7
                c = add(c, 1)
                w[index][1] = c",
            ),
            (
                "let y = &p; let c = w[y.1..3][i].entry(1).or_insert(0); p.1 = 7; *c += 1",
                "var y2 *Tuple2[uint8, uint] = p
                var index uint = y2.Field1
                var c uint8 = orInsert(sliceOf(w, index, 3)[i], 1, 0)
                p.Field1 = 7
                c = add(c, 1)
                sliceOf(w, index, 3)[i][1] = c",
            ),
            (
                "let y = &q; let c = m.entry(y[0]).or_insert(0); q[0] = 7; *c += 1",
                "var y2 []uint8 = q
                var key uint8 = y2[0]
                var c uint8 = orInsert(m, key, 0)
                q[0] = 7
                c = add(c, 1)
                m[key] = c",
            ),
            (
                "let y = &q; let c = w[y.len()].entry(1).or_insert(0); q.push(7); *c += 1",
                "var y2 []uint8 = q
                var c uint8 = orInsert(w[uint(len(y2))], 1, 0)
                q = append(q, 7)
                c = add(c, 1)
                w[uint(len(y2))][1] = c",
            ),
            (
                "let c = w[q.len()].entry(1).or_insert(0); q.push(7); *c += 1",
                "var index uint = uint(len(q))
                var c uint8 = orInsert(w[index], 1, 0)
                q = append(q, 7)
                c = add(c, 1)
                w[index][1] = c",
            ),
            (
                "{ let a = 1; let d = a; } if let Some(d) = o { let c = m.entry(d).or_insert(0); *c += 1; }",
                "{
                var a2 int32 = 1
                var d int32 = a2
                _ = d
                }
                if o.some {
                var d uint8 = o.value
                var c uint8 = orInsert(m, d, 0)
                c = add(c, 1)
                m[d] = c
                }",
            ),
            (
                "let c = m.entry({ let d = k; k = 1; d }).or_insert(0); *c += 1",
                "var value uint8
                {
                var d uint8 = k
                k = 1
                value = d
                }
                var c uint8 = orInsert(m, value, 0)
                c = add(c, 1)
                m[value] = c",
            ),
            (
                "{ let mut key = 1; key += 1; } let c = m.entry(a).or_insert(0); let key = a; let d = r.entry(key).or_insert(0); *d += *c",
                "{
                var key int32 = 1
                _ = key
                key = add(key, 1)
                }
                var c uint8 = orInsert(m, a, 0)
                var key uint8 = a
                var d uint8 = orInsert(*r, key, 0)
                d = add(d, c)
                (*r)[key] = d",
            ),
            (
                "let y = (a, k); k = 7; let c = m.entry(y.0).or_insert(0); *c += y.1",
                "var y2 Tuple2[uint8, uint8] = Tuple2[uint8, uint8]{Field0: a, Field1: k}
                k = 7
                var c uint8 = orInsert(m, y2.Field0, 0)
                c = add(c, y2.Field1)
                m[y2.Field0] = c",
            ),
            (
                "let mut y = (a, k); let c = m.entry(y.0).or_insert(0); y.0 = 7; *c += y.0",
                "var y2 Tuple2[uint8, uint8] = Tuple2[uint8, uint8]{Field0: a, Field1: k}
                var key uint8 = y2.Field0
                var c uint8 = orInsert(m, key, 0)
                y2.Field0 = 7
                c = add(c, y2.Field0)
                m[key] = c",
            ),
            (
                "let mut z = vec![i]; let y = &z; let c = w[y[0]].entry(1).or_insert(0); z[0] = 2; *c += 1",
                "var z []uint = []uint{i}
                var y2 []uint = z
                var index uint = y2[0]
                var c uint8 = orInsert(w[index], 1, 0)
                z[0] = 2
                c = add(c, 1)
                w[index][1] = c",
            ),
            (
                "let z = vec![i]; let c = w[z[0]].entry(o.unwrap()).or_insert(0); *c += 1",
                "var z []uint = []uint{i}
                var index uint = z[0]
                _ = w[index]
                var key uint8 = unwrapOption(o)
                var c uint8 = orInsert(w[index], key, 0)
                c = add(c, 1)
                w[index][key] = c",
            ),
            (
                "for d in 0..a { let c = m.entry(d).or_insert(0); *c += 1; }",
                "for d := range a {
                var c uint8 = orInsert(m, d, 0)
                c = add(c, 1)
                m[d] = c
                }",
            ),
            (
                "for d in vec![a, k] { let c = m.entry(d).or_insert(0); *c += 1; }",
                "for _, d := range []uint8{a, k} {
                var c uint8 = orInsert(m, d, 0)
                c = add(c, 1)
                m[d] = c
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Default)] struct S {{ n: u8, v: Vec<u8>, m: HashMap<u8, u8> }}
                impl S {{ fn up(&mut self) {{ self.n += 1; }} }} enum E {{ A(u8), B }} enum O {{ V(HashMap<u8, Vec<u8>>), N }} struct M {{ l: Option<&'static L>, v: HashMap<u8, u8> }} struct L {{ n: M }}
                fn f(mut m: HashMap<u8, u8>, r: &mut HashMap<u8, u8>, mut s: HashMap<u8, S>, mut v: HashMap<u8, Vec<u8>>, mut n: HashMap<u8, HashMap<u8, u8>>, mut e: HashMap<u8, E>, mut w: Vec<HashMap<u8, u8>>, mut p: Box<(u8, usize)>, mut q: Vec<u8>, mut b: HashMap<u8, Box<u8>>, mut l: L, y: &mut O, mut k: u8, mut i: usize, a: u8, x: &u8, o: Option<u8>) {{ {body}; }}"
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
    fn when_passed_with_value_of_a_map_then_returns_it_stored_after_the_call() {
        let cases = [
            (
                "u(m.entry(a).or_insert(0))",
                "var value uint8 = orInsert(m, a, 0)
                U(&value)
                m[a] = value",
            ),
            (
                "let b = u(m.entry(a).or_insert(0)) + m[&a]",
                "var value uint8 = orInsert(m, a, 0)
                var value2 uint8 = U(&value)
                m[a] = value
                var b uint8 = add(value2, valueAt(m, a))
                _ = b",
            ),
            (
                "t(m.entry(a).or_insert(0), o.get_mut(&k).unwrap()); k += 1",
                "var value uint8 = orInsert(m, a, 0)
                var key uint8 = k
                var value2 uint8 = unwrapOption(getValue(o, key))
                T(&value, &value2)
                m[a] = value
                o[key] = value2
                k = add(k, 1)",
            ),
            (
                "n(m.entry(k).or_insert(0), { k += 1; k })",
                "var key uint8 = k
                var value uint8 = orInsert(m, key, 0)
                var value2 uint8
                {
                k = add(k, 1)
                value2 = k
                }
                N(&value, value2)
                m[key] = value",
            ),
            (
                "l(v.entry(a).or_default())",
                "var value []uint8 = orInsert(v, a, []uint8{})
                L(value)
                v[a] = value",
            ),
            (
                "l(&mut s.get_mut(&a).unwrap().v)",
                "var value S = unwrapOption(getValue(s, a))
                L(value.V)
                s[a] = value",
            ),
            (
                "u(&mut s.get_mut(&a).unwrap().n)",
                "var value S = unwrapOption(getValue(s, a))
                U(&value.N)
                s[a] = value",
            ),
            (
                "i(h.entry(a).or_insert(E::B))",
                "var value E = orInsert(h, a, E(EB{}))
                I(&value)
                h[a] = value",
            ),
            (
                "w.append(v.entry(a).or_default())",
                "var value []uint8 = orInsert(v, a, []uint8{})
                moveElements(&w, &value)
                v[a] = value",
            ),
            (
                "let g = |b: &mut u8| *b += 1; g(m.entry(a).or_insert(0))",
                "var g func(*uint8) = func(b *uint8) {
                *b = add(*b, 1)
                }
                var value uint8 = orInsert(m, a, 0)
                g(&value)
                m[a] = value",
            ),
            (
                "r(m.entry(a).or_insert(0))",
                "var value uint8 = orInsert(m, a, 0)
                R(value)",
            ),
            (
                "let c = m.entry(a).or_insert(0); u(c); t(c, &mut k)",
                "var c uint8 = orInsert(m, a, 0)
                U(&c)
                m[a] = c
                T(&c, &k)
                m[a] = c",
            ),
            (
                "while u(m.entry(a).or_insert(0)) < 3 {}",
                "for {
                var value uint8 = orInsert(m, a, 0)
                var value2 uint8 = U(&value)
                m[a] = value
                if !(value2 < 3) {
                break
                }
                }",
            ),
            (
                "q(p(a), m.get_mut(&a).unwrap())",
                "var value uint8 = P(a)
                var value2 uint8 = unwrapOption(getValue(m, a))
                Q(value, &value2)
                m[a] = value2",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ n: u8, v: Vec<u8> }} enum E {{ A(u8), B }} fn u(a: &mut u8) -> u8 {{ *a += 1; *a }} fn t(a: &mut u8, b: &mut u8) {{}} fn n(a: &mut u8, b: u8) {{}} fn l(a: &mut [u8]) {{}} fn i(a: &mut E) {{}} fn r(a: &u8) {{}} fn p(a: u8) -> u8 {{ a }} fn q(a: u8, b: &mut u8) {{}}
                fn f(mut m: HashMap<u8, u8>, mut o: HashMap<u8, u8>, mut s: HashMap<u8, S>, mut v: HashMap<u8, Vec<u8>>, mut h: HashMap<u8, E>, mut w: Vec<u8>, mut k: u8, a: u8) {{ {body}; }}"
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
    fn when_matched_with_value_found_in_a_map_then_returns_a_copy_stored_after_each_change() {
        let cases = [
            (
                "if let Some(c) = m.get_mut(&a) { *c += 1; } else { m.insert(a, 1); }",
                "var option Option[uint8] = getValue(m, a)
                if option.some {
                var c uint8 = option.value
                c = add(c, 1)
                m[a] = c
                } else {
                m[a] = 1
                }",
            ),
            (
                "if let Some(c) = r.get_mut(&k) { k += 1; *c = k; }",
                "var key uint8 = k
                var option Option[uint8] = getValue(*r, key)
                if option.some {
                var c uint8 = option.value
                k = add(k, 1)
                c = k
                (*r)[key] = c
                }",
            ),
            (
                "if let Some(c) = m.get_mut(&a) { k = *c; }",
                "var option Option[uint8] = getValue(m, a)
                if option.some {
                var c uint8 = option.value
                k = c
                }",
            ),
            (
                "if let Some(c) = m.get_mut(&a) { m.remove(&a); }",
                "var option Option[uint8] = getValue(m, a)
                if option.some {
                delete(m, a)
                }",
            ),
            (
                "if let Some(c) = v.get_mut(&a) { c.push(1); c[0] = 2; }",
                "var option Option[[]uint8] = getValue(v, a)
                if option.some {
                var c []uint8 = option.value
                c = append(c, 1)
                v[a] = c
                c[0] = 2
                }",
            ),
            (
                "if let Some(c) = n.get_mut(&a) { c.insert(1, 2); *c = HashMap::new(); }",
                "var option Option[map[uint8]uint8] = getValue(n, a)
                if option.some {
                var c map[uint8]uint8 = option.value
                c[1] = 2
                c = map[uint8]uint8{}
                n[a] = c
                }",
            ),
            (
                "if let Some(S { n: c, v: d, .. }) = s.get_mut(&a) { *c = 1; d.push(2); }",
                "var option Option[S] = getValue(s, a)
                if option.some {
                var c *uint8 = &option.value.N
                var d *[]uint8 = &option.value.V
                *c = 1
                s[a] = option.value
                *d = append(*d, 2)
                s[a] = option.value
                }",
            ),
            (
                "if let Some(E::A(c)) = e.get_mut(&a) { *c = 1; }",
                "var option Option[E] = getValue(e, a)
                asEA, isEA := option.value.(EA)
                if option.some && isEA {
                var c *uint8 = &asEA.Field0
                *c = 1
                option.value = asEA
                e[a] = option.value
                }",
            ),
            (
                "if let Some(Some(c)) = o.get_mut(&a) { *c = 1; }",
                "var option Option[Option[uint8]] = getValue(o, a)
                if option.some && option.value.some {
                var c *uint8 = &option.value.value
                *c = 1
                o[a] = option.value
                }",
            ),
            (
                "if let Some(c) = m.get_mut(&a) && *c > 1 { *c = 1; }",
                "var option Option[uint8] = getValue(m, a)
                if option.some && option.value > 1 {
                var c uint8 = option.value
                c = 1
                m[a] = c
                }",
            ),
            (
                "if let Some(c) = o.get_mut(&a) && let Some(d) = c { *d += 1; k = *d; *c = None; }",
                "var option Option[Option[uint8]] = getValue(o, a)
                if option.some {
                var c Option[uint8] = option.value
                if c.some {
                var d *uint8 = &c.value
                *d = add(*d, 1)
                o[a] = c
                k = *d
                c = None[uint8]()
                o[a] = c
                }
                }",
            ),
            (
                "if let Some(c) = s.get_mut(&a) && let Some(d) = &mut c.o { *d = 1; c.n = 2; }",
                "var option Option[S] = getValue(s, a)
                if option.some {
                var c S = option.value
                if c.O.some {
                var d *uint8 = &c.O.value
                *d = 1
                s[a] = c
                c.N = 2
                s[a] = c
                }
                }",
            ),
            (
                "if let Some(c) = p && let Some(d) = &mut c.o { *d = 1; }",
                "if p.some {
                var c *S = &p.value
                if c.O.some {
                var d *uint8 = &c.O.value
                *d = 1
                }
                }",
            ),
            (
                "if let Some(c) = q && let Some(d) = *c.r { k = d; }",
                "if q.some && q.value.R.some {
                var d uint8 = q.value.R.value
                k = d
                }",
            ),
            (
                "if let Some(c) = n.get_mut(&a) && let Some(d) = c.get_mut(&1) { *d += 1; }",
                "var option Option[map[uint8]uint8] = getValue(n, a)
                if option.some {
                var c map[uint8]uint8 = option.value
                var option2 Option[uint8] = getValue(c, 1)
                if option2.some {
                var d uint8 = option2.value
                d = add(d, 1)
                c[1] = d
                }
                }",
            ),
            (
                "match m.get_mut(&a) { Some(c) if *c > 1 => *c = 0, Some(c) => *c += 1, None => { m.insert(a, 1); } }",
                "var option Option[uint8] = getValue(m, a)
                switch {
                case option.some && option.value > 1:
                var c uint8 = option.value
                c = 0
                m[a] = c
                case option.some:
                var c uint8 = option.value
                c = add(c, 1)
                m[a] = c
                default:
                m[a] = 1
                }",
            ),
            (
                "match e.get_mut(&a) { Some(E::A(c)) => *c = 1, Some(c) => *c = E::A(2), None => {} }",
                "var option Option[E] = getValue(e, a)
                asEA, isEA := option.value.(EA)
                switch {
                case option.some && isEA:
                var c *uint8 = &asEA.Field0
                *c = 1
                option.value = asEA
                e[a] = option.value
                case option.some:
                var c E = option.value
                c = EA{Field0: 2}
                e[a] = c
                case !option.some:
                default:
                panic(\"unreachable\")
                }",
            ),
            (
                "match e.get_mut(&a).unwrap() { E::A(_) => {} c => *c = E::A(2) }",
                "var value E = unwrapOption(getValue(e, a))
                switch value.(type) {
                case EA:
                default:
                var c E = value
                c = EA{Field0: 2}
                e[a] = c
                }",
            ),
            (
                "match &mut *e.get_mut(&a).unwrap() { E::A(_) => {} c => *c = E::A(2) }",
                "var value E = unwrapOption(getValue(e, a))
                switch value.(type) {
                case EA:
                default:
                var c E = value
                c = EA{Field0: 2}
                e[a] = c
                }",
            ),
            (
                "let c = e.entry(a).or_insert(E::B); match c { E::A(_) => {} d => *d = E::A(2) }",
                "var c E = orInsert(e, a, E(EB{}))
                switch c.(type) {
                case EA:
                default:
                var d *E = &c
                *d = EA{Field0: 2}
                e[a] = c
                }",
            ),
            (
                "let Some(c) = m.get_mut(&a) else { return }; *c += 1",
                "var option Option[uint8] = getValue(m, a)
                if !option.some {
                return
                }
                var c uint8 = option.value
                c = add(c, 1)
                m[a] = c",
            ),
            (
                "while let Some(c) = m.get_mut(&a) { *c += 1; if *c > 3 { m.remove(&a); } }",
                "for {
                var option Option[uint8] = getValue(m, a)
                if !option.some {
                break
                }
                var c uint8 = option.value
                c = add(c, 1)
                m[a] = c
                if c > 3 {
                delete(m, a)
                }
                }",
            ),
            (
                "let c = matches!(m.get_mut(&a), Some(d) if *d > 1)",
                "var option Option[uint8] = getValue(m, a)
                var c bool = option.some && option.value > 1
                _ = c",
            ),
            (
                "if let Some(c) = &mut j && let Some(d) = c { *d += 1; }",
                "if j.some && j.value.some {
                var d *uint8 = &j.value.value
                *d = add(*d, 1)
                }",
            ),
            (
                "let mut t = t; let d = &t; if let Some(c) = m.get_mut(&**d) { *t = 7; *c += 1; }",
                "var t2 *uint8 = t
                var d *uint8 = t2
                var key uint8 = *d
                var option Option[uint8] = getValue(m, key)
                if option.some {
                var c uint8 = option.value
                *t2 = 7
                c = add(c, 1)
                m[key] = c
                }",
            ),
            (
                "if let Some(d) = &p.as_ref().unwrap().o && let Some(c) = m.get_mut(d) { *c += 1; }",
                "var option Option[uint8] = unwrapOption(*p).O
                if option.some {
                var d uint8 = option.value
                var option2 Option[uint8] = getValue(m, d)
                if option2.some {
                var c uint8 = option2.value
                c = add(c, 1)
                m[d] = c
                }
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ n: u8, v: Vec<u8>, o: Option<u8> }} enum E {{ A(u8), B }} struct R<'a> {{ r: &'a Option<u8> }}
                fn f(mut m: HashMap<u8, u8>, r: &mut HashMap<u8, u8>, mut s: HashMap<u8, S>, mut v: HashMap<u8, Vec<u8>>, mut n: HashMap<u8, HashMap<u8, u8>>, mut e: HashMap<u8, E>, mut o: HashMap<u8, Option<u8>>, t: Box<u8>, p: &mut Option<S>, mut j: Option<Option<u8>>, q: &Option<R<'_>>, mut k: u8, a: u8) {{ {body}; }}"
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
}
