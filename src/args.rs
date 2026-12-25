use std::ffi::OsString;
use std::path::PathBuf;

use crate::file_name::{GoFileName, UnfitName};
use crate::names::PackageName;

#[derive(Debug, PartialEq)]
pub struct Args {
    pub input: PathBuf,
    pub input_name: OsString,
    pub outdir: PathBuf,
    pub file: GoFileName,
    pub package: PackageName,
}

#[derive(Debug, PartialEq)]
pub enum Usage {
    Arguments,
    FileName(UnfitName),
}

impl std::fmt::Display for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Usage::FileName(name) = self {
            writeln!(f, "{name}")?;
        }
        f.write_str(
            "usage: aurugo <file.rs> <outdir>\nthe last part of <outdir> names the Go package: lowercase letters and digits, not a Go keyword, `main` or `documentation`",
        )
    }
}

impl Args {
    pub fn parse(args: &[OsString]) -> Result<Self, Usage> {
        let [input, outdir] = args else {
            return Err(Usage::Arguments);
        };
        let input = PathBuf::from(input);
        let input_name = input.file_name().ok_or(Usage::Arguments)?.to_os_string();
        let stem = input.file_stem().ok_or(Usage::Arguments)?;
        let outdir = PathBuf::from(outdir);
        let name = outdir.file_name().ok_or(Usage::Arguments)?;
        let package = name
            .to_string_lossy()
            .parse()
            .map_err(|_| Usage::Arguments)?;
        let file = GoFileName::try_from(stem).map_err(Usage::FileName)?;
        Ok(Args {
            input,
            input_name,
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
            input_name: OsString::from(format!("{stem}.rs")),
            outdir: PathBuf::from(format!("out/{package}")),
            file: GoFileName::try_from(stem.as_ref()).unwrap(),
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
            assert_eq!(Args::parse(&args), Err(Usage::Arguments), "{case:?}");
        }
    }

    #[test]
    fn when_parse_with_file_that_go_leaves_out_then_returns_the_reason_before_the_usage() {
        let usage = Args::parse(&["a_test.rs", "out"].map(OsString::from)).unwrap_err();
        let reason = GoFileName::try_from("a_test".as_ref()).unwrap_err();
        assert_eq!(usage.to_string(), format!("{reason}\n{}", Usage::Arguments));
    }

    #[test]
    fn when_display_with_usage_then_returns_command_line() {
        assert!(
            Usage::Arguments
                .to_string()
                .starts_with("usage: aurugo <file.rs> <outdir>\n")
        );
    }
}
