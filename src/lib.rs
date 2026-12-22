mod args;
mod error;
mod go;
mod lower;
mod names;
mod parse;
mod program;
mod resolve;
mod syntax;

pub use args::{Args, Usage};
pub use error::{Error, Reason};
pub use names::PackageName;

pub fn transpile(package: &PackageName, source: &str) -> Result<String, Error> {
    let functions = parse::parse(source)?;
    let program = resolve::resolve(&functions)?;
    Ok(lower::lower(package, &program).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_transpile_with_function_then_returns_go_package() {
        let source =
            "/// Largest\npub fn larger_of(a: u8, b: u8) -> u8 { if a < b { b } else { a } }";
        let expected = "package sample\n\nfunc LargerOf(a uint8, b uint8) uint8 {\n\tif a < b {\n\t\treturn b\n\t} else {\n\t\treturn a\n\t}\n}\n";
        let package = "sample".parse::<PackageName>().unwrap();
        assert_eq!(transpile(&package, source), Ok(expected.to_string()));
    }

    #[test]
    fn when_transpile_with_unsupported_source_then_returns_its_line() {
        let package = "sample".parse::<PackageName>().unwrap();
        let cases = [("\nstruct S;", 2), ("\n\nfn f() -> f64 { a }", 3)];
        for (source, line) in cases {
            let error = transpile(&package, source).unwrap_err();
            assert_eq!(error.line, line, "{source}");
        }
    }
}
