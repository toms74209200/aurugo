use crate::resolve::after_end::AfterEnd;
use crate::resolve::at_end::{Asks, Passed};
use crate::resolve::from_end::FromBothEnds;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Heard {
    Nothing,
    Something,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Compared {
    Alike,
    Reversed,
    BelowEmptyTake,
    EndAskedTwice,
    PastTake,
    EmptyByNumber,
    FromBothEnds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct ByNumber {
    advance_by_zero: Heard,
    advance_by_zero_then_next: Compared,
    advance_by: Compared,
    nth_zero: Compared,
    nth: Compared,
}

impl ByNumber {
    const ALIKE: Self = ByNumber {
        advance_by_zero: Heard::Nothing,
        advance_by_zero_then_next: Compared::Alike,
        advance_by: Compared::Alike,
        nth_zero: Compared::Alike,
        nth: Compared::Alike,
    };

    fn or(self, other: Self) -> Self {
        let zero_then_next = self.advance_by_zero_then_next;
        ByNumber {
            advance_by_zero: self.advance_by_zero.max(other.advance_by_zero),
            advance_by_zero_then_next: zero_then_next.max(other.advance_by_zero_then_next),
            advance_by: self.advance_by.max(other.advance_by),
            nth_zero: self.nth_zero.max(other.nth_zero),
            nth: self.nth.max(other.nth),
        }
    }

    fn below_empty(self, unlike: Compared) -> Self {
        let advanced = self.advance_by_zero.makes(unlike);
        ByNumber {
            advance_by_zero: self.advance_by_zero,
            advance_by_zero_then_next: advanced,
            advance_by: advanced,
            ..ByNumber::ALIKE
        }
    }

    fn below_take_of_one(self) -> Self {
        ByNumber {
            nth: self.nth_zero.max(self.nth),
            ..self
        }
    }

    fn below_options(self, fold: Compared) -> Self {
        ByNumber {
            advance_by_zero: self.advance_by_zero,
            advance_by_zero_then_next: self.advance_by_zero_then_next,
            advance_by: fold,
            nth_zero: self.advance_by_zero_then_next,
            nth: fold,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct OneByOne {
    next: Compared,
    at_first: ByNumber,
    after_end: ByNumber,
    fold: Compared,
    next_then_fold: Compared,
    count: Compared,
}

impl OneByOne {
    pub(crate) const ALIKE: Self = OneByOne {
        next: Compared::Alike,
        at_first: ByNumber::ALIKE,
        after_end: ByNumber::ALIKE,
        fold: Compared::Alike,
        next_then_fold: Compared::Alike,
        count: Compared::Alike,
    };

    fn or(self, other: Self) -> Self {
        OneByOne {
            next: self.next.max(other.next),
            at_first: self.at_first.or(other.at_first),
            after_end: self.after_end.or(other.after_end),
            fold: self.fold.max(other.fold),
            next_then_fold: self.next_then_fold.max(other.next_then_fold),
            count: self.count.max(other.count),
        }
    }

    pub(crate) fn of_reversed_range(self) -> Self {
        OneByOne {
            at_first: ByNumber {
                nth_zero: Compared::Reversed,
                nth: Compared::Reversed,
                ..self.at_first
            },
            ..self
        }
    }

    pub(crate) fn asked(self) -> Self {
        OneByOne {
            at_first: self.at_first.or(self.after_end),
            ..self
        }
    }

    pub(crate) fn lent(self) -> Self {
        OneByOne {
            count: self.fold,
            ..self.asked()
        }
    }

    pub(crate) fn stepped(self) -> Self {
        OneByOne {
            at_first: ByNumber {
                advance_by: self.fold,
                nth: self.fold,
                ..ByNumber::ALIKE
            },
            after_end: ByNumber::ALIKE,
            count: self.fold,
            ..self
        }
    }

    pub(crate) fn searched(self) -> Self {
        OneByOne {
            next: self.next.max(self.fold),
            ..self.stepped()
        }
    }

    pub(crate) fn skipped(self, after: AfterEnd, passed: Passed) -> Self {
        let ByNumber {
            advance_by,
            nth_zero,
            nth,
            ..
        } = self.at_first;
        let asked_again = Heard::after_end(after).makes(Compared::EndAskedTwice);
        let by = |nth_before: Compared| OneByOne {
            next: self.next,
            at_first: ByNumber {
                advance_by_zero: Heard::before_end(after),
                advance_by_zero_then_next: asked_again.max(advance_by),
                advance_by,
                nth_zero: nth,
                nth,
            },
            after_end: self.after_end,
            fold: nth_before.max(self.next_then_fold),
            next_then_fold: nth.max(self.next_then_fold),
            count: nth_before.max(self.count),
        };
        match passed {
            Passed::Nothing => self,
            Passed::One => by(nth_zero),
            Passed::More => by(nth),
            Passed::Unknown => self.or(by(nth_zero.max(nth))),
        }
    }

    pub(crate) fn spaced(self) -> Self {
        OneByOne {
            at_first: ByNumber {
                nth: self.at_first.nth,
                ..ByNumber::ALIKE
            },
            ..OneByOne::ALIKE
        }
    }

    pub(crate) fn taken(self, count: Passed) -> Self {
        let empty = OneByOne {
            at_first: self.at_first.below_empty(Compared::BelowEmptyTake),
            after_end: self.at_first.below_empty(Compared::BelowEmptyTake),
            ..OneByOne::ALIKE
        };
        let used_up = self.after_end.below_empty(Compared::BelowEmptyTake);
        let by = |at_first: ByNumber| OneByOne {
            at_first,
            after_end: self.after_end.below_take_of_one().or(used_up),
            count: self.at_first.advance_by,
            ..self
        };
        match count {
            Passed::Nothing => empty,
            Passed::One => by(self.at_first.below_take_of_one()),
            Passed::More => by(self.at_first),
            Passed::Unknown => empty.or(by(self.at_first.below_take_of_one())),
        }
    }

    pub(crate) fn asked_before(self, from_both_ends: FromBothEnds) -> Self {
        let from_both_ends = match from_both_ends {
            FromBothEnds::Alike => Compared::Alike,
            FromBothEnds::Unequal => Compared::FromBothEnds,
        };
        OneByOne {
            next: self.next.max(from_both_ends),
            ..self
        }
    }

    pub(crate) fn skipped_from_end(self) -> Self {
        let empty = self
            .at_first
            .or(self.after_end)
            .below_empty(Compared::EmptyByNumber);
        OneByOne {
            at_first: self.at_first.or(empty),
            ..self
        }
    }

    pub(crate) fn spaced_from_end(self) -> Self {
        OneByOne {
            next: self.next.max(self.at_first.nth),
            ..self.spaced()
        }
    }

    pub(crate) fn taken_from_end(
        self,
        (after, when_empty): (AfterEnd, Heard),
        count: Passed,
    ) -> Self {
        let heard = Heard::before_end(after);
        let emptied = heard.makes(Compared::EmptyByNumber);
        let empty = ByNumber {
            advance_by_zero: heard,
            advance_by_zero_then_next: emptied,
            advance_by: emptied,
            nth_zero: emptied,
            nth: emptied,
        };
        let past = Heard::at_end(after).makes(Compared::PastTake);
        let ByNumber {
            advance_by_zero_then_next,
            advance_by,
            nth,
            ..
        } = self.at_first;
        let fold = self.next_then_fold.max(past);
        let given = OneByOne {
            next: self.next.max(nth),
            at_first: ByNumber {
                advance_by_zero: heard,
                advance_by_zero_then_next,
                advance_by: advance_by.max(past),
                nth_zero: Compared::Alike,
                nth: when_empty.makes(Compared::EmptyByNumber),
            },
            after_end: empty,
            fold,
            next_then_fold: fold,
            count: fold,
        };
        let nothing = OneByOne {
            at_first: empty,
            after_end: empty,
            ..OneByOne::ALIKE
        };
        match count {
            Passed::Nothing => nothing,
            Passed::One | Passed::More => given,
            Passed::Unknown => given.or(nothing),
        }
    }

    pub(crate) fn zipped_from_end(self, right: Self) -> Self {
        OneByOne {
            next: self.next.max(right.next),
            ..OneByOne::ALIKE
        }
    }

    pub(crate) fn chained_from_end(self, after: AfterEnd, first: Self) -> Self {
        let asked_again = Heard::after_end(after).makes(Compared::EndAskedTwice);
        let chained = self.chained(first);
        OneByOne {
            next: chained.next.max(asked_again),
            ..chained
        }
    }

    pub(crate) fn is_alike_after_end(self) -> bool {
        self.after_end == ByNumber::ALIKE
    }

    pub(crate) fn chained(self, second: Self) -> Self {
        let (first, other) = (self.at_first, second.at_first);
        OneByOne {
            next: self.next.max(second.next),
            at_first: ByNumber {
                advance_by_zero: first.advance_by_zero,
                advance_by_zero_then_next: first.advance_by_zero_then_next,
                advance_by: first.advance_by.max(other.advance_by),
                nth_zero: first.advance_by_zero_then_next.max(other.nth_zero),
                nth: first.advance_by.max(other.nth_zero).max(other.nth),
            },
            after_end: second.after_end,
            fold: self.fold.max(second.fold),
            next_then_fold: self.next_then_fold.max(second.fold),
            count: self.count.max(second.count),
        }
    }

    pub(crate) fn flattened(self, after: AfterEnd, inner: Self) -> Self {
        let after_end = Heard::after_end(after);
        let asked_again = after_end.makes(Compared::EndAskedTwice);
        let by_zero = asked_again
            .max(self.fold)
            .max(inner.at_first.advance_by_zero_then_next);
        let by_more = self.fold.max(inner.at_first.advance_by);
        OneByOne {
            next: self.next.max(inner.next),
            at_first: ByNumber {
                advance_by_zero: Heard::before_end(after).max(inner.at_first.advance_by_zero),
                advance_by_zero_then_next: by_zero,
                advance_by: by_more,
                nth_zero: by_zero,
                nth: by_more,
            },
            after_end: ByNumber {
                advance_by_zero: after_end,
                advance_by_zero_then_next: asked_again,
                nth_zero: asked_again,
                ..ByNumber::ALIKE
            },
            fold: self.fold.max(inner.fold),
            next_then_fold: self.next_then_fold.max(inner.fold),
            count: self.fold.max(inner.count),
        }
    }

    pub(crate) fn flattened_options(self) -> Self {
        OneByOne {
            at_first: self.at_first.below_options(self.fold),
            after_end: self.after_end.below_options(Compared::Alike),
            count: self.fold,
            ..self
        }
    }

    pub(crate) fn refused(self, asks: Asks) -> Option<&'static str> {
        let ByNumber { nth_zero, nth, .. } = self.at_first;
        let again = self.asked().at_first;
        let compared = self.next.max(match asks {
            Asks::InSteps
            | Asks::Again
            | Asks::Skipping(Passed::Nothing)
            | Asks::Spacing(Passed::Nothing) => Compared::Alike,
            Asks::AtOnce => self.fold,
            Asks::NextThenAtOnce => self.next_then_fold,
            Asks::Counting => self.count,
            Asks::Skipping(Passed::One | Passed::More | Passed::Unknown)
            | Asks::ByNumber(Passed::One | Passed::More) => nth,
            Asks::Spacing(Passed::One) => again.nth_zero,
            Asks::Spacing(Passed::More) => nth_zero.max(again.nth),
            Asks::Spacing(Passed::Unknown) => again.nth_zero.max(again.nth),
            Asks::ByNumber(Passed::Nothing) => nth_zero,
            Asks::ByNumber(Passed::Unknown) => nth_zero.max(nth),
        });
        match compared {
            Compared::Alike => None,
            Compared::Reversed => {
                Some("range in place that may be reversed and is asked by number by")
            }
            Compared::BelowEmptyTake => {
                Some("take that may give no values over a skip, take, flat_map or flatten before")
            }
            Compared::EndAskedTwice => Some("zip or map_while that is asked at its end twice by"),
            Compared::PastTake => {
                Some("take from the end over a reversed zip or step_by that is asked at its end by")
            }
            Compared::EmptyByNumber => {
                Some("take or skip that may give no values and is asked by number from its end by")
            }
            Compared::FromBothEnds => Some(
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
            ),
        }
    }
}

impl Heard {
    pub(crate) fn before_end(after: AfterEnd) -> Self {
        match after {
            AfterEnd::Unheard => Heard::Nothing,
            AfterEnd::Silent
            | AfterEnd::Once
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Counted
            | AfterEnd::Unequal => Heard::Something,
        }
    }

    fn at_end(after: AfterEnd) -> Self {
        match after {
            AfterEnd::Once => Heard::Something,
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Counted
            | AfterEnd::Unequal => Heard::after_end(after),
        }
    }

    fn after_end(after: AfterEnd) -> Self {
        match after {
            AfterEnd::Unheard | AfterEnd::Silent | AfterEnd::Once => Heard::Nothing,
            AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Counted
            | AfterEnd::Unequal => Heard::Something,
        }
    }

    fn makes(self, compared: Compared) -> Compared {
        match self {
            Heard::Nothing => Compared::Alike,
            Heard::Something => compared,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_resolve_with_empty_take_over_flat_map_then_returns_error_if_rust_asks_below_it() {
        let cases = [
            ("F.take(n)\n.count()", None),
            ("F.take(0)\n.count()", None),
            ("F.take(2).take(n)\n.count()", None),
            ("F.take(1).take(2)\n.count()", None),
            ("v.iter().take(n).take(n)\n.count()", None),
            ("F.map(|x| x).take(n).take(n)\n.count()", None),
            ("F.cloned().take(n).take(n)\n.count()", None),
            ("F.take(n).map(|x| x).take(n)\n.count()", None),
            ("F.take(n).cloned().take(n)\n.count()", None),
            ("F.zip(v).take(n).take(n)\n.count()", None),
            ("F.filter(|x| true).take(n).take(n)\n.count()", None),
            ("F.take(n).take(n)\n.last()", None),
            ("F.take(n).take(n)\n.nth(n)", None),
            ("F.take(n).take(n)\n.skip(n).next()", None),
            ("F.take(n).take(n)\n.count()", Some("count")),
            ("F.take(0).take(2)\n.count()", Some("count")),
            ("F.take(2).take(n).take(2)\n.count()", Some("count")),
            ("F.take(n).take(2).take(2)\n.count()", Some("count")),
            (
                "F.take(n).copied().enumerate().skip(1).take(n)\n.count()",
                Some("count"),
            ),
            ("v.iter().chain(F.take(n)).take(n)\n.count()", Some("count")),
            ("v.iter().chain(F).take(n).take(n)\n.count()", None),
            ("F.chain(v).take(n).take(n)\n.count()", Some("count")),
            ("O.flatten().take(n).take(n)\n.count()", Some("count")),
            ("O.take(n).flatten()\n.nth(0)", Some("nth")),
            ("v.iter().map(|x| Some(x)).take(n).flatten()\n.nth(0)", None),
            ("v.iter().flat_map(|x| v.iter().take(n))\n.nth(1)", None),
            ("v.iter().flat_map(|x| F.take(2))\n.nth(1)", None),
            ("v.iter().flat_map(|x| F.take(n))\n.nth(1)", Some("nth")),
            (
                "v.iter().flat_map(|x| F.take(n)).take(2)\n.count()",
                Some("count"),
            ),
            ("F.take(2).chain(v)\n.skip(1).next()", None),
            ("F.take(n).chain(v)\n.collect::<Vec<_>>()", None),
            ("F.take(n).chain(v)\n.skip(0).next()", None),
            ("F.take(n).chain(v)\n.sum::<u8>()", None),
            ("F.take(n).chain(v)\n.skip(1).next()", Some("skip")),
            ("F.take(n).chain(v)\n.nth(1)", Some("nth")),
            ("F.take(n).take(0).chain(v)\n.nth(1)", Some("nth")),
            ("F.take(n).skip(1).chain(v)\n.nth(0)", Some("nth")),
            ("F.take(n).chain(v).take(2)\n.count()", Some("count")),
            (
                "vec![M].into_iter().flatten().skip(1).take(n).take(n)\n.count()",
                Some("count"),
            ),
            ("F.take(0).take(0).chain(v)\n.nth(1)", Some("nth")),
            ("v.iter().take(0).take(0).chain(v)\n.nth(1)", None),
            ("v.iter().take(0).take(2)\n.count()", None),
            (
                "vec![F].into_iter().flatten().take(n).take(n)\n.count()",
                Some("count"),
            ),
            ("v.iter().chain(F.take(n))\n.nth(1)", None),
            ("v.iter().chain(F.take(n)).chain(v)\n.nth(1)", Some("nth")),
            ("v.iter().chain(F.take(n).chain(v))\n.nth(1)", Some("nth")),
            (
                "{ let mut i = F.take(2); i.by_ref().take(2)\n.count() }",
                None,
            ),
            (
                "{ let mut i = O.take(n).flatten().take(2); i\n.nth(1) }",
                Some("nth"),
            ),
            (
                "{ let mut i = O.take(n).flatten().take(1); i.by_ref().take(1)\n.count() }",
                Some("count"),
            ),
            (
                "{ let mut i = O.take(2).flatten().take(1); i.by_ref().take(1)\n.count() }",
                None,
            ),
            (
                "{ let mut i = O.take(1).flatten().take(2); i\n.nth(1) }",
                None,
            ),
            (
                "{ let mut i = v.iter().chain(F.take(0)).skip(1); i.by_ref().chain(v)\n.nth(0); }",
                Some("nth"),
            ),
            (
                "{ let mut i = v.iter().map(|x| Some(x)).chain(O.take(n)).flatten(); i.by_ref().chain(v)\n.nth(0); }",
                Some("nth"),
            ),
            (
                "{ let mut i = v.iter().map(|x| Some(x)).chain(O).flatten(); i.by_ref().chain(v)\n.nth(0); }",
                None,
            ),
            (
                "{ let mut i = v.iter().chain(F.take(n)); i.by_ref().chain(v)\n.nth(0); }",
                Some("nth"),
            ),
            (
                "{ let mut i = v.iter().chain(F.take(2)); i.by_ref().chain(v)\n.nth(0); }",
                None,
            ),
            (
                "{ let mut i = v.iter().chain(F.take(0)).take(n); i.by_ref().chain(v)\n.nth(0); }",
                Some("nth"),
            ),
            (
                "{ let mut i = v.iter().chain(F.take(n)); i\n.nth(0); }",
                None,
            ),
            (
                "{ let mut i = v.iter().map(|x| Some(x)).chain(O.take(n)).flatten(); i\n.nth(0); }",
                Some("nth"),
            ),
            (
                "{ let mut i = v.iter().chain(M.flat_map(|x| v)); i.by_ref().take(0).take(2)\n.count() }",
                None,
            ),
            (
                "{ let mut i = v.iter().chain(M.zip(v).flat_map(|x| v)); i.by_ref().take(0).take(2)\n.count() }",
                Some("count"),
            ),
            (
                "{ let mut i = F.take(n); i.by_ref().take(2)\n.count() }",
                Some("count"),
            ),
            (
                "{ let mut i = F.take(2); i.by_ref().chain(v)\n.nth(1); }",
                None,
            ),
            (
                "{ let mut i = F.take(n); i.by_ref().chain(v)\n.nth(1); }",
                Some("nth"),
            ),
            ("{ let mut i = F; i.by_ref().take(2)\n.count() }", None),
            (
                "{ let mut i = F; i.by_ref().take(n).take(2)\n.count() }",
                Some("count"),
            ),
            ("v.iter().skip(1).take(n).take(n)\n.count()", None),
            ("M.take(n).take(n)\n.count()", None),
            ("M.skip(1).take(n)\n.count()", None),
            ("M.skip(1).take(n).take(n)\n.count()", Some("count")),
            (
                "v.iter().chain(v).cloned().skip(1).take(n).take(n)\n.count()",
                Some("count"),
            ),
            ("M.zip(v).skip(1).take(n).take(n)\n.count()", Some("count")),
            (
                "v.iter().zip(M).skip(1).take(n).take(n)\n.count()",
                Some("count"),
            ),
            ("v.iter().zip(v).skip(1).take(n).take(n)\n.count()", None),
            ("M.skip(1).take(n).chain(v)\n.skip(1).next()", Some("skip")),
            ("M.skip(1).take(2).chain(v)\n.skip(1).next()", None),
            ("v.iter().skip(1).take(n).chain(v)\n.skip(1).next()", None),
            (
                "vec![w.clone()].iter().flatten().take(n).chain(v)\n.skip(1).next()",
                None,
            ),
            ("vec![w].iter().flatten().take(n).take(n)\n.count()", None),
            (
                "vec![w].iter().filter(|x| true).flatten().take(n).take(n)\n.count()",
                Some("count"),
            ),
            (
                "vec![Some(1)].iter().flatten().skip(1).take(n).take(n)\n.count()",
                None,
            ),
            (
                "M.map(|x| Some(x)).flatten().take(n).take(n)\n.count()",
                None,
            ),
            (
                "M.map(|x| Some(x)).skip(1).flatten().take(n).take(n)\n.count()",
                Some("count"),
            ),
            (
                "{ let mut i = v.iter(); i.by_ref().skip(1).take(n).take(n)\n.count() }",
                Some("count"),
            ),
            (
                "{ let mut i = v.iter(); i.by_ref().take(n).take(n)\n.count() }",
                None,
            ),
        ];
        for (chain, name) in cases {
            let chain = chain.replace('F', "v.iter().flat_map(|x| v)");
            let chain = chain.replace('M', "v.iter().inspect(|x| {})");
            let chain = chain.replace('O', "v.iter().flat_map(|x| vec![Some(x)])");
            let source = format!("fn f(v: &[u8], w: Vec<u8>, n: usize) {{ {chain}; }}");
            let expected = name.map(|name| {
                let construct =
                    "take that may give no values over a skip, take, flat_map or flatten before";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}");
        }
    }

    #[test]
    fn when_resolve_with_flat_map_or_skip_over_zip_then_returns_error_if_rust_asks_for_the_end_twice()
     {
        let by_fold = Some("sum");
        let by_max = Some("max");
        let by_collect = Some("collect");
        let by_skip = Some("skip");
        let by_nth = Some("nth");
        let cases = [
            ("F\n.skip(1).next()", None),
            ("F\n.skip(1).collect::<Vec<_>>()", None),
            ("F.skip(1).skip(1).take(1)\n.next()", None),
            ("F\n.map(|x| x).skip(1).sum::<u8>()", None),
            ("F\n.filter(|x| true).skip(1).sum::<u8>()", None),
            ("F.flat_map(|x| Some(x))\n.skip(1).sum::<u8>()", None),
            ("F.chain(v)\n.skip(1).next()", None),
            (
                "v.iter().map(|x| x).zip(F.skip(1)).map(|p| p.0)\n.sum::<u8>()",
                None,
            ),
            ("F.skip(1).zip(v).map(|p| p.0)\n.sum::<u8>()", None),
            (
                "vec![v].iter().flatten().zip(s.chars()).flat_map(|x| vec![x.0]).skip(1)\n.sum::<u8>()",
                None,
            ),
            (
                "vec![a].iter().map(|x| *x).flatten().zip(s.chars()).flat_map(|x| vec![x.0]).skip(1)\n.sum::<u8>()",
                by_fold,
            ),
            ("Z.map(|x| x.0)\n.skip(1).sum::<u8>()", None),
            ("Z.flat_map(|x| Some(x.0))\n.skip(1).sum::<u8>()", None),
            ("w.flat_map(|x| vec![1])\n.skip(1).sum::<u8>()", None),
            (
                "v.iter().map_while(|x| Some(1)).flat_map(|x| vec![x])\n.skip(1).sum::<u8>()",
                None,
            ),
            ("F.map(|x| x)\n.nth(1)", None),
            ("w.flat_map(|x| vec![1])\n.nth(1)", None),
            ("F\n.nth(1)", None),
            ("F\n.nth(0)", by_nth),
            ("F\n.nth(v.len())", by_nth),
            ("F\n.map(|x| x).nth(0)", None),
            (
                "w.flat_map(|x| v.clone().into_iter().chain(F))\n.nth(1)",
                None,
            ),
            (
                "w.flat_map(|x| v.clone().into_iter().chain(F))\n.nth(0)",
                None,
            ),
            (
                "v.into_iter().chain(F).chain(a.iter().copied())\n.nth(1)",
                None,
            ),
            (
                "v.into_iter().chain(F).chain(a.iter().copied())\n.nth(0)",
                None,
            ),
            ("O.flatten()\n.nth(1)", None),
            ("O.flatten()\n.nth(0)", by_nth),
            (
                "v.into_iter().map(|x| Some(x)).chain(O).flatten()\n.nth(1)",
                None,
            ),
            ("F\n.skip(2).sum::<u8>()", None),
            ("F\n.skip(0).sum::<u8>()", None),
            ("F.skip(v.len())\n.sum::<u8>()", by_fold),
            ("F.skip(2)\n.nth(0)", None),
            ("F.skip(1).skip(0)\n.sum::<u8>()", by_fold),
            ("F.skip(1).map(|x| x)\n.skip(0).next()", None),
            ("F.skip(1).map(|x| x)\n.skip(2).next()", by_skip),
            ("O.skip(1).flatten()\n.skip(2).next()", by_skip),
            ("O.skip(1).flatten()\n.sum::<u8>()", by_fold),
            (
                "v.clone().into_iter().chain(F).chain(F.skip(1))\n.next()",
                None,
            ),
            (
                "v.clone().into_iter().chain(v.into_iter().chain(F)).chain(F.skip(1))\n.sum::<u8>()",
                by_fold,
            ),
            (
                "F.skip(1).chain(v.into_iter().chain(F))\n.skip(1).next()",
                by_skip,
            ),
            ("v.into_iter().chain(F)\n.skip(0).next()", None),
            ("v.into_iter().chain(F)\n.nth(1)", by_nth),
            ("F.skip(1)\n.nth(1)", None),
            ("F.skip(1).map(|x| x)\n.nth(1)", by_nth),
            ("F.skip(1)\n.sum::<u8>()", by_fold),
            ("F.enumerate().skip(1).map(|x| x.1)\n.sum::<u8>()", by_fold),
            ("F.take(1)\n.skip(1).sum::<u8>()", by_skip),
            ("F.take(2).skip(1)\n.sum::<u8>()", by_fold),
            ("F.skip(1).take(1)\n.sum::<u8>()", by_fold),
            ("F.skip(1).skip(1)\n.sum::<u8>()", None),
            ("F.skip(1).chain(v)\n.sum::<u8>()", by_fold),
            ("F.skip(1).chain(F.skip(1))\n.sum::<u8>()", by_fold),
            ("F.take(1)\n.nth(5)", by_nth),
            ("F.take(v.len())\n.skip(5).next()", by_skip),
            ("F.take(2)\n.nth(5)", None),
            ("F.take(0)\n.nth(5)", None),
            ("F.take(2)\n.skip(5).next()", None),
            ("v.into_iter().chain(F).take(2)\n.nth(5)", by_nth),
            ("{ let mut i = F; i\n.nth(5) }", None),
            (
                "{ let mut i = F.skip(1); i.by_ref()\n.skip(1).next() }",
                None,
            ),
            ("{ let mut i = F.skip(1); i.by_ref()\n.next() }", None),
            ("{ let mut i = F.skip(1); i\n.nth(1) }", None),
            ("{ let mut i = F.skip(1); i\n.nth(0) }", by_nth),
            ("{ let mut i = F.skip(1).enumerate(); i\n.nth(0); }", by_nth),
            (
                "{ let mut i = v.into_iter().chain(F.skip(1)); i\n.nth(0) }",
                by_nth,
            ),
            (
                "{ let mut i = v.into_iter().chain(F); i.by_ref().chain(vec![])\n.nth(0) }",
                by_nth,
            ),
            ("{ let mut i = O.skip(1).flatten(); i\n.nth(0) }", by_nth),
            ("{ let mut i = F.skip(1).map(|x| x); i\n.nth(0) }", None),
            ("F.skip(1).chain(v).take(1)\n.skip(1).next()", by_skip),
            ("F.skip(1).chain(v).take(1)\n.skip(2).next()", by_skip),
            ("F.skip(1).chain(v).take(v.len())\n.skip(2).next()", by_skip),
            ("F.skip(1).chain(v).take(2)\n.skip(1).next()", None),
            ("F.skip(1).chain(v)\n.skip(1).next()", None),
            (
                "w.flat_map(|x| F.skip(1)).take(1)\n.skip(1).next()",
                by_skip,
            ),
            ("w.flat_map(|x| F.skip(1))\n.skip(1).next()", None),
            (
                "v.clone().into_iter().chain(F.skip(1).chain(v))\n.skip(1).next()",
                by_skip,
            ),
            ("Z.skip(3)\n.nth(0)", None),
            ("Z.map(|x| x.0).skip(3).chain(v)\n.nth(1)", None),
            ("Z.map(|x| x.0).skip(3).chain(v)\n.nth(0)", by_nth),
            ("Z.map(|x| x.0).skip(0).chain(v)\n.nth(0)", None),
            ("Z.map(|x| x.0).skip(3).map(|x| x).chain(v)\n.nth(0)", None),
            ("Z.map(|x| x.0).skip(3).skip(1).chain(v)\n.nth(0)", by_nth),
            ("v.into_iter().chain(Z.map(|x| x.0).skip(3))\n.nth(0)", None),
            ("v.iter().copied().skip(3).chain(v)\n.nth(0)", None),
            ("Z.map(|x| Some(x.0)).skip(3).flatten()\n.nth(0)", by_nth),
            ("w.flat_map(|x| Z.skip(3))\n.nth(0)", by_nth),
            (
                "w.flat_map(|x| Z.skip(3)).map(|x| x.0).skip(1)\n.sum::<u8>()",
                None,
            ),
            (
                "w.flat_map(|x| Z.map(|x| x.0).skip(3)).skip(1)\n.sum::<u8>()",
                by_fold,
            ),
            ("v.into_iter().chain(F.skip(1))\n.sum::<u8>()", by_fold),
            ("F.skip(1).inspect(|x| {})\n.sum::<u8>()", by_fold),
            ("F.skip(1).map(|x| 1)\n.sum::<u8>()", by_fold),
            (
                "a.iter().cloned().zip(s.chars()).flat_map(|x| &v).skip(1).cloned()\n.sum::<u8>()",
                by_fold,
            ),
            ("F.skip(1).flat_map(|x| Some(x))\n.sum::<u8>()", by_fold),
            ("F.skip(1).flat_map(|x| vec![x])\n.sum::<u8>()", by_fold),
            (
                "Z.flat_map(|x| vec![Some(x.0)]).flatten().skip(1)\n.sum::<u8>()",
                by_fold,
            ),
            ("w.flat_map(|x| F).skip(1)\n.sum::<u8>()", by_fold),
            ("w.flat_map(|x| F.skip(1))\n.sum::<u8>()", by_fold),
            ("F.skip(1)\n.max()", None),
            ("F.skip(1)\n.min_by_key(|x| *x)", None),
            ("F.skip(1).skip(1)\n.max()", None),
            ("F.skip(1).map(|x| 1)\n.skip(0).max()", None),
            ("F.skip(1).chain(v)\n.max()", None),
            ("F.skip(1).flat_map(|x| Some(x))\n.max()", None),
            ("F\n.max()", None),
            ("v.into_iter().chain(F)\n.max()", None),
            ("{ let mut i = F.skip(1); i.by_ref()\n.max() }", None),
            ("v.into_iter().chain(F.skip(1))\n.max()", by_max),
            ("v.into_iter().chain(F.skip(1)).map(|x| 1)\n.max()", by_max),
            ("v.into_iter().chain(F.skip(1).map(|x| x))\n.max()", by_max),
            ("F.skip(1).map(|x| x).chain(F.skip(1))\n.max()", by_max),
            ("F.skip(1).map(|x| x).chain(v)\n.max()", None),
            (
                "v.into_iter().chain(F.skip(1).chain(a.iter().copied()))\n.max()",
                by_max,
            ),
            ("v.into_iter().chain(F.skip(1)).skip(1)\n.max()", by_max),
            ("w.flat_map(|x| F.skip(1))\n.max()", by_max),
            ("w.flat_map(|x| F.skip(1)).skip(1)\n.max()", by_max),
            ("F.skip(1).chain(F.skip(1)).map(|x| 1)\n.max()", by_max),
            ("F.skip(1).map(|x| 'a')\n.collect::<String>()", by_collect),
            ("F.skip(1).map(|x| &'a')\n.collect::<String>()", by_collect),
            ("F.skip(1).map(|x| \"a\")\n.collect::<String>()", by_collect),
            (
                "F.skip(1).map(|x| x.to_string())\n.collect::<String>()",
                None,
            ),
            (
                "{ let mut t = String::new(); t.extend(\nF.skip(1).map(|x| x.to_string())) }",
                Some("extend"),
            ),
            (
                "v.into_iter().chain(F.skip(1)).map(|x| x.to_string())\n.collect::<String>()",
                by_collect,
            ),
            (
                "Z.map(|x| vec![x.0]).flatten().skip(1)\n.sum::<u8>()",
                by_fold,
            ),
            ("v.into_iter().chain(F)\n.skip(1).next()", by_skip),
            (
                "v.into_iter().chain(F.enumerate().map(|x| x.1))\n.skip(1).next()",
                None,
            ),
            (
                "v.into_iter().enumerate().chain(F.enumerate()).take(1)\n.skip(1).next()",
                by_skip,
            ),
        ];
        for (chain, refused) in cases {
            let flat = "Z.flat_map(|x| vec![x.0])";
            let zip = "a.iter().map(|x| *x).zip(s.chars())";
            let options = "Z.flat_map(|x| vec![Some(x.0)])";
            let chain = chain
                .replace('F', flat)
                .replace('O', options)
                .replace('Z', zip);
            let source = format!(
                "fn f(v: Vec<u8>, a: &[u8], s: &str) {{ let w = a.iter().map(|x| *x); {chain}; }}"
            );
            let expected = refused.map(|name| {
                let construct = "zip or map_while that is asked at its end twice by";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}");
        }
    }

    #[test]
    fn when_resolve_with_ways_to_ask_through_adapters_then_returns_error_if_rust_asks_for_the_end_twice()
     {
        let cases = [
            ("V.chain(F)\n.nth(0)", Some("nth")),
            ("F.chain(V).chain(V)\n.nth(0)", Some("nth")),
            ("O.flatten().chain(V)\n.nth(0)", Some("nth")),
            ("F.flat_map(|x| Some(x)).chain(V)\n.nth(0)", None),
            ("V.flat_map(|x| Some(x)).chain(V)\n.nth(0)", None),
            ("F.skip(1).map(|x| x).chain(V)\n.nth(1)", Some("nth")),
            (
                "F.skip(1).flat_map(|x| Some(x)).chain(V)\n.nth(1)",
                Some("nth"),
            ),
            ("V.chain(F.skip(1)).skip(1)\n.last()", Some("last")),
            ("V.flat_map(|x| Some(x))\n.last()", None),
            ("V.chain(F.skip(1)).chain(V)\n.max()", Some("max")),
            (
                "V.chain(F.skip(1)).flat_map(|x| vec![x])\n.max()",
                Some("max"),
            ),
            (
                "V.chain(F.skip(1)).flat_map(|x| Some(x))\n.max()",
                Some("max"),
            ),
            ("V.skip(1)\n.count()", None),
            ("V.chain(V)\n.count()", None),
            ("V.flat_map(|x| Some(x))\n.count()", None),
            ("F.skip(1).map(|x| x)\n.count()", Some("count")),
            ("F.skip(1).chain(V)\n.count()", Some("count")),
            ("V.chain(F.skip(1))\n.count()", Some("count")),
            ("V\n.step_by(2).next()", None),
            ("F\n.step_by(0).next()", None),
            ("F\n.step_by(1).next()", Some("step_by")),
            ("F\n.step_by(2).next()", Some("step_by")),
            ("F.map(|x| x)\n.step_by(2).next()", None),
            ("F.skip(1)\n.step_by(0).next()", None),
            ("F.skip(1)\n.step_by(1).next()", Some("step_by")),
            ("F.skip(1)\n.step_by(2).next()", None),
            ("F.skip(1).map(|x| x)\n.step_by(1).next()", None),
            ("F.skip(1).map(|x| x)\n.step_by(2).next()", Some("step_by")),
            ("F.skip(1).map(|x| x).step_by(1)\n.nth(0)", None),
            ("F.skip(1).map(|x| x).step_by(1)\n.nth(1)", Some("nth")),
            ("F.skip(1).map(|x| x).step_by(1)\n.last()", None),
            (
                "{ let mut i = F.skip(1).map(|x| x).step_by(1); i\n.nth(1) }",
                Some("nth"),
            ),
            ("V.chain(F.skip(1)).skip(1)\n.count()", Some("count")),
            ("F.skip(1).flat_map(|x| vec![x])\n.count()", Some("count")),
            ("F.skip(1).flat_map(|x| Some(x))\n.count()", Some("count")),
            ("V.flat_map(|x| F.skip(1))\n.count()", Some("count")),
            ("{ let mut i = V; i.by_ref()\n.count() }", None),
            (
                "{ let mut i = F.skip(1); i.by_ref()\n.count() }",
                Some("count"),
            ),
            ("{ let mut i = V; i.by_ref().chain(V)\n.nth(0) }", None),
            (
                "{ let mut i = Z.map(|x| x.0).skip(3); i.by_ref().chain(V)\n.nth(0) }",
                Some("nth"),
            ),
            ("{ let mut i = V.skip(1); i\n.nth(0) }", None),
            ("{ let mut i = V.chain(V); i\n.nth(0) }", None),
            ("{ let mut i = F.chain(V).skip(1); i\n.nth(0) }", None),
            ("{ let mut i = F.chain(V); i\n.nth(0) }", Some("nth")),
            ("{ let mut i = V.flat_map(|x| vec![x]); i\n.nth(0) }", None),
            ("{ let mut i = V.flat_map(|x| Some(x)); i\n.nth(0) }", None),
            (
                "{ let mut i = V.map(|x| Some(x)).chain(O).flatten(); i\n.nth(0) }",
                Some("nth"),
            ),
        ];
        for (chain, refused) in cases {
            let chain = chain
                .replace('F', "Z.flat_map(|x| vec![x.0])")
                .replace('O', "Z.flat_map(|x| vec![Some(x.0)])")
                .replace('Z', "V.map(|x| x).zip(s.chars())")
                .replace('V', "v.iter().copied()");
            let source = format!("fn f(v: &[u8], s: &str) {{ {chain}; }}");
            let expected = refused.map(|name| {
                let construct = "zip or map_while that is asked at its end twice by";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}");
        }
    }

    #[test]
    fn when_resolve_with_number_that_is_not_known_then_returns_error_if_any_number_is_refused() {
        let sources = [
            "V",
            "P",
            "F",
            "V.chain(F)",
            "F.skip(1)",
            "F.skip(1).map(|x| x)",
            "V.chain(F.skip(1))",
            "O.take(n).flatten().take(2)",
        ];
        let asks = [
            "count()",
            "last()",
            "max()",
            "nth(0)",
            "nth(1)",
            "chain(V).nth(0)",
            "chain(V).nth(1)",
            "take(0).chain(V).nth(1)",
            "step_by(2).next()",
            "step_by(1).nth(1)",
        ];
        for source in sources {
            for ask in asks {
                for chain in [
                    format!("{source}.skip(N).{ask}"),
                    format!("{source}.take(N).{ask}"),
                    format!("{source}.step_by(N).{ask}"),
                    format!("{{ let mut i = {source}.skip(N); i.{ask} }}"),
                ] {
                    let chain = chain
                        .replace('P', "V.flat_map(|x| vec![x])")
                        .replace('F', "V.map(|x| x).zip(s.chars()).flat_map(|x| vec![x.0])")
                        .replace('O', "V.flat_map(|x| vec![Some(x)])")
                        .replace('V', "v.iter().copied()");
                    let [unknown, zero, one, more] = ["n", "0", "1", "2"].map(|number| {
                        let chain = chain.replace('N', number);
                        let source = format!("fn f(v: &[u8], s: &str, n: usize) {{ {chain}; }}");
                        resolve(&parse(0, &source).unwrap().items.into()).is_err()
                    });
                    assert_eq!(unknown, zero || one || more, "{chain}");
                }
            }
        }
    }
}
