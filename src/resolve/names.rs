use std::collections::HashMap;
use std::ops::ControlFlow;
use std::rc::Rc;

use crate::error::{Error, Reason};
use crate::floats::FloatConstant;
use crate::modules::{ModuleId, Modules};
use crate::parsed::IntErrorKind;
use crate::primitive::Float;
use crate::program::{TraitId, TypeId};
use crate::resolve::constants::DeclaredConstant;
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
    Constant(FreeConstant),
    ConstantOfBlock(Rc<DeclaredConstant>),
    Variant(TypeId, String),
    Library(String),
    LibraryFunction(LibraryFunction),
    LibraryConstant(Float, FloatConstant),
    IntErrorKind(IntErrorKind),
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum LibraryFunction {
    Arguments,
    Exit,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct FreeFunction(pub(super) usize);

#[derive(Clone, Copy, PartialEq)]
pub(super) struct FreeConstant(pub(super) usize);

#[derive(Clone, PartialEq)]
struct Known {
    item: NamedItem,
    reach: ModuleId,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Entry {
    Named(Namespace, String),
    Unnamed(TraitId),
}

type Table = HashMap<ModuleId, HashMap<Entry, Known>>;

#[derive(Clone, Copy)]
pub(super) struct Scope<'a> {
    pub(super) module: ModuleId,
    pub(super) blocks: &'a [BlockNames],
}

#[derive(Clone)]
pub(super) struct BlockNames {
    known: HashMap<Entry, Known>,
    pub(super) outside: usize,
}

impl From<ModuleId> for Scope<'_> {
    fn from(module: ModuleId) -> Self {
        let blocks = &[];
        Scope { module, blocks }
    }
}

impl<'a> Scope<'a> {
    pub(super) fn block_with(self, namespace: Namespace, name: &str) -> Option<&'a BlockNames> {
        let entry = Entry::Named(namespace, name.to_string());
        let mut outwards = self.blocks.iter().rev();
        outwards.find(|block| block.known.contains_key(&entry))
    }

    pub(super) fn without_locals(self) -> Vec<BlockNames> {
        let blocks = self.blocks.iter().cloned();
        let blocks = blocks.map(|block| BlockNames {
            outside: 0,
            ..block
        });
        blocks.collect()
    }
}

const NAMESPACES: [Namespace; 3] = [Namespace::Types, Namespace::Values, Namespace::Macros];
const OF_TYPES_WITH_VALUES: [Namespace; 2] = [Namespace::Types, Namespace::Values];

const CRATES: &str = "";
const STD: &str = "std";
const LIBRARY_FUNCTIONS: [(&str, &str, LibraryFunction); 2] = [
    ("std::env", "args", LibraryFunction::Arguments),
    ("std::process", "exit", LibraryFunction::Exit),
];
const LIBRARY: [(&str, &[&str]); 22] = [
    ("std::boxed", &["Box"]),
    ("std::clone", &["Clone"]),
    ("std::cmp", &["Eq", "Ord", "PartialEq", "PartialOrd"]),
    ("std::collections", &["HashMap", "HashSet"]),
    ("std::convert", &["From"]),
    ("std::default", &["Default"]),
    ("std::env", &[]),
    ("std::f32", &[]),
    ("std::f32::consts", &[]),
    ("std::f64", &[]),
    ("std::f64::consts", &[]),
    ("std::fmt", &["Debug"]),
    ("std::hash", &["Hash"]),
    ("std::marker", &["Copy", "Send", "Sized", "Sync"]),
    (
        "std::num",
        &["IntErrorKind", "ParseFloatError", "ParseIntError"],
    ),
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
            "Range",
            "RangeFrom",
            "RangeInclusive",
            "Rem",
            "RemAssign",
            "Sub",
            "SubAssign",
        ],
    ),
    ("std::option", &["Option"]),
    ("std::process", &["ExitCode"]),
    ("std::result", &["Result"]),
    ("std::str", &["ParseBoolError"]),
    ("std::string", &["String"]),
    ("std::vec", &["Vec"]),
];

pub(super) struct Names<'a> {
    modules: &'a Modules,
    definitions: Vec<&'a syntax::Definition>,
    known: Table,
}

