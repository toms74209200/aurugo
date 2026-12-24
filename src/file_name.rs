use std::ffi::{OsStr, OsString};
use std::path::Path;

use crate::library::Shared;

const SHARED: &str = "aurugo-";

const SYSTEMS: [&str; 18] = [
    "aix",
    "android",
    "darwin",
    "dragonfly",
    "freebsd",
    "hurd",
    "illumos",
    "ios",
    "js",
    "linux",
    "nacl",
    "netbsd",
    "openbsd",
    "plan9",
    "solaris",
    "wasip1",
    "windows",
    "zos",
];

const ARCHITECTURES: [&str; 24] = [
    "386",
    "amd64",
    "amd64p32",
    "arm",
    "arm64",
    "arm64be",
    "armbe",
    "loong64",
    "mips",
    "mips64",
    "mips64le",
    "mips64p32",
    "mips64p32le",
    "mipsle",
    "ppc",
    "ppc64",
    "ppc64le",
    "riscv",
    "riscv64",
    "s390",
    "s390x",
    "sparc",
    "sparc64",
    "wasm",
];

#[derive(Debug, Clone, PartialEq)]
pub struct GoFileName(OsString);

#[derive(Debug, PartialEq)]
pub struct UnfitName {
    stem: String,
    reason: Reason,
}

#[derive(Debug, PartialEq)]
enum Reason {
    Shared,
    Start,
    Test,
    Platform(String),
}

impl TryFrom<&OsStr> for GoFileName {
    type Error = UnfitName;

    fn try_from(stem: &OsStr) -> Result<Self, Self::Error> {
        let text = stem.to_string_lossy();
        let before_dot = text.split('.').next().unwrap_or_default();
        let words: Vec<&str> = before_dot.split('_').skip(1).collect();
        let words = words.strip_suffix(&["test"]).unwrap_or(&words);
        let platform = words
            .last()
            .filter(|word| SYSTEMS.contains(word) || ARCHITECTURES.contains(word));

        let reason = if text.starts_with(SHARED) {
            Reason::Shared
        } else if !text.starts_with(|c: char| c.is_ascii_alphanumeric() || !c.is_ascii()) {
            Reason::Start
        } else if text.ends_with("_test") {
            Reason::Test
        } else if let Some(platform) = platform {
            Reason::Platform(platform.to_string())
        } else {
            return Ok(GoFileName([stem, OsStr::new(".go")].into_iter().collect()));
        };
        Err(UnfitName {
            stem: text.to_string(),
            reason,
        })
    }
}

impl From<Shared> for GoFileName {
    fn from(shared: Shared) -> Self {
        GoFileName(format!("{SHARED}{shared}.go").into())
    }
}

impl AsRef<Path> for GoFileName {
    fn as_ref(&self) -> &Path {
        Path::new(&self.0)
    }
}

impl std::fmt::Display for UnfitName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let file = format!("{}.go", self.stem);
        let not_always = format!("Go does not always build `{file}`: its name");
        match &self.reason {
            Reason::Shared => write!(
                f,
                "`{file}` cannot be told from the files that aurugo adds to a package: its name starts with `{SHARED}`"
            ),
            Reason::Start => write!(f, "{not_always} does not start with a letter or a digit"),
            Reason::Test => write!(f, "{not_always} ends in `_test`"),
            Reason::Platform(platform) => write!(f, "{not_always} limits it to `{platform}`"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::at_least_one::AtLeastOne;
    use crate::library::{LibraryType, TupleFunction, TupleSize};
    use crate::names::HelperName;
    use crate::primitive::Derived;

    #[test]
    fn when_try_from_with_stem_that_go_builds_then_returns_it_with_the_extension() {
        let cases = [
            ("shape", "shape.go"),
            ("a.b", "a.b.go"),
            ("2d", "2d.go"),
            ("図", "図.go"),
            ("test", "test.go"),
            ("windows", "windows.go"),
            ("shape_unix", "shape_unix.go"),
            ("shape_windows_2", "shape_windows_2.go"),
            ("shape_test.v1", "shape_test.v1.go"),
            ("shape.v1_windows", "shape.v1_windows.go"),
            ("aurugo", "aurugo.go"),
        ];
        for (stem, file) in cases {
            let name = GoFileName::try_from(OsStr::new(stem)).unwrap();
            assert_eq!(name.as_ref(), Path::new(file));
        }
    }

    #[test]
    fn when_try_from_with_unfit_stem_then_returns_the_reason() {
        let platform = |name: &str| Reason::Platform(name.to_string());
        let cases = [
            ("", Reason::Start),
            ("_shape", Reason::Start),
            (".shape", Reason::Start),
            ("-shape", Reason::Start),
            ("shape_test", Reason::Test),
            ("shape.v1_test", Reason::Test),
            ("shape_windows", platform("windows")),
            ("shape_arm64", platform("arm64")),
            ("shape_linux_amd64", platform("amd64")),
            ("windows_arm64", platform("arm64")),
            ("shape_windows.v1", platform("windows")),
            ("shape_windows_test.v1", platform("windows")),
            ("aurugo-add", Reason::Shared),
        ];
        for (stem, reason) in cases {
            let expected = UnfitName {
                stem: stem.to_string(),
                reason,
            };
            assert_eq!(GoFileName::try_from(OsStr::new(stem)), Err(expected));
        }
    }

    #[test]
    fn when_display_with_each_reason_then_returns_the_file_with_the_reason() {
        let cases = [
            (
                Reason::Shared,
                "`shape.go` cannot be told from the files that aurugo adds to a package: its name starts with `aurugo-`",
            ),
            (
                Reason::Start,
                "Go does not always build `shape.go`: its name does not start with a letter or a digit",
            ),
            (
                Reason::Test,
                "Go does not always build `shape.go`: its name ends in `_test`",
            ),
            (
                Reason::Platform("windows".to_string()),
                "Go does not always build `shape.go`: its name limits it to `windows`",
            ),
        ];
        for (reason, expected) in cases {
            let error = UnfitName {
                stem: "shape".to_string(),
                reason,
            };
            assert_eq!(error.to_string(), expected);
        }
    }

    #[test]
    fn when_from_with_each_shared_declaration_then_returns_a_file_that_go_builds() {
        let clone = TupleFunction {
            derived: Derived::Clone,
            size: TupleSize::of(&AtLeastOne {
                first: (),
                more: vec![()],
            }),
        };
        let cases = [
            (Shared::Integer, "aurugo-integer.go"),
            (Shared::Library(LibraryType::Option), "aurugo-Option.go"),
            (Shared::Helper(HelperName::ElementAt), "aurugo-elementAt.go"),
            (Shared::TupleFunction(clone), "aurugo-cloneTuple2.go"),
        ];
        for (shared, file) in cases {
            assert_eq!(GoFileName::from(shared).as_ref(), Path::new(file));
        }
    }
}
