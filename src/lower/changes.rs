use std::collections::{HashMap, HashSet};
use std::ops::ControlFlow;

use crate::go::Expr;
use crate::names::{LocalName, ReachedBy, Scope};
use crate::program::{Definition, Type, TypeId};

#[derive(Default)]
pub(super) struct Changes {
    made: usize,
    last: HashMap<LocalName, usize>,
    last_behind_pointers: usize,
    used: HashMap<LocalName, usize>,
}

#[derive(Clone, Copy)]
pub(super) struct Moment(usize);

fn searched(
    definitions: &[Definition],
    sought: fn(&Type) -> bool,
    seen: HashSet<TypeId>,
    ty: &Type,
) -> ControlFlow<(), HashSet<TypeId>> {
    if sought(ty) {
        return ControlFlow::Break(());
    }
    let mut inside = ty.inside_of().into_iter();
    let seen = inside.try_fold(seen, |seen, ty| searched(definitions, sought, seen, ty))?;
    match ty {
        Type::Defined(id, _) if !seen.contains(id) => {
            let seen = seen.into_iter().chain([*id]).collect();
            let start = ControlFlow::Continue(seen);
            let content = &definitions[id.0].content;
            content.fold(start, &|seen, ty| searched(definitions, sought, seen?, ty))
        }
        _ => ControlFlow::Continue(seen),
    }
}

fn is_storage(ty: &Type) -> bool {
    matches!(ty, Type::Box(_) | Type::Vec(_)) || ty.key().is_some()
}

fn is_reference(ty: &Type) -> bool {
    matches!(ty, Type::Reference(_) | Type::MutableReference(_))
}

pub(super) fn reached_by(definitions: &[Definition], ty: &Type) -> ReachedBy {
    let holds =
        |sought: fn(&Type) -> bool| searched(definitions, sought, HashSet::new(), ty).is_break();
    match (holds(is_reference), holds(is_storage)) {
        (true, _) => ReachedBy::OtherNames,
        (false, true) => ReachedBy::WhatTookItFromTheName,
        (false, false) => ReachedBy::OnlyTheName,
    }
}

pub(super) fn parameter_reached_by(definitions: &[Definition], ty: &Type) -> ReachedBy {
    match ty {
        Type::Reference(_) => ReachedBy::OnlyTheName,
        Type::MutableReference(_) => ReachedBy::WhatTookItFromTheName,
        given => reached_by(definitions, given),
    }
}

pub(super) fn can_be_changed_by_a_call(definitions: &[Definition], ty: &Type) -> bool {
    match ty {
        Type::Reference(_) => false,
        given if given.lends_to_change() => true,
        given => searched(definitions, is_storage, HashSet::new(), given).is_break(),
    }
}

impl Changes {
    pub(super) fn now(&self) -> Moment {
        Moment(self.made)
    }

    pub(super) fn add(&mut self, changed: LocalName) {
        self.made += 1;
        self.last.insert(changed, self.made);
    }

    pub(super) fn add_behind_pointers(&mut self) {
        self.made += 1;
        self.last_behind_pointers = self.made;
    }

    pub(super) fn using(&mut self, place: &Expr) {
        self.made += 1;
        let used = place.locals().into_iter().cloned();
        self.used.extend(used.map(|name| (name, self.made)));
    }

    pub(super) fn reach(&self, scope: &Scope, read_at: Moment, value: &Expr) -> bool {
        value.any(&|part| self.reach_part(scope, read_at, part))
    }

    pub(super) fn reach_names(&self, Moment(read_at): Moment, value: &Expr) -> bool {
        let mut names = value.locals().into_iter();
        names.any(|name| self.last.get(name).is_some_and(|at| *at > read_at))
    }

    pub(super) fn reach_outside_calls(&self, scope: &Scope, read_at: Moment, value: &Expr) -> bool {
        value.any_outside_calls(&|part| self.reach_part(scope, read_at, part))
    }

