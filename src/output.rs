use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use crate::file_name::GoFileName;
use crate::go::mark::{Mark, MarkedFile, Root, is_of_program};
use crate::modules::Origin;
use crate::names::PackageName;

#[derive(Debug, PartialEq)]
pub struct Translation {
    pub(crate) package: PackageName,
    pub(crate) shared: Vec<(GoFileName, String)>,
    pub(crate) own: Vec<(GoFileName, Origin, String)>,
}

#[derive(Debug, PartialEq)]
pub enum Found {
    Nothing,
    File(Vec<u8>),
    Other,
}

#[derive(Debug, PartialEq)]
pub struct Plan {
    pub written: Vec<(GoFileName, String)>,
    pub removed: Vec<OsString>,
}

#[derive(Debug, PartialEq)]
pub struct Taken(Conflict);

#[derive(Debug, PartialEq)]
enum Conflict {
    File {
        file: GoFileName,
        needed: Mark,
        by: Occupant,
    },
    Directory {
        file: OsString,
        mark: Mark,
    },
}

#[derive(Debug, PartialEq)]
enum Occupant {
    Unmarked,
    Marked(Box<Mark>),
}

impl Translation {
    pub fn plan<E: From<Taken>>(
        self,
        root: &Root,
        present: BTreeSet<OsString>,
        look: impl Fn(&Path) -> Result<Found, E>,
    ) -> Result<Plan, E> {
        let shared = self.shared.into_iter();
        let shared = shared.map(|(name, go)| (name, Mark::Shared, go));
        let own = self.own.into_iter().map(|(name, origin, go)| {
            let root = root.clone();
            (name, Mark::Own { origin, root }, go)
        });
        let written = shared.chain(own).map(|(file, needed, go)| {
            let occupant = match look(file.as_ref())? {
                Found::Nothing => None,
                Found::File(content) => match Mark::of(&content) {
                    Some(mark) if mark == needed => None,
                    Some(mark) => Some(Occupant::Marked(Box::new(mark))),
                    None => Some(Occupant::Unmarked),
                },
                Found::Other => Some(Occupant::Unmarked),
            };
            match occupant {
                None => Ok((file, MarkedFile { mark: needed, go }.to_string())),
                Some(by) => Err(Taken(Conflict::File { file, needed, by }).into()),
            }
        });
        let written = written.collect::<Result<Vec<_>, E>>()?;

        let others = present.into_iter().filter(|name| {
            let name = Path::new(name);
            name.extension() == Some(OsStr::new("go"))
                && written.iter().all(|(file, _)| file.as_ref() != name)
        });
        let is_program = self.package == PackageName::Main;
        let removed = others.filter_map(|name| {
            let content = match look(name.as_ref()) {
                Ok(Found::File(content)) => content,
                Ok(Found::Nothing | Found::Other) => return None,
                Err(error) => return Some(Err(error)),
            };
            let is_beside_program = is_of_program(&content);
            match Mark::of(&content)? {
                Mark::Own {
                    origin: Origin::Module(path),
                    root: of,
                } if of == *root => {
                    let is_its_file = path.go_file().as_ref() == Path::new(&name);
                    is_its_file.then_some(Ok(name))
                }
                Mark::Own { root: of, .. } if of == *root => None,
                mark @ Mark::Own { .. } => {
                    let conflict = Conflict::Directory { file: name, mark };
                    (is_program || is_beside_program).then(|| Err(Taken(conflict).into()))
                }
                Mark::Shared => (is_program != is_beside_program).then_some(Ok(name)),
            }
        });
        let removed = removed.collect::<Result<Vec<_>, E>>()?;
        Ok(Plan { written, removed })
    }
}

impl std::fmt::Display for Taken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Taken(conflict) = self;
        let (file, needed, by) = match conflict {
            Conflict::File { file, needed, by } => (file, needed, by),
            Conflict::Directory { file, mark } => {
                let file = file.display();
                return write!(
                    f,
                    "a program needs an output directory without other roots, but it has `{file}` generated {mark} (paths as seen from there)"
                );
            }
        };
        let file = file.as_ref().display();
        let there = match by {
            Occupant::Marked(mark) => format!("generated {mark} (paths as seen from there)"),
            Occupant::Unmarked => {
                "without a mark of aurugo; remove it to let aurugo write its own".to_string()
            }
        };
        write!(
            f,
            "`{file}` is to be generated {needed}, but the output directory has one {there}"
        )
    }
}

impl std::error::Error for Taken {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::ModulePath;

