use std::collections::HashMap;
use std::ops::ControlFlow;

use crate::error::{Error, Reason};
use crate::modules::{ModuleId, Modules};
use crate::program::{TraitId, TypeId};
use crate::resolve::{HASH_MAP, variants_of};
use crate::syntax::{self, Visibility, Visible};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Namespace {
    Types,
    Values,
}

#[derive(Clone, PartialEq)]
pub(super) enum NamedItem<'a> {
    Module(ModuleId),
    Defined(TypeId),
    Trait(TraitId),
    Function(FreeFunction),
    Variant(TypeId, &'a str),
    Library(String),
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct FreeFunction(pub(super) usize);

#[derive(Clone, PartialEq)]
struct Known<'a> {
    item: NamedItem<'a>,
    reach: ModuleId,
}

type Table<'a> = HashMap<(ModuleId, Namespace, &'a str), Known<'a>>;

pub(super) struct Names<'a> {
    modules: &'a Modules,
    definitions: Vec<&'a syntax::Definition>,
    known: Table<'a>,
}

impl<'a> TryFrom<&'a Modules> for Names<'a> {
    type Error = Error;

    fn try_from(modules: &'a Modules) -> Result<Self, Error> {
        let reach = |module, visibility| match visibility {
            Visibility::Module => module,
            Visibility::Parent => modules.parent(module).unwrap_or(module),
            Visibility::Crate => ModuleId::ROOT,
        };
        let entry = |module, namespace, name: &'a str, visibility, item| {
            let reach = reach(module, visibility);
            ((module, namespace, name), Known { item, reach })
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
        let types = types.map(|((module, Visible { visibility, item }), id)| {
            let name = &item.name.text;
            let item = NamedItem::Defined(id);
            entry(module, Namespace::Types, name, *visibility, item)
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
        let written: Table<'a> = written.collect();
        let uses = modules.items().flat_map(|(module, items)| {
            let uses = items.uses.iter();
            uses.map(move |Visible { visibility, item }| {
                let reach = reach(module, *visibility);
                Use {
                    module,
                    item,
                    reach,
                }
            })
        });
        let uses: Vec<Use<'a>> = uses.collect();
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

struct Use<'a> {
    module: ModuleId,
    item: &'a syntax::QualifiedName,
    reach: ModuleId,
}

impl<'a> Names<'a> {
    pub(super) fn item(
        &self,
        from: ModuleId,
        namespace: Namespace,
        path: &[&str],
    ) -> NamedItem<'a> {
        let found = self.found(from, namespace, path);
        found.unwrap_or_else(|| NamedItem::Library(path.join("::")))
    }

    fn found(&self, from: ModuleId, namespace: Namespace, path: &[&str]) -> Option<NamedItem<'a>> {
        let Some((name, of @ [_, ..])) = path.split_last() else {
            let name = path.concat();
            return match name.as_str() {
                "crate" => Some(NamedItem::Module(ModuleId::ROOT)),
                "self" => Some(NamedItem::Module(from)),
                "super" => self.modules.parent(from).map(NamedItem::Module),
                text => {
                    let known = self.known.get(&(from, namespace, text));
                    let known = known.map(|known| known.item.clone());
                    Some(known.unwrap_or(NamedItem::Library(name)))
                }
            };
        };
        match self.found(from, Namespace::Types, of)? {
            NamedItem::Module(id) if *name == "super" => {
                self.modules.parent(id).map(NamedItem::Module)
            }
            NamedItem::Module(id) => {
                let known = self.known.get(&(id, namespace, name))?;
                self.sees(from, known.reach).then(|| known.item.clone())
            }
            NamedItem::Defined(id) => {
                let mut variants = variants_of(self.definitions[id.0]).iter();
                let variant = variants.find(|variant| variant.name.text == *name)?;
                Some(NamedItem::Variant(id, &variant.name.text))
            }
            NamedItem::Library(of) => Some(NamedItem::Library(format!("{of}::{name}"))),
            NamedItem::Trait(_) | NamedItem::Function(_) | NamedItem::Variant(..) => None,
        }
    }

    fn sees(&self, from: ModuleId, reach: ModuleId) -> bool {
        let mut outwards = std::iter::successors(Some(from), |id| self.modules.parent(*id));
        outwards.any(|id| id == reach)
    }

    fn with_uses(&self, written: &Table<'a>, uses: &[Use<'a>]) -> Table<'a> {
        let known = uses.iter().flat_map(|used| {
            let Use {
                module,
                item,
                reach,
            } = *used;
            let known = [Namespace::Types, Namespace::Values].map(|namespace| {
                let name = (module, namespace, item.name.as_str());
                let item = self.found(module, namespace, &item.segments())?;
                Some((name, Known { item, reach }))
            });
            known.into_iter().flatten()
        });
        known.fold(written.clone(), |mut table, (name, known)| {
            table.entry(name).or_insert(known);
            table
        })
    }

    fn check(&self, used: &Use<'_>) -> Result<(), Error> {
        let name = used.item;
        let found = [Namespace::Types, Namespace::Values]
            .into_iter()
            .find_map(|namespace| self.found(used.module, namespace, &name.segments()));
        let operators = ["Add", "Sub", "Mul", "Div", "Rem", "Neg"].into_iter();
        let mut operators = operators.flat_map(|name| [name.to_string(), format!("{name}Assign")]);
        let is_supported = match found {
            None => false,
            Some(NamedItem::Library(name)) => match name.as_str() {
                HASH_MAP | "std::fmt::Debug" | "std::hash::Hash" => true,
                name => name
                    .strip_prefix("std::ops::")
                    .is_some_and(|name| operators.any(|operator| operator == name)),
            },
            Some(_) => true,
        };
        match is_supported {
            true => Ok(()),
            false => Err(Error {
                line: name.line,
                reason: Reason::Meaning {
                    construct: "use of",
                    name: name.to_string(),
                },
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::modules::Modules;
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::program::{TraitId, Type, TypeId};
    use crate::resolve::resolve;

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
            let modules = Modules::from(parse(&source).unwrap());
            let program = resolve(&modules).unwrap();
            let mut names = program.definitions.iter().map(|found| &found.name);
            let id = names.position(|name| *name == ExportedName::from(expected));
            let ty = Type::Defined(TypeId(id.unwrap()), vec![]);
            assert_eq!(program.functions[0].locals[0].ty, ty, "{source}");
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
            let modules = Modules::from(parse(&source).unwrap());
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
            let modules = Modules::from(parse(&source).unwrap());
            assert_eq!(resolve(&modules), Err(expected), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_use_of_nothing_known_then_returns_it_with_its_line() {
        let cases = [
            "a::b",
            "a::A",
            "std::collections::HashSet",
            "self::Vec::new",
            "super::S",
        ];
        for path in cases {
            let source = format!("mod a {{ struct A {{}} }}\nuse {path};");
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "use of",
                    name: path.to_string(),
                },
            };
            let modules = Modules::from(parse(&source).unwrap());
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
        let modules = Modules::from(parse(source).unwrap());
        assert_eq!(resolve(&modules), Err(expected));
    }

    #[test]
    fn when_resolve_with_trait_of_other_module_then_returns_it() {
        let source = "mod a { pub trait T {} } use a::T; fn f(a: Box<dyn T>, b: &dyn a::T) {}";
        let program = resolve(&Modules::from(parse(source).unwrap())).unwrap();
        let object = || Type::Object(TraitId(0));
        let locals = program.functions[0].locals.iter();
        let types: Vec<&Type> = locals.map(|local| &local.ty).collect();
        assert_eq!(types, [&object(), &Type::Reference(object().into())]);
    }
}