    fn reach_part(&self, scope: &Scope, Moment(read_at): Moment, part: &Expr) -> bool {
        let is_later = |at: Option<&usize>| at.is_some_and(|at| *at > read_at);
        let is_reached = |name: &LocalName| match scope.reached_by(name) {
            ReachedBy::OnlyTheName => false,
            ReachedBy::WhatTookItFromTheName => is_later(self.used.get(name)),
            ReachedBy::OtherNames => true,
        };
        match part {
            Expr::Local(name) => is_later(self.last.get(name)),
            part => {
                self.last_behind_pointers > read_at
                    && part.reads_behind_a_pointer()
                    && part.locals().into_iter().any(is_reached)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::go::Callee;
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_reach_with_changes_then_returns_whether_one_came_after_the_read() {
        let mut scope = Scope::default();
        let [read, other] = ["a", "b"].map(|name| scope.introduce(name));
        let value = Expr::Not(Box::new(Expr::Local(read.clone())));
        let cases = [
            (vec![], vec![], false),
            (vec![&read], vec![], false),
            (vec![], vec![&read], true),
            (vec![], vec![&other], false),
            (vec![&read], vec![&other, &read, &other], true),
        ];
        for (before, after, expected) in cases {
            let mut changes = Changes::default();
            before
                .into_iter()
                .for_each(|name| changes.add(name.clone()));
            let read_at = changes.now();
            after.iter().for_each(|name| changes.add((*name).clone()));
            assert_eq!(
                changes.reach(&scope, read_at, &value),
                expected,
                "{after:?}"
            );
        }
    }

    #[test]
    fn when_reach_with_change_behind_pointers_then_returns_whether_the_name_is_known_to_miss_it() {
        let cases = [
            (ReachedBy::OnlyTheName, false, true, false),
            (ReachedBy::OnlyTheName, true, true, false),
            (ReachedBy::WhatTookItFromTheName, false, true, false),
            (ReachedBy::WhatTookItFromTheName, true, true, true),
            (ReachedBy::WhatTookItFromTheName, true, false, false),
            (ReachedBy::OtherNames, false, true, true),
            (ReachedBy::OtherNames, true, false, false),
        ];
        for (by, is_used, is_changed, expected) in cases {
            let mut scope = Scope::default();
            let name = scope.introduce("a");
            scope.reached(&name, by);
            let local = Expr::Local(name);
            let behind = Expr::Pointee(Box::new(local.clone()));
            let mut changes = Changes::default();
            changes.using(&local);
            changes.add_behind_pointers();
            let read_at = changes.now();
            is_used.then(|| changes.using(&local));
            is_changed.then(|| changes.add_behind_pointers());
            let found = [&behind, &local].map(|value| changes.reach(&scope, read_at, value));
            assert_eq!(found, [expected, false], "{by:?} {is_used} {is_changed}");
        }
    }

    #[test]
    fn when_reach_outside_calls_with_read_in_a_call_then_returns_false() {
        let mut scope = Scope::default();
        let behind = Expr::Pointee(Box::new(Expr::Local(scope.introduce("a"))));
        let call = Expr::Call {
            callee: Callee::Item(ExportedName::from("F").into()),
            arguments: vec![behind.clone()],
        };
        let mut changes = Changes::default();
        let read_at = changes.now();
        changes.add_behind_pointers();
        let cases = [
            (behind.clone(), true),
            (Expr::Not(Box::new(behind)), true),
            (call.clone(), false),
            (Expr::Not(Box::new(call)), false),
        ];
        for (value, expected) in cases {
            let found = changes.reach_outside_calls(&scope, read_at, &value);
            assert_eq!(found, expected, "{value:?}");
            assert!(changes.reach(&scope, read_at, &value), "{value:?}");
        }
    }

    #[test]
    fn when_reached_by_with_each_type_then_returns_who_reaches_its_content() {
        use ReachedBy::{OnlyTheName, OtherNames, WhatTookItFromTheName};
        let cases = [
            ("u8", OnlyTheName, OnlyTheName, false),
            ("String", OnlyTheName, OnlyTheName, false),
            ("Plain", OnlyTheName, OnlyTheName, false),
            ("Option<(u8, Plain)>", OnlyTheName, OnlyTheName, false),
            (
                "Box<u8>",
                WhatTookItFromTheName,
                WhatTookItFromTheName,
                true,
            ),
            (
                "Vec<u8>",
                WhatTookItFromTheName,
                WhatTookItFromTheName,
                true,
            ),
            (
                "HashMap<u8, u8>",
                WhatTookItFromTheName,
                WhatTookItFromTheName,
                true,
            ),
            (
                "HashSet<u8>",
                WhatTookItFromTheName,
                WhatTookItFromTheName,
                true,
            ),
            (
                "Option<Box<u8>>",
                WhatTookItFromTheName,
                WhatTookItFromTheName,
                true,
            ),
            (
                "(Plain, Owner)",
                WhatTookItFromTheName,
                WhatTookItFromTheName,
                true,
            ),
            ("Tree", WhatTookItFromTheName, WhatTookItFromTheName, true),
            (
                "Of<Box<u8>>",
                WhatTookItFromTheName,
                WhatTookItFromTheName,
                true,
            ),
            ("Of<u8>", OnlyTheName, OnlyTheName, false),
            ("Holder", OtherNames, OtherNames, false),
            ("Box<Holder>", OtherNames, OtherNames, true),
            ("&Box<u8>", OtherNames, OnlyTheName, false),
            ("&mut u8", OtherNames, WhatTookItFromTheName, true),
        ];
        for (ty, by, of_parameter, expected) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}};
                struct Plain {{ a: u8 }} struct Owner {{ a: u8, b: Box<u8> }} struct Of<T> {{ a: T }}
                enum Tree {{ Leaf(u8), Node(Box<Tree>, Box<Tree>) }} struct Holder<'a> {{ a: &'a u8 }}
                fn f(a: {ty}) {{}}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let definitions = &program.definitions;
            let ty = &program.functions[0].locals[0].ty;
            assert_eq!(reached_by(definitions, ty), by, "{ty:?}");
            assert_eq!(
                parameter_reached_by(definitions, ty),
                of_parameter,
                "{ty:?}"
            );
            assert_eq!(
                can_be_changed_by_a_call(definitions, ty),
                expected,
                "{ty:?}"
            );
        }
    }
}
