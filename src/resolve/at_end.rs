use std::collections::BTreeSet;

use crate::program::InTurn;
use crate::resolve::after_end::{AfterEnd, Lender};
use crate::resolve::from_end::FromBothEnds;
use crate::resolve::one_by_one::{Heard, OneByOne};
use crate::resolve::unknowns::Way;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Passed {
    Nothing,
    One,
    More,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Asks {
    InSteps,
    Again,
    AtOnce,
    NextThenAtOnce,
    Counting,
    Skipping(Passed),
    Spacing(Passed),
    ByNumber(Passed),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct AtEnd {
    when_empty: Heard,
    after: AfterEnd,
    lender: Lender,
    one_by_one: OneByOne,
}

impl AtEnd {
    pub(crate) const UNHEARD: Self = AtEnd {
        when_empty: Heard::Nothing,
        after: AfterEnd::Unheard,
        lender: Lender::Alike,
        one_by_one: OneByOne::ALIKE,
    };

    pub(crate) fn of_reversed_range(self) -> Self {
        AtEnd {
            one_by_one: self.one_by_one.of_reversed_range(),
            ..self
        }
    }

    pub(crate) fn lent(self) -> Self {
        AtEnd {
            after: self.after.heard(),
            lender: self.lender.max(Lender::of(self.after)),
            one_by_one: self.one_by_one.lent(),
            ..self
        }
    }

    pub(crate) fn asked(self) -> Self {
        AtEnd {
            one_by_one: self.one_by_one.asked(),
            ..self
        }
    }

    pub(crate) fn mapped(self) -> Self {
        self.stepped(self.after.mapped())
    }

    pub(crate) fn mapped_while(self) -> Self {
        self.stepped(self.after.mapped_while())
    }

    pub(crate) fn searched(self) -> Self {
        AtEnd {
            after: self.after.searched(),
            one_by_one: self.one_by_one.searched(),
            ..self
        }
    }

    fn stepped(self, after: AfterEnd) -> Self {
        AtEnd {
            after,
            one_by_one: self.one_by_one.stepped(),
            ..self
        }
    }

    pub(crate) fn numbered(self) -> Self {
        AtEnd {
            after: self.after.numbered(),
            ..self
        }
    }

    pub(crate) fn skipped(self, passed: Passed) -> Self {
        AtEnd {
            when_empty: Heard::before_end(self.after),
            after: self.after.skipped(),
            lender: self.lender,
            one_by_one: self.one_by_one.skipped(self.after, passed),
        }
    }

    pub(crate) fn spaced(self) -> Self {
        AtEnd {
            when_empty: Heard::before_end(self.after),
            after: self.after.spaced(),
            lender: self.lender,
            one_by_one: self.one_by_one.spaced(),
        }
    }

    pub(crate) fn taken(self, count: Passed) -> Self {
        AtEnd {
            after: self.after.taken(),
            one_by_one: self.one_by_one.taken(count),
            ..self
        }
    }

    pub(crate) fn zipped(self, right: Self, way: Way) -> Self {
        AtEnd {
            when_empty: self.trimmed(right, way),
            after: self.after.zipped(right.after, way),
            lender: Lender::Alike,
            one_by_one: OneByOne::ALIKE,
        }
    }

    pub(crate) fn chained(self, second: Self) -> Self {
        AtEnd {
            when_empty: self.when_empty.max(second.when_empty),
            after: self.after.chained(second.after),
            lender: self.lender.max(second.lender),
            one_by_one: self.one_by_one.chained(second.one_by_one),
        }
    }

    pub(crate) fn asked_before(self, from_both_ends: FromBothEnds) -> Self {
        AtEnd {
            one_by_one: self.one_by_one.asked_before(from_both_ends),
            ..self
        }
    }

    pub(crate) fn skipped_from_end(self) -> Self {
        AtEnd {
            when_empty: Heard::Nothing,
            after: self.after.min(AfterEnd::Silent),
            lender: self.lender,
            one_by_one: self.one_by_one.skipped_from_end(),
        }
    }

    pub(crate) fn spaced_from_end(self) -> Self {
        AtEnd {
            one_by_one: self.one_by_one.spaced_from_end(),
            ..self.spaced()
        }
    }

    pub(crate) fn taken_from_end(self, count: Passed) -> Self {
        let source = (self.after, self.when_empty);
        AtEnd {
            after: self.after.taken(),
            one_by_one: self.one_by_one.taken_from_end(source, count),
            ..self
        }
    }

    pub(crate) fn zipped_from_end(self, right: Self, way: Way) -> Self {
        AtEnd {
            when_empty: self.trimmed(right, way),
            after: self.after.zipped(right.after, Way::ByIndex),
            lender: Lender::Alike,
            one_by_one: self.one_by_one.zipped_from_end(right.one_by_one),
        }
    }

    pub(crate) fn chained_from_end(self, first: Self) -> Self {
        let one_by_one = self.one_by_one;
        AtEnd {
            one_by_one: one_by_one.chained_from_end(self.after, first.one_by_one),
            ..self.chained(first)
        }
    }

    fn trimmed(self, right: Self, way: Way) -> Heard {
        match way {
            Way::ByIndex => Heard::Nothing,
            Way::Stepped
            | Way::Borrowed
            | Way::Reversed
            | Way::Taken
            | Way::Chained
            | Way::Spaced
            | Way::Ranged
            | Way::Owned => Heard::before_end(self.after.max(right.after)),
        }
    }

    pub(crate) fn is_heard_when_empty(self) -> bool {
        self.when_empty == Heard::Something
    }

    pub(crate) fn is_heard_after_end(self) -> bool {
        self.after > AfterEnd::Once
    }

    pub(crate) fn is_alike_after_end(self) -> bool {
        self.one_by_one.is_alike_after_end()
    }

    pub(crate) fn fused(self) -> Self {
        AtEnd {
            after: self.after.min(AfterEnd::Silent),
            ..self
        }
    }

    pub(crate) fn flattened(self, in_turn: InTurn, inner: Self) -> Self {
        AtEnd {
            when_empty: self.when_empty.max(inner.when_empty),
            after: self.after.flattened(inner.after),
            lender: self.lender,
            one_by_one: match in_turn {
                InTurn::Option => self.one_by_one.flattened_options(),
                InTurn::Iterator | InTurn::Elements | InTurn::Range(_) => {
                    self.one_by_one.flattened(self.after, inner.one_by_one)
                }
            },
        }
    }

    fn refused(self, asks: Asks) -> Option<&'static str> {
        let by_lender = self.lender.refused(self.after, asks);
        by_lender.or_else(|| self.one_by_one.refused(asks))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AtEndOfAny(BTreeSet<AtEnd>);

impl From<AtEnd> for AtEndOfAny {
    fn from(at_end: AtEnd) -> Self {
        AtEndOfAny(BTreeSet::from([at_end]))
    }
}

impl AtEndOfAny {
    pub(crate) fn or(&self, other: &Self) -> Self {
        AtEndOfAny(&self.0 | &other.0)
    }

    pub(crate) fn each(&self, step: impl Fn(AtEnd) -> AtEnd) -> Self {
        AtEndOfAny(self.0.iter().copied().map(step).collect())
    }

    pub(crate) fn with(&self, other: &Self, both: impl Fn(AtEnd, AtEnd) -> AtEnd) -> Self {
        let pairs = self.0.iter().flat_map(|first| {
            let others = other.0.iter();
            others.map(|second| both(*first, *second))
        });
        AtEndOfAny(pairs.collect())
    }

    pub(crate) fn any(&self, holds: impl Fn(AtEnd) -> bool) -> bool {
        self.0.iter().copied().any(holds)
    }

    pub(crate) fn refused(&self, asks: Asks) -> Option<&'static str> {
        self.0.iter().find_map(|at_end| at_end.refused(asks))
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_refused_with_either_of_two_numbers_then_returns_what_follows_for_any() {
        let twice = "zip or map_while that is asked at its end twice by";
        let flat = "take that may give no values over a skip, take, flat_map or flatten before";
        let cases = [
            ("Z.skip(0)", "Z.skip(1)", "last()", Some((twice, "last"))),
            ("Z.skip(0)", "Z.skip(n)", "count()", Some((twice, "count"))),
            (
                "Z.skip(0)",
                "Z.skip(1)",
                "take(1).skip(1)",
                Some((twice, "skip")),
            ),
            ("Z.skip(0)", "Z.skip(1)", "skip(1).next()", None),
            ("Z.skip(0)", "Z.skip(0)", "last()", None),
            ("Z.take(2)", "Z.take(1)", "skip(1)", Some((twice, "skip"))),
            ("Z.take(2)", "Z.take(3)", "skip(1)", None),
            ("Z.take(2)", "Z.take(n)", "take(2).last()", None),
            (
                "Z.take(2)",
                "Z.take(n)",
                "take(2).count()",
                Some((flat, "count")),
            ),
            (
                "F.take(2)",
                "F.take(n)",
                "take(2).count()",
                Some((flat, "count")),
            ),
            (
                "F.take(2)",
                "F.take(n)",
                "chain(v).skip(1)",
                Some((flat, "skip")),
            ),
            ("F.take(2)", "F.take(n)", "zip(v).count()", None),
            ("F.take(2)", "F.take(n)", "flat_map(|_| v).count()", None),
            ("F.take(2)", "F.take(1)", "take(2).count()", None),
        ];
        for (first, second, rest, refused) in cases {
            for (first, second) in [(first, second), (second, first)] {
                let chain = format!("(if c {{ {first} }} else {{ {second} }}).{rest}");
                let chain = chain.replace('Z', "v.iter().filter_map(o).zip(s.chars()).flat_map(p)");
                let chain = chain.replace('F', "v.iter().flat_map(g)");
                let source = format!(
                    "fn g(x: &u8) -> Vec<&u8> {{ vec![x] }} fn o(x: &u8) -> Option<u8> {{ None }}
                    fn p(x: (u8, char)) -> Vec<u8> {{ vec![] }}
                    fn f(v: &[u8], s: &str, c: bool, n: usize) {{ {chain}; }}"
                );
                let found = resolve(&parse(0, &source).unwrap().items.into());
                let expected = refused.map(|(construct, name)| {
                    let name = name.to_string();
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 3, reason }
                });
                assert_eq!(found.err(), expected, "{chain}");
            }
        }
    }
}
