use crate::resolve::unknowns::{Asking, Way};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum AfterEnd {
    Unheard,
    Silent,
    Runs,
    Shortened,
    Goes,
    Numbered,
    Counted,
    Unequal,
}

impl AfterEnd {
    pub(crate) fn heard(self) -> Self {
        self.max(AfterEnd::Silent)
    }

    pub(crate) fn mapped(self) -> Self {
        match self {
            AfterEnd::Numbered => AfterEnd::Goes,
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Counted
            | AfterEnd::Unequal => self.heard(),
        }
    }

    pub(crate) fn mapped_while(self) -> Self {
        match self {
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Goes
            | AfterEnd::Numbered => AfterEnd::Goes,
            AfterEnd::Shortened | AfterEnd::Counted => AfterEnd::Counted,
            AfterEnd::Unequal => AfterEnd::Unequal,
        }
    }

    pub(crate) fn searched(self) -> Self {
        match self {
            AfterEnd::Shortened | AfterEnd::Counted => AfterEnd::Unequal,
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Unequal => self.mapped(),
        }
    }

    pub(crate) fn numbered(self) -> Self {
        match self {
            AfterEnd::Goes => AfterEnd::Numbered,
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Numbered
            | AfterEnd::Counted
            | AfterEnd::Unequal => self,
        }
    }

    pub(crate) fn skipped(self) -> Self {
        match self {
            AfterEnd::Shortened | AfterEnd::Goes | AfterEnd::Numbered | AfterEnd::Counted => {
                AfterEnd::Unequal
            }
            AfterEnd::Unheard | AfterEnd::Silent | AfterEnd::Runs | AfterEnd::Unequal => self,
        }
    }

    pub(crate) fn taken(self) -> Self {
        match self {
            AfterEnd::Runs => AfterEnd::Shortened,
            AfterEnd::Goes | AfterEnd::Numbered => AfterEnd::Counted,
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Shortened
            | AfterEnd::Counted
            | AfterEnd::Unequal => self,
        }
    }

    pub(crate) fn zipped(self, right: Self, way: Way) -> Self {
        match (self, self.max(right), way) {
            (_, AfterEnd::Unequal, _) => AfterEnd::Unequal,
            (_, AfterEnd::Goes | AfterEnd::Numbered | AfterEnd::Counted, _) => AfterEnd::Goes,
            (_, AfterEnd::Runs | AfterEnd::Shortened, _)
            | (AfterEnd::Silent, AfterEnd::Silent, Way::Stepped) => AfterEnd::Runs,
            (_, most @ (AfterEnd::Unheard | AfterEnd::Silent), _) => most,
        }
    }

    pub(crate) fn chained(self, second: Self) -> Self {
        match self {
            AfterEnd::Unequal => AfterEnd::Unequal,
            AfterEnd::Unheard => second,
            AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Counted => second.heard(),
        }
    }

