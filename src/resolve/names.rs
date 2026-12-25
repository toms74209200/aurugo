use std::collections::HashMap;
use std::ops::ControlFlow;

use crate::error::{Error, Reason};
use crate::modules::{ModuleId, Modules};
use crate::program::{TraitId, TypeId};
use crate::resolve::variants_of;
use crate::syntax::{self, Content, Fields, Imported, Visibility, Visible};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Namespace {
    Types,
    Values,
    Macros,
}

#[derive(Clone, PartialEq)]
pub(super) enum NamedItem {
    Module(ModuleId),
    Defined(TypeId),
    Trait(TraitId),
    Function(FreeFunction),
    Variant(TypeId, String),
    Library(String),
}

#[derive(Clone, PartialEq)]
pub(super) struct FreeFunction(pub(super) usize);

#[derive(Clone, PartialEq)]
struct Known {
    item: NamedItem,
    reach: ModuleId,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Entry<'a> {
    Named(Namespace, &'a str),
    Unnamed(TraitId),
}

type Table<'a> = HashMap<ModuleId, HashMap<Entry<'a>, Known>>;

const NAMESPACES: [Namespace; 3] = [Namespace::Types, Namespace::Values, Namespace::Macros];
const OF_TYPES_WITH_VALUES: [Namespace; 2] = [Namespace::Types, Namespace::Values];

const CRATES: &str = "";
const STD: &str = "std";
const LIBRARY: [(&str, &[&str]); 14] = [
    ("std::boxed", &["Box"]),
    ("std::clone", &["Clone"]),
    ("std::cmp", &["Eq", "Ord", "PartialEq", "PartialOrd"]),
    ("std::collections", &["HashMap"]),
    ("std::convert", &["From"]),
    ("std::default", &["Default"]),
    ("std::fmt", &["Debug"]),
    ("std::hash", &["Hash"]),
    ("std::marker", &["Copy", "Send", "Sized", "Sync"]),
    (
        "std::ops",
        &[
            "Add",
            "AddAssign",
            "Div",
            "DivAssign",
            "Fn",
            "FnMut",
            "FnOnce",
            "Mul",
            "MulAssign",
            "Neg",
            "Rem",
            "RemAssign",
            "Sub",
            "SubAssign",
        ],
    ),
    ("std::option", &["Option"]),
    ("std::result", &["Result"]),
    ("std::string", &["String"]),
    ("std::vec", &["Vec"]),
];

pub(super) struct Names<'a> {
    modules: &'a Modules,
    definitions: Vec<&'a syntax::Definition>,
    known: Table<'a>,
}

