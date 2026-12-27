use crate::program::InTurn;
use crate::resolve::at_end::{AtEnd, AtEndOfAny};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ByLength {
    Enumerate,
    Skip,
    Take,
    Zip,
}

impl ByLength {
    pub(crate) fn construct(self) -> &'static str {
        match self {
            ByLength::Enumerate => "enumerate before",
            ByLength::Skip => "skip before",
            ByLength::Take => "take before",
            ByLength::Zip => "zip before",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FromEnd {
    Never,
    After(ByLength),
    Asked(AtEndOfAny),
}

impl FromEnd {
    pub(crate) fn each(&self, step: impl Fn(AtEnd) -> AtEnd) -> Self {
        match self {
            FromEnd::Never => FromEnd::Never,
            FromEnd::After(by) => FromEnd::After(*by),
            FromEnd::Asked(at_end) => FromEnd::Asked(at_end.each(step)),
        }
    }

    pub(crate) fn counted(&self, by: ByLength) -> Self {
        match self {
            FromEnd::Never => FromEnd::Never,
            FromEnd::After(_) | FromEnd::Asked(_) => FromEnd::After(by),
        }
    }

    pub(crate) fn zipped(&self, right: &Self) -> Self {
        match (self, right) {
            (FromEnd::Never, _) => FromEnd::Never,
            (FromEnd::After(_) | FromEnd::Asked(_), right) => right.counted(ByLength::Zip),
        }
    }

    pub(crate) fn chained(&self, second: &Self) -> Self {
        second.with(self, AtEnd::chained)
    }

    pub(crate) fn flattened(&self, in_turn: InTurn, inner: &Self) -> Self {
        self.with(inner, |source, inner| source.flattened(in_turn, inner))
    }

    fn with(&self, other: &Self, both: impl Fn(AtEnd, AtEnd) -> AtEnd) -> Self {
        match (self, other) {
            (FromEnd::Never, _) | (_, FromEnd::Never) => FromEnd::Never,
            (FromEnd::After(by), _) | (_, FromEnd::After(by)) => FromEnd::After(*by),
            (FromEnd::Asked(at_end), FromEnd::Asked(other)) => {
                FromEnd::Asked(at_end.with(other, both))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_asked_with_adapters_before_rev_then_returns_what_follows_for_the_end_it_starts_from() {
        let cases = [
            ("FLAT.rev()", true),
            ("v.iter().chain(FLAT)", false),
            ("v.iter().chain(FLAT).rev()", true),
            ("v.iter().chain(FLAT).rev().rev()", false),
            ("FLAT.chain(v)", true),
            ("FLAT.chain(v).rev()", false),
            ("FLAT.chain(v).rev().rev()", true),
            ("FLAT.map(|x| x).rev()", false),
            ("FLAT.rev().map(|x| x)", false),
            ("FLAT.chain(v).rev().chain(FLAT)", false),
            ("FLAT.chain(v).rev().chain(FLAT).rev()", true),
        ];
        for (iterator, is_refused) in cases {
            let iterator = iterator.replace("FLAT", "v.iter().flat_map(g)");
            let source = format!(
                "fn g(x: &u8) -> Vec<&u8> {{ vec![x] }}
                fn f(v: &[u8], n: usize) {{ {iterator}.take(n).chain(v).nth(1); }}"
            );
            let construct =
                "take that may give no values over a skip, take, flat_map or flatten before";
            let name = "nth".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = is_refused.then_some(Error { line: 2, reason });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{iterator}");
        }
    }
}
