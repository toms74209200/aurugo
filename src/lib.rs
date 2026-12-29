mod args;
mod at_least_one;
mod characters;
mod chars;
mod clean_up;
mod collections;
mod decimal;
mod error;
mod file_name;
mod floats;
mod go;
mod integers;
mod library;
mod lower;
mod maps;
mod method;
mod modules;
mod names;
mod output;
mod parse;
mod parsed;
mod primitive;
mod program;
mod resolve;
mod sizes;
mod sources;
mod spelling;
mod syntax;
mod texts;
mod vectors;

use error::Error;
use modules::{ModuleId, Modules, Origin};
use program::Program;

pub use args::{Args, Usage};
pub use clean_up::after_clean_up;
pub use file_name::GoFileName;
pub use go::mark::Root;
pub use names::{LibraryName, PackageName};
pub use output::{Found, Plan, Taken, Translation};
pub use sources::Refusal;

use std::path::Path;

pub fn transpile<E: From<Refusal> + From<Usage>>(
    args: &Args,
    source: &str,
    read: impl Fn(&Path) -> Result<Option<String>, E>,
) -> Result<Translation, E> {
    let (sources, modules) = sources::load(&args.input, source, &read)?;
    let resolved = resolved(&args.file, &modules);
    let (names, program) = resolved.map_err(|error| Refusal { sources, error })?;
    let package = match (program.main, &args.package) {
        (Some(_), _) => PackageName::Main,
        (None, Some(name)) => PackageName::Library(name.clone()),
        (None, None) => return Err(Usage::Arguments.into()),
    };
    Ok(translated(package, names, &program))
}

type GoFiles = Vec<(ModuleId, Origin, GoFileName)>;

fn resolved(file: &GoFileName, modules: &Modules) -> Result<(GoFiles, Program), Error> {
    Ok((modules.go_files(file)?, resolve::resolve(modules)?))
}

