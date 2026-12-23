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
pub use file_name::GoFileName;
pub use names::PackageName;

pub fn transpile(
    package: &PackageName,
    file: &GoFileName,
    source: &str,
) -> Result<Vec<(GoFileName, String)>, Error> {
    let program = resolve::resolve(&parse::parse(source)?)?;
    let output = lower::lower(package, &program);
    let shared = output.shared.into_iter().map(|shared| {
        let text = go::SharedFile { package, shared }.to_string();
        (GoFileName::from(shared), text)
    });
    let written = [(file.clone(), output.file.to_string())];
    Ok(shared.chain(written).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{LibraryType, Shared};
    use crate::names::HelperName;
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

        let file = GoFileName::try_from("a".as_ref()).unwrap();
        let expected = vec![(file.clone(), expected)];
        assert_eq!(transpile(&package, &file, source), Ok(expected));
    }

    #[test]
    fn when_transpile_with_shared_declarations_then_returns_a_file_for_each_before_the_source() {
        let package_name = format!("p{}", RandomState::new().hash_one("package"));
        let package = package_name.parse::<PackageName>().unwrap();
        let file = GoFileName::try_from("a".as_ref()).unwrap();

        let source = "fn f(a: u8, b: Option<u8>) -> u8 { a + 1 }";
        let files = transpile(&package, &file, source).unwrap();
        let shared = [
            Shared::Integer,
            Shared::Library(LibraryType::Option),
            Shared::Helper(HelperName::Add),
        ];
        let expected = shared.map(|shared| {
            let package = &package;
            let text = go::SharedFile { package, shared }.to_string();
            (GoFileName::from(shared), text)
        });
        assert_eq!(files[..3], expected);
        assert_eq!(files[3].0, file);
        assert_eq!(files.len(), 4);
    }

    #[test]
    fn when_transpile_with_unsupported_source_then_returns_its_line() {
        let package_name = format!("p{}", RandomState::new().hash_one("package"));
        let package = package_name.parse::<PackageName>().unwrap();

        let file = GoFileName::try_from("a".as_ref()).unwrap();
        let cases = [("\nstruct S;", 2), ("\n\nfn f() -> f64 { a }", 3)];
        for (source, line) in cases {
            let error = transpile(&package, &file, source).unwrap_err();
            assert_eq!(error.line, line, "{source}");
        }
    }
}
