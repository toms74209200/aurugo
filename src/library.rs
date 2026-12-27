use std::num::NonZeroUsize;

use crate::at_least_one::AtLeastOne;
use crate::names::{ExportedName, HelperName};
use crate::primitive::Derived;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum LibraryType {
    Option,
    Result,
    Box,
    Iterator,
    Tuple(TupleSize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct TupleSize(NonZeroUsize);

impl TupleSize {
    pub(crate) fn of<T>(parts: &AtLeastOne<T>) -> Self {
        TupleSize(NonZeroUsize::MIN.saturating_add(parts.more.len()))
    }

    pub(crate) fn positions(self) -> std::ops::Range<usize> {
        0..self.0.get()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Shared {
    Integer,
    Library(LibraryType),
    TupleFunction(TupleFunction),
    Helper(HelperName),
    Length(Length),
}

impl std::fmt::Display for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Shared::Integer => f.write_str("integer"),
            Shared::Library(library) => library.fmt(f),
            Shared::TupleFunction(function) => function.fmt(f),
            Shared::Helper(helper) => helper.fmt(f),
            Shared::Length(length) => length.fmt(f),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Length {
    Slice,
    Mapped,
    Enumerated,
    Skipped,
}

impl Length {
    pub(crate) const ALL: [Self; 4] = [
        Length::Slice,
        Length::Mapped,
        Length::Enumerated,
        Length::Skipped,
    ];

    pub(crate) fn iterator(self) -> HelperName {
        match self {
            Length::Slice => HelperName::IterSlice,
            Length::Mapped => HelperName::MapIter,
            Length::Enumerated => HelperName::EnumerateIter,
            Length::Skipped => HelperName::SkipIter,
        }
    }
}

impl std::fmt::Display for Length {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Length::Slice => "lenOfSliceIter",
            Length::Mapped => "lenOfMappedIter",
            Length::Enumerated => "lenOfEnumeratedIter",
            Length::Skipped => "lenOfSkippedIter",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct TupleFunction {
    pub(crate) derived: Derived,
    pub(crate) size: TupleSize,
}

impl std::fmt::Display for TupleFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.derived, LibraryType::Tuple(self.size))
    }
}

impl std::fmt::Display for LibraryType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LibraryType::Option => f.write_str("Option"),
            LibraryType::Result => f.write_str("Result"),
            LibraryType::Box => f.write_str("Box"),
            LibraryType::Iterator => f.write_str("Iterator"),
            LibraryType::Tuple(TupleSize(parts)) => write!(f, "Tuple{parts}"),
        }
    }
}

impl LibraryType {
    pub(crate) const WITH_CONSTRUCTORS: [Self; 3] =
        [LibraryType::Option, LibraryType::Result, LibraryType::Box];

    pub(crate) fn name(self) -> ExportedName {
        ExportedName::from(self.to_string().as_str())
    }

    pub(crate) fn names(self) -> Vec<ExportedName> {
        let functions = self.functions().into_iter().map(ExportedName::from);
        functions.chain([self.name()]).collect()
    }

    pub(crate) fn functions(self) -> Vec<&'static str> {
        let constructors: &[Constructor] = match self {
            LibraryType::Option => &[Constructor::Some, Constructor::None],
            LibraryType::Result => &[Constructor::Ok, Constructor::Err],
            LibraryType::Box => return vec![NEW_BOX],
            LibraryType::Iterator | LibraryType::Tuple(_) => &[],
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
