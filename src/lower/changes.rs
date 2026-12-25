use std::collections::{HashMap, HashSet};

use crate::go::Expr;
use crate::names::LocalName;

#[derive(Default)]
pub(super) struct Changes {
    made: usize,
    last: HashMap<LocalName, usize>,
    pointers: HashSet<LocalName>,
}

#[derive(Clone, Copy)]
pub(super) struct Moment(usize);

impl Changes {
    pub(super) fn now(&self) -> Moment {
        Moment(self.made)
    }

    pub(super) fn add(&mut self, changed: LocalName) {
        self.made += 1;
        self.last.insert(changed, self.made);
    }

    pub(super) fn pointing(&mut self, pointer: LocalName) {
        self.pointers.insert(pointer);
    }

    pub(super) fn reach(&self, read_at: Moment, value: &Expr) -> bool {
        let Moment(read_at) = read_at;
        read_at < self.made
            && value.any(&|part| match part {
                Expr::Pointee(pointer) => matches!(&**pointer, Expr::Local(name)
                    if self.pointers.contains(name)),
                Expr::Local(name) => self.last.get(name).is_some_and(|last| *last > read_at),
                _ => false,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::Scope;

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
            assert_eq!(changes.reach(read_at, &value), expected, "{after:?}");
        }
    }

    #[test]
    fn when_reach_with_pointer_then_returns_whether_a_change_may_be_behind_it() {
        let mut scope = Scope::default();
        let [pointer, other] = ["a", "b"].map(|name| scope.introduce(name));
        let cases = [
            (vec![], &other, false),
            (vec![], &pointer, true),
            (vec![&other], &other, false),
            (vec![&pointer], &other, true),
        ];
        for (pointing, changed, expected) in cases {
            let mut changes = Changes::default();
            pointing
                .iter()
                .for_each(|name| changes.pointing((*name).clone()));
            let read_at = changes.now();
            changes.add(changed.clone());
            let value = Expr::Pointee(Box::new(Expr::Local(pointer.clone())));
            let found = changes.reach(read_at, &value);
            assert_eq!(found, expected, "{pointing:?} {changed:?}");
        }
    }
}
