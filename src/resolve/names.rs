use std::collections::HashMap;

use crate::program::{TraitId, TypeId};
use crate::syntax;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Namespace {
    Types,
    Values,
}

#[derive(Clone)]
pub(super) enum Item {
    Defined(TypeId),
    Trait(TraitId),
    Function(FreeFunction),
    Library(String),
}

#[derive(Clone, Copy)]
pub(super) struct FreeFunction(pub(super) usize);

pub(super) struct Names<'a>(HashMap<(Namespace, &'a str), Item>);

impl<'a> From<&'a syntax::File> for Names<'a> {
    fn from(source: &'a syntax::File) -> Self {
        let definitions = source.definitions.iter().map(|definition| &definition.name);
        let definitions = definitions.zip((0..).map(TypeId).map(Item::Defined));
        let traits = source.traits.iter().map(|defined| &defined.name);
        let traits = traits.zip((0..).map(TraitId).map(Item::Trait));
        let types = definitions.chain(traits);
        let types = types.map(|(name, item)| ((Namespace::Types, name.text.as_str()), item));
        let functions = source.functions.iter();
        let functions = functions.map(|function| &function.signature.name);
        let functions = functions.zip((0..).map(FreeFunction).map(Item::Function));
        let functions =
            functions.map(|(name, item)| ((Namespace::Values, name.text.as_str()), item));
        Names(types.chain(functions).collect())
    }
}

impl Names<'_> {
    pub(super) fn item(&self, namespace: Namespace, path: &[&str]) -> Item {
        let found = match path {
            [name] => self.0.get(&(namespace, *name)),
            _ => None,
        };
        found
            .cloned()
            .unwrap_or_else(|| Item::Library(path.join("::")))
    }
}
