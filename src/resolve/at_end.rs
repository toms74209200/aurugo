use std::collections::BTreeSet;

use crate::program::InTurn;
use crate::resolve::after_end::{AfterEnd, EndAskedTwice, Lender};
use crate::resolve::empty_take::EmptyTake;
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
    ByNumber(Passed),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct AtEnd {
    after: AfterEnd,
    lender: Lender,
    end_asked_twice: EndAskedTwice,
    empty_take: EmptyTake,
}

impl AtEnd {
    pub(crate) const UNHEARD: Self = AtEnd {
        after: AfterEnd::Unheard,
        lender: Lender::Alike,
        end_asked_twice: EndAskedTwice::Never,
        empty_take: EmptyTake::Silent,
    };

    pub(crate) fn lent(self) -> Self {
        AtEnd {
            after: self.after.heard(),
            lender: self.lender.max(Lender::of(self.after)),
            end_asked_twice: self.end_asked_twice.lent(),
            empty_take: self.empty_take.lent(),
        }
    }

    pub(crate) fn mapped(self) -> Self {
        self.stepped(self.after.mapped())
    }

    pub(crate) fn mapped_while(self) -> Self {
        self.stepped(self.after.mapped_while())
    }

    pub(crate) fn searched(self) -> Self {
        self.stepped(self.after.searched())
    }

    fn stepped(self, after: AfterEnd) -> Self {
        AtEnd {
            after,
            lender: self.lender,
            end_asked_twice: self.end_asked_twice.stepped(),
            empty_take: EmptyTake::Seen,
        }
    }

    pub(crate) fn numbered(self) -> Self {
        AtEnd {
            after: self.after.numbered(),
            lender: self.lender,
            end_asked_twice: self.end_asked_twice,
            empty_take: self.empty_take,
        }
    }

    pub(crate) fn skipped(self, passed: Passed) -> Self {
        AtEnd {
            after: self.after.skipped(),
            lender: self.lender,
            end_asked_twice: self.end_asked_twice.skipped(self.after, passed),
            empty_take: self.empty_take.skipped(),
        }
    }

    pub(crate) fn taken(self, count: Passed) -> Self {
        AtEnd {
            after: self.after.taken(),
            lender: self.lender,
            end_asked_twice: self.end_asked_twice.taken(count),
            empty_take: self.empty_take.taken(count),
        }
    }

    pub(crate) fn zipped(self, right: Self, way: Way) -> Self {
        AtEnd {
            after: self.after.zipped(right.after, way),
            lender: Lender::Alike,
            end_asked_twice: EndAskedTwice::Never,
            empty_take: self.empty_take.zipped(right.empty_take),
        }
    }

    pub(crate) fn chained(self, second: Self) -> Self {
        AtEnd {
            after: self.after.chained(second.after),
            lender: self.lender.max(second.lender),
            end_asked_twice: self.end_asked_twice.chained(second.end_asked_twice),
            empty_take: self.empty_take.chained(second.empty_take),
        }
    }

    fn fused(self) -> Option<Self> {
        match self.after {
            AfterEnd::Unheard | AfterEnd::Silent => None,
            AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Counted
            | AfterEnd::Unequal => Some(AtEnd {
                after: AfterEnd::Silent,
                lender: self.lender,
                end_asked_twice: self.end_asked_twice,
                empty_take: self.empty_take,
            }),
        }
    }

    pub(crate) fn flattened(self, in_turn: InTurn, inner: Self) -> Self {
        let (end_asked_twice, empty_take) = match in_turn {
            InTurn::Option => (
                self.end_asked_twice.flattened_options(),
                self.empty_take.flattened_options(),
            ),
            InTurn::Iterator | InTurn::Elements => {
                let source = self.end_asked_twice;
                (
                    source.flattened(self.after, inner.end_asked_twice),
                    self.empty_take.flattened(inner.empty_take),
                )
            }
        };
        AtEnd {
            after: self.after.mapped(),
            lender: self.lender,
            end_asked_twice,
            empty_take,
        }
    }

    fn refused(self, asks: Asks) -> Option<&'static str> {
        let by_lender = self.lender.refused(self.after, asks);
        let by_end = by_lender.or_else(|| self.end_asked_twice.refused(asks));
        by_end.or_else(|| self.empty_take.refused(asks))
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

    pub(crate) fn fused(&self) -> Option<Self> {
        let mut each = self.0.iter();
        let is_heard = each.any(|at_end| at_end.fused().is_some());
        is_heard.then(|| self.each(|at_end| at_end.fused().unwrap_or(at_end)))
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
        let flat = "take that may give no values over a skip, flat_map or flatten before";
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