impl<'a> TryFrom<&'a Modules> for Names<'a> {
    type Error = Error;

    fn try_from(modules: &'a Modules) -> Result<Self, Error> {
        let entry = |module, namespace, name: &'a str, visibility, item| {
            let reach = reach(modules, module, visibility);
            (module, Entry::Named(namespace, name), Known { item, reach })
        };
        let inside = modules.inside().map(|(id, inside)| {
            let (name, visibility) = (&inside.name, inside.visibility);
            let item = NamedItem::Module(id);
            entry(inside.parent, Namespace::Types, name, visibility, item)
        });
        let definitions = modules.items().flat_map(|(module, items)| {
            let definitions = items.definitions.iter();
            definitions.map(move |definition| (module, definition))
        });
        let types = definitions.clone().zip((0..).map(TypeId));
        let types = types.flat_map(|((module, Visible { visibility, item }), id)| {
            let name = &item.name.text;
            let namespaces = match item.content {
                Content::Struct(Fields::Unit | Fields::Tuple(_)) => &OF_TYPES_WITH_VALUES[..],
                Content::Struct(Fields::Named(_)) | Content::Enum(_) => &[Namespace::Types],
            };
            let namespaces = namespaces.iter();
            namespaces.map(move |namespace| {
                entry(
                    module,
                    *namespace,
                    name,
                    *visibility,
                    NamedItem::Defined(id),
                )
            })
        });
        let traits = modules.items().flat_map(|(module, items)| {
            let traits = items.traits.iter();
            traits.map(move |defined| (module, defined))
        });
        let traits = traits.zip((0..).map(TraitId));
        let traits = traits.map(|((module, Visible { visibility, item }), id)| {
            let name = &item.name.text;
            let item = NamedItem::Trait(id);
            entry(module, Namespace::Types, name, *visibility, item)
        });
        let functions = modules.items().flat_map(|(module, items)| {
            let functions = items.functions.iter();
            functions.map(move |function| (module, function))
        });
        let functions = functions.zip((0..).map(FreeFunction));
        let functions = functions.map(|((module, Visible { visibility, item }), id)| {
            let name = &item.signature.name.text;
            let item = NamedItem::Function(id);
            entry(module, Namespace::Values, name, *visibility, item)
        });
        let written = inside.chain(types).chain(traits).chain(functions);
        let written = known(Table::new(), written);
        let uses = modules.items().flat_map(|(module, items)| {
            let uses = items.uses.iter();
            uses.map(move |Visible { visibility, item }| {
                let reach = reach(modules, module, *visibility);
                KnownUse {
                    module,
                    item,
                    reach,
                }
            })
        });
        let uses: Vec<KnownUse<'a>> = uses.collect();
        let start = Names {
            modules,
            definitions: definitions.map(|(_, declared)| &declared.item).collect(),
            known: written.clone(),
        };
        let found = (0..=uses.len()).try_fold(start, |names, _| {
            let known = names.with_uses(&written, &uses);
            match known == names.known {
                true => ControlFlow::Break(names),
                false => ControlFlow::Continue(Names { known, ..names }),
            }
        });
        let (ControlFlow::Break(names) | ControlFlow::Continue(names)) = found;
        uses.iter().try_for_each(|used| names.check(used))?;
        Ok(names)
    }
}

fn reach(modules: &Modules, module: ModuleId, visibility: Visibility) -> ModuleId {
    match visibility {
        Visibility::Module => module,
        Visibility::Parent => modules.parent(module).unwrap_or(module),
        Visibility::Crate => ModuleId::ROOT,
    }
}

struct KnownUse<'a> {
    module: ModuleId,
    item: &'a syntax::Use,
    reach: ModuleId,
}

fn known<'a>(
    start: Table<'a>,
    more: impl IntoIterator<Item = (ModuleId, Entry<'a>, Known)>,
) -> Table<'a> {
    let more = more.into_iter();
    more.fold(start, |mut table, (module, name, known)| {
        let names = table.entry(module).or_default();
        names.entry(name).or_insert(known);
        table
    })
}

fn library(namespace: Namespace, of: &str, name: &str) -> Option<NamedItem> {
    let path = match (of, name) {
        (CRATES, STD | "core") => STD.to_string(),
        _ => format!("{of}::{name}"),
    };
    let is_module = path == STD || LIBRARY.iter().any(|(module, _)| *module == path);
    let mut modules = LIBRARY.iter();
    let is_item = modules.any(|(module, items)| *module == of && items.contains(&name));
    match namespace {
        Namespace::Types if is_module => Some(NamedItem::Library(path)),
        Namespace::Types | Namespace::Macros if is_item => {
            Some(NamedItem::Library(name.to_string()))
        }
        _ => None,
    }
}

impl<'a> Names<'a> {
    pub(super) fn item(&self, from: ModuleId, namespace: Namespace, path: &[&str]) -> NamedItem {
        let found = self.found(from, namespace, path);
        found.unwrap_or_else(|| NamedItem::Library(path.join("::")))
    }

