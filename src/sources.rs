use std::path::{Path, PathBuf};

use crate::error::{Error, Reason};
use crate::parse::parse;
use crate::syntax::{File, Module, ModuleBody, Visible};

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Sources {
    files: Vec<Source>,
    lines: usize,
}

#[derive(Debug, PartialEq)]
struct Source {
    path: PathBuf,
    lines_before: usize,
}

#[derive(Debug, PartialEq)]
pub struct Refusal {
    pub(crate) sources: Sources,
    pub(crate) error: Error,
}

struct Place<'a> {
    path: &'a Path,
    line: usize,
}

impl Sources {
    fn with(mut self, path: &Path, source: &str) -> Self {
        self.files.push(Source {
            path: path.to_path_buf(),
            lines_before: self.lines,
        });
        self.lines += source.lines().count().max(1);
        self
    }

    fn place(&self, line: usize) -> Place<'_> {
        let after = self.files.partition_point(|file| file.lines_before < line);
        let Source { path, lines_before } = &self.files[after - 1];
        let line = line - lines_before;
        Place { path, line }
    }
}

impl std::fmt::Display for Place<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: line {}", self.path.display(), self.line)
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Error { line, reason } = &self.error;
        write!(f, "{}: unsupported: {reason}", self.sources.place(*line))?;
        match reason {
            Reason::Clash { first, .. } => {
                write!(f, "; the first is in {}", self.sources.place(*first))
            }
            _ => Ok(()),
        }
    }
}

impl std::error::Error for Refusal {}

pub(crate) fn load<E: From<Refusal>>(
    path: &Path,
    source: &str,
    read: &impl Fn(&Path) -> Result<Option<String>, E>,
) -> Result<(Sources, File), E> {
    let directory = path.parent().unwrap_or(Path::new(""));
    file(Sources::default(), path, directory, source, read)
}

fn file<E: From<Refusal>>(
    sources: Sources,
    path: &Path,
    directory: &Path,
    source: &str,
    read: &impl Fn(&Path) -> Result<Option<String>, E>,
) -> Result<(Sources, File), E> {
    let lines_before = sources.lines;
    let sources = sources.with(path, source);
    match parse(lines_before, source) {
        Ok(file) => complete(sources, directory, file, read),
        Err(error) => Err(Refusal { sources, error }.into()),
    }
}

