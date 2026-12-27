use crate::resolve::at_end::{Asks, Passed};
use crate::resolve::unknowns::Way;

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
    ByAdvance,
    ByNthOfZero,
    ByNth,
    ByFold(Skips),
    ByNthOrFold(Skips),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Skips {
    BeforeTheFirst,
    Later,
}

impl EndAskedTwice {
    fn or(self, other: Self) -> Self {
        match (self, other) {
            (EndAskedTwice::Never, either)
            | (either, EndAskedTwice::Never)
            | (either @ EndAskedTwice::ByNth, EndAskedTwice::ByNth) => either,
            (EndAskedTwice::ByAdvance, either) | (either, EndAskedTwice::ByAdvance) => either,
            (EndAskedTwice::ByNthOfZero, either) | (either, EndAskedTwice::ByNthOfZero) => either,
            (EndAskedTwice::ByFold(first), EndAskedTwice::ByFold(second)) => {
                EndAskedTwice::ByFold(first.max(second))
            }
            (EndAskedTwice::ByNth, EndAskedTwice::ByFold(skips))
            | (EndAskedTwice::ByFold(skips), EndAskedTwice::ByNth)
            | (EndAskedTwice::ByNthOrFold(skips), EndAskedTwice::ByNth)
            | (EndAskedTwice::ByNth, EndAskedTwice::ByNthOrFold(skips)) => {
                EndAskedTwice::ByNthOrFold(skips)
            }
            (EndAskedTwice::ByNthOrFold(first), EndAskedTwice::ByFold(second))
            | (EndAskedTwice::ByFold(first), EndAskedTwice::ByNthOrFold(second))
            | (EndAskedTwice::ByNthOrFold(first), EndAskedTwice::ByNthOrFold(second)) => {
                EndAskedTwice::ByNthOrFold(first.max(second))
            }
        }
    }

    fn later(self) -> Self {
        match self {
            EndAskedTwice::ByFold(_) => EndAskedTwice::ByFold(Skips::Later),
            EndAskedTwice::ByNthOrFold(_) => EndAskedTwice::ByNthOrFold(Skips::Later),
            EndAskedTwice::Never
            | EndAskedTwice::ByAdvance
            | EndAskedTwice::ByNthOfZero
            | EndAskedTwice::ByNth => self,
        }
    }

    fn advanced(self) -> Self {
        match self {
            EndAskedTwice::ByAdvance | EndAskedTwice::ByNth => EndAskedTwice::ByNthOfZero,
            EndAskedTwice::Never
            | EndAskedTwice::ByNthOfZero
            | EndAskedTwice::ByFold(_)
            | EndAskedTwice::ByNthOrFold(_) => self,
        }
    }

    pub(crate) fn lent(self) -> Self {
        match self {
            EndAskedTwice::ByFold(skips) => EndAskedTwice::ByNthOrFold(skips),
            EndAskedTwice::Never
            | EndAskedTwice::ByAdvance
            | EndAskedTwice::ByNthOfZero
            | EndAskedTwice::ByNth
            | EndAskedTwice::ByNthOrFold(_) => self,
        }
    }

    pub(crate) fn taken(self, count: Passed) -> Self {
        match (self, count) {
            (EndAskedTwice::ByNthOfZero, Passed::One | Passed::Unknown) => EndAskedTwice::ByNth,
            (EndAskedTwice::ByNthOfZero, Passed::Nothing | Passed::More)
            | (
                EndAskedTwice::Never
                | EndAskedTwice::ByAdvance
                | EndAskedTwice::ByNth
                | EndAskedTwice::ByFold(_)
                | EndAskedTwice::ByNthOrFold(_),
                _,
            ) => self,
        }
    }

