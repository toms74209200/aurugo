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

#[derive(Debug, Clone, Copy, PartialEq)]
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

    pub(crate) fn fused(self) -> Option<Self> {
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

    pub(crate) fn refused(self, asks: Asks) -> Option<&'static str> {
        let by_lender = self.lender.refused(self.after, asks);
        let by_end = by_lender.or_else(|| self.end_asked_twice.refused(asks));
        by_end.or_else(|| self.empty_take.refused(asks))
    }
}
