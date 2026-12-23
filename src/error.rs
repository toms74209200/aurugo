use crate::file_name::UnfitName;

#[derive(Debug, PartialEq)]
pub(crate) struct Error {
    pub(crate) line: usize,
    pub(crate) reason: Reason,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Reason {
    Syntax {
        found: String,
        expected: &'static str,
    },
    Meaning {
        construct: &'static str,
        name: String,
    },
    Clash {
        construct: &'static str,
        name: String,
        first: usize,
    },
    Types,
    FileName(UnfitName),
}

impl std::fmt::Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Reason::Syntax { found, expected } => write!(f, "`{found}`, expected {expected}"),
            Reason::Meaning { construct, name }
            | Reason::Clash {
                construct, name, ..
            } => write!(f, "{construct} `{name}`"),
            Reason::FileName(unfit) => unfit.fmt(f),
            Reason::Types => f.write_str("a value of another type than expected here"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_name::GoFileName;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_display_with_each_reason_then_returns_its_text() {
        let random = RandomState::new();
        let found = format!("found_{}", random.hash_one("found"));
        let name = format!("name_{}", random.hash_one("name"));

        let unfit = GoFileName::try_from("a_test".as_ref()).unwrap_err();
        let unfit_text = unfit.to_string();

        let cases = [
            (
                Reason::Syntax {
                    found: found.clone(),
                    expected: "a function",
                },
                format!("`{found}`, expected a function"),
            ),
            (
                Reason::Meaning {
                    construct: "type",
                    name: name.clone(),
                },
                format!("type `{name}`"),
            ),
            (
                Reason::Clash {
                    construct: "second",
                    name: name.clone(),
                    first: 1,
                },
                format!("second `{name}`"),
            ),
            (Reason::FileName(unfit), unfit_text),
            (
                Reason::Types,
                "a value of another type than expected here".to_string(),
            ),
        ];

        for (reason, expected) in cases {
            assert_eq!(reason.to_string(), expected);
        }
    }
}
