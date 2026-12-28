use std::num::NonZeroUsize;

use crate::at_least_one::AtLeastOne;
use crate::names::{ExportedName, HelperName};
use crate::parsed::{IntErrorKind, ParseError};
use crate::primitive::{Derived, RangeKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum LibraryType {
    Option,
    Result,
    Box,
    Iterator,
    Range(RangeKind),
    Tuple(TupleSize),
    ParseError(ParseError),
    IntErrorKind,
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
    Back(Back),
}

impl std::fmt::Display for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Shared::Integer => f.write_str("integer"),
            Shared::Library(library) => library.fmt(f),
            Shared::TupleFunction(function) => function.fmt(f),
            Shared::Helper(helper) => helper.fmt(f),
            Shared::Length(length) => length.fmt(f),
            Shared::Back(back) => back.fmt(f),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum LastBy {
    #[default]
    Asking,
    Counting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Length {
    Slice,
    Range,
    Inclusive,
    LentRange,
    RangeBy,
    Mapped,
    Enumerated,
    Skipped,
    Zipped,
    Taken,
    Spaced,
    Inspected,
    Reversed,
}

impl Length {
    pub(crate) const ALL: [Self; 13] = [
        Length::Slice,
        Length::Range,
        Length::Inclusive,
        Length::LentRange,
        Length::RangeBy,
        Length::Mapped,
        Length::Enumerated,
        Length::Skipped,
        Length::Zipped,
        Length::Taken,
        Length::Spaced,
        Length::Inspected,
        Length::Reversed,
    ];

    pub(crate) fn needed_by(self) -> LastBy {
        match self {
            Length::Slice
            | Length::Range
            | Length::Mapped
            | Length::Enumerated
            | Length::Skipped => LastBy::Asking,
            Length::Inclusive
            | Length::LentRange
            | Length::RangeBy
            | Length::Zipped
            | Length::Taken
            | Length::Spaced
            | Length::Inspected
            | Length::Reversed => LastBy::Counting,
        }
    }

    pub(crate) fn iterator(self) -> HelperName {
        match self {
            Length::Slice => HelperName::IterSlice,
            Length::Range => HelperName::IterRange,
            Length::Inclusive => HelperName::IterInclusive,
            Length::LentRange => HelperName::LendRange,
            Length::RangeBy => HelperName::IterInclusiveBy,
            Length::Mapped => HelperName::MapIter,
            Length::Enumerated => HelperName::EnumerateIter,
            Length::Skipped => HelperName::SkipIter,
            Length::Zipped => HelperName::ZipIter,
            Length::Taken => HelperName::TakeIter,
            Length::Spaced => HelperName::StepByIter,
            Length::Inspected => HelperName::InspectIter,
            Length::Reversed => HelperName::RevIter,
        }
    }
}

impl std::fmt::Display for Length {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Length::Slice => "lenOfSliceIter",
            Length::Range => "lenOfRangeIter",
            Length::Inclusive => "lenOfInclusiveIter",
            Length::LentRange => "lenOfLentRangeIter",
            Length::RangeBy => "lenOfRangeByIter",
            Length::Mapped => "lenOfMappedIter",
            Length::Enumerated => "lenOfEnumeratedIter",
            Length::Skipped => "lenOfSkippedIter",
            Length::Zipped => "lenOfZippedIter",
            Length::Taken => "lenOfTakenIter",
            Length::Spaced => "lenOfSpacedIter",
            Length::Inspected => "lenOfInspectedIter",
            Length::Reversed => "lenOfReversedIter",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Back {
    Slice,
    Range,
    Inclusive,
    LentRange,
    RangeBy,
    Chars,
    CharIndices,
    Split,
    Option,
    Mapped,
    Filtered,
    FilterMapped,
    Inspected,
    Chained,
    Flattened,
    Enumerated,
    Skipped,
    Taken,
    Spaced,
    Zipped,
    Paired,
    Fused,
}

impl Back {
    pub(crate) const ALL: [Self; 22] = [
        Back::Slice,
        Back::Range,
        Back::Inclusive,
        Back::LentRange,
        Back::RangeBy,
        Back::Chars,
        Back::CharIndices,
        Back::Split,
        Back::Option,
        Back::Mapped,
        Back::Filtered,
        Back::FilterMapped,
        Back::Inspected,
        Back::Chained,
        Back::Flattened,
        Back::Enumerated,
        Back::Skipped,
        Back::Taken,
        Back::Spaced,
        Back::Zipped,
        Back::Paired,
        Back::Fused,
    ];

    pub(crate) fn needed_by(self) -> LastBy {
        match self {
            Back::Slice
            | Back::Range
            | Back::Inclusive
            | Back::LentRange
            | Back::Chars
            | Back::CharIndices
            | Back::Split
            | Back::Option
            | Back::Mapped
            | Back::Filtered
            | Back::FilterMapped
            | Back::Inspected
            | Back::Chained
            | Back::Flattened => LastBy::Asking,
            Back::RangeBy
            | Back::Enumerated
            | Back::Skipped
            | Back::Taken
            | Back::Spaced
            | Back::Zipped
            | Back::Paired
            | Back::Fused => LastBy::Counting,
        }
    }

    pub(crate) fn iterator(self) -> HelperName {
        match self {
            Back::Slice => HelperName::IterSlice,
            Back::Range => HelperName::IterRange,
            Back::Inclusive => HelperName::IterInclusive,
            Back::LentRange => HelperName::LendRange,
            Back::RangeBy => HelperName::IterInclusiveBy,
            Back::Chars => HelperName::IterChars,
            Back::CharIndices => HelperName::IterCharIndices,
            Back::Split => HelperName::SplitFunc,
            Back::Option => HelperName::IterOption,
            Back::Mapped => HelperName::MapIter,
            Back::Filtered => HelperName::FilterIter,
            Back::FilterMapped => HelperName::FilterMapIter,
            Back::Inspected => HelperName::InspectIter,
            Back::Chained => HelperName::ChainIter,
            Back::Flattened => HelperName::FlattenIter,
            Back::Enumerated => HelperName::EnumerateIter,
            Back::Skipped => HelperName::SkipIter,
            Back::Taken => HelperName::TakeIter,
            Back::Spaced => HelperName::StepByIter,
            Back::Zipped => HelperName::ZipIter,
            Back::Paired => HelperName::ZipIndexed,
            Back::Fused => HelperName::FuseIter,
        }
    }
}

impl std::fmt::Display for Back {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Back::Slice => "nextBackOfSliceIter",
            Back::Range => "nextBackOfRangeIter",
            Back::Inclusive => "nextBackOfInclusiveIter",
            Back::LentRange => "nextBackOfLentRangeIter",
            Back::RangeBy => "nextBackOfRangeByIter",
            Back::Chars => "nextBackOfCharsIter",
            Back::CharIndices => "nextBackOfCharIndicesIter",
            Back::Split => "nextBackOfSplitIter",
            Back::Option => "nextBackOfOptionIter",
            Back::Mapped => "nextBackOfMappedIter",
            Back::Filtered => "nextBackOfFilteredIter",
            Back::FilterMapped => "nextBackOfFilterMappedIter",
            Back::Inspected => "nextBackOfInspectedIter",
            Back::Chained => "nextBackOfChainedIter",
            Back::Flattened => "nextBackOfFlattenedIter",
            Back::Enumerated => "nextBackOfEnumeratedIter",
            Back::Skipped => "nextBackOfSkippedIter",
            Back::Taken => "nextBackOfTakenIter",
            Back::Spaced => "nextBackOfSpacedIter",
            Back::Zipped => "nextBackOfZippedIter",
            Back::Paired => "nextBackOfIndexedPairsIter",
            Back::Fused => "nextBackOfFusedIter",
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
            LibraryType::Range(kind) => f.write_str(kind.name()),
            LibraryType::Tuple(TupleSize(parts)) => write!(f, "Tuple{parts}"),
            LibraryType::ParseError(error) => f.write_str(error.name()),
            LibraryType::IntErrorKind => f.write_str(IntErrorKind::NAME),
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
        let variants: &[IntErrorKind] = match self {
            LibraryType::IntErrorKind => &IntErrorKind::ALL,
            _ => &[],
        };
        let variants = variants.iter().map(|kind| kind.constant());
        functions.chain(variants).chain([self.name()]).collect()
    }

    pub(crate) fn functions(self) -> Vec<&'static str> {
        let constructors: &[Constructor] = match self {
            LibraryType::Option => &[Constructor::Some, Constructor::None],
            LibraryType::Result => &[Constructor::Ok, Constructor::Err],
            LibraryType::Box => return vec![NEW_BOX],
            LibraryType::Iterator
            | LibraryType::Range(_)
            | LibraryType::Tuple(_)
            | LibraryType::ParseError(_)
            | LibraryType::IntErrorKind => &[],
        };
        let names = constructors.iter();
        names.map(|constructor| constructor.name()).collect()
    }
}

pub(crate) const NEW_BOX: &str = "NewBox";
pub(crate) const START: &str = "Start";
pub(crate) const END: &str = "End";
pub(crate) const KIND: &str = "Kind";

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
