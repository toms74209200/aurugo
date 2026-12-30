use std::collections::{HashMap, HashSet};

use crate::primitive::Derived;
use crate::spelling::Spelling;

pub(crate) const MAIN: &str = "main";

const KEYWORDS: [&str; 25] = [
    "break",
    "case",
    "chan",
    "const",
    "continue",
    "default",
    "defer",
    "else",
    "fallthrough",
    "for",
    "func",
    "go",
    "goto",
    "if",
    "import",
    "interface",
    "map",
    "package",
    "range",
    "return",
    "select",
    "struct",
    "switch",
    "type",
    "var",
];

#[derive(Debug, Clone, PartialEq)]
pub enum PackageName {
    Main,
    Library(LibraryName),
}

#[derive(Debug, Clone, PartialEq)]
pub struct LibraryName(String);

#[derive(Debug, PartialEq)]
pub struct InvalidLibraryName;

impl std::str::FromStr for LibraryName {
    type Err = InvalidLibraryName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let starts_with_letter = name.starts_with(|c: char| c.is_ascii_lowercase());
        let plain = name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        let left_out = ["documentation", MAIN].contains(&name);
        if starts_with_letter && plain && !left_out && !KEYWORDS.contains(&name) {
            Ok(LibraryName(name.to_string()))
        } else {
            Err(InvalidLibraryName)
        }
    }
}

impl std::fmt::Display for PackageName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            PackageName::Main => MAIN,
            PackageName::Library(LibraryName(name)) => name,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ExportedName(String);

impl std::fmt::Display for ExportedName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for ExportedName {
    fn from(rust_name: &str) -> Self {
        let pascal: String = rust_name
            .split('_')
            .flat_map(|word| {
                let mut rest = word.chars();
                let first = rest.next().map(|first| {
                    let upper = Spelling::try_from(first.to_uppercase().to_string().as_str());
                    upper.map_or(first.to_string(), |upper| upper.to_string())
                });
                first.into_iter().chain([rest.as_str().to_string()])
            })
            .collect();
        if pascal.starts_with(char::is_uppercase) {
            ExportedName(pascal)
        } else {
            ExportedName(format!("X{pascal}"))
        }
    }
}

impl ExportedName {
    pub(crate) fn inside(definition: &str, inside: &str) -> Self {
        let [definition, inside] = [definition, inside].map(ExportedName::from);
        definition.before(&inside)
    }

    pub(crate) fn before(&self, inside: &Self) -> Self {
        ExportedName(format!("{self}{inside}"))
    }

    pub(crate) fn of_constant(rust_name: &str) -> Self {
        let lower = rust_name.split('_').map(|word| {
            let lower = Spelling::try_from(word.to_lowercase().as_str());
            lower.map_or(word.to_string(), |lower| lower.to_string())
        });
        match rust_name.contains(char::is_lowercase) {
            true => ExportedName::from(rust_name),
            false => ExportedName::from(lower.collect::<Vec<_>>().join("_").as_str()),
        }
    }

    pub(crate) fn unnamed(position: usize) -> Self {
        ExportedName(format!("Field{position}"))
    }

    pub(crate) fn free(&self, is_taken: &impl Fn(&ExportedName) -> bool) -> ExportedName {
        match is_taken(self) {
            true => self.numbered(2, is_taken),
            false => self.clone(),
        }
    }

    fn numbered(&self, number: usize, is_taken: &impl Fn(&ExportedName) -> bool) -> ExportedName {
        let name = ExportedName(format!("{self}{number}"));
        match is_taken(&name) {
            true => self.numbered(number + 1, is_taken),
            false => name,
        }
    }

    pub(crate) fn getter(&self) -> Self {
        ExportedName(format!("Get{self}"))
    }
}

