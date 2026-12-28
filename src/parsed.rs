use crate::names::ExportedName;
use crate::primitive::{Float, Integer};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Parsed {
    Integer(Integer),
    Float(Float),
    Bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ParseError {
    Integer,
    Float,
    Bool,
}

impl ParseError {
    pub(crate) const ALL: [Self; 3] = [ParseError::Integer, ParseError::Float, ParseError::Bool];

    pub(crate) fn named(name: &str) -> Option<Self> {
        let mut every = ParseError::ALL.into_iter();
        every.find(|error| error.name() == name)
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            ParseError::Integer => "ParseIntError",
            ParseError::Float => "ParseFloatError",
            ParseError::Bool => "ParseBoolError",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IntErrorKind {
    Empty,
    InvalidDigit,
    PosOverflow,
    NegOverflow,
    Zero,
}

impl IntErrorKind {
    pub(crate) const NAME: &str = "IntErrorKind";
    pub(crate) const ALL: [Self; 5] = [
        IntErrorKind::Empty,
        IntErrorKind::InvalidDigit,
        IntErrorKind::PosOverflow,
        IntErrorKind::NegOverflow,
        IntErrorKind::Zero,
    ];

    pub(crate) fn named(name: &str) -> Option<Self> {
        let mut every = IntErrorKind::ALL.into_iter();
        every.find(|kind| kind.name() == name)
    }

    pub(crate) fn constant(self) -> ExportedName {
        ExportedName::inside(IntErrorKind::NAME, self.name())
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            IntErrorKind::Empty => "Empty",
            IntErrorKind::InvalidDigit => "InvalidDigit",
            IntErrorKind::PosOverflow => "PosOverflow",
            IntErrorKind::NegOverflow => "NegOverflow",
            IntErrorKind::Zero => "Zero",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_named_with_name_of_an_error_then_returns_the_error() {
        let unknown = format!("Parse{}", RandomState::new().hash_one("name"));
        let cases = [
            ("ParseIntError", Some(ParseError::Integer)),
            ("ParseFloatError", Some(ParseError::Float)),
            ("ParseBoolError", Some(ParseError::Bool)),
            (unknown.as_str(), None),
        ];
        for (name, expected) in cases {
            assert_eq!(ParseError::named(name), expected, "{name}");
        }
    }

    #[test]
    fn when_named_with_name_of_a_kind_then_returns_the_kind_with_its_constant() {
        let unknown = format!("Empty{}", RandomState::new().hash_one("name"));
        let cases = [
            ("Empty", Some("IntErrorKindEmpty")),
            ("InvalidDigit", Some("IntErrorKindInvalidDigit")),
            ("PosOverflow", Some("IntErrorKindPosOverflow")),
            ("NegOverflow", Some("IntErrorKindNegOverflow")),
            ("Zero", Some("IntErrorKindZero")),
            (unknown.as_str(), None),
        ];
        for (name, expected) in cases {
            let constant = IntErrorKind::named(name).map(IntErrorKind::constant);
            let constant = constant.map(|constant| constant.to_string());
            assert_eq!(constant.as_deref(), expected, "{name}");
        }
    }
}
