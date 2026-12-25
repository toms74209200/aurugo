use std::ffi::OsStr;

use crate::error::{Error, Reason};
use crate::file_name::{GoFileName, UnfitName};
use crate::spelling::Spelling;
use crate::syntax::{ModuleItems, Visibility};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ModuleId(usize);

impl ModuleId {
    pub(crate) const ROOT: Self = ModuleId(0);
}

pub(crate) struct Modules {
    root: ModuleItems,
    inside: Vec<InnerModule>,
}

pub(crate) struct InnerModule {
    pub(crate) parent: ModuleId,
    pub(crate) name: String,
    pub(crate) line: usize,
    pub(crate) visibility: Visibility,
    pub(crate) items: ModuleItems,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Origin {
    Root,
    Module(ModulePath),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ModulePath {
    names: Vec<String>,
    file: GoFileName,
}

impl TryFrom<Vec<String>> for ModulePath {
    type Error = UnfitName;

    fn try_from(names: Vec<String>) -> Result<Self, UnfitName> {
        let file = GoFileName::try_from(OsStr::new(&names.join(".")))?;
        Ok(ModulePath { names, file })
    }
}

impl ModulePath {
    pub(crate) fn parse(path: &str) -> Option<Self> {
        let names = path.split("::").map(|written| {
            let name = Spelling::try_from(written).ok()?.to_string();
            (name == written && name != "_").then_some(name)
        });
        ModulePath::try_from(names.collect::<Option<Vec<_>>>()?).ok()
    }

    pub(crate) fn go_file(&self) -> &GoFileName {
        &self.file
    }
}

impl std::fmt::Display for ModulePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.names.join("::"))
    }
}

impl From<ModuleItems> for Modules {
    fn from(root: ModuleItems) -> Self {
        let inside = Vec::new();
        Modules { root, inside }
    }
}

impl Modules {
    pub(crate) fn with(mut self, module: InnerModule) -> (Self, ModuleId) {
        self.inside.push(module);
        let id = ModuleId(self.inside.len());
        (self, id)
    }

    pub(crate) fn items(&self) -> impl Iterator<Item = (ModuleId, &ModuleItems)> + Clone {
        let inside = self.inside().map(|(id, module)| (id, &module.items));
        std::iter::once((ModuleId::ROOT, &self.root)).chain(inside)
    }

    pub(crate) fn inside(&self) -> impl Iterator<Item = (ModuleId, &InnerModule)> + Clone {
        (1..).map(ModuleId).zip(&self.inside)
    }

    pub(crate) fn go_files(
        &self,
        root: &GoFileName,
    ) -> Result<Vec<(ModuleId, Origin, GoFileName)>, Error> {
        let inside = self.inside().map(|(id, module)| {
            let line = module.line;
            let outwards = std::iter::successors(Some(id), |id| self.parent(*id));
            let names = outwards.filter_map(|ModuleId(id)| self.inside.get(id.checked_sub(1)?));
            let names: Vec<String> = names.map(|module| module.name.clone()).collect();
            let names: Vec<String> = names.into_iter().rev().collect();
            let path = ModulePath::try_from(names).map_err(|unfit| Error {
                line,
                reason: Reason::FileName(unfit),
            })?;
            let file = path.go_file().clone();
            match file == *root {
                true => {
                    let construct = "module with the Go file of its crate";
                    let name = module.name.clone();
                    let reason = Reason::Meaning { construct, name };
                    Err(Error { line, reason })
                }
                false => Ok((id, Origin::Module(path), file)),
            }
        });
        let root = Ok((ModuleId::ROOT, Origin::Root, root.clone()));
        std::iter::once(root).chain(inside).collect()
    }