macro_rules! names_of_go {
    ($(#[$derive:meta])* $names:ident { $($name:ident $text:literal),+ $(,)? }) => {
        $(#[$derive])*
        pub(crate) enum $names {
            $($name),+
        }

        impl $names {
            const ALL: &[&str] = &[$($text),+];
        }

        impl std::fmt::Display for $names {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(match self {
                    $($names::$name => $text),+
                })
            }
        }
    };
}

names_of_go!(Predeclared {
    Any "any",
    Append "append",
    Bool "bool",
    Comparable "comparable",
    Delete "delete",
    False "false",
    Float32 "float32",
    Float64 "float64",
    Int "int",
    Int8 "int8",
    Int16 "int16",
    Int32 "int32",
    Int64 "int64",
    Len "len",
    Make "make",
    Max "max",
    Min "min",
    New "new",
    Panic "panic",
    Rune "rune",
    String "string",
    True "true",
    Uint "uint",
    Uint8 "uint8",
    Uint16 "uint16",
    Uint32 "uint32",
    Uint64 "uint64",
});

names_of_go!(
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    Package {
        Cmp "cmp",
        Fmt "fmt",
        Maps "maps",
        Math "math",
        Bits "bits",
        Os "os",
        Slices "slices",
        Strings "strings",
        Unicode "unicode",
        Utf16 "utf16",
        Utf8 "utf8",
    }
);

impl Package {
    pub(crate) fn path(&self) -> String {
        match self {
            Package::Bits => format!("{}/{self}", Package::Math),
            Package::Utf16 | Package::Utf8 => format!("{}/{self}", Package::Unicode),
            _ => self.to_string(),
        }
    }
}

names_of_go!(
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    HelperName {
        Add "add",
        Sub "sub",
        Mul "mul",
        Div "div",
        Rem "rem",
        Neg "neg",
        Abs "abs",
        AbsDiff "absDiff",
        Clamp "clamp",
        DivEuclid "divEuclid",
        Pow "pow",
        RemEuclid "remEuclid",
        FromBool "fromBool",
        ParseInt "parseInt",
        ParseFloat "parseFloat",
        PointFirst "pointFirst",
        ParseBool "parseBool",
        FromFloat "fromFloat",
        QuietNan "quietNaN",
        Abs32 "abs32",
        Copysign32 "copysign32",
        SignumFloat "signumFloat",
        FractFloat "fractFloat",
        ToDegrees "toDegrees",
        ToRadians "toRadians",
        NextUp "nextUp",
        NextDown "nextDown",
        MinFloat "minFloat",
        MaxFloat "maxFloat",
        ClampFloat "clampFloat",
        DivEuclidFloat "divEuclidFloat",
        RemEuclidFloat "remEuclidFloat",
        MidpointFloat "midpointFloat",
        MulAdd32 "mulAdd32",
        IsNormal "isNormal",
        IsSubnormal "isSubnormal",
        IsAlphabetic "isAlphabetic",
        IsNumeric "isNumeric",
        IsAlphanumeric "isAlphanumeric",
        IsWhitespace "isWhitespace",
        IsUppercase "isUppercase",
        IsLowercase "isLowercase",
        IsInRanges "isInRanges",
        AlphabeticRunes "alphabeticRunes",
        NumericRunes "numericRunes",
        WhitespaceRunes "whitespaceRunes",
        UppercaseRunes "uppercaseRunes",
        LowercaseRunes "lowercaseRunes",
        IsAsciiAlphabetic "isASCIIAlphabetic",
        IsAsciiUppercase "isASCIIUppercase",
        IsAsciiLowercase "isASCIILowercase",
        IsAsciiAlphanumeric "isASCIIAlphanumeric",
        IsAsciiDigit "isASCIIDigit",
        IsAsciiHexDigit "isASCIIHexDigit",
        IsAsciiPunctuation "isASCIIPunctuation",
        IsAsciiGraphic "isASCIIGraphic",
        IsAsciiWhitespace "isASCIIWhitespace",
        IsAsciiControl "isASCIIControl",
        ToAsciiUppercase "toASCIIUppercase",
        ToAsciiLowercase "toASCIILowercase",
        EqualIgnoringAsciiCase "equalIgnoringASCIICase",
        IsDigit "isDigit",
        ToDigit "toDigit",
        FromDigit "fromDigit",
        RuneFrom "runeFrom",
        Shl "shl",
        Shr "shr",
        StrictAnd "strictAnd",
        StrictOr "strictOr",
        ElementAt "elementAt",
        SliceFrom "sliceFrom",
        SliceOf "sliceOf",
        SliceThrough "sliceThrough",
        TextFrom "textFrom",
        TextOf "textOf",
        TextThrough "textThrough",
        CheckEdge "checkEdge",
        IsCharBoundary "isCharBoundary",
        RepeatText "repeatText",
        PopChar "popChar",
        RemoveChar "removeChar",
        InsertText "insertText",
        TruncateText "truncateText",
        IsAsciiText "isASCIIText",
        EqualTextsIgnoringAsciiCase "equalTextsIgnoringASCIICase",
        FoundAt "foundAt",
        StartsWithFunc "startsWithFunc",
        EndsWithFunc "endsWithFunc",
        ReplaceFunc "replaceFunc",
        ReplaceAny "replaceAny",
        TrimFunc "trimFunc",
        TrimStartMatches "trimStartMatches",
        TrimEndMatches "trimEndMatches",
        OptionOf "optionOf",
        StripPrefixFunc "stripPrefixFunc",
        StripSuffixFunc "stripSuffixFunc",
        SplitOnce "splitOnce",
        RsplitOnce "rsplitOnce",
        SplitOnceFunc "splitOnceFunc",
        RsplitOnceFunc "rsplitOnceFunc",
        LinesOf "linesOf",
        SplitText "splitText",
        SplitFunc "splitFunc",
        IsAnyOf "isAnyOf",
        GetElement "getElement",
        GetSliceFrom "getSliceFrom",
        GetSliceOf "getSliceOf",
        GetSliceThrough "getSliceThrough",
        GetTextFrom "getTextFrom",
        GetTextOf "getTextOf",
        GetTextThrough "getTextThrough",
        LastElement "lastElement",
        ContainsElement "containsElement",
        IsSorted "isSorted",
        JoinSlices "joinSlices",
        ValueAt "valueAt",
        GetValue "getValue",
        OrInsert "orInsert",
        OrInsertWith "orInsertWith",
        ModifyValue "modifyValue",
        HasKey "hasKey",
        PopLast "popLast",
        WithCapacity "withCapacity",
        WithoutLimit "withoutLimit",
        InsertElement "insertElement",
        RemoveElement "removeElement",
        SwapRemove "swapRemove",
        SwapElements "swapElements",
        TruncateSlice "truncateSlice",
        MoveElements "moveElements",
        DedupElements "dedupElements",
        RetainElements "retainElements",
        RetainEntries "retainEntries",
        RetainMembers "retainMembers",
        TakeEntries "takeEntries",
        InsertValue "insertValue",
        RemoveKey "removeKey",
        InsertMember "insertMember",
        InsertEntries "insertEntries",
        InsertMembers "insertMembers",
        RemoveMember "removeMember",
        ValueBehind "valueBehind",
        UnwrapOption "unwrapOption",
        UnwrapResult "unwrapResult",
        ExpectOption "expectOption",
        ExpectResult "expectResult",
        UnwrapErr "unwrapErr",
        ExpectErr "expectErr",
        UnwrapOptionOr "unwrapOptionOr",
        UnwrapResultOr "unwrapResultOr",
        OkOption "okOption",
        ErrOption "errOption",
        OkOr "okOr",
        MapOption "mapOption",
        MapResult "mapResult",
        MapErr "mapErr",
        AndThenOption "andThenOption",
        AndThenResult "andThenResult",
        UnwrapOptionOrElse "unwrapOptionOrElse",
        UnwrapResultOrElse "unwrapResultOrElse",
        FilterOption "filterOption",
        OrElseOption "orElseOption",
        OrElseResult "orElseResult",
        OkOrElse "okOrElse",
        IsSomeAnd "isSomeAnd",
        IsOkAnd "isOkAnd",
        DebugFormat "debugFormat",
        DebugFields "debugFields",
        DebugValues "debugValues",
        DebugBool "debugBool",
        DebugInteger "debugInteger",
        DebugFloat "debugFloat",
        DebugChar "debugChar",
        DebugExitCode "debugExitCode",
        DebugParseIntError "debugParseIntError",
        DebugParseFloatError "debugParseFloatError",
        DebugParseBoolError "debugParseBoolError",
        DebugIntErrorKind "debugIntErrorKind",
        DebugString "debugString",
        DebugUnit "debugUnit",
        DebugOptions "debugOptions",
        DebugResults "debugResults",
        DebugSlices "debugSlices",
        DebugMaps "debugMaps",
        DebugSets "debugSets",
        DebugBoxes "debugBoxes",
        DebugRanges "debugRanges",
        DebugInclusiveRanges "debugInclusiveRanges",
        DebugRangesFrom "debugRangesFrom",
        EscapeChar "escapeChar",
        EscapedRunes "escapedRunes",
        Same "same",
        EqualSlices "equalSlices",
        EqualMaps "equalMaps",
        EqualOptions "equalOptions",
        EqualResults "equalResults",
        EqualBoxes "equalBoxes",
        Itself "itself",
        CloneRepeated "cloneRepeated",
        CloneSlices "cloneSlices",
        CloneMaps "cloneMaps",
        CloneOptions "cloneOptions",
        CloneResults "cloneResults",
        CloneBoxes "cloneBoxes",
        PadStart "padStart",
        PadBoth "padBoth",
        PadEnd "padEnd",
        PadZeros "padZeros",
        FormatFloat "formatFloat",
        FormatDecimals "formatDecimals",
        CheckedWidth "checkedWidth",
        ValuesOf "valuesOf",
        InOrder "inOrder",
        KeysOf "keysOf",
        ValuesOfMap "valuesOfMap",
        EntriesOf "entriesOf",
        SetOf "setOf",
        UnionOf "unionOf",
        IntersectionOf "intersectionOf",
        DifferenceOf "differenceOf",
        SymmetricDifferenceOf "symmetricDifferenceOf",
        IsSubset "isSubset",
        IsSuperset "isSuperset",
        IsDisjoint "isDisjoint",
        CompareKeys "compareKeys",
        ProgramArgs "programArgs",
        IterSlice "iterSlice",
        IterPointers "iterPointers",
        IterRange "iterRange",
        IterInclusive "iterInclusive",
        IterRangeOf "iterRangeOf",
        IterInclusiveOf "iterInclusiveOf",
        IterFrom "iterFrom",
        IterRangeBy "iterRangeBy",
        IterInclusiveBy "iterInclusiveBy",
        IterFromBy "iterFromBy",
        LastInSteps "lastInSteps",
        LendRange "lendRange",
        LendFrom "lendFrom",
        IterRunesFrom "iterRunesFrom",
        IterChars "iterChars",
        IterCharIndices "iterCharIndices",
        MapIter "mapIter",
        FilterIter "filterIter",
        FilterMapIter "filterMapIter",
        SkipWhileIter "skipWhileIter",
        TakeWhileIter "takeWhileIter",
        MapWhileIter "mapWhileIter",
        InspectIter "inspectIter",
        EnumerateIter "enumerateIter",
        ZipIter "zipIter",
        ZipIndexed "zipIndexed",
        LenOf "lenOf",
        ChainIter "chainIter",
        SkipIter "skipIter",
        TakeIter "takeIter",
        StepByIter "stepByIter",
        StepOf "stepOf",
        CountIter "countIter",
        LastIter "lastIter",
        NthIter "nthIter",
        FoldIter "foldIter",
        ForEachIter "forEachIter",
        AnyIter "anyIter",
        AllIter "allIter",
        FindIter "findIter",
        FindMapIter "findMapIter",
        PositionIter "positionIter",
        RpositionIter "rpositionIter",
        MinIter "minIter",
        MaxIter "maxIter",
        MinByKeyIter "minByKeyIter",
        MaxByKeyIter "maxByKeyIter",
        SumIter "sumIter",
        SumFloats "sumFloats",
        ProductIter "productIter",
        ProductFloats "productFloats",
        FlattenIter "flattenIter",
        IterOption "iterOption",
        FuseIter "fuseIter",
        RevIter "revIter",
        NextBack "nextBack",
        CollectIter "collectIter",
        CollectText "collectText",
        CollectMap "collectMap",
        CollectSet "collectSet",
        ExhaustIter "exhaustIter",
        UntilNone "untilNone",
        UntilErr "untilErr",
    }
);

impl HelperName {
    pub(crate) fn needs_integers(self) -> bool {
        match self {
            HelperName::Add
            | HelperName::Sub
            | HelperName::Mul
            | HelperName::Div
            | HelperName::Rem
            | HelperName::Neg
            | HelperName::Abs
            | HelperName::AbsDiff
            | HelperName::Clamp
            | HelperName::DivEuclid
            | HelperName::Pow
            | HelperName::RemEuclid
            | HelperName::FromBool
            | HelperName::ParseInt
            | HelperName::FromFloat
            | HelperName::Shl
            | HelperName::Shr
            | HelperName::SumIter
            | HelperName::ProductIter
            | HelperName::IterRange
            | HelperName::IterInclusive
            | HelperName::IterRangeOf
            | HelperName::IterInclusiveOf
            | HelperName::IterFrom
            | HelperName::IterRangeBy
            | HelperName::IterInclusiveBy
            | HelperName::IterFromBy
            | HelperName::LastInSteps
            | HelperName::LendRange
            | HelperName::LendFrom
            | HelperName::DebugInteger => true,
            HelperName::StrictAnd
            | HelperName::IsAlphabetic
            | HelperName::IsNumeric
            | HelperName::IsAlphanumeric
            | HelperName::IsWhitespace
            | HelperName::IsUppercase
            | HelperName::IsLowercase
            | HelperName::IsInRanges
            | HelperName::AlphabeticRunes
            | HelperName::NumericRunes
            | HelperName::WhitespaceRunes
            | HelperName::UppercaseRunes
            | HelperName::LowercaseRunes
            | HelperName::IsAsciiAlphabetic
            | HelperName::IsAsciiUppercase
            | HelperName::IsAsciiLowercase
            | HelperName::IsAsciiAlphanumeric
            | HelperName::IsAsciiDigit
            | HelperName::IsAsciiHexDigit
            | HelperName::IsAsciiPunctuation
            | HelperName::IsAsciiGraphic
            | HelperName::IsAsciiWhitespace
            | HelperName::IsAsciiControl
            | HelperName::ToAsciiUppercase
            | HelperName::ToAsciiLowercase
            | HelperName::EqualIgnoringAsciiCase
            | HelperName::IsDigit
            | HelperName::ToDigit
            | HelperName::FromDigit
            | HelperName::RuneFrom
            | HelperName::NextDown
            | HelperName::IsSubnormal
            | HelperName::IsNormal
            | HelperName::MulAdd32
            | HelperName::MidpointFloat
            | HelperName::RemEuclidFloat
            | HelperName::DivEuclidFloat
            | HelperName::ClampFloat
            | HelperName::MaxFloat
            | HelperName::MinFloat
            | HelperName::NextUp
            | HelperName::ToRadians
            | HelperName::ToDegrees
            | HelperName::FractFloat
            | HelperName::SignumFloat
            | HelperName::Copysign32
            | HelperName::Abs32
            | HelperName::QuietNan
            | HelperName::StrictOr
            | HelperName::ElementAt
            | HelperName::SliceFrom
            | HelperName::SliceOf
            | HelperName::SliceThrough
            | HelperName::TextFrom
            | HelperName::TextOf
            | HelperName::TextThrough
            | HelperName::CheckEdge
            | HelperName::IsCharBoundary
            | HelperName::RepeatText
            | HelperName::PopChar
            | HelperName::RemoveChar
            | HelperName::InsertText
            | HelperName::TruncateText
            | HelperName::IsAsciiText
            | HelperName::EqualTextsIgnoringAsciiCase
            | HelperName::FoundAt
            | HelperName::StartsWithFunc
            | HelperName::EndsWithFunc
            | HelperName::ReplaceFunc
            | HelperName::ReplaceAny
            | HelperName::TrimFunc
            | HelperName::TrimStartMatches
            | HelperName::TrimEndMatches
            | HelperName::OptionOf
            | HelperName::StripPrefixFunc
            | HelperName::StripSuffixFunc
            | HelperName::SplitOnce
            | HelperName::RsplitOnce
            | HelperName::SplitOnceFunc
            | HelperName::RsplitOnceFunc
            | HelperName::LinesOf
            | HelperName::SplitText
            | HelperName::SplitFunc
            | HelperName::IsAnyOf
            | HelperName::GetElement
            | HelperName::GetSliceFrom
            | HelperName::GetSliceOf
            | HelperName::GetSliceThrough
            | HelperName::GetTextFrom
            | HelperName::GetTextOf
            | HelperName::GetTextThrough
            | HelperName::LastElement
            | HelperName::ContainsElement
            | HelperName::IsSorted
            | HelperName::JoinSlices
            | HelperName::ValueAt
            | HelperName::GetValue
            | HelperName::OrInsert
            | HelperName::OrInsertWith
            | HelperName::ModifyValue
            | HelperName::HasKey
            | HelperName::PopLast
            | HelperName::WithCapacity
            | HelperName::WithoutLimit
            | HelperName::InsertElement
            | HelperName::RemoveElement
            | HelperName::SwapRemove
            | HelperName::SwapElements
            | HelperName::TruncateSlice
            | HelperName::MoveElements
            | HelperName::DedupElements
            | HelperName::RetainElements
            | HelperName::RetainEntries
            | HelperName::RetainMembers
            | HelperName::TakeEntries
            | HelperName::InsertValue
            | HelperName::RemoveKey
            | HelperName::InsertMember
            | HelperName::InsertEntries
            | HelperName::InsertMembers
            | HelperName::RemoveMember
            | HelperName::ValueBehind
            | HelperName::UnwrapOption
            | HelperName::UnwrapResult
            | HelperName::ExpectOption
            | HelperName::ExpectResult
            | HelperName::UnwrapErr
            | HelperName::ExpectErr
            | HelperName::UnwrapOptionOr
            | HelperName::UnwrapResultOr
            | HelperName::OkOption
            | HelperName::ErrOption
            | HelperName::OkOr
            | HelperName::MapOption
            | HelperName::MapResult
            | HelperName::MapErr
            | HelperName::AndThenOption
            | HelperName::AndThenResult
            | HelperName::UnwrapOptionOrElse
            | HelperName::UnwrapResultOrElse
            | HelperName::FilterOption
            | HelperName::OrElseOption
            | HelperName::OrElseResult
            | HelperName::OkOrElse
            | HelperName::IsSomeAnd
            | HelperName::IsOkAnd
            | HelperName::DebugFormat
            | HelperName::DebugFields
            | HelperName::DebugValues
            | HelperName::DebugBool
            | HelperName::DebugFloat
            | HelperName::DebugChar
            | HelperName::DebugExitCode
            | HelperName::DebugParseIntError
            | HelperName::DebugParseFloatError
            | HelperName::DebugParseBoolError
            | HelperName::DebugIntErrorKind
            | HelperName::DebugString
            | HelperName::DebugUnit
            | HelperName::DebugOptions
            | HelperName::DebugResults
            | HelperName::DebugSlices
            | HelperName::DebugMaps
            | HelperName::DebugSets
            | HelperName::DebugBoxes
            | HelperName::DebugRanges
            | HelperName::DebugInclusiveRanges
            | HelperName::DebugRangesFrom
            | HelperName::EscapeChar
            | HelperName::EscapedRunes
            | HelperName::Same
            | HelperName::EqualSlices
            | HelperName::EqualMaps
            | HelperName::EqualOptions
            | HelperName::EqualResults
            | HelperName::EqualBoxes
            | HelperName::Itself
            | HelperName::CloneRepeated
            | HelperName::CloneSlices
            | HelperName::CloneMaps
            | HelperName::CloneOptions
            | HelperName::CloneResults
            | HelperName::CloneBoxes
            | HelperName::PadStart
            | HelperName::PadBoth
            | HelperName::PadEnd
            | HelperName::PadZeros
            | HelperName::FormatFloat
            | HelperName::FormatDecimals
            | HelperName::ParseFloat
            | HelperName::PointFirst
            | HelperName::ParseBool
            | HelperName::CheckedWidth
            | HelperName::ValuesOf
            | HelperName::InOrder
            | HelperName::KeysOf
            | HelperName::ValuesOfMap
            | HelperName::EntriesOf
            | HelperName::SetOf
            | HelperName::UnionOf
            | HelperName::IntersectionOf
            | HelperName::DifferenceOf
            | HelperName::SymmetricDifferenceOf
            | HelperName::IsSubset
            | HelperName::IsSuperset
            | HelperName::IsDisjoint
            | HelperName::CompareKeys
            | HelperName::ProgramArgs
            | HelperName::IterSlice
            | HelperName::IterPointers
            | HelperName::IterChars
            | HelperName::IterRunesFrom
            | HelperName::IterCharIndices
            | HelperName::MapIter
            | HelperName::FilterIter
            | HelperName::FilterMapIter
            | HelperName::SkipWhileIter
            | HelperName::TakeWhileIter
            | HelperName::MapWhileIter
            | HelperName::InspectIter
            | HelperName::EnumerateIter
            | HelperName::ZipIter
            | HelperName::ZipIndexed
            | HelperName::LenOf
            | HelperName::ChainIter
            | HelperName::SkipIter
            | HelperName::TakeIter
            | HelperName::StepByIter
            | HelperName::StepOf
            | HelperName::FlattenIter
            | HelperName::IterOption
            | HelperName::FuseIter
            | HelperName::RevIter
            | HelperName::NextBack
            | HelperName::CountIter
            | HelperName::LastIter
            | HelperName::NthIter
            | HelperName::FoldIter
            | HelperName::ForEachIter
            | HelperName::AnyIter
            | HelperName::AllIter
            | HelperName::FindIter
            | HelperName::FindMapIter
            | HelperName::PositionIter
            | HelperName::RpositionIter
            | HelperName::MinIter
            | HelperName::MaxIter
            | HelperName::MinByKeyIter
            | HelperName::MaxByKeyIter
            | HelperName::SumFloats
            | HelperName::ProductFloats
            | HelperName::CollectIter
            | HelperName::CollectText
            | HelperName::CollectMap
            | HelperName::CollectSet
            | HelperName::ExhaustIter
            | HelperName::UntilNone
            | HelperName::UntilErr => false,
        }
    }

    pub(crate) fn needed(self) -> &'static [HelperName] {
        match self {
            HelperName::DebugFormat => &[
                HelperName::PadStart,
                HelperName::PadEnd,
                HelperName::PadZeros,
            ],
            HelperName::DebugFields
            | HelperName::DebugValues
            | HelperName::DebugBool
            | HelperName::DebugInteger
            | HelperName::DebugUnit
            | HelperName::DebugParseBoolError
            | HelperName::DebugIntErrorKind
            | HelperName::DebugSlices
            | HelperName::DebugBoxes
            | HelperName::DebugRanges
            | HelperName::DebugInclusiveRanges
            | HelperName::DebugRangesFrom
            | HelperName::UnwrapResult
            | HelperName::ExpectResult
            | HelperName::UnwrapErr
            | HelperName::ExpectErr => &[HelperName::DebugFormat],
            HelperName::DebugMaps => &[HelperName::DebugFormat, HelperName::InOrder],
            HelperName::DebugSets => &[HelperName::DebugFormat, HelperName::KeysOf],
            HelperName::EqualMaps
            | HelperName::CloneMaps
            | HelperName::RetainEntries
            | HelperName::RetainMembers
            | HelperName::ValuesOfMap
            | HelperName::EntriesOf => &[HelperName::InOrder],
            HelperName::CollectMap => &[HelperName::InsertEntries],
            HelperName::CollectSet => &[HelperName::InsertMembers],
            HelperName::InOrder => &[HelperName::KeysOf],
            HelperName::KeysOf => &[HelperName::CompareKeys],
            HelperName::IntersectionOf | HelperName::DifferenceOf => {
                &[HelperName::KeysOf, HelperName::HasKey]
            }
            HelperName::UnionOf | HelperName::SymmetricDifferenceOf => &[HelperName::DifferenceOf],
            HelperName::IsSubset | HelperName::IsDisjoint => &[HelperName::HasKey],
            HelperName::IsSuperset => &[HelperName::IsSubset],
            HelperName::CompareKeys => &[HelperName::FromBool],
            HelperName::DebugFloat => &[
                HelperName::DebugFormat,
                HelperName::FormatFloat,
                HelperName::FormatDecimals,
            ],
            HelperName::IterRangeOf => &[HelperName::IterRange],
            HelperName::IterInclusiveOf => &[HelperName::IterInclusive],
            HelperName::ZipIndexed => &[HelperName::LenOf],
            HelperName::StepByIter | HelperName::LastInSteps => &[HelperName::StepOf],
            HelperName::IterInclusiveBy => &[HelperName::LastInSteps],
            HelperName::IterRangeBy => &[HelperName::IterInclusiveBy],
            HelperName::IterFromBy => &[HelperName::StepOf, HelperName::Add],
            HelperName::RevIter => &[HelperName::NextBack],
            HelperName::RpositionIter => &[HelperName::LenOf, HelperName::NextBack],
            HelperName::ProductIter => &[HelperName::Mul],
            HelperName::DebugChar | HelperName::DebugString => {
                &[HelperName::DebugFormat, HelperName::EscapeChar]
            }
            HelperName::DebugExitCode => &[HelperName::DebugValues, HelperName::DebugInteger],
            HelperName::DebugParseIntError => {
                &[HelperName::DebugFields, HelperName::DebugIntErrorKind]
            }
            HelperName::DebugParseFloatError => &[HelperName::DebugFields],
            HelperName::DebugOptions | HelperName::DebugResults => &[HelperName::DebugValues],
            HelperName::EscapeChar => &[HelperName::EscapedRunes],
            HelperName::ProgramArgs => &[HelperName::MapIter, HelperName::IterSlice],
            HelperName::IterPointers => &[HelperName::IterSlice],
            HelperName::IterFrom | HelperName::LendFrom => &[HelperName::Add],
            HelperName::SignumFloat => &[HelperName::QuietNan],
            HelperName::ParseFloat => &[HelperName::QuietNan, HelperName::PointFirst],
            HelperName::ClampFloat => &[HelperName::DebugFloat],
            HelperName::IsNormal => &[HelperName::IsSubnormal],
            HelperName::NextDown => &[HelperName::NextUp],
            HelperName::IsAlphabetic => &[HelperName::IsInRanges, HelperName::AlphabeticRunes],
            HelperName::IsNumeric => &[HelperName::IsInRanges, HelperName::NumericRunes],
            HelperName::IsAlphanumeric => &[HelperName::IsAlphabetic, HelperName::IsNumeric],
            HelperName::IsWhitespace => &[HelperName::IsInRanges, HelperName::WhitespaceRunes],
            HelperName::IsUppercase => &[HelperName::IsInRanges, HelperName::UppercaseRunes],
            HelperName::IsLowercase => &[HelperName::IsInRanges, HelperName::LowercaseRunes],
            HelperName::IsAsciiAlphabetic => {
                &[HelperName::IsAsciiUppercase, HelperName::IsAsciiLowercase]
            }
            HelperName::IsAsciiAlphanumeric => {
                &[HelperName::IsAsciiAlphabetic, HelperName::IsAsciiDigit]
            }
            HelperName::IsAsciiPunctuation => {
                &[HelperName::IsAsciiGraphic, HelperName::IsAsciiAlphanumeric]
            }
            HelperName::ToAsciiUppercase => &[HelperName::IsAsciiLowercase],
            HelperName::ToAsciiLowercase => &[HelperName::IsAsciiUppercase],
            HelperName::EqualIgnoringAsciiCase => &[HelperName::ToAsciiLowercase],
            HelperName::ToDigit => &[HelperName::IsDigit],
            HelperName::SliceThrough => &[HelperName::SliceOf],
            HelperName::TextFrom => &[HelperName::TextOf],
            HelperName::TextOf => &[HelperName::CheckEdge],
            HelperName::TextThrough => &[HelperName::CheckEdge, HelperName::TextOf],
            HelperName::CheckEdge => &[HelperName::DebugChar],
            HelperName::GetSliceFrom | HelperName::GetSliceThrough => &[HelperName::GetSliceOf],
            HelperName::GetTextFrom | HelperName::GetTextThrough => &[HelperName::GetTextOf],
            HelperName::GetTextOf => &[HelperName::IsCharBoundary],
            HelperName::RemoveChar => &[HelperName::TextFrom],
            HelperName::InsertText => &[HelperName::IsCharBoundary],
            HelperName::TruncateText => &[HelperName::IsCharBoundary],
            HelperName::EqualTextsIgnoringAsciiCase => &[HelperName::EqualIgnoringAsciiCase],
            HelperName::ReplaceAny => &[HelperName::ReplaceFunc, HelperName::IsAnyOf],
            HelperName::Add
            | HelperName::IsCharBoundary
            | HelperName::RepeatText
            | HelperName::PopChar
            | HelperName::IsAsciiText
            | HelperName::FoundAt
            | HelperName::StartsWithFunc
            | HelperName::EndsWithFunc
            | HelperName::ReplaceFunc
            | HelperName::TrimFunc
            | HelperName::TrimStartMatches
            | HelperName::TrimEndMatches
            | HelperName::OptionOf
            | HelperName::StripPrefixFunc
            | HelperName::StripSuffixFunc
            | HelperName::SplitOnce
            | HelperName::RsplitOnce
            | HelperName::SplitOnceFunc
            | HelperName::RsplitOnceFunc
            | HelperName::LinesOf
            | HelperName::SplitText
            | HelperName::SplitFunc
            | HelperName::IsAnyOf
            | HelperName::Sub
            | HelperName::Mul
            | HelperName::Div
            | HelperName::Rem
            | HelperName::Neg
            | HelperName::Abs
            | HelperName::AbsDiff
            | HelperName::Clamp
            | HelperName::DivEuclid
            | HelperName::Pow
            | HelperName::RemEuclid
            | HelperName::FromBool
            | HelperName::ParseInt
            | HelperName::FromFloat
            | HelperName::IsInRanges
            | HelperName::AlphabeticRunes
            | HelperName::NumericRunes
            | HelperName::WhitespaceRunes
            | HelperName::UppercaseRunes
            | HelperName::LowercaseRunes
            | HelperName::IsAsciiUppercase
            | HelperName::IsAsciiLowercase
            | HelperName::IsAsciiDigit
            | HelperName::IsAsciiHexDigit
            | HelperName::IsAsciiGraphic
            | HelperName::IsAsciiWhitespace
            | HelperName::IsAsciiControl
            | HelperName::IsDigit
            | HelperName::FromDigit
            | HelperName::RuneFrom
            | HelperName::IsSubnormal
            | HelperName::DivEuclidFloat
            | HelperName::RemEuclidFloat
            | HelperName::MidpointFloat
            | HelperName::MulAdd32
            | HelperName::FractFloat
            | HelperName::ToDegrees
            | HelperName::ToRadians
            | HelperName::NextUp
            | HelperName::MinFloat
            | HelperName::MaxFloat
            | HelperName::QuietNan
            | HelperName::Abs32
            | HelperName::Copysign32
            | HelperName::Shl
            | HelperName::Shr
            | HelperName::StrictAnd
            | HelperName::StrictOr
            | HelperName::ElementAt
            | HelperName::SliceFrom
            | HelperName::SliceOf
            | HelperName::GetElement
            | HelperName::GetSliceOf
            | HelperName::LastElement
            | HelperName::ContainsElement
            | HelperName::IsSorted
            | HelperName::JoinSlices
            | HelperName::ValueAt
            | HelperName::GetValue
            | HelperName::OrInsert
            | HelperName::OrInsertWith
            | HelperName::ModifyValue
            | HelperName::HasKey
            | HelperName::SetOf
            | HelperName::PopLast
            | HelperName::WithCapacity
            | HelperName::WithoutLimit
            | HelperName::InsertElement
            | HelperName::RemoveElement
            | HelperName::SwapRemove
            | HelperName::SwapElements
            | HelperName::TruncateSlice
            | HelperName::MoveElements
            | HelperName::DedupElements
            | HelperName::RetainElements
            | HelperName::TakeEntries
            | HelperName::InsertValue
            | HelperName::RemoveKey
            | HelperName::InsertMember
            | HelperName::InsertEntries
            | HelperName::InsertMembers
            | HelperName::RemoveMember
            | HelperName::ValueBehind
            | HelperName::UnwrapOption
            | HelperName::ExpectOption
            | HelperName::UnwrapOptionOr
            | HelperName::UnwrapResultOr
            | HelperName::OkOption
            | HelperName::ErrOption
            | HelperName::OkOr
            | HelperName::MapOption
            | HelperName::MapResult
            | HelperName::MapErr
            | HelperName::AndThenOption
            | HelperName::AndThenResult
            | HelperName::UnwrapOptionOrElse
            | HelperName::UnwrapResultOrElse
            | HelperName::FilterOption
            | HelperName::OrElseOption
            | HelperName::OrElseResult
            | HelperName::OkOrElse
            | HelperName::IsSomeAnd
            | HelperName::IsOkAnd
            | HelperName::Same
            | HelperName::EqualSlices
            | HelperName::EqualOptions
            | HelperName::EqualResults
            | HelperName::EqualBoxes
            | HelperName::Itself
            | HelperName::CloneRepeated
            | HelperName::CloneSlices
            | HelperName::CloneOptions
            | HelperName::CloneResults
            | HelperName::CloneBoxes
            | HelperName::PadStart
            | HelperName::PadBoth
            | HelperName::PadEnd
            | HelperName::PadZeros
            | HelperName::FormatFloat
            | HelperName::FormatDecimals
            | HelperName::PointFirst
            | HelperName::ParseBool
            | HelperName::CheckedWidth
            | HelperName::ValuesOf
            | HelperName::IterSlice
            | HelperName::IterRange
            | HelperName::IterInclusive
            | HelperName::LendRange
            | HelperName::IterChars
            | HelperName::IterRunesFrom
            | HelperName::IterCharIndices
            | HelperName::MapIter
            | HelperName::FilterIter
            | HelperName::FilterMapIter
            | HelperName::SkipWhileIter
            | HelperName::TakeWhileIter
            | HelperName::MapWhileIter
            | HelperName::InspectIter
            | HelperName::EnumerateIter
            | HelperName::ZipIter
            | HelperName::LenOf
            | HelperName::ChainIter
            | HelperName::SkipIter
            | HelperName::TakeIter
            | HelperName::StepOf
            | HelperName::FlattenIter
            | HelperName::IterOption
            | HelperName::FuseIter
            | HelperName::NextBack
            | HelperName::SumIter
            | HelperName::CountIter
            | HelperName::LastIter
            | HelperName::NthIter
            | HelperName::FoldIter
            | HelperName::ForEachIter
            | HelperName::AnyIter
            | HelperName::AllIter
            | HelperName::FindIter
            | HelperName::FindMapIter
            | HelperName::PositionIter
            | HelperName::MinIter
            | HelperName::MaxIter
            | HelperName::MinByKeyIter
            | HelperName::MaxByKeyIter
            | HelperName::SumFloats
            | HelperName::ProductFloats
            | HelperName::CollectIter
            | HelperName::CollectText
            | HelperName::ExhaustIter
            | HelperName::UntilNone
            | HelperName::UntilErr
            | HelperName::EscapedRunes => &[],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct LocalName(String);

impl std::fmt::Display for LocalName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Default)]
pub(crate) struct Scope {
    introduced: Vec<Introduced>,
    taken: HashSet<String>,
    numbered: HashMap<String, usize>,
}

struct Introduced {
    name: String,
    base: String,
    numbered_before: Option<usize>,
    content: Content,
    reached_by: ReachedBy,
}

#[derive(PartialEq)]
enum Content {
    MayChange,
    Stays,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ReachedBy {
    OnlyTheName,
    WhatTookItFromTheName,
    OtherNames,
}

pub(crate) struct Outside(usize);

impl Scope {
    pub(crate) fn introduce(&mut self, rust_name: &str) -> LocalName {
        let mut of_tuples = [Derived::Clone, Derived::Equality, Derived::Debug]
            .map(|derived| format!("{derived}Tuple"))
            .into_iter();
        let reserved = KEYWORDS.contains(&rust_name)
            || Predeclared::ALL.contains(&rust_name)
            || Package::ALL.contains(&rust_name)
            || HelperName::ALL.contains(&rust_name)
            || of_tuples.any(|function| rust_name.starts_with(&function))
            || rust_name.starts_with(char::is_uppercase);
        let base = if reserved {
            format!("{rust_name}_")
        } else {
            rust_name.to_string()
        };
        let numbered_before = self.numbered.get(&base).copied();
        let (number, name) = self.free(&base, numbered_before.unwrap_or(1));
        self.numbered.insert(base.clone(), number);
        self.taken.insert(name.clone());
        self.introduced.push(Introduced {
            name: name.clone(),
            base,
            numbered_before,
            content: Content::MayChange,
            reached_by: ReachedBy::OtherNames,
        });
        LocalName(name)
    }

    fn free(&self, base: &str, number: usize) -> (usize, String) {
        let name = match number {
            1 => base.to_string(),
            _ => format!("{base}{number}"),
        };
        match self.taken.contains(&name) {
            true => self.free(base, number + 1),
            false => (number, name),
        }
    }

    pub(crate) fn enter(&self) -> Outside {
        Outside(self.introduced.len())
    }

    pub(crate) fn never_changes(&mut self, name: &LocalName) {
        let introduced = self.introduced.iter_mut();
        for introduced in introduced.filter(|introduced| introduced.name == name.0) {
            introduced.content = Content::Stays;
        }
    }

    pub(crate) fn none_changes_since(&mut self, outside: &Outside) {
        for introduced in &mut self.introduced[outside.0..] {
            introduced.content = Content::Stays;
        }
    }

    pub(crate) fn may_change(&self, name: &LocalName) -> bool {
        let mut introduced = self.introduced.iter();
        let introduced = introduced.find(|introduced| introduced.name == name.0);
        introduced.is_none_or(|introduced| introduced.content == Content::MayChange)
    }

    pub(crate) fn reached(&mut self, name: &LocalName, by: ReachedBy) {
        let introduced = self.introduced.iter_mut();
        for introduced in introduced.filter(|introduced| introduced.name == name.0) {
            introduced.reached_by = by;
        }
    }

    pub(crate) fn reached_by(&self, name: &LocalName) -> ReachedBy {
        let mut introduced = self.introduced.iter();
        let introduced = introduced.find(|introduced| introduced.name == name.0);
        introduced.map_or(ReachedBy::OtherNames, |introduced| introduced.reached_by)
    }

    pub(crate) fn leave(&mut self, outside: Outside) {
        for introduced in self.introduced.drain(outside.0..).rev() {
            self.taken.remove(&introduced.name);
            match introduced.numbered_before {
                Some(number) => self.numbered.insert(introduced.base, number),
                None => self.numbered.remove(&introduced.base),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_library_name_with_valid_text_then_returns_it() {
        let expected = LibraryName("shapes2".to_string());
        assert_eq!("shapes2".parse(), Ok(expected));
    }

    #[test]
    fn when_library_name_with_invalid_text_then_returns_error() {
        let cases = [
            "",
            "2shapes",
            "Shapes",
            "my_shapes",
            "func",
            "main",
            "documentation",
        ];
        for text in cases {
            assert_eq!(
                text.parse::<LibraryName>(),
                Err(InvalidLibraryName),
                "{text}"
            );
        }
    }

    #[test]
    fn when_path_with_package_then_returns_the_directories_before_its_name() {
        let cases = [(Package::Math, "math"), (Package::Bits, "math/bits")];
        for (package, expected) in cases {
            assert_eq!(package.path(), expected);
        }
    }

    #[test]
    fn when_exported_name_with_rust_names_then_returns_pascal_case() {
        let cases = [
            ("larger_of", "LargerOf"),
            ("_hidden", "Hidden"),
            ("_1", "X1"),
            ("été_été", "ÉtéÉté"),
            ("ǆ", "Ǆ"),
            ("ǅ", "Ǆ"),
            ("合計", "X合計"),
            ("商品_数", "X商品数"),
            ("ßa_ßa", "SSaSSa"),
            ("ŉ", "XʼN"),
            ("ǰ", "Xǰ"),
            ("ɷ", "Xɷ"),
        ];
        for (rust, go) in cases {
            assert_eq!(ExportedName::from(rust).to_string(), go);
        }
    }

    #[test]
    fn when_inside_with_rust_names_then_returns_the_definition_first() {
        let name = ExportedName::inside("line_kind", "Two_words");
        assert_eq!(name.to_string(), "LineKindTwoWords");
    }

    #[test]
    fn when_unnamed_with_position_then_returns_the_field_there() {
        let position = usize::from(RandomState::new().hash_one("position") as u16);
        let name = ExportedName::unnamed(position);
        assert_eq!(name.to_string(), format!("Field{position}"));
    }

    #[test]
    fn when_free_with_taken_names_then_returns_the_first_free_name() {
        let base = format!("name_{}", RandomState::new().hash_one("base"));
        let base = ExportedName::from(base.as_str());
        let numbered = |number: usize| ExportedName(format!("{base}{number}"));
        let cases = [
            (vec![], base.clone()),
            (vec![numbered(2)], base.clone()),
            (vec![base.clone()], numbered(2)),
            (vec![base.clone(), numbered(2), numbered(4)], numbered(3)),
        ];
        for (taken, expected) in cases {
            assert_eq!(
                base.free(&|name| taken.contains(name)),
                expected,
                "{taken:?}"
            );
        }
    }

    #[test]
    fn when_introduce_with_names_in_scope_then_returns_free_name() {
        let cases: [(&str, &[&str], &str); 19] = [
            ("x", &[], "x"),
            ("x", &["x"], "x2"),
            ("x", &["x", "x"], "x3"),
            ("x", &["x", "x2"], "x3"),
            ("func", &[], "func_"),
            ("uint8", &["uint8_"], "uint8_2"),
            ("string", &[], "string_"),
            ("len", &[], "len_"),
            ("panic", &[], "panic_"),
            ("new", &[], "new_"),
            ("slices", &[], "slices_"),
            ("fmt", &[], "fmt_"),
            ("add", &[], "add_"),
            ("cloneTuple2", &[], "cloneTuple2_"),
            ("equalTuple12", &[], "equalTuple12_"),
            ("Max", &[], "Max_"),
            ("合計", &["合計"], "合計2"),
            ("É", &[], "É_"),
            ("ǅ", &[], "ǅ"),
        ];
        for (rust, before, go) in cases {
            let mut scope = Scope::default();
            for name in before {
                scope.introduce(name);
            }
            assert_eq!(scope.introduce(rust).to_string(), go);
        }
    }

    #[test]
    fn when_may_change_with_names_then_returns_false_only_for_what_is_said_to_stay() {
        let mut scope = Scope::default();
        let [stays, other] = ["x", "y"].map(|name| scope.introduce(name));
        scope.never_changes(&stays);
        let outside = scope.enter();
        let inside = scope.introduce("z");
        scope.none_changes_since(&outside);
        let found = [&stays, &other, &inside].map(|name| scope.may_change(name));
        assert_eq!(found, [false, true, false]);
    }

    #[test]
    fn when_may_change_with_name_of_a_scope_that_ended_then_returns_true() {
        let mut scope = Scope::default();
        let outside = scope.enter();
        let ended = scope.introduce("x");
        scope.never_changes(&ended);
        scope.leave(outside);
        assert!(scope.may_change(&ended));
        let next = scope.introduce("x");
        assert_eq!(next, ended);
        assert!(scope.may_change(&next));
    }

    #[test]
    fn when_reached_by_with_names_then_returns_what_is_said_of_each_until_its_scope_ends() {
        let mut scope = Scope::default();
        let [known, other] = ["x", "y"].map(|name| scope.introduce(name));
        scope.reached(&known, ReachedBy::OnlyTheName);
        let outside = scope.enter();
        let ended = scope.introduce("z");
        scope.reached(&ended, ReachedBy::WhatTookItFromTheName);
        let found = [&known, &other, &ended].map(|name| scope.reached_by(name));
        let expected = [
            ReachedBy::OnlyTheName,
            ReachedBy::OtherNames,
            ReachedBy::WhatTookItFromTheName,
        ];
        assert_eq!(found, expected);
        scope.leave(outside);
        assert_eq!(scope.reached_by(&ended), ReachedBy::OtherNames);
        let next = scope.introduce("z");
        assert_eq!(next, ended);
        assert_eq!(scope.reached_by(&next), ReachedBy::OtherNames);
    }

    #[test]
    fn when_leave_with_names_introduced_since_enter_then_returns_only_those_to_be_free() {
        let mut scope = Scope::default();
        scope.introduce("x");
        let outside = scope.enter();
        for name in ["x", "y", "x"] {
            scope.introduce(name);
        }
        scope.leave(outside);
        let names = ["x", "y", "x"].map(|name| scope.introduce(name).to_string());
        assert_eq!(names, ["x2", "y", "x3"]);
    }

    #[test]
    fn when_of_constant_with_name_then_returns_words_that_start_with_a_capital() {
        let cases = [
            ("MAX", "Max"),
            ("MAX_SIZE", "MaxSize"),
            ("A", "A"),
            ("SHA_256", "Sha256"),
            ("_UNUSED", "Unused"),
            ("max_size", "MaxSize"),
            ("Mixed_NAME", "MixedNAME"),
        ];
        for (name, expected) in cases {
            assert_eq!(
                ExportedName::of_constant(name).to_string(),
                expected,
                "{name}"
            );
        }
    }
}