    fn found(&self, from: ModuleId, namespace: Namespace, path: &[&str]) -> Option<NamedItem> {
        let Some((name, of @ [_, ..])) = path.split_last() else {
            let name = path.concat();
            return match name.as_str() {
                "crate" => Some(NamedItem::Module(ModuleId::ROOT)),
                "self" => Some(NamedItem::Module(from)),
                "super" => self.modules.parent(from).map(NamedItem::Module),
                CRATES => Some(NamedItem::Library(name)),
                text => {
                    let known = self.known.get(&from);
                    let known = known.and_then(|known| known.get(&Entry::Named(namespace, text)));
                    let known = known.map(|known| known.item.clone());
                    known.or_else(|| library(namespace, CRATES, text))
                }
            };
        };
        if *name == "self" {
            return match namespace {
                Namespace::Types => self.found(from, namespace, of),
                Namespace::Values | Namespace::Macros => None,
            };
        }
        match self.found(from, Namespace::Types, of)? {
            NamedItem::Module(id) if *name == "super" => {
                self.modules.parent(id).map(NamedItem::Module)
            }
            NamedItem::Module(id) => {
                let known = self.known.get(&id)?.get(&Entry::Named(namespace, name))?;
                self.sees(from, known.reach).then(|| known.item.clone())
            }
            NamedItem::Defined(id) => {
                let mut variants = variants_of(self.definitions[id.0]).iter();
                let variant = variants.find(|variant| variant.name.text == *name)?;
                Some(NamedItem::Variant(id, variant.name.text.clone()))
            }
            NamedItem::Library(of) => library(namespace, &of, name),
            NamedItem::Trait(_) | NamedItem::Function(_) | NamedItem::Variant(..) => None,
        }
    }

    pub(super) fn reaches(
        &self,
        from: ModuleId,
        (module, visibility): (ModuleId, Visibility),
    ) -> bool {
        self.sees(from, reach(self.modules, module, visibility))
    }

    pub(super) fn has_in_scope(&self, from: ModuleId, sought: TraitId) -> bool {
        let mut known = self.known.get(&from).into_iter().flat_map(HashMap::values);
        known.any(|known| known.item == NamedItem::Trait(sought))
    }

    fn sees(&self, from: ModuleId, reach: ModuleId) -> bool {
        let mut outwards = std::iter::successors(Some(from), |id| self.modules.parent(*id));
        outwards.any(|id| id == reach)
    }

    fn everything(&self, from: ModuleId, path: &[&str]) -> Option<Vec<(Entry<'a>, Known)>> {
        match self.found(from, Namespace::Types, path)? {
            NamedItem::Module(id) => {
                let known = self.known.get(&id).into_iter().flatten();
                let known = known.filter(|(_, known)| self.sees(from, known.reach));
                Some(known.map(|(name, known)| (*name, known.clone())).collect())
            }
            NamedItem::Defined(id) => {
                let variants = variants_of(self.definitions[id.0]).iter();
                let variants = variants.flat_map(|variant| {
                    let name = variant.name.text.as_str();
                    let item = NamedItem::Variant(id, name.to_string());
                    let reach = ModuleId::ROOT;
                    let known = Known { item, reach };
                    OF_TYPES_WITH_VALUES
                        .map(|namespace| (Entry::Named(namespace, name), known.clone()))
                });
                Some(variants.collect())
            }
            _ => None,
        }
    }

