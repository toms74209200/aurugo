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

    #[test]
    fn when_display_with_each_reason_then_returns_line_with_reason() {
        let found = "struct".to_string();
        let name = "f64".to_string();
        let cases = [
            (
                Reason::Syntax {
                    found,
                    expected: "a function",
                },
                "line 3: unsupported: `struct`, expected a function",
            ),
            (
                Reason::Meaning {
                    construct: "type",
                    name,
                },
                "line 3: unsupported: type `f64`",
            ),
        ];
        for (reason, expected) in cases {
            assert_eq!(Error { line: 3, reason }.to_string(), expected);
        }
    }
}