    #[test]
    fn when_plan_with_empty_directory_then_returns_each_file_after_its_mark() {
        let name = |stem| GoFileName::try_from(OsStr::new(stem)).unwrap();
        let root = Root::new(OsStr::new("a.rs"), Path::new("/src"), Path::new("/out"));
        let translation = Translation {
            package: PackageName::Library("p".parse().unwrap()),
            shared: vec![(name("s"), "package s\n".to_string())],
            own: vec![
                (name("a"), Origin::Root, "package a\n".to_string()),
                (
                    name("b.c"),
                    Origin::Module(ModulePath::parse("b::c").unwrap()),
                    "package b\n".to_string(),
                ),
            ],
        };
        let expected = [
            (
                name("s"),
                "// Code generated by aurugo for every file translated into this directory. DO NOT EDIT.\n\npackage s\n",
            ),
            (
                name("a"),
                "// Code generated by aurugo from \"../src/a.rs\". DO NOT EDIT.\n\npackage a\n",
            ),
            (
                name("b.c"),
                "// Code generated by aurugo from module `b::c` of \"../src/a.rs\". DO NOT EDIT.\n\npackage b\n",
            ),
        ];
        let expected = expected.map(|(name, go)| (name, go.to_string()));
        let expected = Plan {
            written: expected.into(),
            removed: Vec::new(),
        };
        let plan = translation.plan::<Taken>(&root, BTreeSet::new(), |_| Ok(Found::Nothing));
        assert_eq!(plan, Ok(expected));
    }

    #[test]
    fn when_plan_with_files_of_the_same_origins_then_returns_them_as_written() {
        let name = |stem| GoFileName::try_from(OsStr::new(stem)).unwrap();
        let root = Root::new(OsStr::new("a.rs"), Path::new("/src"), Path::new("/out"));
        let present = |path: &Path| {
            let origin = match path.to_str().unwrap() {
                "s.go" => "for every file translated into this directory",
                "a.go" => "from \"../src/a.rs\"",
                "b.go" => "from module `b` of \"../src/a.rs\"",
                _ => return Ok(Found::Nothing),
            };
            let edited = format!("// Code generated by aurugo {origin}. DO NOT EDIT.\nedited");
            Ok(Found::File(edited.into_bytes()))
        };
        let translation = Translation {
            package: PackageName::Library("p".parse().unwrap()),
            shared: vec![(name("s"), String::new())],
            own: vec![
                (name("a"), Origin::Root, String::new()),
                (
                    name("b"),
                    Origin::Module(ModulePath::parse("b").unwrap()),
                    String::new(),
                ),
                (
                    name("c"),
                    Origin::Module(ModulePath::parse("c").unwrap()),
                    String::new(),
                ),
            ],
        };
        let names = ["a.go", "b.go", "s.go"].map(OsString::from);
        let plan = translation.plan::<Taken>(&root, names.into(), present);
        let Plan { written, removed } = plan.unwrap();
        let written: Vec<GoFileName> = written.into_iter().map(|(name, _)| name).collect();
        assert_eq!(written, ["s", "a", "b", "c"].map(name));
        assert_eq!(removed, Vec::<OsString>::new());
    }

    #[test]
    fn when_plan_with_place_that_is_taken_then_returns_what_is_there() {
        let file = GoFileName::try_from(OsStr::new("b")).unwrap();
        let root = |name| Root::new(OsStr::new(name), Path::new("/src"), Path::new("/out"));
        let own = |origin, name| {
            let root = root(name);
            Mark::Own { origin, root }
        };
        let module = |path| Origin::Module(ModulePath::parse(path).unwrap());
        let marked = |mark| {
            let go = String::new();
            let text = MarkedFile { mark, go }.to_string();
            Found::File(text.into_bytes())
        };
        let marked_by = |mark| Occupant::Marked(Box::new(mark));
        let origins = [Origin::Root, module("b")];
        for origin in origins {
            let cases = [
                (Found::Other, Occupant::Unmarked),
                (Found::File(Vec::new()), Occupant::Unmarked),
                (Found::File(b"package p\n".into()), Occupant::Unmarked),
                (Found::File(b"\xff".into()), Occupant::Unmarked),
                (marked(Mark::Shared), marked_by(Mark::Shared)),
                (
                    marked(own(Origin::Root, "c.rs")),
                    marked_by(own(Origin::Root, "c.rs")),
                ),
                (
                    marked(own(module("b"), "c.rs")),
                    marked_by(own(module("b"), "c.rs")),
                ),
                (
                    marked(own(module("B"), "b.rs")),
                    marked_by(own(module("B"), "b.rs")),
                ),
            ];
            for (there, by) in cases {
                let translation = Translation {
                    package: PackageName::Library("p".parse().unwrap()),
                    shared: Vec::new(),
                    own: vec![(file.clone(), origin.clone(), String::new())],
                };
                let there = std::cell::Cell::new(Some(there));
                let plan = translation.plan::<Taken>(&root("b.rs"), BTreeSet::new(), |_| {
                    Ok(there.take().unwrap())
                });
                let expected = Conflict::File {
                    file: file.clone(),
                    needed: own(origin.clone(), "b.rs"),
                    by,
                };
                assert_eq!(plan, Err(Taken(expected)));
            }
        }
    }

