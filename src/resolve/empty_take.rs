use crate::resolve::after_end::{Asks, Passed};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum EmptyTake {
    Never,
    Flat,
    OnceUsedUp,
    Pulls,
    PullsByCount,
    PullsByNth,
}

impl EmptyTake {
    pub(crate) fn taken(self, count: Option<Passed>) -> Self {
        match (self, count) {
            (EmptyTake::Never, _) => EmptyTake::Never,
            (EmptyTake::Flat | EmptyTake::OnceUsedUp, Some(Passed::One | Passed::More)) => {
                EmptyTake::OnceUsedUp
            }
            (EmptyTake::Flat | EmptyTake::OnceUsedUp, None | Some(Passed::Unknown)) => {
                EmptyTake::Pulls
            }
            (EmptyTake::Pulls | EmptyTake::PullsByCount, _) => EmptyTake::PullsByCount,
            (EmptyTake::PullsByNth, _) => EmptyTake::PullsByNth,
        }
    }

    pub(crate) fn lent(self) -> Self {
        match self {
            EmptyTake::OnceUsedUp => EmptyTake::Pulls,
            EmptyTake::Never
            | EmptyTake::Flat
            | EmptyTake::Pulls
            | EmptyTake::PullsByCount
            | EmptyTake::PullsByNth => self,
        }
    }

    pub(crate) fn chained(self, second: Self) -> Self {
        second.max(self.advanced(self))
    }

    pub(crate) fn flattened(inner: Self) -> Self {
        inner.advanced(EmptyTake::Flat)
    }

    pub(crate) fn flattened_options(self) -> Self {
        self.advanced(self.min(EmptyTake::Flat))
    }

    fn advanced(self, otherwise: Self) -> Self {
        match self {
            EmptyTake::Never | EmptyTake::Flat | EmptyTake::OnceUsedUp => otherwise,
            EmptyTake::Pulls | EmptyTake::PullsByCount | EmptyTake::PullsByNth => {
                EmptyTake::PullsByNth
            }
        }
    }

    pub(crate) fn refused(self, asks: Asks) -> Option<&'static str> {
        let pulls = "flat_map or flatten below a take that may give no values before";
        match (self, asks) {
            (EmptyTake::PullsByCount | EmptyTake::PullsByNth, Asks::Counting)
            | (EmptyTake::PullsByNth, Asks::Skipping(Some(_)) | Asks::ByNumber(_)) => Some(pulls),
            (
                EmptyTake::Never
                | EmptyTake::Flat
                | EmptyTake::OnceUsedUp
                | EmptyTake::Pulls
                | EmptyTake::PullsByCount,
                Asks::Skipping(_) | Asks::ByNumber(_),
            )
            | (
                EmptyTake::Never | EmptyTake::Flat | EmptyTake::OnceUsedUp | EmptyTake::Pulls,
                Asks::Counting,
            )
            | (EmptyTake::PullsByNth, Asks::Skipping(None))
            | (_, Asks::InSteps | Asks::Again | Asks::AtOnce) => None,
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
        ];
        for (chain, name) in cases {
            let chain = chain.replace('F', "v.iter().flat_map(|x| v)");
            let chain = chain.replace('O', "v.iter().flat_map(|x| vec![Some(x)])");
            let source = format!("fn f(v: &[u8], n: usize) {{ {chain}; }}");
            let expected = name.map(|name| {
                let construct = "flat_map or flatten below a take that may give no values before";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}");
        }
    }
}