impl<'a> TryFrom<&'a Modules> for Names<'a> {
    type Error = Error;

    fn try_from(modules: &'a Modules) -> Result<Self, Error> {
        let entry = |module, namespace, name: &str, visibility, item| {
            let reach = reach(modules, module, visibility);
            (
                module,
                Entry::Named(namespace, name.to_string()),
                Known { item, reach },
            )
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
        let constants = modules.items().flat_map(|(module, items)| {
            let constants = items.constants.iter();
            constants.map(move |constant| (module, constant))
        });
        let constants = constants.zip((0..).map(FreeConstant));
        let constants = constants.map(|((module, Visible { visibility, item }), id)| {
            let name = &item.name.text;
            let item = NamedItem::Constant(id);
            entry(module, Namespace::Values, name, *visibility, item)
        });
        let written = inside.chain(types).chain(traits).chain(functions);
        let written = written.chain(constants);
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
        uses.iter()
            .try_for_each(|used| names.check(used.module.into(), used.item))?;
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

fn known(start: Table, more: impl IntoIterator<Item = (ModuleId, Entry, Known)>) -> Table {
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
        Namespace::Values => {
            let constant = |float| {
                let constant = FloatConstant::of_consts(name);
                constant.map(|constant| NamedItem::LibraryConstant(float, constant))
            };
            match of {
                "std::f32::consts" => constant(Float::F32),
                "std::f64::consts" => constant(Float::F64),
                IntErrorKind::NAME => IntErrorKind::named(name).map(NamedItem::IntErrorKind),
                _ => {
                    let mut functions = LIBRARY_FUNCTIONS.into_iter();
                    let function =
                        functions.find(|(module, function, _)| (*module, *function) == (of, name));
                    function.map(|(_, _, function)| NamedItem::LibraryFunction(function))
                }
            }
        }
        Namespace::Types | Namespace::Macros => None,
    }
}

impl Names<'_> {
    pub(super) fn item(&self, from: Scope<'_>, namespace: Namespace, path: &[&str]) -> NamedItem {
        let found = self.found(from, namespace, path);
        found.unwrap_or_else(|| NamedItem::Library(path.join("::")))
    }

    fn found(&self, from: Scope<'_>, namespace: Namespace, path: &[&str]) -> Option<NamedItem> {
        let entry = |name: &str| Entry::Named(namespace, name.to_string());
        let Some((name, of @ [_, ..])) = path.split_last() else {
            let name = path.concat();
            return match name.as_str() {
                "crate" => Some(NamedItem::Module(ModuleId::ROOT)),
                "self" => Some(NamedItem::Module(from.module)),
                "super" => self.modules.parent(from.module).map(NamedItem::Module),
                CRATES => Some(NamedItem::Library(name)),
                text => {
                    let known = self
                        .outwards(from)
                        .find_map(|known| known.get(&entry(text)));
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
                let known = self.known.get(&id)?.get(&entry(name))?;
                self.sees(from.module, known.reach)
                    .then(|| known.item.clone())
            }
            NamedItem::Defined(id) => {
                let mut variants = variants_of(self.definitions[id.0]).iter();
                let variant = variants.find(|variant| variant.name.text == *name)?;
                Some(NamedItem::Variant(id, variant.name.text.clone()))
            }
            NamedItem::Library(of) => library(namespace, &of, name),
            NamedItem::Trait(_)
            | NamedItem::Function(_)
            | NamedItem::Constant(_)
            | NamedItem::ConstantOfBlock(_)
            | NamedItem::LibraryFunction(_)
            | NamedItem::LibraryConstant(..)
            | NamedItem::IntErrorKind(_)
            | NamedItem::Variant(..) => None,
        }
    }

    fn outwards<'s>(&'s self, from: Scope<'s>) -> impl Iterator<Item = &'s HashMap<Entry, Known>> {
        let blocks = from.blocks.iter().rev().map(|block| &block.known);
        blocks.chain(self.known.get(&from.module))
    }

    pub(super) fn reaches(
        &self,
        from: ModuleId,
        (module, visibility): (ModuleId, Visibility),
    ) -> bool {
        self.sees(from, reach(self.modules, module, visibility))
    }

    pub(super) fn has_in_scope(&self, from: Scope<'_>, sought: TraitId) -> bool {
        let mut known = self.outwards(from).flat_map(HashMap::values);
        known.any(|known| known.item == NamedItem::Trait(sought))
    }

    fn sees(&self, from: ModuleId, reach: ModuleId) -> bool {
        let mut outwards = std::iter::successors(Some(from), |id| self.modules.parent(*id));
        outwards.any(|id| id == reach)
    }

    fn everything(&self, from: Scope<'_>, path: &[&str]) -> Option<Vec<(Entry, Known)>> {
        match self.found(from, Namespace::Types, path)? {
            NamedItem::Module(id) => {
                let known = self.known.get(&id).into_iter().flatten();
                let known = known.filter(|(_, known)| self.sees(from.module, known.reach));
                let known = known.map(|(name, known)| (name.clone(), known.clone()));
                Some(known.collect())
            }
            NamedItem::Defined(id) => {
                let variants = variants_of(self.definitions[id.0]).iter();
                let variants = variants.flat_map(|variant| {
                    let name = &variant.name.text;
                    let item = NamedItem::Variant(id, name.clone());
                    let reach = ModuleId::ROOT;
                    let known = Known { item, reach };
                    OF_TYPES_WITH_VALUES
                        .map(|namespace| (Entry::Named(namespace, name.clone()), known.clone()))
                });
                Some(variants.collect())
            }
            NamedItem::Library(name) if name == IntErrorKind::NAME => {
                let known = IntErrorKind::ALL.map(|kind| {
                    let name = Entry::Named(Namespace::Values, kind.name().to_string());
                    let item = NamedItem::IntErrorKind(kind);
                    let reach = ModuleId::ROOT;
                    (name, Known { item, reach })
                });
                Some(known.into())
            }
            _ => None,
        }
    }

    fn imported(
        &self,
        from: Scope<'_>,
        used: &syntax::Use,
        reach: ModuleId,
    ) -> Vec<(Entry, Known)> {
        let path = used.path.segments();
        let named = |entry: &dyn Fn(Namespace, &NamedItem) -> Option<Entry>| {
            let known = NAMESPACES.into_iter().filter_map(|namespace| {
                let item = self.found(from, namespace, &path)?;
                Some((entry(namespace, &item)?, Known { item, reach }))
            });
            known.collect()
        };
        match &used.imported {
            Imported::Named(name) => {
                named(&|namespace, _| Some(Entry::Named(namespace, name.clone())))
            }
            Imported::Nothing => named(&|_, item| match item {
                NamedItem::Trait(id) => Some(Entry::Unnamed(*id)),
                _ => None,
            }),
            Imported::Everything => {
                let known = self.everything(from, &path).unwrap_or_default();
                let known = known.into_iter().map(|(name, Known { item, reach: of })| {
                    let reach = of.max(reach);
                    (name, Known { item, reach })
                });
                known.collect()
            }
        }
    }

    fn with_uses(&self, written: &Table, uses: &[KnownUse<'_>]) -> Table {
        let (everything, named): (Vec<_>, Vec<_>) = uses
            .iter()
            .partition(|used| used.item.imported == Imported::Everything);
        let found = named.into_iter().chain(everything).flat_map(|used| {
            let found = self.imported(used.module.into(), used.item, used.reach);
            let found = found.into_iter();
            found.map(|(name, known)| (used.module, name, known))
        });
        known(written.clone(), found)
    }

    pub(super) fn block(
        &self,
        from: Scope<'_>,
        uses: &[syntax::Use],
        outside: usize,
    ) -> Result<BlockNames, Error> {
        let (everything, named): (Vec<_>, Vec<_>) = uses
            .iter()
            .partition(|used| used.imported == Imported::Everything);
        let uses: Vec<&syntax::Use> = named.into_iter().chain(everything).collect();
        let around = |found: &[Vec<(Entry, Known)>], itself: usize| {
            let others = found.iter().enumerate();
            let others = others.filter(|(index, _)| *index != itself);
            let block = BlockNames::new(others.flat_map(|(_, found)| found), outside);
            let blocks = from.blocks.iter().cloned().chain([block]);
            blocks.collect::<Vec<BlockNames>>()
        };
        let start = vec![Vec::new(); uses.len()];
        let found = (0..=uses.len()).try_fold(start, |found, _| {
            let next = uses.iter().enumerate().map(|(index, used)| {
                let blocks = &around(&found, index);
                self.imported(Scope { blocks, ..from }, used, from.module)
            });
            let next: Vec<_> = next.collect();
            match next == found {
                true => ControlFlow::Break(found),
                false => ControlFlow::Continue(next),
            }
        });
        let (ControlFlow::Break(found) | ControlFlow::Continue(found)) = found;
        uses.iter().enumerate().try_for_each(|(index, used)| {
            let blocks = &around(&found, index);
            self.check(Scope { blocks, ..from }, used)
        })?;
        Ok(BlockNames::new(found.iter().flatten(), outside))
    }

    fn check(&self, from: Scope<'_>, used: &syntax::Use) -> Result<(), Error> {
        let path = used.path.segments();
        let found = match used.imported {
            Imported::Everything => self.everything(from, &path).map(|_| ()),
            Imported::Named(_) | Imported::Nothing => {
                let found = NAMESPACES.map(|namespace| self.found(from, namespace, &path));
                found.into_iter().flatten().next().map(|_| ())
            }
        };
        found.ok_or_else(|| unresolved(used))
    }
}

impl BlockNames {
    pub(super) fn with_constants<'s>(
        mut self,
        module: ModuleId,
        constants: impl IntoIterator<Item = (&'s syntax::Constant, DeclaredConstant)>,
    ) -> Self {
        let constants = constants.into_iter().map(|(written, declared)| {
            let name = Entry::Named(Namespace::Values, written.name.text.clone());
            let item = NamedItem::ConstantOfBlock(Rc::new(declared));
            (
                name,
                Known {
                    item,
                    reach: module,
                },
            )
        });
        self.known.extend(constants);
        self
    }

    fn new<'a>(found: impl Iterator<Item = &'a (Entry, Known)>, outside: usize) -> Self {
        let known = found.fold(HashMap::new(), |mut known, (name, found)| {
            known.entry(name.clone()).or_insert(found.clone());
            known
        });
        BlockNames { known, outside }
    }
}

fn unresolved(used: &syntax::Use) -> Error {
    Error {
        line: used.path.line,
        reason: Reason::Meaning {
            construct: "use of",
            name: used.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::names::ExportedName;
    use crate::program::{Kind, TraitId, Type, TypeId};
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
            (
                "use std::num;",
                "a: num::ParseIntError, b: num::ParseFloatError, c: num::IntErrorKind",
                "a: ParseIntError, b: ParseFloatError, c: IntErrorKind",
            ),
            (
                "use std::str;",
                "a: str::ParseBoolError",
                "a: ParseBoolError",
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
    fn when_resolve_with_path_to_the_trait_of_an_impl_then_returns_the_same_as_for_its_name() {
        let cases = [
            ("clone::Clone", "Clone", "fn clone(&self) -> S { S }"),
            ("convert::From<u8>", "From<u8>", "fn from(a: u8) -> S { S }"),
            ("default::Default", "Default", "fn default() -> S { S }"),
        ];
        for (written, name, method) in cases {
            let programs = [written, name].map(|implemented| {
                let source = format!(
                    "use std::{{clone, convert, default}}; struct S;
                    impl {implemented} for S {{ {method} }}"
                );
                let file = Path::new("a.rs");
                let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
                resolve(&modules).unwrap()
            });
            let [found, expected] = &programs;
            assert_eq!(found, expected, "{written}");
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
            (
                "mod a { pub struct A {} } mod b { use super::a::*; }",
                "b::A",
            ),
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
            "std::collections::BTreeSet",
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

    #[test]
    fn when_resolve_with_uses_in_blocks_then_returns_the_same_as_for_the_whole_paths() {
        let modules = "fn x() -> u8 { 0 }
            mod a {
                pub use self::xa as x;
                pub fn xa() -> u8 { 1 }
                pub struct T(pub u8);
                pub struct N { pub n: u8 }
                pub enum E { P, Q }
                pub mod a { pub use self::xaa as x; pub fn xaa() -> u8 { 2 } }
            }
            mod b { pub mod a { pub use self::xba as x; pub fn xba() -> u8 { 3 } } }";
        let cases = [
            ("use a::x; x()", "a::xa()"),
            ("x(); use a::x; x()", "a::xa(); a::xa()"),
            ("{ use a::x; x(); } x()", "{ a::xa(); } x()"),
            ("use a::x; { x() }", "{ a::xa() }"),
            ("use a::x; { use b::a::x; x() }", "{ b::a::xba() }"),
            ("use a::x as z; z()", "a::xa()"),
            (
                "let y = z; { use a::x as y; y() }",
                "let y = z; { a::xa() }",
            ),
            (
                "let y = z; { use a::x as y; { y() } }",
                "let y = z; { { a::xa() } }",
            ),
            ("use a::x as y; let y = z; y", "let y = z; y"),
            (
                "use a::x as y; let y = z; { use a::x as y; y() }",
                "let y = z; { a::xa() }",
            ),
            ("let a = z; { use a::a; a }", "let a = z; { a }"),
            ("let fmt = z; { use std::fmt; fmt }", "let fmt = z; { fmt }"),
            ("use a::a; a::x()", "a::a::xaa()"),
            ("use b::a; use a::x; x()", "b::a::xba()"),
            ("use a::x; use b::a; x()", "b::a::xba()"),
            (
                "use a::x; { use b::a; a::x() + x() }",
                "{ b::a::xba() + a::xa() }",
            ),
            ("use c::a::x; use b as c; x()", "b::a::xba()"),
            ("use d::x; use c::a as d; use b as c; x()", "b::a::xba()"),
            ("use a::T as _; z", "z"),
            ("use a::*; x()", "a::xa()"),
            ("use a::x; use b::a::*; x()", "a::xa()"),
            ("use b::a::*; use a::a::x; x()", "a::a::xaa()"),
            (
                "use a::T; let y: T = T(z); y.0",
                "let y: a::T = a::T(z); y.0",
            ),
            (
                "use a::N as T; let y: T = T { n: z }; y.n",
                "let y: a::N = a::N { n: z }; y.n",
            ),
            (
                "use a::T as F; let y: F = F(z); y.0",
                "let y: a::T = a::T(z); y.0",
            ),
            (
                "use a::E::{self, *}; match E::P { P => 1, Q => 2 }",
                "match a::E::P { a::E::P => 1, a::E::Q => 2 }",
            ),
            (
                "use std::collections::{self, HashMap as M}; let y: M<u8, u8> = collections::HashMap::new(); z",
                "let y: HashMap<u8, u8> = HashMap::new(); z",
            ),
        ];
        for (written, expected) in cases {
            let programs = [written, expected].map(|body| {
                let source =
                    format!("{modules} fn f<T, F: Fn(u8)>(z: u8, t: T, c: F) -> u8 {{ {body} }}");
                let file = Path::new("a.rs");
                let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
                resolve(&modules).map_err(|error| error.reason)
            });
            let [found, expected] = programs;
            assert!(found.is_ok(), "{written}: {found:?}");
            assert_eq!(found, expected, "{written}");
        }
    }

    #[test]
    fn when_resolve_with_use_of_nothing_known_in_a_block_then_returns_it_with_its_line() {
        let cases = [
            ("use a::S;", "a::S"),
            ("use a::a;", "a::a"),
            ("use std::rc::Rc;", "std::rc::Rc"),
            (
                "use std::num::ParseIntError::*;",
                "std::num::ParseIntError::*",
            ),
            ("use c::*;", "c::*"),
            ("use a::b; use b::a;", "a::b"),
            ("use a::S as T; use a::b as a;", "a::S"),
        ];
        for (used, name) in cases {
            let source = format!(
                "mod a {{ struct S {{}} pub mod b {{}} }} mod b {{ pub mod a {{}} }}
                fn c() {{}}
                fn f() {{\n{used} }}"
            );
            let expected = Error {
                line: 4,
                reason: Reason::Meaning {
                    construct: "use of",
                    name: name.to_string(),
                },
            };
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            assert_eq!(resolve(&modules), Err(expected), "{used}");
        }
    }

    #[test]
    fn when_resolve_with_method_of_a_trait_used_in_a_block_then_returns_it_only_there() {
        let cases = [
            ("use a::T; b.t()", true),
            ("use a::T as _; { b.t() }", true),
            ("use a::*; b.t()", true),
            ("{ use a::T; } b.t()", false),
            ("use a::T as _; { use a::x as b; } b.t()", true),
            ("b.t()", false),
        ];
        for (body, is_found) in cases {
            let source = format!(
                "struct S {{}} fn f(b: S) -> u8 {{ {body} }} mod a {{ pub fn x() {{}}
                pub trait T {{ fn t(&self) -> u8; }} impl T for super::S {{ fn t(&self) -> u8 {{ 1 }} }} }}"
            );
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            assert_eq!(resolve(&modules).is_ok(), is_found, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_path_to_a_constant_then_returns_the_constant() {
        let cases = [
            ("super::A", "A"),
            ("crate::A", "A"),
            ("self::B", "B"),
            ("C", "C"),
            ("D", "C"),
            ("c::C", "C"),
        ];
        for (value, expected) in cases {
            let source = format!(
                "const A: u8 = 1; mod b {{ use c::{{C, C as D}}; const B: u8 = 1;
                fn f() -> u8 {{ {value} }} mod c {{ pub const C: u8 = 1; }} }}"
            );
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            let program = resolve(&modules).unwrap();
            let found = &program.functions[0].body.value.as_ref().unwrap().kind;
            let expected = ExportedName::from(expected);
            assert!(
                matches!(found, Kind::Constant(name) if *name == expected),
                "{value}: {found:?}"
            );
        }
    }
}
