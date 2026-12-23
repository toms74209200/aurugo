mod args;
mod at_least_one;
mod error;
mod file_name;
mod go;
mod library;
mod lower;
mod modules;
mod names;
mod parse;
mod primitive;
mod program;
mod resolve;
mod syntax;

use modules::Modules;

pub use args::{Args, Usage};
pub use error::{Error, Reason};
pub use file_name::GoFileName;
pub use names::PackageName;

pub fn transpile(
    package: &PackageName,
    file: &GoFileName,
    source: &str,
) -> Result<Vec<(GoFileName, String)>, Error> {
    let modules = Modules::from(parse::parse(source)?);
    let names = modules.go_files(file)?;
    let program = resolve::resolve(&modules)?;
    let mut output = lower::lower(package, &program);
    let shared = output.shared.into_iter().map(|shared| {
        let text = go::SharedFile { package, shared }.to_string();
        (GoFileName::from(shared), text)
    });
    let written = names.into_iter().map(|(id, name)| {
        let file = output.files.remove(&id);
        let file = file.unwrap_or_else(|| go::File::from(package));
        (name, file.to_string())
    });
    Ok(shared.chain(written).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{LibraryType, Shared};
    use crate::names::HelperName;
    use std::hash::{BuildHasher, RandomState};
    use std::path::PathBuf;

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
    fn when_transpile_with_modules_then_returns_a_file_for_each_with_its_imports() {
        let package_name = format!("p{}", RandomState::new().hash_one("package"));
        let package = package_name.parse::<PackageName>().unwrap();
        let file = GoFileName::try_from("a".as_ref()).unwrap();

        let source = "fn f() {} mod b { fn g(a: Vec<u8>) -> Vec<u8> { a.clone() } mod c {} }
            mod d { fn h<T: Ord>(a: T) {} }";
        let files = transpile(&package, &file, source).unwrap().into_iter();
        let files = files.map(|(name, go)| (name.as_ref().to_path_buf(), go));
        let expected = [
            ("a.go", "\nfunc F() {\n}\n"),
            (
                "b.go",
                "\nimport \"slices\"\n\nfunc G(a []uint8) []uint8 {\n\treturn slices.Clone(a)\n}\n",
            ),
            ("b.c.go", ""),
            (
                "d.go",
                "\nimport \"cmp\"\n\nfunc H[T cmp.Ordered](a T) {\n}\n",
            ),
        ];
        let expected = expected.map(|(name, go)| {
            let go = format!("package {package_name}\n{go}");
            (PathBuf::from(name), go)
        });
        assert_eq!(files.collect::<Vec<_>>(), expected);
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
