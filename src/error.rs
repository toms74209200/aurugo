use crate::file_name::UnfitName;

#[derive(Debug, PartialEq)]
pub struct Error {
    pub line: usize,
    pub reason: Reason,
}

#[derive(Debug, PartialEq)]
pub enum Reason {
    Syntax {
        found: String,
        expected: &'static str,
    },
    Meaning {
        construct: &'static str,
        name: String,
    },
    Types,
    FileName(UnfitName),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: unsupported: ", self.line)?;
        match &self.reason {
            Reason::Syntax { found, expected } => write!(f, "`{found}`, expected {expected}"),
            Reason::Meaning { construct, name } => write!(f, "{construct} `{name}`"),
            Reason::FileName(unfit) => unfit.fmt(f),
            Reason::Types => f.write_str("a value of another type than expected here"),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_name::GoFileName;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_display_with_each_reason_then_returns_line_with_reason() {
        let random = RandomState::new();
        let line = random.hash_one("line") as usize;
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
                format!("line {line}: unsupported: `{found}`, expected a function"),
            ),
            (
                Reason::Meaning {
                    construct: "type",
                    name: name.clone(),
                },
                format!("line {line}: unsupported: type `{name}`"),
            ),
            (
                Reason::FileName(unfit),
                format!("line {line}: unsupported: {unfit_text}"),
            ),
            (
                Reason::Types,
                format!("line {line}: unsupported: a value of another type than expected here"),
            ),
        ];

        for (reason, expected) in cases {
            assert_eq!(Error { line, reason }.to_string(), expected);
        }
    }
}
