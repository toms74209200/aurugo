#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub line: usize,
    pub reason: Reason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    Syntax {
        found: String,
        expected: &'static str,
    },
    Meaning {
        construct: &'static str,
        name: String,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let line = self.line;
        match &self.reason {
            Reason::Syntax { found, expected } => {
                write!(
                    f,
                    "line {line}: unsupported: `{found}`, expected {expected}"
                )
            }
            Reason::Meaning { construct, name } => {
                write!(f, "line {line}: unsupported: {construct} `{name}`")
            }
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_display_with_each_reason_then_returns_line_with_reason() {
        let random = RandomState::new();
        let line = random.hash_one("line") as usize;
        let found = format!("found_{}", random.hash_one("found"));
        let name = format!("name_{}", random.hash_one("name"));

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
        ];

        for (reason, expected) in cases {
            assert_eq!(Error { line, reason }.to_string(), expected);
        }
    }
}