    fn refused_again(self) -> Option<&'static str> {
        match self {
            AfterEnd::Unequal => {
                Some("skip or take over a zip or map_while that is asked after its end by")
            }
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Counted => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum EndAskedTwice {
    Never,
    ByNthOfZero,
    ByNth,
    ByFold,
}

impl EndAskedTwice {
    pub(crate) fn stepped(self) -> Self {
        match self {
            EndAskedTwice::Never | EndAskedTwice::ByNthOfZero | EndAskedTwice::ByNth => {
                EndAskedTwice::Never
            }
            EndAskedTwice::ByFold => EndAskedTwice::ByFold,
        }
    }

    pub(crate) fn skipped(self) -> Self {
        match self {
            EndAskedTwice::Never => EndAskedTwice::Never,
            EndAskedTwice::ByNthOfZero | EndAskedTwice::ByNth | EndAskedTwice::ByFold => {
                EndAskedTwice::ByFold
            }
        }
    }

    pub(crate) fn chained(self, second: Self) -> Self {
        match second {
            EndAskedTwice::ByNthOfZero => self.max(EndAskedTwice::ByNth),
            EndAskedTwice::Never | EndAskedTwice::ByNth | EndAskedTwice::ByFold => self.max(second),
        }
    }

    pub(crate) fn flattened(self, after: AfterEnd, inner: Self) -> Self {
        let itself = match after {
            AfterEnd::Unheard | AfterEnd::Silent => EndAskedTwice::Never,
            AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Counted
            | AfterEnd::Unequal => EndAskedTwice::ByNthOfZero,
        };
        itself.max(self.stepped()).max(inner)
    }

    fn refused(self, asks: Asks) -> Option<&'static str> {
        match (self, asks) {
            (EndAskedTwice::ByNth, Asks::Skipping) => {
                Some("flat_map or flatten over a zip at the end of a chain before")
            }
            (EndAskedTwice::ByFold, Asks::AtOnce) => {
                Some("skip over a flat_map or flatten over a zip before")
            }
            (
                EndAskedTwice::ByNthOfZero | EndAskedTwice::ByNth | EndAskedTwice::ByFold,
                Asks::ByNumber,
            ) => Some("flat_map or flatten over a zip before"),
            (_, Asks::InSteps | Asks::Again)
            | (EndAskedTwice::Never, Asks::ByNumber)
            | (
                EndAskedTwice::Never | EndAskedTwice::ByNthOfZero | EndAskedTwice::ByFold,
                Asks::Skipping,
            )
            | (
                EndAskedTwice::Never | EndAskedTwice::ByNthOfZero | EndAskedTwice::ByNth,
                Asks::AtOnce,
            ) => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Lender {
    Alike,
    Counting,
    Unequal,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Asks {
    InSteps,
    Again,
    AtOnce,
    Skipping,
    ByNumber,
}

impl Lender {
    pub(crate) fn of(after: AfterEnd) -> Self {
        match after {
            AfterEnd::Unheard | AfterEnd::Silent | AfterEnd::Runs | AfterEnd::Goes => Lender::Alike,
            AfterEnd::Shortened | AfterEnd::Numbered | AfterEnd::Counted => Lender::Counting,
            AfterEnd::Unequal => Lender::Unequal,
        }
    }

    fn refused(self, after: AfterEnd, asks: Asks) -> Option<&'static str> {
        match (self, asks) {
            (
                Lender::Unequal,
                Asks::InSteps | Asks::Again | Asks::AtOnce | Asks::Skipping | Asks::ByNumber,
            ) => Some("&mut of a skip or take over a zip or map_while before"),
            (Lender::Counting, Asks::AtOnce | Asks::Skipping | Asks::ByNumber) => {
                Some("&mut of a take or enumerate over a zip or map_while before")
            }
            (Lender::Alike | Lender::Counting, Asks::Again) => after.refused_again(),
            (Lender::Alike | Lender::Counting, Asks::InSteps)
            | (Lender::Alike, Asks::AtOnce | Asks::Skipping | Asks::ByNumber) => None,
        }
    }
}

pub(crate) fn refused(asking: &Asking, asks: Asks) -> Option<&'static str> {
    let by_lender = asking.lender.refused(asking.after, asks);
    by_lender.or_else(|| asking.end_asked_twice.refused(asks))
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_resolve_with_next_after_the_end_of_map_while_then_returns_error_if_rust_counts_otherwise()
     {
        let unequal = Some("skip or take over a zip or map_while that is asked after its end by");
        let cases = [
            ("w", None),
            ("w.map(|x| x)", None),
            ("w.filter(|x| true)", None),
            ("w.filter_map(|x| Some(x))", None),
            ("w.skip_while(|x| true)", None),
            ("w.take_while(|x| true)", None),
            ("w.inspect(|x| {})", None),
            ("w.enumerate()", None),
            ("w.take(2)", None),
            ("w.map(|x| &v).flatten().skip(1)", None),
            ("w.skip(1).flat_map(|x| &v)", None),
            ("w.chain(&v).flat_map(|x| Some(x)).skip(1)", None),
            ("std::env::args().flat_map(|x| Some(x)).skip(1)", None),
            ("s.chars().flat_map(|x| v.iter().chain(w)).skip(1)", None),
            ("w.take(2).map(|x| x)", None),
            ("w.enumerate().filter(|x| true)", None),
            ("w.enumerate().map(|x| x).filter(|x| true)", None),
            ("w.take(2).zip(s.chars()).filter(|x| true)", None),
            ("w.take(2).chain(&v).filter(|x| true)", None),
            ("w.chain(&v).skip(1)", None),
            ("w.skip(1)", unequal),
            ("w.enumerate().skip(1)", unequal),
            ("w.take(2).skip(1)", unequal),
            ("w.map_while(|x| Some(x)).skip(1)", unequal),
            ("w.filter(|x| true).skip(1)", unequal),
            ("w.map(|x| x).skip(1)", unequal),
            ("w.enumerate().enumerate().skip(1)", unequal),
            ("w.enumerate().map(|x| x).skip(1)", unequal),
            ("w.enumerate().map_while(|x| Some(x)).skip(1)", unequal),
            ("w.zip(s.chars()).skip(1)", unequal),
            ("w.take(2).zip(s.chars()).skip(1)", unequal),
            ("s.chars().zip(w).skip(1)", unequal),
            ("s.chars().zip(w.enumerate()).skip(1)", unequal),
            ("v.iter().chain(w).skip(1)", unequal),
            ("w.take(2).filter(|x| true)", unequal),
            ("w.take(2).filter_map(|x| Some(x))", unequal),
            ("w.take(2).skip_while(|x| true)", unequal),
            ("w.take(2).take(1).filter(|x| true)", unequal),
            ("w.take(2).map(|x| x).filter(|x| true)", unequal),
            ("w.take(2).enumerate().filter(|x| true)", unequal),
            ("w.enumerate().take(2).filter(|x| true)", unequal),
            ("w.take(2).map_while(|x| Some(x)).filter(|x| true)", unequal),
            ("v.iter().chain(w.take(2)).filter(|x| true)", unequal),
            (
                "v.iter().map(|x| x).zip(s.chars()).take(2).map_while(|x| Some(x)).filter(|x| true)",
                unequal,
            ),
            ("w.skip(1).map(|x| x)", unequal),
            ("w.skip(1).filter(|x| true)", unequal),
            ("w.skip(1).map_while(|x| Some(x))", unequal),
            ("w.skip(1).enumerate()", unequal),
            ("w.skip(1).skip(1)", unequal),
            ("w.skip(1).take(1)", unequal),
            ("w.skip(1).zip(s.chars())", unequal),
            ("s.chars().zip(w.skip(1))", unequal),
            ("w.skip(1).chain(&v)", unequal),
            ("v.iter().chain(w.skip(1))", unequal),
        ];
        for (chain, refused) in cases {
            let source = format!(
                "fn f(v: Vec<u8>, s: &str) {{ let w = v.iter().map_while(|x| Some(x)); let mut a = {chain};\na.next(); }}"
            );
            let expected = refused.map(|construct| {
                let name = "next".to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}");
        }
    }

    #[test]
    fn when_resolve_with_every_value_of_an_iterator_that_ends_once_then_returns_program() {
        let cases = [
            "w.skip(1).collect::<Vec<_>>();",
            "w.take(2).filter(|x| true).sum::<u8>();",
            "for a in w.enumerate().skip(1) {}",
            "v.clone().into_iter().chain(w.skip(1).copied()).sum::<u8>();",
            "w.skip(1).next();",
            "z.take(2).filter_map(|x| Some(x)).collect::<Vec<_>>();",
            "z.take(2).inspect(|x| {}).filter(|x| true).map(|(x, _)| *x).sum::<u8>();",
            "for a in z.take(2).skip(1) {}",
            "z.take(2).skip_while(|x| true).next();",
        ];
        for body in cases {
            let source = format!(
                "fn f(v: Vec<u8>, s: &str) {{ let w = v.iter().map_while(|x| Some(x)); let z = v.iter().map(|x| x).zip(s.chars()); {body} }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), None, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_next_after_the_end_of_a_take_over_zip_then_returns_error_if_rust_counts_otherwise()
     {
        let refused = Some("skip or take over a zip or map_while that is asked after its end by");
        let cases = [
            ("Z", None),
            ("Z.enumerate().skip(1)", None),
            ("Z.take(2).zip(s.chars())", None),
            ("Z.take(2).chain(Z)", None),
            ("v.iter().zip(s.chars()).take(2)", None),
            ("v.iter().map(|x| x).zip(&v).take(2)", None),
            ("v.iter().map(|x| x).chain(&v).take(2)", None),
            ("s.chars().zip(v.iter().map(|x| x)).take(2)", None),
            ("Z.take(2)", refused),
            ("Z.enumerate().take(2)", refused),
            ("Z.skip(1).take(2)", refused),
            ("Z.map(|x| x).take(2)", refused),
            ("Z.map(|x| x).take(2).inspect(|x| {})", refused),
            ("Z.take(2).take(1)", refused),
            ("Z.take(2).skip(1)", refused),
            ("Z.take(2).enumerate()", refused),
            ("Z.take(2).flat_map(|x| &v)", refused),
            ("Z.take(2).take_while(|x| true)", refused),
            ("Z.take(2).filter(|x| true)", refused),
            ("Z.take(2).zip(s.chars()).take(1)", refused),
            ("v.iter().zip(Z).take(1)", refused),
            ("Z.chain(Z).take(2)", refused),
            (
                "v.iter().map(|x| x).chain(&v).zip(s.chars()).take(2)",
                refused,
            ),
            ("v.iter().filter(|x| true).zip(s.chars()).take(2)", refused),
            ("v.iter().cloned().zip(s.chars()).take(2)", refused),
            ("(&mut i).zip(s.chars()).take(2)", refused),
        ];
        let methods = [
            "filter(|x| true)",
            "filter_map(|x| Some(x))",
            "skip_while(|x| true)",
            "skip(1)",
        ];
        for method in methods {
            for (chain, refused) in cases {
                let zip = "v.iter().map(|x| x).zip(s.chars())";
                let chain = chain.replace('Z', zip);
                let source = format!(
                    "fn f(v: Vec<u8>, s: &str) {{ let mut i = v.iter(); let mut a = {chain}.{method};\na.next(); }}"
                );
                let expected = refused.map(|construct| {
                    let name = "next".to_string();
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 2, reason }
                });
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), expected, "{chain}.{method}");
            }
        }
    }

    #[test]
    fn when_resolve_with_borrowed_iterator_then_returns_error_if_rust_counts_otherwise() {
        let counting = "&mut of a take or enumerate over a zip or map_while before";
        let unequal = "&mut of a skip or take over a zip or map_while before";
        let again = "skip or take over a zip or map_while that is asked after its end by";
        let cases = [
            ("w", "(&mut i)\n.filter(|x| true);", None),
            ("w", "(&mut i)\n.sum::<u8>();", None),
            ("z", "(&mut i)\n.map(|(x, _)| *x).sum::<u8>();", None),
            ("w.enumerate().map(|x| x)", "(&mut i)\n.skip(1);", None),
            ("w.take(2)", "(&mut i)\n.next();", None),
            ("w.take(2)", "(&mut i)\n.collect::<Vec<_>>();", None),
            ("w.take(2)", "for a in\n&mut i {}", None),
            ("w.take(2)", "i.map(|x| x)\n.sum::<u8>();", None),
            (
                "w.take(2)",
                "let mut b = i.by_ref().map(|x| x); b\n.next();",
                None,
            ),
            ("w.take(2)", "v.iter().chain(&mut i)\n.next();", None),
            ("w.take(2)", "i.by_ref().copied()\n.next();", None),
            ("w.take(2)", "i.by_ref().enumerate()\n.next();", None),
            ("w.take(2)", "i.by_ref().take(1)\n.next();", None),
            (
                "w.take(2).map(|x| Some(x))",
                "i.by_ref().flatten()\n.next();",
                None,
            ),
            (
                "w.take(2)",
                "let mut b = i.by_ref().flat_map(|x| Some(x)); (&mut b)\n.sum::<u8>();",
                Some((counting, "sum")),
            ),
            (
                "z.take(2)",
                "for a in i.by_ref().take_while(|x| true).inspect(|x| {})\n{}",
                None,
            ),
            (
                "z.take(2)",
                "i.by_ref().zip(s.chars()).map(|((x, _), _)| *x)\n.sum::<u8>();",
                None,
            ),
            (
                "w.take(2)",
                "(&mut i)\n.sum::<u8>();",
                Some((counting, "sum")),
            ),
            (
                "w.take(2)",
                "(&mut i).map(|x| x)\n.sum::<u8>();",
                Some((counting, "sum")),
            ),
            ("w.take(2)", "i\n.count();", None),
            ("w.take(2)", "i\n.last();", None),
            ("w.take(2)", "i\n.for_each(|x| {});", None),
            ("w.take(2)", "i\n.fold(1, |a, x| a);", None),
            (
                "w.take(2)",
                "(&mut i)\n.count();",
                Some((counting, "count")),
            ),
            ("w.take(2)", "(&mut i)\n.last();", Some((counting, "last"))),
            (
                "w.take(2)",
                "(&mut i)\n.for_each(|x| {});",
                Some((counting, "for_each")),
            ),
            (
                "w.take(2)",
                "(&mut i)\n.fold(1, |a, x| a);",
                Some((counting, "fold")),
            ),
            ("w.take(2)", "i\n.any(|x| true);", Some((counting, "any"))),
            ("w.take(2)", "i\n.nth(1);", Some((counting, "nth"))),
            ("w.take(2)", "i.map(|x| x)\n.any(|x| true);", None),
            ("w.take(2)", "i.map(|x| x)\n.nth(1);", None),
            (
                "w.take(2)",
                "i.by_ref().map(|x| x)\n.nth(1);",
                Some((counting, "nth")),
            ),
            ("w.skip(2)", "i\n.all(|x| true);", Some((unequal, "all"))),
            ("w.skip(2)", "i\n.nth(1);", Some((unequal, "nth"))),
            ("w", "i\n.position(|x| true);", None),
            ("w", "i\n.nth(1);", None),
            ("v.iter().take(2)", "i\n.find(|x| true);", None),
            ("v.iter().take(2)", "i\n.nth(1);", None),
            (
                "w.take(2)",
                "v.iter().chain(&mut i)\n.sum::<u8>();",
                Some((counting, "sum")),
            ),
            (
                "w.take(2)",
                "i.by_ref().chain(&v)\n.sum::<u8>();",
                Some((counting, "sum")),
            ),
            (
                "z.take(4).flat_map(|p| Some(*p.0))",
                "i.by_ref()\n.sum::<u8>();",
                Some((counting, "sum")),
            ),
            (
                "z.take(4)",
                "i.by_ref().take_while(|_| true).map(|p| *p.0)\n.sum::<u8>();",
                Some((counting, "sum")),
            ),
            (
                "z.take(4)",
                "i.by_ref().flat_map(|p| Some(*p.0))\n.sum::<u8>();",
                Some((counting, "sum")),
            ),
            (
                "z.take(2)",
                "let mut b = i.by_ref().inspect(|_| {}); (&mut b)\n.filter(|_| true);",
                Some((counting, "filter")),
            ),
            (
                "z.take(2)",
                "i.by_ref()\n.filter_map(|x| Some(x));",
                Some((counting, "filter_map")),
            ),
            (
                "z.take(2)",
                "i.by_ref()\n.skip_while(|_| true);",
                Some((counting, "skip_while")),
            ),
            (
                "w.enumerate()",
                "(&mut i)\n.skip(1);",
                Some((counting, "skip")),
            ),
            (
                "w",
                "let mut b = i.by_ref().skip(1); b\n.next();",
                Some((again, "next")),
            ),
            (
                "z",
                "let mut b = i.by_ref().take(2).filter(|_| true); b\n.next();",
                Some((again, "next")),
            ),
            ("w.skip(1)", "(&mut i)\n.next();", Some((unequal, "next"))),
            (
                "w.skip(1)",
                "(&mut i)\n.collect::<Vec<_>>();",
                Some((unequal, "collect")),
            ),
            (
                "z.take(2).skip(1)",
                "v.iter()\n.zip(&mut i);",
                Some((unequal, "zip")),
            ),
            ("w.skip(1)", "for a in\n&mut i {}", Some((unequal, "for"))),
        ];
        for (chain, body, refused) in cases {
            let source = format!(
                "fn f(v: Vec<u8>, s: &str) {{ let w = v.iter().map_while(|x| Some(x)); let z = v.iter().map(|x| x).zip(s.chars()); let mut i = {chain}; {body} }}"
            );
            let expected = refused.map(|(construct, name)| {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}: {body}");
        }
    }

    #[test]
    fn when_resolve_with_skip_over_flat_map_then_returns_error_if_rust_asks_for_the_end_twice() {
        let by_fold = Some(("skip over a flat_map or flatten over a zip before", "sum"));
        let at_the_end = "flat_map or flatten over a zip at the end of a chain before";
        let by_nth = Some((at_the_end, "skip"));
        let by_number = Some(("flat_map or flatten over a zip before", "nth"));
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
            ("Z.map(|x| x.0)\n.skip(1).sum::<u8>()", None),
            ("Z.flat_map(|x| Some(x.0))\n.skip(1).sum::<u8>()", None),
            ("w.flat_map(|x| vec![1])\n.skip(1).sum::<u8>()", None),
            (
                "v.iter().map_while(|x| Some(1)).flat_map(|x| vec![x])\n.skip(1).sum::<u8>()",
                None,
            ),
            ("F.map(|x| x)\n.nth(1)", None),
            ("w.flat_map(|x| vec![1])\n.nth(1)", None),
            ("F\n.nth(1)", by_number),
            ("v.into_iter().chain(F)\n.nth(1)", by_number),
            ("F.skip(1)\n.nth(1)", by_number),
            ("F.skip(1)\n.sum::<u8>()", by_fold),
            ("F.enumerate().skip(1).map(|x| x.1)\n.sum::<u8>()", by_fold),
            ("F.take(1).skip(1)\n.sum::<u8>()", by_fold),
            ("F.skip(1).take(1)\n.sum::<u8>()", by_fold),
            ("F.skip(1).skip(1)\n.sum::<u8>()", by_fold),
            ("F.skip(1).chain(v)\n.sum::<u8>()", by_fold),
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
            (
                "Z.map(|x| vec![x.0]).flatten().skip(1)\n.sum::<u8>()",
                by_fold,
            ),
            ("v.into_iter().chain(F)\n.skip(1).next()", by_nth),
            (
                "v.into_iter().chain(F.enumerate().map(|x| x.1))\n.skip(1).next()",
                None,
            ),
            (
                "v.into_iter().enumerate().chain(F.enumerate()).take(1)\n.skip(1).next()",
                by_nth,
            ),
        ];
        for (chain, refused) in cases {
            let flat = "Z.flat_map(|x| vec![x.0])";
            let zip = "a.iter().map(|x| *x).zip(s.chars())";
            let chain = chain.replace('F', flat).replace('Z', zip);
            let source = format!(
                "fn f(v: Vec<u8>, a: &[u8], s: &str) {{ let w = a.iter().map(|x| *x); {chain}; }}"
            );
            let expected = refused.map(|(construct, name)| {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}");
        }
    }
}