fn translated(package: PackageName, names: GoFiles, program: &Program) -> Translation {
    let mut output = lower::lower(&package, program);
    let shared = output.shared.into_iter().map(|shared| {
        let package = &package;
        let text = go::SharedFile { package, shared }.to_string();
        (GoFileName::from(shared), text)
    });
    let own = names.into_iter().map(|(id, origin, name)| {
        let file = output.files.remove(&id);
        let file = file.unwrap_or_else(|| go::File::from(&package));
        (name, origin, file.to_string())
    });
    Translation {
        shared: shared.collect(),
        own: own.collect(),
        package,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{LibraryType, Shared};
    use crate::names::HelperName;
    use std::hash::{BuildHasher, RandomState};
    use std::path::PathBuf;

    type Failure = Box<dyn std::error::Error>;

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
            package: PackageName::Library(package_name.parse().unwrap()),
            shared: Vec::new(),
            own: vec![(args.file.clone(), Origin::Root, expected)],
        };
        let translation = transpile::<Failure>(&args, source, |_| Ok(None)).unwrap();
        assert_eq!(translation, expected);
    }

    #[test]
    fn when_transpile_with_shared_declarations_then_returns_a_file_for_each_beside_the_source() {
        let package_name = format!("p{}", RandomState::new().hash_one("package"));
        let args = ["a.rs".into(), format!("out/{package_name}").into()];
        let args = Args::parse(&args).unwrap();

        let source = "fn f(a: u8, b: Option<u8>) -> u8 { a + 1 }";
        let translation = transpile::<Failure>(&args, source, |_| Ok(None)).unwrap();
        let shared = [
            Shared::Integer,
            Shared::Library(LibraryType::Option),
            Shared::Helper(HelperName::Add),
        ];
        let expected = shared.map(|shared| {
            let package = &PackageName::Library(package_name.parse().unwrap());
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
        let files = transpile::<Failure>(&args, source, |_| Ok(None))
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
        let files = transpile::<Failure>(&args, "mod b;", read).unwrap();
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
    fn when_transpile_with_main_then_returns_package_main_for_any_directory() {
        let source = "mod b { pub fn f(a: u8) -> u8 { a + 1 } }
            fn g(a: impl Fn()) { a() }
            fn main() { if b::f(1) == 1 { crate::main(); g(main) } }";
        let main = "\nfunc G(a func()) {\n\ta()\n}\n\nfunc main() {\n\tif F(1) == 1 {\n\t\tmain()\n\t\tG(func() {\n\t\t\tmain()\n\t\t})\n\t}\n}\n";
        let start = "package main\n";
        for outdir in ["out/My-Tool", "out/main", "out/tool", "out/..", "/", "."] {
            let args = Args::parse(&["a.rs".into(), outdir.into()]).unwrap();
            let translation = transpile::<Failure>(&args, source, |_| Ok(None)).unwrap();
            assert_eq!(translation.package, PackageName::Main, "{outdir}");
            assert_eq!(translation.own[0].2, format!("{start}{main}"), "{outdir}");
            assert!(translation.own[1].2.starts_with(start), "{outdir}");
            let shared = translation.shared.iter();
            let packages: Vec<bool> = shared.map(|(_, go)| go.starts_with(start)).collect();
            assert_eq!(packages, [true, true], "{outdir}");
        }
    }

    #[test]
    fn when_transpile_with_local_named_main_then_returns_another_name_for_it_in_a_program() {
        let args = Args::parse(&["a.rs".into(), "out/p".into()]).unwrap();
        let cases = [
            ("fn main() {}", "main2"),
            ("fn main() -> Result<(), u8> { Ok(()) }", "main2"),
            ("", "main"),
        ];
        for (start, name) in cases {
            let source = format!("fn f(main: u8) -> u8 {{ main }} {start}");
            let translation = transpile::<Failure>(&args, &source, |_| Ok(None)).unwrap();
            let expected = format!("\nfunc F({name} uint8) uint8 {{\n\treturn {name}\n}}\n");
            let go = &translation.own[0].2;
            assert!(go.contains(&expected), "{start}: {go}");
        }
    }

    #[test]
    fn when_transpile_with_exit_then_returns_the_import_of_os() {
        let args = Args::parse(&["a.rs".into(), "out/p".into()]).unwrap();
        let source = "fn f() { std::process::exit(1) }";
        let translation = transpile::<Failure>(&args, source, |_| Ok(None)).unwrap();
        let expected = "package p\n\nimport \"os\"\n\nfunc F() {\n\tos.Exit(1)\n}\n";
        assert_eq!(translation.own[0].2, expected);
    }

    #[test]
    fn when_transpile_with_args_then_returns_the_shared_files_that_they_need() {
        let args = Args::parse(&["a.rs".into(), "out/p".into()]).unwrap();
        let source = "fn f() { std::env::args(); }";
        let translation = transpile::<Failure>(&args, source, |_| Ok(None)).unwrap();
        let shared = translation.shared.iter();
        let names: Vec<_> = shared
            .map(|(name, _)| name.as_ref().to_path_buf())
            .collect();
        let expected = [
            "aurugo-Iterator.go",
            "aurugo-Option.go",
            "aurugo-iterSlice.go",
            "aurugo-mapIter.go",
            "aurugo-programArgs.go",
        ];
        for file in expected {
            assert!(names.contains(&PathBuf::from(file)), "{file}: {names:?}");
        }
        assert_eq!(names.len(), expected.len());
    }

    #[test]
    fn when_transpile_with_no_main_nor_name_of_a_package_then_returns_usage() {
        for outdir in ["out/Out", "out/main", "out/..", "/"] {
            let args = Args::parse(&["a.rs".into(), outdir.into()]).unwrap();
            let failure = transpile::<Failure>(&args, "fn f() {}", |_| Ok(None)).unwrap_err();
            let usage = failure.downcast::<Usage>().unwrap();
            assert_eq!(*usage, Usage::Arguments, "{outdir}");
        }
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
            let refusal = transpile::<Failure>(&args, source, read).unwrap_err();
            let found = refusal.to_string();
            assert!(found.starts_with(expected), "{found}");
        }
    }
}
