mod args;
mod at_least_one;
mod error;
mod file_name;
mod go;
mod library;
mod lower;
mod names;
mod parse;
mod primitive;
mod program;
mod resolve;
mod syntax;

pub use args::{Args, Usage};
pub use error::{Error, Reason};
pub use names::PackageName;

pub fn transpile(package: &PackageName, source: &str) -> Result<String, Error> {
    let file = parse::parse(source)?;
    let program = resolve::resolve(&file)?;
    Ok(lower::lower(package, &program).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_transpile_with_function_then_returns_go_package() {
        let package_name = format!("p{}", RandomState::new().hash_one("package"));
        let package = package_name.parse::<PackageName>().unwrap();

        let source =
            "/// Largest\npub fn larger_of(a: u8, b: u8) -> u8 { if a < b { b } else { a } }";
        let expected = format!(
            "package {package_name}\n\nfunc LargerOf(a uint8, b uint8) uint8 {{\n\tif a < b {{\n\t\treturn b\n\t}} else {{\n\t\treturn a\n\t}}\n}}\n"
        );

        assert_eq!(transpile(&package, source), Ok(expected));
    }

    #[test]
    fn when_transpile_with_unsupported_source_then_returns_its_line() {
        let package_name = format!("p{}", RandomState::new().hash_one("package"));
        let package = package_name.parse::<PackageName>().unwrap();

        let cases = [("\nstruct S;", 2), ("\n\nfn f() -> f64 { a }", 3)];
        for (source, line) in cases {
            let error = transpile(&package, source).unwrap_err();
            assert_eq!(error.line, line, "{source}");
        }
    }
}
