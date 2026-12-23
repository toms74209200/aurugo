use crate::names::HelperName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum LibraryType {
    Option,
    Result,
    Box,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Shared {
    Integer,
    Library(LibraryType),
    Helper(HelperName),
}

impl std::fmt::Display for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Shared::Integer => f.write_str("integer"),
            Shared::Library(library) => f.write_str(library.name()),
            Shared::Helper(helper) => helper.fmt(f),
        }
    }
}

impl LibraryType {
    pub(crate) const ALL: [Self; 3] = [LibraryType::Option, LibraryType::Result, LibraryType::Box];

    pub(crate) fn name(self) -> &'static str {
        match self {
            LibraryType::Option => "Option",
            LibraryType::Result => "Result",
            LibraryType::Box => "Box",
        }
    }

    pub(crate) fn functions(self) -> Vec<&'static str> {
        let constructors: &[Constructor] = match self {
            LibraryType::Option => &[Constructor::Some, Constructor::None],
            LibraryType::Result => &[Constructor::Ok, Constructor::Err],
            LibraryType::Box => return vec![NEW_BOX],
        };
        let names = constructors.iter();
        names.map(|constructor| constructor.name()).collect()
    }
}

pub(crate) const NEW_BOX: &str = "NewBox";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

    pub(crate) fn library(self) -> LibraryType {
        match self {
            Constructor::Some | Constructor::None => LibraryType::Option,
            Constructor::Ok | Constructor::Err => LibraryType::Result,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Constructor::Some => "Some",
            Constructor::None => "None",
            Constructor::Ok => "Ok",
            Constructor::Err => "Err",
        }
    }
}