    pub(crate) fn flattened_options(self) -> Self {
        self.stepped().or(match self {
            EndAskedTwice::ByAdvance | EndAskedTwice::ByNthOfZero | EndAskedTwice::ByNth => {
                EndAskedTwice::ByNthOfZero
            }
            EndAskedTwice::Never | EndAskedTwice::ByFold(_) | EndAskedTwice::ByNthOrFold(_) => {
                EndAskedTwice::Never
            }
        })
    }

    pub(crate) fn stepped(self) -> Self {
        match self {
            EndAskedTwice::Never
            | EndAskedTwice::ByAdvance
            | EndAskedTwice::ByNthOfZero
            | EndAskedTwice::ByNth => EndAskedTwice::Never,
            EndAskedTwice::ByFold(skips) | EndAskedTwice::ByNthOrFold(skips) => {
                EndAskedTwice::ByNthOrFold(skips)
            }
        }
    }

    pub(crate) fn skipped(self, after: AfterEnd, passed: Passed) -> Self {
        match (self, passed) {
            (_, Passed::Nothing) => self,
            (
                EndAskedTwice::Never | EndAskedTwice::ByAdvance,
                Passed::One | Passed::More | Passed::Unknown,
            ) => self.or(EndAskedTwice::of(after, EndAskedTwice::ByAdvance)),
            (EndAskedTwice::ByNthOfZero, Passed::More) => EndAskedTwice::ByNthOfZero,
            (EndAskedTwice::ByNthOfZero, Passed::One | Passed::Unknown)
            | (EndAskedTwice::ByNth, Passed::One | Passed::More | Passed::Unknown) => {
                EndAskedTwice::ByFold(Skips::BeforeTheFirst)
            }
            (
                EndAskedTwice::ByFold(skips) | EndAskedTwice::ByNthOrFold(skips),
                Passed::One | Passed::More | Passed::Unknown,
            ) => EndAskedTwice::ByFold(skips),
        }
    }

    pub(crate) fn chained(self, second: Self) -> Self {
        self.advanced().or(match second {
            EndAskedTwice::ByNthOfZero => EndAskedTwice::ByNth,
            EndAskedTwice::Never
            | EndAskedTwice::ByAdvance
            | EndAskedTwice::ByNth
            | EndAskedTwice::ByFold(_)
            | EndAskedTwice::ByNthOrFold(_) => second.later(),
        })
    }

    pub(crate) fn flattened(self, after: AfterEnd, inner: Self) -> Self {
        let itself = EndAskedTwice::of(after, EndAskedTwice::ByNthOfZero);
        itself.or(self.stepped()).or(inner.advanced().later())
    }

    fn of(after: AfterEnd, heard: Self) -> Self {
        match after {
            AfterEnd::Unheard | AfterEnd::Silent => EndAskedTwice::Never,
            AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Counted
            | AfterEnd::Unequal => heard,
        }
    }

