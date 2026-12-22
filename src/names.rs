use std::collections::HashSet;

const KEYWORDS: [&str; 25] = [
    "break",
    "case",
    "chan",
    "const",
    "continue",
    "default",
    "defer",
    "else",
    "fallthrough",
    "for",
    "func",
    "go",
    "goto",
    "if",
    "import",
    "interface",
    "map",
    "package",
    "range",
    "return",
    "select",
    "struct",
    "switch",
    "type",
    "var",
];

const PREDECLARED: [&str; 14] = [
    "bool", "false", "int", "int16", "int32", "int64", "int8", "string", "true", "uint", "uint16",
    "uint32", "uint64", "uint8",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageName(String);

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidPackageName;

impl std::str::FromStr for PackageName {
    type Err = InvalidPackageName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let starts_with_letter = name.starts_with(|c: char| c.is_ascii_lowercase());
        let plain = name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        let left_out = ["documentation", "main"].contains(&name);
        if starts_with_letter && plain && !left_out && !KEYWORDS.contains(&name) {
            Ok(PackageName(name.to_string()))
        } else {
            Err(InvalidPackageName)
        }
    }
}

impl std::fmt::Display for PackageName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ItemName(String);

impl std::fmt::Display for ItemName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for ItemName {
    fn from(rust_name: &str) -> Self {
        let pascal: String = rust_name
            .split('_')
            .flat_map(|word| {
                let mut rest = word.chars();
                let first = rest.next().into_iter().flat_map(char::to_uppercase);
                first.chain(rest).collect::<Vec<char>>()
            })
            .collect();
        if pascal.starts_with(char::is_uppercase) {
            ItemName(pascal)
        } else {
            ItemName(format!("X{pascal}"))
        }
    }
}

macro_rules! helper_names {
    ($($helper:ident $text:literal),+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub(crate) enum HelperName {
            $($helper),+
        }

        impl HelperName {
            const ALL: &[&str] = &[$($text),+];
        }

        impl std::fmt::Display for HelperName {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(match self {
                    $(HelperName::$helper => $text),+
                })
            }
        }
    };
}

helper_names!(Add "add", Sub "sub", Mul "mul", Div "div", Rem "rem", Neg "neg");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuiltinName {
    Len,
}

impl std::fmt::Display for BuiltinName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            BuiltinName::Len => "len",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LocalName(String);

impl From<BuiltinName> for LocalName {
    fn from(shadowed: BuiltinName) -> Self {
        LocalName(shadowed.to_string())
    }
}

impl std::fmt::Display for LocalName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl LocalName {
    pub(crate) fn new(rust_name: &str, visible: &[LocalName]) -> Self {
        let reserved = KEYWORDS.contains(&rust_name)
            || PREDECLARED.contains(&rust_name)
            || HelperName::ALL.contains(&rust_name)
            || rust_name.starts_with(char::is_uppercase);
        let base = if reserved {
            format!("{rust_name}_")
        } else {
            rust_name.to_string()
        };
        let taken: HashSet<&str> = visible.iter().map(|name| name.0.as_str()).collect();
        let free = |name: &String| !taken.contains(name.as_str());
        let numbered = (2..).map(|n| format!("{base}{n}"));
        let name = std::iter::once(base.clone()).chain(numbered).find(free);
        LocalName(name.unwrap_or(base))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_package_name_with_valid_text_then_returns_it() {
        let name = "shapes2".parse::<PackageName>().unwrap();
        assert_eq!(name.to_string(), "shapes2");
    }

    #[test]
    fn when_package_name_with_invalid_text_then_returns_error() {
        let cases = [
            "",
            "2shapes",
            "Shapes",
            "my_shapes",
            "func",
            "main",
            "documentation",
        ];
        for text in cases {
            assert_eq!(
                text.parse::<PackageName>(),
                Err(InvalidPackageName),
                "{text}"
            );
        }
    }

    #[test]
    fn when_item_name_with_rust_names_then_returns_pascal_case() {
        let cases = [
            ("larger_of", "LargerOf"),
            ("_hidden", "Hidden"),
            ("_1", "X1"),
        ];
        for (rust, go) in cases {
            assert_eq!(ItemName::from(rust).to_string(), go);
        }
    }

    #[test]
    fn when_local_name_with_builtin_then_returns_another_name_only_where_it_is_visible() {
        let builtin = LocalName::from(BuiltinName::Len);
        for (visible, go) in [(vec![], "len"), (vec![builtin], "len2")] {
            assert_eq!(LocalName::new("len", &visible).to_string(), go);
        }
    }

    #[test]
    fn when_local_name_with_visible_names_then_returns_free_name() {
        let cases: [(&str, &[&str], &str); 8] = [
            ("x", &[], "x"),
            ("x", &["x"], "x2"),
            ("x", &["x", "x2"], "x3"),
            ("func", &[], "func_"),
            ("uint8", &["uint8_"], "uint8_2"),
            ("string", &[], "string_"),
            ("add", &[], "add_"),
            ("Max", &[], "Max_"),
        ];
        for (rust, visible, go) in cases {
            let visible: Vec<LocalName> = visible
                .iter()
                .map(|name| LocalName(name.to_string()))
                .collect();
            assert_eq!(LocalName::new(rust, &visible).to_string(), go);
        }
    }
}