    #[test]
    fn when_plan_with_shared_file_without_a_mark_then_returns_it_as_taken() {
        let file = GoFileName::try_from(OsStr::new("s")).unwrap();
        let root = Root::new(OsStr::new("a.rs"), Path::new("/src"), Path::new("/out"));
        let translation = Translation {
            package: PackageName::Library("p".parse().unwrap()),
            shared: vec![(file.clone(), String::new())],
            own: Vec::new(),
        };
        let look = |_: &Path| Ok(Found::File(b"package p\n".into()));
        let expected = Conflict::File {
            file,
            needed: Mark::Shared,
            by: Occupant::Unmarked,
        };
        assert_eq!(
            translation.plan::<Taken>(&root, BTreeSet::new(), look),
            Err(Taken(expected))
        );
    }

    #[test]
    fn when_plan_with_files_of_no_part_then_returns_those_of_former_modules_as_removed() {
        let root = Root::new(OsStr::new("a.rs"), Path::new("/src"), Path::new("/out"));
        let gone = "from module `gone` of \"../src/a.rs\"";
        let cases = [
            ("gone.go", gone, true),
            (
                "gone.inner.go",
                "from module `gone::inner` of \"../src/a.rs\"",
                true,
            ),
            ("copy.go", gone, false),
            ("x.y.go", "from module `x.y` of \"../src/a.rs\"", false),
            ("Gone.go", gone, false),
            ("gone.txt", gone, false),
            ("gone", gone, false),
            ("other.go", "from module `other` of \"../src/b.rs\"", false),
            ("a.go", "from \"../src/a.rs\"", false),
            (
                "aurugo-add.go",
                "for every file translated into this directory",
                false,
            ),
        ];
        let look = |path: &Path| {
            let marked = cases.iter().find(|(name, ..)| Path::new(name) == path);
            Ok(marked.map_or(Found::Other, |(_, origin, _)| {
                let text = format!("// Code generated by aurugo {origin}. DO NOT EDIT.\n");
                Found::File(text.into_bytes())
            }))
        };
        let translation = Translation {
            package: PackageName::Library("p".parse().unwrap()),
            shared: Vec::new(),
            own: Vec::new(),
        };
        let present = cases.iter().map(|(name, ..)| OsString::from(name));
        let present = present.chain([OsString::from("directory.go")]).collect();
        let Plan { removed, .. } = translation.plan::<Taken>(&root, present, look).unwrap();
        let expected = cases.iter().filter(|(.., removed)| *removed);
        let expected: Vec<OsString> = expected.map(|(name, ..)| OsString::from(name)).collect();
        assert_eq!(removed, expected);
    }

    #[test]
    fn when_plan_with_program_and_another_root_then_returns_the_file_of_the_other() {
        let of = |name| Root::new(OsStr::new(name), Path::new("/src"), Path::new("/out"));
        let module = || Origin::Module(ModulePath::parse("b").unwrap());
        for (package, other) in [("main", "p"), ("p", "main"), ("main", "main")] {
            for origin in [Origin::Root, module()] {
                let translation = Translation {
                    package: match package {
                        "main" => PackageName::Main,
                        name => PackageName::Library(name.parse().unwrap()),
                    },
                    shared: Vec::new(),
                    own: Vec::new(),
                };
                let root = of("c.rs");
                let mark = Mark::Own { origin, root };
                let present = MarkedFile {
                    mark: mark.clone(),
                    go: format!("package {other}\n"),
                };
                let text = present.to_string();
                let look = |_: &Path| Ok(Found::File(text.clone().into_bytes()));
                let file = OsString::from("b.go");
                let plan = translation.plan::<Taken>(&of("a.rs"), [file.clone()].into(), look);
                let expected = Taken(Conflict::Directory { file, mark });
                assert_eq!(plan, Err(expected), "{package} {other}");
            }
        }
    }

    #[test]
    fn when_plan_with_shared_file_of_other_package_then_returns_it_as_removed_for_programs() {
        let cases = [
            (PackageName::Main, "p", true),
            (PackageName::Main, "main", false),
            (PackageName::Library("p".parse().unwrap()), "main", true),
            (PackageName::Library("p".parse().unwrap()), "p", false),
        ];
        for (package, there, is_removed) in cases {
            let translation = Translation {
                package,
                shared: Vec::new(),
                own: Vec::new(),
            };
            let present = MarkedFile {
                mark: Mark::Shared,
                go: format!("package {there}\n"),
            };
            let text = present.to_string();
            let root = Root::new(OsStr::new("a.rs"), Path::new("/src"), Path::new("/out"));
            let name = OsString::from("aurugo-add.go");
            let look = |_: &Path| Ok(Found::File(text.clone().into_bytes()));
            let plan = translation.plan::<Taken>(&root, [name.clone()].into(), look);
            let removed = plan.unwrap().removed;
            assert_eq!(removed == [name], is_removed, "{there}");
        }
    }

