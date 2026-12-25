mod args;
mod at_least_one;
mod characters;
mod clean_up;
mod decimal;
mod error;
mod file_name;
mod go;
mod integers;
mod library;
mod lower;
mod modules;
mod names;
mod output;
mod parse;
mod primitive;
mod program;
mod resolve;
mod sources;
mod spelling;
mod syntax;

use error::Error;
use modules::Modules;

pub use args::{Args, Usage};
pub use clean_up::after_clean_up;
pub use file_name::GoFileName;
pub use go::mark::Root;
pub use names::PackageName;
pub use output::{Found, Plan, Taken, Translation};
pub use sources::Refusal;

use std::path::Path;

pub fn transpile<E: From<Refusal>>(
    args: &Args,
    source: &str,
    read: impl Fn(&Path) -> Result<Option<String>, E>,
) -> Result<Translation, E> {
    let (sources, modules) = sources::load(&args.input, source, &read)?;
    let translated = translated(&args.package, &args.file, &modules);
    translated.map_err(|error| Refusal { sources, error }.into())
}

fn translated(
    package: &PackageName,
    file: &GoFileName,
    modules: &Modules,
) -> Result<Translation, Error> {
    let names = modules.go_files(file)?;
    let program = resolve::resolve(modules)?;
    let mut output = lower::lower(package, &program);
    let shared = output.shared.into_iter().map(|shared| {
        let text = go::SharedFile { package, shared }.to_string();
        (GoFileName::from(shared), text)
    });
    let own = names.into_iter().map(|(id, origin, name)| {
        let file = output.files.remove(&id);
        let file = file.unwrap_or_else(|| go::File::from(package));
        (name, origin, file.to_string())
    });
    Ok(Translation {
        shared: shared.collect(),
        own: own.collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{LibraryType, Shared};
    use crate::modules::Origin;
    use crate::names::HelperName;
    use std::hash::{BuildHasher, RandomState};
    use std::path::PathBuf;

    #[test]
    fn when_transpile_with_function_then_returns_go_package() {
        let package_name = format!("p{}", RandomState::new().hash_one("package"));
        let args = ["a.rs".into(), format!("out/{package_name}").into()];
        let args = Args::parse(&args).unwrap();

        let source =
            "/// Largest\npub fn larger_of(a: u8, b: u8) -> u8 { if a < b { b } else { a } }";
        let expected = format!(
            "package {package_name}\n\nfunc LargerOf(a uint8, b uint8) uint8 {{\n\tif a < b {{\n\t\treturn b\n\t}} else {{\n\t\treturn a\n\t}}\n}}\n"
        );

        let expected = Translation {
            shared: Vec::new(),
            own: vec![(args.file.clone(), Origin::Root, expected)],
        };
        let translation = transpile::<Refusal>(&args, source, |_| Ok(None)).unwrap();
        assert_eq!(translation, expected);
    }

    #[test]
    fn when_transpile_with_shared_declarations_then_returns_a_file_for_each_beside_the_source() {
        let package_name = format!("p{}", RandomState::new().hash_one("package"));
        let args = ["a.rs".into(), format!("out/{package_name}").into()];
        let args = Args::parse(&args).unwrap();

        let source = "fn f(a: u8, b: Option<u8>) -> u8 { a + 1 }";
        let translation = transpile::<Refusal>(&args, source, |_| Ok(None)).unwrap();
        let shared = [
            Shared::Integer,
            Shared::Library(LibraryType::Option),
            Shared::Helper(HelperName::Add),
        ];
        let expected = shared.map(|shared| {
            let package = &args.package;
            let text = go::SharedFile { package, shared }.to_string();
            (GoFileName::from(shared), text)
        });
        assert_eq!(translation.shared, expected);
        assert_eq!(translation.own.len(), 1);
        assert_eq!(translation.own[0].0, args.file);
    }

    #[test]
    fn when_transpile_with_modules_then_returns_a_file_for_each_with_its_imports() {
        let package_name = format!("p{}", RandomState::new().hash_one("package"));
        let args = ["a.rs".into(), format!("out/{package_name}").into()];
        let args = Args::parse(&args).unwrap();

        let source = "fn f() {} mod b { fn g(a: Vec<u8>) -> Vec<u8> { a.clone() } mod c {} }
            mod d { fn h<T: Ord>(a: T) {} }";
        let files = transpile::<Refusal>(&args, source, |_| Ok(None))
            .unwrap()
            .own
            .into_iter();
        let files = files.map(|(name, _, go)| (name.as_ref().to_path_buf(), go));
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
    fn when_transpile_with_module_in_another_file_then_returns_its_go_file() {
        let args = Args::parse(&["src/a.rs".into(), "out/p".into()]).unwrap();
        let read = |path: &Path| Ok((path == "src/b.rs").then(|| "fn g() {}".to_string()));
        let files = transpile::<Refusal>(&args, "mod b;", read).unwrap();
        let expected = [
            ("a.go", "package p\n"),
            ("b.go", "package p\n\nfunc G() {\n}\n"),
        ];
        let expected = expected.map(|(name, go)| (PathBuf::from(name), go.to_string()));
        let files = files.own.into_iter();
        let files = files.map(|(name, _, go)| (name.as_ref().to_path_buf(), go));
        assert_eq!(files.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn when_transpile_with_unsupported_source_then_returns_its_place() {
        let args = Args::parse(&["src/a.rs".into(), "out/p".into()]).unwrap();
        let cases = [
            ("\nstruct S =", "src/a.rs: line 2: unsupported: `=`"),
            (
                "\n\nfn f() -> u128 { a }",
                "src/a.rs: line 3: unsupported: type `u128`",
            ),
            ("mod b;", "src/b.rs: line 2: unsupported: type `u128`"),
        ];
        for (source, expected) in cases {
            let read =
                |path: &Path| Ok((path == "src/b.rs").then(|| "\nfn g() -> u128 {}".to_string()));
            let refusal = transpile::<Refusal>(&args, source, read).unwrap_err();
            let found = refusal.to_string();
            assert!(found.starts_with(expected), "{found}");
        }
    }
}
