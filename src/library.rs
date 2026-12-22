use crate::names::ExportedName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum LibraryType {
    Option,
    Result,
}

impl LibraryType {
    pub(crate) const ALL: [Self; 2] = [LibraryType::Option, LibraryType::Result];

    pub(crate) fn rust_name(self) -> &'static str {
        match self {
            LibraryType::Option => "Option",
            LibraryType::Result => "Result",
        }
    }

    pub(crate) fn go_name(self) -> ExportedName {
        ExportedName::from(self.rust_name())
    }

    pub(crate) fn constructors(self) -> [Constructor; 2] {
        match self {
            LibraryType::Option => [Constructor::Some, Constructor::None],
            LibraryType::Result => [Constructor::Ok, Constructor::Err],
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Constructor {
    Some,
    None,
    Ok,
    Err,
}

impl Constructor {
    pub(crate) fn new(name: &str) -> Option<Self> {
        let constructors = LibraryType::ALL.into_iter();
        let mut constructors = constructors.flat_map(LibraryType::constructors);
        constructors.find(|constructor| constructor.rust_name() == name)
    }

    pub(crate) fn library(self) -> LibraryType {
        match self {
            Constructor::Some | Constructor::None => LibraryType::Option,
            Constructor::Ok | Constructor::Err => LibraryType::Result,
        }
    }

    pub(crate) fn rust_name(self) -> &'static str {
        match self {
            Constructor::Some => "Some",
            Constructor::None => "None",
            Constructor::Ok => "Ok",
            Constructor::Err => "Err",
        }
    }

    pub(crate) fn go_name(self) -> ExportedName {
        ExportedName::of_variant(self.library().rust_name(), self.rust_name())
    }

    pub(crate) fn payload(self) -> Option<Payload> {
        match self {
            Constructor::Some | Constructor::Ok => Some(Payload::Value),
            Constructor::None => None,
            Constructor::Err => Some(Payload::Error),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Payload {
    Value,
    Error,
}

impl Payload {
    pub(crate) fn go_name(self) -> ExportedName {
        ExportedName::from(match self {
            Payload::Value => "value",
            Payload::Error => "error",
        })
    }
}
