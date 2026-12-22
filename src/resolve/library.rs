use crate::names::{ExportedName, LibraryName};
use crate::primitive::Integer;
use crate::program::{StrMethod, Type};

pub(crate) fn str_method(name: &str) -> Option<(StrMethod, Type)> {
    match name {
        "len" => Some((StrMethod::Len, Type::Integer(Integer::Usize))),
        "is_empty" => Some((StrMethod::IsEmpty, Type::Bool)),
        "to_string" => Some((StrMethod::ToString, Type::String)),
        _ => None,
    }
}

pub(crate) const VALUE: &str = "value";
pub(crate) const ERROR: &str = "error";

#[derive(Clone, Copy)]
pub(crate) enum Constructor {
    Some,
    None,
    Ok,
    Err,
}

impl Constructor {
    pub(crate) fn new(name: &str) -> Option<Self> {
        match name {
            "Some" => Some(Constructor::Some),
            "None" => Some(Constructor::None),
            "Ok" => Some(Constructor::Ok),
            "Err" => Some(Constructor::Err),
            _ => None,
        }
    }

    pub(crate) fn of_path(definition: &str, variant: &str) -> Option<Self> {
        let constructor = Constructor::new(variant)?;
        let (of, _) = constructor.rust_names();
        (of == definition).then_some(constructor)
    }

    pub(crate) fn rust_names(self) -> (&'static str, &'static str) {
        match self {
            Constructor::Some => ("Option", "Some"),
            Constructor::None => ("Option", "None"),
            Constructor::Ok => ("Result", "Ok"),
            Constructor::Err => ("Result", "Err"),
        }
    }

    pub(crate) fn go_name(self) -> ExportedName {
        let (definition, variant) = self.rust_names();
        ExportedName::of_variant(definition, variant)
    }
}

pub(crate) fn go_names(library: LibraryName) -> [ExportedName; 3] {
    let (name, constructors) = match library {
        LibraryName::Option => ("Option", [Constructor::Some, Constructor::None]),
        LibraryName::Result => ("Result", [Constructor::Ok, Constructor::Err]),
    };
    let [first, second] = constructors.map(Constructor::go_name);
    [ExportedName::from(name), first, second]
}