fn complete<E: From<Refusal>>(
    sources: Sources,
    directory: &Path,
    File { modules, items }: File,
    read: &impl Fn(&Path) -> Result<Option<String>, E>,
) -> Result<(Sources, File), E> {
    let start = (sources, Vec::new());
    let mut modules = modules.into_iter();
    let (sources, modules) = modules.try_fold(start, |(sources, mut modules), module| {
        let Visible { visibility, item } = module;
        let Module { name, body } = item;
        let inner = directory.join(&name.text);
        let (sources, body) = match body {
            ModuleBody::Here(file) => {
                let (sources, file) = complete(sources, &inner, file, read)?;
                (sources, ModuleBody::Here(file))
            }
            ModuleBody::Elsewhere => {
                let beside = inner.with_extension("rs");
                let within = inner.join("mod.rs");
                let found = match (read(&beside)?, read(&within)?) {
                    (None, None) => None,
                    (Some(source), None) => Some((beside, source)),
                    (None, Some(source)) => Some((within, source)),
                    (Some(_), Some(_)) => {
                        let error = Error {
                            line: name.line,
                            reason: Reason::Meaning {
                                construct: "module with two files",
                                name: name.text,
                            },
                        };
                        return Err(Refusal { sources, error }.into());
                    }
                };
                match found {
                    None => (sources, ModuleBody::Elsewhere),
                    Some((path, source)) => {
                        let (sources, file) = file(sources, &path, &inner, &source, read)?;
                        (sources, ModuleBody::Here(file))
                    }
                }
            }
        };
        let item = Module { name, body };
        modules.push(Visible { visibility, item });
        Ok::<_, E>((sources, modules))
    })?;
    Ok((sources, File { modules, items }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_load_with_modules_then_returns_the_contents_of_the_file_of_each() {
        let cases = [
            ("src/main.rs", "mod a;", "src/a.rs"),
            ("src/main.rs", "mod a;", "src/a/mod.rs"),
            ("main.rs", "mod a;", "a.rs"),
            ("b/any.rs", "mod r#a;", "b/a.rs"),
            ("src/main.rs", "mod b { mod c { mod a; } }", "src/b/c/a.rs"),
            ("src/main.rs", "mod b;", "src/b/a.rs"),
            ("src/main.rs", "mod b;", "src/b/a/mod.rs"),
            ("src/main.rs", "mod c;", "src/c/a.rs"),
            ("src/main.rs", "mod d;", "src/d/b/a.rs"),
        ];
        for (path, source, expected) in cases {
            let files = HashMap::from([
                ("src/b.rs", "mod a;"),
                ("src/c/mod.rs", "mod a;"),
                ("src/d.rs", "mod b { mod a; }"),
                (expected, "fn found() {}"),
            ]);
            let read = |path: &Path| {
                let source = files.get(path.to_str().unwrap());
                Ok(source.map(|source| source.to_string()))
            };
            let (_, file) = load::<Refusal>(Path::new(path), source, &read).unwrap();
            assert!(format!("{file:?}").contains("found"), "{expected}");
        }
    }

    #[test]
    fn when_load_with_no_file_of_a_module_then_returns_it_as_elsewhere() {
        let path = Path::new("a.rs");
        let (_, file) = load::<Refusal>(path, "mod b;", &|_| Ok(None)).unwrap();
        assert_eq!(file.modules[0].item.body, ModuleBody::Elsewhere);
    }

    #[test]
    fn when_load_with_unsupported_file_then_returns_its_place() {
        let cases = [
            ("1", "a.rs: line 1"),
            ("mod b;\n1", "a.rs: line 2"),
            ("mod b;\nmod empty;\nmod c;", "c.rs: line 3"),
            ("mod b;\nmod empty; mod d;", "d/mod.rs: line 1"),
            ("\nmod twice;", "a.rs: line 2"),
            ("mod b; mod empty; mod e { mod twice; }", "a.rs: line 1"),
            ("mod b; mod empty; mod f;", "f.rs: line 2"),
        ];
        let files = HashMap::from([
            ("b.rs", "fn f() {}\n"),
            ("empty.rs", ""),
            ("c.rs", "\n\n1"),
            ("d/mod.rs", "1"),
            ("f.rs", "\nmod twice;"),
            ("twice.rs", ""),
            ("twice/mod.rs", ""),
            ("e/twice.rs", ""),
            ("e/twice/mod.rs", ""),
            ("f/twice.rs", ""),
            ("f/twice/mod.rs", ""),
        ]);
        for (source, expected) in cases {
            let read = |path: &Path| {
                let source = files.get(path.to_str().unwrap());
                Ok(source.map(|source| source.to_string()))
            };
            let refusal = load::<Refusal>(Path::new("a.rs"), source, &read).unwrap_err();
            let found = refusal.to_string();
            assert!(found.starts_with(&format!("{expected}: ")), "{found}");
        }
    }

    #[test]
    fn when_load_with_unreadable_file_then_returns_its_error() {
        let read = |path: &Path| Err(Box::<dyn std::error::Error>::from(path.to_str().unwrap()));
        let error = load(Path::new("a.rs"), "mod b;", &read).unwrap_err();
        assert_eq!(error.to_string(), "b.rs");
    }

    #[test]
    fn when_display_with_clash_then_returns_the_place_of_both() {
        let name = format!("Name{}", RandomState::new().hash_one("name"));
        let sources = Sources::default();
        let sources = sources.with(Path::new("a.rs"), "\n\n\n");
        let sources = sources.with(Path::new("b.rs"), "\n\n\n");
        let error = Error {
            line: 5,
            reason: Reason::Clash {
                construct: "second",
                name: name.clone(),
                first: 3,
            },
        };
        let expected =
            format!("b.rs: line 2: unsupported: second `{name}`; the first is in a.rs: line 3");
        assert_eq!(Refusal { sources, error }.to_string(), expected);
    }
}
