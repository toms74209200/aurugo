use std::ffi::{OsStr, OsString};
use std::path::Path;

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

#[derive(Debug, PartialEq)]
pub struct GoFileName(OsString);

#[derive(Debug, PartialEq)]
pub struct NotAlwaysBuilt {
    stem: String,
    reason: Reason,
}

#[derive(Debug, PartialEq)]
enum Reason {
    Start,
    Test,
    Platform(String),
}

impl TryFrom<&OsStr> for GoFileName {
    type Error = NotAlwaysBuilt;

    fn try_from(stem: &OsStr) -> Result<Self, Self::Error> {
        let text = stem.to_string_lossy();
        let before_dot = text.split('.').next().unwrap_or_default();
        let words: Vec<&str> = before_dot.split('_').skip(1).collect();
        let words = words.strip_suffix(&["test"]).unwrap_or(&words);
        let platform = words
            .last()
            .filter(|word| SYSTEMS.contains(word) || ARCHITECTURES.contains(word));

        let reason = if !text.starts_with(|c: char| c.is_ascii_alphanumeric() || !c.is_ascii()) {
            Reason::Start
        } else if text.ends_with("_test") {
            Reason::Test
        } else if let Some(platform) = platform {
            Reason::Platform(platform.to_string())
        } else {
            return Ok(GoFileName([stem, OsStr::new(".go")].into_iter().collect()));
        };
        Err(NotAlwaysBuilt {
            stem: text.to_string(),
            reason,
        })
    }
}

impl AsRef<Path> for GoFileName {
    fn as_ref(&self) -> &Path {
        Path::new(&self.0)
    }
}

impl std::fmt::Display for NotAlwaysBuilt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Go does not always build `{}.go`: its name ", self.stem)?;
        match &self.reason {
            Reason::Start => f.write_str("does not start with a letter or a digit"),
            Reason::Test => f.write_str("ends in `_test`"),
            Reason::Platform(platform) => write!(f, "limits it to `{platform}`"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        ];
        for (stem, file) in cases {
            let name = GoFileName::try_from(OsStr::new(stem)).unwrap();
            assert_eq!(name.as_ref(), Path::new(file));
        }
    }

    #[test]
    fn when_try_from_with_stem_that_go_leaves_out_then_returns_the_reason() {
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
        ];
        for (stem, reason) in cases {
            let expected = NotAlwaysBuilt {
                stem: stem.to_string(),
                reason,
            };
            assert_eq!(GoFileName::try_from(OsStr::new(stem)), Err(expected));
        }
    }

    #[test]
    fn when_display_with_each_reason_then_returns_the_file_with_the_reason() {
        let cases = [
            (Reason::Start, "does not start with a letter or a digit"),
            (Reason::Test, "ends in `_test`"),
            (
                Reason::Platform("windows".to_string()),
                "limits it to `windows`",
            ),
        ];
        for (reason, expected) in cases {
            let error = NotAlwaysBuilt {
                stem: "shape".to_string(),
                reason,
            };
            assert_eq!(
                error.to_string(),
                format!("Go does not always build `shape.go`: its name {expected}")
            );
        }
    }
}
