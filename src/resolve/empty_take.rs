use crate::resolve::at_end::{Asks, Passed};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum EmptyTake {
    Silent,
    Seen,
    BelowTake,
    OnceUsedUp,
    Pulls,
    PullsByCount,
    PullsByNth,
}

impl EmptyTake {
    pub(crate) fn taken(self, count: Passed) -> Self {
        match (self, count) {
            (EmptyTake::Silent | EmptyTake::Seen | EmptyTake::PullsByNth, _) => self,
            (EmptyTake::BelowTake | EmptyTake::OnceUsedUp, Passed::One | Passed::More) => {
                EmptyTake::OnceUsedUp
            }
            (EmptyTake::BelowTake | EmptyTake::OnceUsedUp, Passed::Nothing | Passed::Unknown) => {
                EmptyTake::Pulls
            }
            (EmptyTake::Pulls | EmptyTake::PullsByCount, _) => EmptyTake::PullsByCount,
        }
    }

    pub(crate) fn lent(self) -> Self {
        match self {
            EmptyTake::Silent => EmptyTake::Seen,
            EmptyTake::OnceUsedUp => EmptyTake::Pulls,
            EmptyTake::Seen
            | EmptyTake::BelowTake
            | EmptyTake::Pulls
            | EmptyTake::PullsByCount
            | EmptyTake::PullsByNth => self,
        }
    }

    pub(crate) fn skipped(self) -> Self {
        match self {
            EmptyTake::Silent => EmptyTake::Silent,
            EmptyTake::Seen
            | EmptyTake::BelowTake
            | EmptyTake::OnceUsedUp
            | EmptyTake::Pulls
            | EmptyTake::PullsByCount
            | EmptyTake::PullsByNth => self.max(EmptyTake::BelowTake),
        }
    }

    pub(crate) fn zipped(self, other: Self) -> Self {
        self.max(other).min(EmptyTake::Seen)
    }

    pub(crate) fn chained(self, second: Self) -> Self {
        second.max(self.advanced(self))
    }

    pub(crate) fn flattened(self, inner: Self) -> Self {
        inner.advanced(match self {
            EmptyTake::Silent => inner.min(EmptyTake::BelowTake),
            EmptyTake::Seen
            | EmptyTake::BelowTake
            | EmptyTake::OnceUsedUp
            | EmptyTake::Pulls
            | EmptyTake::PullsByCount
            | EmptyTake::PullsByNth => EmptyTake::BelowTake,
        })
    }

    pub(crate) fn flattened_options(self) -> Self {
        self.advanced(self.min(EmptyTake::BelowTake))
    }

    fn advanced(self, otherwise: Self) -> Self {
        match self {
            EmptyTake::Silent | EmptyTake::Seen | EmptyTake::BelowTake | EmptyTake::OnceUsedUp => {
                otherwise
            }
            EmptyTake::Pulls | EmptyTake::PullsByCount | EmptyTake::PullsByNth => {
                EmptyTake::PullsByNth
            }
        }
    }

    pub(crate) fn refused(self, asks: Asks) -> Option<&'static str> {
        match (self, asks) {
            (EmptyTake::PullsByCount | EmptyTake::PullsByNth, Asks::Counting)
            | (
                EmptyTake::PullsByNth,
                Asks::Skipping(Passed::One | Passed::More | Passed::Unknown) | Asks::ByNumber(_),
            ) => Some("take that may give no values over a skip, flat_map or flatten before"),
            (
                EmptyTake::Silent
                | EmptyTake::Seen
                | EmptyTake::BelowTake
                | EmptyTake::OnceUsedUp
                | EmptyTake::Pulls
                | EmptyTake::PullsByCount,
                Asks::Skipping(_) | Asks::ByNumber(_),
            )
            | (
                EmptyTake::Silent
                | EmptyTake::Seen
                | EmptyTake::BelowTake
                | EmptyTake::OnceUsedUp
                | EmptyTake::Pulls,
                Asks::Counting,
            )
            | (EmptyTake::PullsByNth, Asks::Skipping(Passed::Nothing))
            | (_, Asks::InSteps | Asks::Again | Asks::AtOnce | Asks::NextThenAtOnce) => None,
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
            ("v.iter().chain(F).take(n).take(n)\n.count()", Some("count")),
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
            ("v.iter().chain(F.take(n))\n.nth(1)", None),
            ("v.iter().chain(F.take(n)).chain(v)\n.nth(1)", Some("nth")),
            ("v.iter().chain(F.take(n).chain(v))\n.nth(1)", Some("nth")),
            (
                "{ let mut i = F.take(2); i.by_ref().take(2)\n.count() }",
                Some("count"),
            ),
            (
                "{ let mut i = F.take(2); i.by_ref().chain(v)\n.nth(1); }",
                Some("nth"),
            ),
            ("{ let mut i = F; i.by_ref().take(2)\n.count() }", None),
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
                    "take that may give no values over a skip, flat_map or flatten before";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}");
        }
    }
}