    #[test]
    fn when_plan_with_own_files_of_other_package_then_returns_former_modules_as_removed() {
        for (package, there) in [
            (PackageName::Main, "p"),
            (PackageName::Library("p".parse().unwrap()), "main"),
        ] {
            let translation = Translation {
                package,
                shared: Vec::new(),
                own: Vec::new(),
            };
            let look = |path: &Path| {
                let origin = match path.to_str().unwrap() {
                    "copy.go" => "",
                    _ => "module `b` of ",
                };
                let text = format!(
                    "// Code generated by aurugo from {origin}\"../src/a.rs\". DO NOT EDIT.\n\npackage {there}\n"
                );
                Ok(Found::File(text.into()))
            };
            let root = Root::new(OsStr::new("a.rs"), Path::new("/src"), Path::new("/out"));
            let present = ["b.go", "c.go", "copy.go"].map(OsString::from);
            let plan = translation.plan::<Taken>(&root, present.into(), look);
            assert_eq!(plan.unwrap().removed, ["b.go"], "{there}");
        }
    }

    #[test]
    fn when_display_with_shared_directory_then_returns_the_file_with_its_origin() {
        let root = Root::new(OsStr::new("c.rs"), Path::new("/src"), Path::new("/out"));
        let origin = Origin::Root;
        let mark = Mark::Own { origin, root };
        let file = OsString::from("c.go");
        let expected = "a program needs an output directory without other roots, but it has `c.go` generated from \"../src/c.rs\" (paths as seen from there)";
        let taken = Taken(Conflict::Directory { file, mark });
        assert_eq!(taken.to_string(), expected);
    }

    #[test]
    fn when_plan_with_file_that_cannot_be_read_then_returns_its_error() {
        let file = GoFileName::try_from(OsStr::new("a")).unwrap();
        let root = Root::new(OsStr::new("a.rs"), Path::new("/src"), Path::new("/out"));
        for unreadable in ["a.go", "b.go"] {
            let translation = Translation {
                package: PackageName::Library("p".parse().unwrap()),
                shared: Vec::new(),
                own: vec![(file.clone(), Origin::Root, String::new())],
            };
            let look = |path: &Path| match path == unreadable {
                true => Err(Box::<dyn std::error::Error>::from(unreadable)),
                false => Ok(Found::Nothing),
            };
            let present = ["a.go", "b.go"].map(OsString::from);
            let error = translation.plan(&root, present.into(), look).unwrap_err();
            assert_eq!(error.to_string(), unreadable);
        }
    }

    #[test]
    fn when_plan_with_other_files_beside_go_files_then_returns_after_a_look_at_go_files_only() {
        let root = Root::new(OsStr::new("a.rs"), Path::new("/src"), Path::new("/out"));
        let translation = Translation {
            package: PackageName::Library("p".parse().unwrap()),
            shared: Vec::new(),
            own: Vec::new(),
        };
        let present = ["notes.txt", "b.go", "go", ".go"].map(OsString::from);
        let seen = std::cell::RefCell::new(Vec::new());
        let look = |path: &Path| {
            seen.borrow_mut().push(path.to_path_buf());
            Ok(Found::Nothing)
        };
        let plan = translation.plan::<Taken>(&root, present.into(), look);
        let expected = Plan {
            written: Vec::new(),
            removed: Vec::new(),
        };
        assert_eq!(plan, Ok(expected));
        assert_eq!(seen.into_inner(), [Path::new("b.go")]);
    }

    #[test]
    fn when_display_with_taken_place_then_returns_both_origins() {
        let of = |name| {
            let origin = Origin::Module(ModulePath::parse("b").unwrap());
            let root = Root::new(OsStr::new(name), Path::new("/src"), Path::new("/out"));
            Mark::Own { origin, root }
        };
        let cases = [
            (
                Occupant::Marked(Box::new(of("c.rs"))),
                "generated from module `b` of \"../src/c.rs\" (paths as seen from there)",
            ),
            (
                Occupant::Unmarked,
                "without a mark of aurugo; remove it to let aurugo write its own",
            ),
        ];
        for (by, there) in cases {
            let taken = Conflict::File {
                file: GoFileName::try_from(OsStr::new("b")).unwrap(),
                needed: of("a.rs"),
                by,
            };
            let expected = format!(
                "`b.go` is to be generated from module `b` of \"../src/a.rs\", but the output directory has one {there}"
            );
            assert_eq!(Taken(taken).to_string(), expected);
        }
    }
}