    pub(crate) fn refused(self, asks: Asks) -> Option<&'static str> {
        match (self, asks) {
            (
                EndAskedTwice::ByNth | EndAskedTwice::ByNthOrFold(_),
                Asks::Skipping(Passed::One | Passed::More | Passed::Unknown) | Asks::ByNumber(_),
            )
            | (
                EndAskedTwice::ByFold(_) | EndAskedTwice::ByNthOrFold(_),
                Asks::AtOnce | Asks::Counting | Asks::ByNumber(_),
            )
            | (
                EndAskedTwice::ByFold(Skips::Later) | EndAskedTwice::ByNthOrFold(Skips::Later),
                Asks::NextThenAtOnce,
            )
            | (EndAskedTwice::ByNthOfZero, Asks::ByNumber(Passed::Nothing | Passed::Unknown)) => {
                Some("zip or map_while that is asked at its end twice by")
            }
            (_, Asks::InSteps | Asks::Again | Asks::Skipping(Passed::Nothing))
            | (EndAskedTwice::Never | EndAskedTwice::ByAdvance, _)
            | (
                EndAskedTwice::ByNthOfZero,
                Asks::AtOnce
                | Asks::NextThenAtOnce
                | Asks::Counting
                | Asks::Skipping(Passed::One | Passed::More | Passed::Unknown)
                | Asks::ByNumber(Passed::One | Passed::More),
            )
            | (EndAskedTwice::ByNth, Asks::AtOnce | Asks::NextThenAtOnce | Asks::Counting)
            | (
                EndAskedTwice::ByFold(Skips::BeforeTheFirst)
                | EndAskedTwice::ByNthOrFold(Skips::BeforeTheFirst),
                Asks::NextThenAtOnce,
            )
            | (
                EndAskedTwice::ByFold(_),
                Asks::Skipping(Passed::One | Passed::More | Passed::Unknown),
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

impl Lender {
    pub(crate) fn of(after: AfterEnd) -> Self {
        match after {
            AfterEnd::Unheard | AfterEnd::Silent | AfterEnd::Runs | AfterEnd::Goes => Lender::Alike,
            AfterEnd::Shortened | AfterEnd::Numbered | AfterEnd::Counted => Lender::Counting,
            AfterEnd::Unequal => Lender::Unequal,
        }
    }

    pub(crate) fn refused(self, after: AfterEnd, asks: Asks) -> Option<&'static str> {
        match (self, asks) {
            (
                Lender::Unequal,
                Asks::InSteps
                | Asks::Again
                | Asks::AtOnce
                | Asks::NextThenAtOnce
                | Asks::Counting
                | Asks::Skipping(_)
                | Asks::ByNumber(_),
            ) => Some("&mut of a skip or take over a zip or map_while before"),
            (
                Lender::Counting,
                Asks::AtOnce
                | Asks::NextThenAtOnce
                | Asks::Counting
                | Asks::Skipping(_)
                | Asks::ByNumber(_),
            ) => Some("&mut of a take or enumerate over a zip or map_while before"),
            (Lender::Alike | Lender::Counting, Asks::Again) => after.refused_again(),
            (Lender::Alike | Lender::Counting, Asks::InSteps)
            | (
                Lender::Alike,
                Asks::AtOnce
                | Asks::NextThenAtOnce
                | Asks::Counting
                | Asks::Skipping(_)
                | Asks::ByNumber(_),
            ) => None,
        }
    }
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
            ("w.take(2)", "i.map(|x| x)\n.max();", None),
            ("w.take(2)", "(&mut i)\n.max();", Some((counting, "max"))),
            ("w.skip(2)", "(&mut i)\n.min();", Some((unequal, "min"))),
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
            (
                "z.flat_map(|x| vec![x]).take(2)",
                "i\n.nth(5);",
                Some((counting, "nth")),
            ),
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
    fn when_resolve_with_flat_map_or_skip_over_zip_then_returns_error_if_rust_asks_for_the_end_twice()
     {
        let by_fold = Some("sum");
        let by_max = Some("max");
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
                by_nth,
            ),
            (
                "v.into_iter().chain(F).chain(a.iter().copied())\n.nth(1)",
                None,
            ),
            (
                "v.into_iter().chain(F).chain(a.iter().copied())\n.nth(0)",
                by_nth,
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
            ("F.skip(2)\n.nth(0)", by_nth),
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
            ("F.skip(1)\n.nth(1)", by_nth),
            ("F.skip(1).map(|x| x)\n.nth(1)", by_nth),
            ("F.skip(1)\n.sum::<u8>()", by_fold),
            ("F.enumerate().skip(1).map(|x| x.1)\n.sum::<u8>()", by_fold),
            ("F.take(1)\n.skip(1).sum::<u8>()", by_skip),
            ("F.take(2).skip(1)\n.sum::<u8>()", by_fold),
            ("F.skip(1).take(1)\n.sum::<u8>()", by_fold),
            ("F.skip(1).skip(1)\n.sum::<u8>()", by_fold),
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
                by_skip,
            ),
            ("{ let mut i = F.skip(1); i.by_ref()\n.next() }", None),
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
}