    fn with_uses(&self, written: &Table<'a>, uses: &[KnownUse<'a>]) -> Table<'a> {
        let named = uses.iter().flat_map(|used| {
            let KnownUse {
                module,
                item,
                reach,
            } = *used;
            let known = NAMESPACES.into_iter().filter_map(|namespace| {
                let found = self.found(module, namespace, &item.path.segments())?;
                let entry = match (&item.imported, &found) {
                    (Imported::Named(name), _) => Entry::Named(namespace, name),
                    (Imported::Nothing, NamedItem::Trait(id)) => Entry::Unnamed(*id),
                    (Imported::Nothing | Imported::Everything, _) => return None,
                };
                let item = found;
                Some((module, entry, Known { item, reach }))
            });
            known.collect::<Vec<_>>()
        });
        let everything = uses
            .iter()
            .filter(|used| used.item.imported == Imported::Everything);
        let everything = everything.flat_map(|used| {
            let known = self.everything(used.module, &used.item.path.segments());
            let known = known.unwrap_or_default().into_iter();
            known.map(|(name, Known { item, reach })| {
                let reach = reach.max(used.reach);
                (used.module, name, Known { item, reach })
            })
        });
        known(written.clone(), named.chain(everything))
    }

    fn check(&self, used: &KnownUse<'_>) -> Result<(), Error> {
        let KnownUse { module, item, .. } = *used;
        let path = item.path.segments();
        let found = match item.imported {
            Imported::Everything => self.everything(module, &path).map(|_| ()),
            Imported::Named(_) | Imported::Nothing => {
                let found = NAMESPACES.map(|namespace| self.found(module, namespace, &path));
                found.into_iter().flatten().next().map(|_| ())
            }
        };
        found.ok_or_else(|| Error {
            line: item.path.line,
            reason: Reason::Meaning {
                construct: "use of",
                name: item.to_string(),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::names::ExportedName;
    use crate::program::{TraitId, Type, TypeId};
    use crate::resolve::resolve;
    use crate::sources::{Refusal, load};
    use std::path::Path;

    #[test]
    fn when_resolve_with_path_to_struct_then_returns_the_one_it_names() {
        let cases = [
            ("struct S {}", "S", "S"),
            ("struct S {}", "self::S", "S"),
            ("struct S {}", "crate::S", "S"),
            ("mod a { pub struct A {} }", "a::A", "A"),
            ("mod a { pub(crate) struct A {} }", "crate::a::A", "A"),
            ("mod a { pub(super) struct A {} }", "self::a::A", "A"),
            ("mod a { pub mod b { pub struct B {} } }", "a::b::B", "B"),
            ("mod a { pub struct A {} } use a::A;", "A", "A"),
            (
                "use a::b; mod a { pub mod b { pub struct B {} } }",
                "b::B",
                "B",
            ),
            (
                "use b::A; mod b { pub use crate::a::A; } mod a { pub struct A {} }",
                "A",
                "A",
            ),
            ("mod a { pub struct A {} } use a::A as B;", "B", "A"),
            (
                "mod a { pub struct A {} pub struct B {} } use a::*; use a::B as A;",
                "A",
                "B",
            ),
            (
                "mod a { pub struct A {} pub use self::A as S; } use a::*; struct S {}",
                "S",
                "S",
            ),
            ("mod a { pub struct A {} } use a::*;", "A", "A"),
            (
                "mod a { pub struct A {} } use a::{self as b, A};",
                "b::A",
                "A",
            ),
            (
                "mod a { pub mod b { pub struct B {} } } use a::{b::{self}};",
                "b::B",
                "B",
            ),
            ("mod a { pub struct A {} } use crate::{a::{*}};", "A", "A"),
            (
                "use b::*; mod a { pub struct A {} } mod b { pub use super::a::*; }",
                "A",
                "A",
            ),
            (
                "mod a { pub(crate) use b::B; mod b { pub struct B {} } }",
                "a::B",
                "B",
            ),
            (
                "mod a { pub(super) use self::b::B; pub mod b { pub struct B {} } } use a::B;",
                "self::B",
                "B",
            ),
        ];
        for (source, path, expected) in cases {
            let source = format!("{source} fn f(a: {path}) {{}}");
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            let program = resolve(&modules).unwrap();
            let mut names = program.definitions.iter().map(|found| &found.name);
            let id = names.position(|name| *name == ExportedName::from(expected));
            let ty = Type::Defined(TypeId(id.unwrap()), vec![]);
            assert_eq!(program.functions[0].locals[0].ty, ty, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_path_to_an_item_of_the_library_then_returns_the_same_as_for_its_name() {
        let cases = [
            ("use std::boxed;", "a: boxed::Box<u8>", "a: Box<u8>"),
            ("use std::option;", "a: option::Option<u8>", "a: Option<u8>"),
            ("use std::string;", "a: string::String", "a: String"),
            ("use std::vec;", "a: vec::Vec<u8>", "a: Vec<u8>"),
            (
                "use std::{result, collections as c};",
                "a: result::Result<u8, c::HashMap<u8, u8>>",
                "a: Result<u8, HashMap<u8, u8>>",
            ),
            (
                "use std::collections::{self, HashMap};",
                "a: HashMap<u8, u8>, b: collections::HashMap<u8, u8>",
                "a: HashMap<u8, u8>, b: HashMap<u8, u8>",
            ),
            ("", "a: std::vec::Vec<u8>", "a: Vec<u8>"),
            ("", "a: core::option::Option<u8>", "a: Option<u8>"),
            (
                "use core as c;",
                "a: c::option::Option<u8>",
                "a: Option<u8>",
            ),
            ("use std::vec::Vec as V;", "a: V<u8>", "a: Vec<u8>"),
            ("mod std {}", "a: ::std::vec::Vec<u8>", "a: Vec<u8>"),
            (
                "mod std {} use ::std::vec;",
                "a: vec::Vec<u8>",
                "a: Vec<u8>",
            ),
            (
                "struct Vec {}",
                "a: ::core::vec::Vec<u8>",
                "a: std::vec::Vec<u8>",
            ),
            (
                "use a::v; mod a { pub use std::vec as v; }",
                "a: v::Vec<u8>",
                "a: Vec<u8>",
            ),
            (
                "use std::clone;",
                "a: impl clone::Clone + std::fmt::Debug",
                "a: impl Clone + Debug",
            ),
            ("use std::cmp;", "a: impl cmp::Eq", "a: impl Eq"),
            ("use std::cmp;", "a: impl cmp::Ord", "a: impl Ord"),
            (
                "use std::cmp;",
                "a: impl cmp::PartialEq",
                "a: impl PartialEq",
            ),
            (
                "use std::cmp;",
                "a: impl cmp::PartialOrd",
                "a: impl PartialOrd",
            ),
            ("use std::hash;", "a: impl hash::Hash", "a: impl Hash"),
            ("use std::marker;", "a: impl marker::Copy", "a: impl Copy"),
            (
                "use std::marker;",
                "a: impl marker::Send + marker::Sync + marker::Sized",
                "a: impl Send + Sync + Sized",
            ),
            (
                "use std::ops;",
                "a: impl ops::AddAssign + ops::SubAssign + ops::MulAssign",
                "a: impl AddAssign + SubAssign + MulAssign",
            ),
            (
                "use std::ops;",
                "a: impl ops::DivAssign + ops::RemAssign",
                "a: impl DivAssign + RemAssign",
            ),
            ("use std::ops;", "a: impl ops::Fn(u8)", "a: impl Fn(u8)"),
            (
                "use std::ops;",
                "a: impl ops::FnMut(u8)",
                "a: impl FnMut(u8)",
            ),
            (
                "use std::ops;",
                "a: impl ops::FnOnce(u8)",
                "a: impl FnOnce(u8)",
            ),
        ];
        for (used, written, expected) in cases {
            let programs = [written, expected].map(|parameters| {
                let source = format!("{used} fn f({parameters}) {{}}");
                let file = Path::new("a.rs");
                let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
                resolve(&modules).unwrap()
            });
            let [found, expected] = programs.each_ref().map(|program| {
                let locals = program.functions[0].locals.iter();
                let types: Vec<&Type> = locals.map(|local| &local.ty).collect();
                let parameters = program.functions[0].type_parameters.iter();
                let constraints: Vec<_> = parameters.map(|declared| &declared.constraint).collect();
                (types, constraints)
            });
            assert_eq!(found, expected, "{used} {written}");
        }
    }

    #[test]
    fn when_resolve_with_operators_of_the_library_by_path_then_returns_the_same_as_for_their_names()
    {
        for name in ["Add", "Sub", "Mul", "Div", "Rem", "Neg"] {
            let programs = ["ops::", ""].map(|module| {
                let source = format!(
                    "use std::ops; use std::ops::{name};
                    fn f<T: {module}{name}<Output = T>>(a: T) {{}}"
                );
                let file = Path::new("a.rs");
                let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
                resolve(&modules).unwrap()
            });
            let [found, expected] = &programs;
            assert_eq!(found, expected, "{name}");
        }
    }

    #[test]
    fn when_resolve_with_path_in_a_derive_then_returns_the_same_as_for_the_name_of_the_trait() {
        let cases = [
            ("", "std::clone::Clone, ::std::marker::Copy", "Clone, Copy"),
            ("use std::clone;", "clone::Clone", "Clone"),
            ("use std::cmp::PartialEq as Same;", "Same", "PartialEq"),
            (
                "use std::cmp::PartialEq as Clone;",
                "Clone",
                "::std::cmp::PartialEq",
            ),
            (
                "use a::*; mod a { pub use std::clone::Clone as C; }",
                "C",
                "Clone",
            ),
            ("trait Clone {}", "Clone", "std::clone::Clone"),
            ("use E::*; enum E { Clone }", "Clone", "std::clone::Clone"),
        ];
        for (used, written, expected) in cases {
            let programs = [written, expected].map(|derives| {
                let source = format!("{used} #[derive({derives})] struct S {{ a: Vec<u8> }}");
                let file = Path::new("a.rs");
                let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
                resolve(&modules).unwrap()
            });
            let [found, expected] = &programs;
            assert_eq!(found, expected, "{used} {written}");
        }
    }

    #[test]
    fn when_resolve_with_path_in_a_module_then_returns_the_struct_it_names() {
        let cases = [
            ("super::S", "S"),
            ("crate::S", "S"),
            ("A", "A"),
            ("self::A", "A"),
            ("b::B", "B"),
            ("b::super::A", "A"),
            ("crate::a::b::B", "B"),
        ];
        for (path, expected) in cases {
            let source = format!(
                "struct S {{}}
                mod a {{ struct A {{}} mod b {{ pub struct B {{}} }} fn f(a: {path}) {{}} }}"
            );
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            let program = resolve(&modules).unwrap();
            let mut names = program.definitions.iter().map(|found| &found.name);
            let id = names.position(|name| *name == ExportedName::from(expected));
            let ty = Type::Defined(TypeId(id.unwrap()), vec![]);
            assert_eq!(program.functions[0].locals[0].ty, ty, "{path}");
        }
    }

    #[test]
    fn when_resolve_with_path_that_names_nothing_visible_then_returns_it_with_its_line() {
        let cases = [
            ("mod a { struct A {} }", "a::A"),
            ("mod a { pub mod b { pub(super) struct A {} } }", "a::b::A"),
            ("mod a { mod b { pub struct A {} } }", "a::b::A"),
            ("mod a { pub(self) struct A {} }", "a::A"),
            ("mod a { pub fn a() {} }", "a::a"),
            ("mod a {}", "a"),
            ("mod a {}", "a::A"),
            ("struct S {}", "super::S"),
            ("struct S {}", "a::S"),
            ("trait T {}", "T::S"),
            ("enum E { A }", "E::A"),
            ("enum E { A }", "E::B"),
            ("use std::fmt;", "fmt::Formatter"),
            ("use std::fmt;", "fmt::vec::Vec"),
            ("mod std {}", "std::vec::Vec"),
            ("mod fmt {}", "fmt::Debug"),
            ("mod a {}", "::a"),
            ("mod a {}", "::std::a"),
        ];
        for (source, path) in cases {
            let source = format!("{source} fn f(\na: {path}) {{}}");
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "type",
                    name: path.to_string(),
                },
            };
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            assert_eq!(resolve(&modules), Err(expected), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_use_of_nothing_known_then_returns_it_with_its_line() {
        let cases = [
            "a::b",
            "a::A",
            "std::collections::HashSet",
            "std::collections::*",
            "a::A::*",
            "a::A as _",
            "a::b as B",
            "super::S",
            "Vec as V",
            "std::vec::Vec::new",
            "std::rc",
            "std::fmt::Display",
            "std::fmt::*",
            "std::option::Option::Some",
            "::a",
            "::*",
        ];
        for path in cases {
            let source = format!("mod a {{ struct A {{}} }}\nuse {path};");
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "use of",
                    name: path.split(" as ").next().unwrap().to_string(),
                },
            };
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            assert_eq!(resolve(&modules), Err(expected), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_uses_in_a_circle_then_returns_the_first() {
        let source = "mod a {\npub use super::b::A; }\nmod b { pub use super::a::A; }";
        let expected = Error {
            line: 2,
            reason: Reason::Meaning {
                construct: "use of",
                name: "super::b::A".to_string(),
            },
        };
        let file = Path::new("a.rs");
        let (_, modules) = load::<Refusal>(file, source, &|_| Ok(None)).unwrap();
        assert_eq!(resolve(&modules), Err(expected));
    }

    #[test]
    fn when_resolve_with_two_modules_that_use_everything_of_each_other_then_returns_program() {
        let source = "mod a { pub use super::b::*; pub struct A {} pub fn f(b: B) {} }
            mod b { pub use super::a::*; pub struct B {} pub fn g(a: A) {} }";
        let file = Path::new("a.rs");
        let (_, modules) = load::<Refusal>(file, source, &|_| Ok(None)).unwrap();
        let program = resolve(&modules).unwrap();
        let types = program
            .functions
            .iter()
            .map(|function| &function.locals[0].ty);
        let [a, b] = [0, 1].map(|id| Type::Defined(TypeId(id), vec![]));
        assert_eq!(types.collect::<Vec<_>>(), [&b, &a]);
    }

    #[test]
    fn when_resolve_with_use_of_struct_without_named_fields_then_returns_its_values() {
        let cases = [
            ("use a::S;", "S(1)", 0),
            ("use a::S as T;", "T(1)", 0),
            ("use a::*;", "S(1)", 0),
            ("", "a::S(1)", 0),
            ("use a::U;", "U", 1),
            ("use a::*;", "U", 1),
            ("use a::U as T;", "T", 1),
            ("", "a::U", 1),
        ];
        for (used, value, id) in cases {
            let source = format!(
                "{used} mod a {{ pub struct S(pub u8); pub struct U; }} fn f() {{ let b = {value}; }}"
            );
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            let program = resolve(&modules).unwrap();
            let expected = Type::Defined(TypeId(id), vec![]);
            assert_eq!(
                program.functions[0].locals[0].ty, expected,
                "{used} {value}"
            );
        }
    }

    #[test]
    fn when_resolve_with_use_of_everything_then_returns_only_what_its_module_shows() {
        let source = "mod a { pub mod b { pub(super) struct B {} } pub use b::*; }\nuse a::*; fn f(\nb: B) {}";
        let expected = Error {
            line: 3,
            reason: Reason::Meaning {
                construct: "type",
                name: "B".to_string(),
            },
        };
        let file = Path::new("a.rs");
        let (_, modules) = load::<Refusal>(file, source, &|_| Ok(None)).unwrap();
        assert_eq!(resolve(&modules), Err(expected));
    }

    #[test]
    fn when_resolve_with_trait_of_other_module_then_returns_it() {
        let source = "mod a { pub trait T {} } use a::T; fn f(a: Box<dyn T>, b: &dyn a::T) {}";
        let file = Path::new("a.rs");
        let (_, modules) = load::<Refusal>(file, source, &|_| Ok(None)).unwrap();
        let program = resolve(&modules).unwrap();
        let object = || Type::Object(TraitId(0));
        let locals = program.functions[0].locals.iter();
        let types: Vec<&Type> = locals.map(|local| &local.ty).collect();
        assert_eq!(
            types,
            [
                &Type::Box(object().into()),
                &Type::Reference(object().into())
            ]
        );
    }
}
