use std::ffi::OsString;
use std::path::PathBuf;

use crate::names::PackageName;

#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    pub input: PathBuf,
    pub outdir: PathBuf,
    pub file: PathBuf,
    pub package: PackageName,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Usage;

impl std::fmt::Display for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(
            "usage: aurugo <file.rs> <outdir>\nthe last part of <outdir> names the Go package: lowercase letters and digits, not a Go keyword",
        )
    }
}

impl Args {
    pub fn parse(args: &[OsString]) -> Result<Self, Usage> {
        let [input, outdir] = args else {
            return Err(Usage);
        };
        let input = PathBuf::from(input);
        let stem = input.file_stem().ok_or(Usage)?;
        let outdir = PathBuf::from(outdir);
        let name = outdir.file_name().ok_or(Usage)?;
        let package = name.to_string_lossy().parse().map_err(|_| Usage)?;
        let file = PathBuf::from(stem).with_extension("go");
        Ok(Args {
            input,
            outdir,
            file,
            package,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_parse_with_file_and_outdir_then_returns_args() {
        let random = RandomState::new();
        let stem = format!("file_{}", random.hash_one("stem"));
        let package = format!("p{}", random.hash_one("package"));

        let args = [format!("src/{stem}.rs"), format!("out/{package}")].map(OsString::from);
        let expected = Args {
            input: PathBuf::from(format!("src/{stem}.rs")),
            outdir: PathBuf::from(format!("out/{package}")),
            file: PathBuf::from(format!("{stem}.go")),
            package: package.parse().unwrap(),
        };
        assert_eq!(Args::parse(&args), Ok(expected));
    }

    #[test]
    fn when_parse_with_invalid_arguments_then_returns_usage() {
        let cases: [&[&str]; 5] = [
            &[],
            &["a.rs"],
            &["..", "out"],
            &["a.rs", "/"],
            &["a.rs", "Out"],
        ];
        for case in cases {
            let args: Vec<OsString> = case.iter().map(OsString::from).collect();
            assert_eq!(Args::parse(&args), Err(Usage), "{case:?}");
        }
    }

    #[test]
    fn when_display_with_usage_then_returns_command_line() {
        assert!(
            Usage
                .to_string()
                .starts_with("usage: aurugo <file.rs> <outdir>\n")
        );
    }
}