    pub(crate) fn parent(&self, ModuleId(id): ModuleId) -> Option<ModuleId> {
        let module = self.inside.get(id.checked_sub(1)?)?;
        Some(module.parent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::{Refusal, load};
    use std::path::Path;

    #[test]
    fn when_go_files_with_modules_then_returns_a_name_from_their_path() {
        let source = "mod b { mod c { mod d {} } mod b_c {} } mod linux {}";
        let path = Path::new("a.rs");
        let (_, modules) = load::<Refusal>(path, source, &|_| Ok(None)).unwrap();
        let root = GoFileName::try_from(OsStr::new("a")).unwrap();
        let files = modules.go_files(&root).unwrap().into_iter();
        let files = files.map(|(ModuleId(id), origin, file)| match origin {
            Origin::Root => (id, None, file),
            Origin::Module(path) => (id, Some(path.to_string()), file),
        });
        let expected = [
            (None, "a"),
            (Some("b"), "b"),
            (Some("b::c"), "b.c"),
            (Some("b::c::d"), "b.c.d"),
            (Some("b::b_c"), "b.b_c"),
            (Some("linux"), "linux"),
        ];
        let expected = (0..).zip(expected).map(|(id, (module, stem))| {
            let file = GoFileName::try_from(OsStr::new(stem)).unwrap();
            (id, module.map(str::to_string), file)
        });
        assert_eq!(files.collect::<Vec<_>>(), expected.collect::<Vec<_>>());
    }

    #[test]
    fn when_parse_with_path_that_a_module_has_then_returns_it() {
        let source = "mod b { mod r#type {} mod C_1 {} } mod 図 { mod e\u{301} {} }
            mod r#fn {} mod \u{212b} {} mod \u{1112}\u{1161}\u{11ab} {}";
        let path = Path::new("a.rs");
        let (_, modules) = load::<Refusal>(path, source, &|_| Ok(None)).unwrap();
        let root = GoFileName::try_from(OsStr::new("a")).unwrap();
        let files = modules.go_files(&root).unwrap().into_iter();
        let paths = files.filter_map(|(_, origin, file)| match origin {
            Origin::Root => None,
            Origin::Module(path) => Some((path.to_string(), path, file)),
        });
        let paths: Vec<(String, ModulePath, GoFileName)> = paths.collect();
        let texts: Vec<&str> = paths.iter().map(|(text, ..)| text.as_str()).collect();
        let expected = ["b", "b::type", "b::C_1", "図", "図::é", "fn", "Å", "한"];
        assert_eq!(texts, expected);
        for (text, path, file) in paths {
            assert_eq!(path.go_file(), &file);
            assert_eq!(ModulePath::parse(&text), Some(path));
        }
    }

    #[test]
    fn when_parse_with_text_that_no_module_has_as_its_path_then_returns_none() {
        let cases = [
            "",
            "x.y",
            "x::",
            "::x",
            "x::::y",
            "x:y",
            "x y",
            " x",
            "1x",
            "_",
            "x::_",
            "_x",
            "x-y",
            "x/y",
            "x`y",
            "r#x",
            "e\u{301}",
            "की",
            "x_test",
            "x::y_test",
            "x_linux",
        ];
        for path in cases {
            assert_eq!(ModulePath::parse(path), None, "{path}");
        }
    }

    #[test]
    fn when_go_files_with_unfit_module_then_returns_it_with_its_line() {
        let unfit = |stem| Reason::FileName(GoFileName::try_from(OsStr::new(stem)).unwrap_err());
        let cases = [
            ("mod b_test {}", unfit("b_test")),
            ("mod _b {}", unfit("_b")),
            ("mod b { mod c_test {} }", unfit("b.c_test")),
            (
                "mod a {}",
                Reason::Meaning {
                    construct: "module with the Go file of its crate",
                    name: "a".to_string(),
                },
            ),
        ];
        for (source, reason) in cases {
            let path = Path::new("a.rs");
            let source = format!("\n{source}");
            let (_, modules) = load::<Refusal>(path, &source, &|_| Ok(None)).unwrap();
            let root = GoFileName::try_from(OsStr::new("a")).unwrap();
            let expected = Error { line: 2, reason };
            assert_eq!(modules.go_files(&root), Err(expected), "{source}");
        }
    }
}
