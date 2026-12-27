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
