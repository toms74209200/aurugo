use crate::chars::Case;
use crate::collections::{Called, Changing, Reading, Taking, changing, reading, taking};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Receiver {
    String,
    Str,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Alone {
    IsEmpty,
    Itself,
    Bytes,
    Chars,
    Words,
    Lines,
    Trimmed(Trimmed),
    IsAscii,
    ToAscii(Case),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Iterated {
    Parts(Alone),
    Bytes,
    Chars,
    CharIndices,
}

impl Iterated {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "split_whitespace" => Some(Iterated::Parts(Alone::Words)),
            "lines" => Some(Iterated::Parts(Alone::Lines)),
            "bytes" => Some(Iterated::Bytes),
            "chars" => Some(Iterated::Chars),
            "char_indices" => Some(Iterated::CharIndices),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Trimmed {
    BothEnds,
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum With {
    IsCharBoundary,
    Repeated,
    EqIgnoreAsciiCase,
    Contains(By),
    Position(End, By),
    HasAt(End, By),
    Stripped(End, By),
    SplitOnce(End, By),
    TrimmedOf(Chars),
    TrimmedAt(End, By),
    Split(Split),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Split {
    At(Separator),
    By(Chars),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Separator {
    Text,
    Character,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum End {
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum By {
    Text,
    Chars(Chars),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Chars {
    AnyOf,
    Holding,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Sought {
    Text,
    Character,
    Characters,
    Holding,
}

impl Sought {
    fn chars(self) -> Option<Chars> {
        match self {
            Sought::Text => None,
            Sought::Character | Sought::Characters => Some(Chars::AnyOf),
            Sought::Holding => Some(Chars::Holding),
        }
    }
}

impl From<Sought> for By {
    fn from(sought: Sought) -> Self {
        match sought {
            Sought::Text | Sought::Character => By::Text,
            Sought::Characters => By::Chars(Chars::AnyOf),
            Sought::Holding => By::Chars(Chars::Holding),
        }
    }
}

impl From<Sought> for Split {
    fn from(sought: Sought) -> Self {
        match sought {
            Sought::Text => Split::At(Separator::Text),
            Sought::Character => Split::At(Separator::Character),
            Sought::Characters => Split::By(Chars::AnyOf),
            Sought::Holding => Split::By(Chars::Holding),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Searching {
    Contains,
    Position(End),
    HasAt(End),
    Stripped(End),
    SplitOnce(End),
    TrimmedOf,
    TrimmedAt(End),
}

impl Searching {
    pub(crate) fn by(self, sought: Sought) -> Option<With> {
        let by = By::from(sought);
        Some(match self {
            Searching::Contains => With::Contains(by),
            Searching::Position(end) => With::Position(end, by),
            Searching::HasAt(end) => With::HasAt(end, by),
            Searching::Stripped(end) => With::Stripped(end, by),
            Searching::SplitOnce(end) => With::SplitOnce(end, by),
            Searching::TrimmedOf => With::TrimmedOf(sought.chars()?),
            Searching::TrimmedAt(end) => {
                With::TrimmedAt(end, sought.chars().map_or(By::Text, By::Chars))
            }
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Patterned {
    Searching(Searching, Returned),
    Replacing,
    Splitting,
}

impl Patterned {
    pub(crate) fn named(name: &str) -> Option<Self> {
        let (searching, returned) = match name {
            "contains" => (Searching::Contains, Returned::Bool),
            "find" => (Searching::Position(End::Start), Returned::OptionOfUsize),
            "rfind" => (Searching::Position(End::End), Returned::OptionOfUsize),
            "starts_with" => (Searching::HasAt(End::Start), Returned::Bool),
            "ends_with" => (Searching::HasAt(End::End), Returned::Bool),
            "strip_prefix" => (Searching::Stripped(End::Start), Returned::OptionOfStr),
            "strip_suffix" => (Searching::Stripped(End::End), Returned::OptionOfStr),
            "split_once" => (Searching::SplitOnce(End::Start), Returned::OptionOfPair),
            "rsplit_once" => (Searching::SplitOnce(End::End), Returned::OptionOfPair),
            "trim_matches" => (Searching::TrimmedOf, Returned::Str),
            "trim_start_matches" => (Searching::TrimmedAt(End::Start), Returned::Str),
            "trim_end_matches" => (Searching::TrimmedAt(End::End), Returned::Str),
            "replace" => return Some(Patterned::Replacing),
            "split" => return Some(Patterned::Splitting),
            _ => return None,
        };
        Some(Patterned::Searching(searching, returned))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Parameter {
    Usize,
    Character,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Returned {
    Usize,
    Bool,
    Str,
    String,
    Bytes,
    VecOfBytes,
    Char,
    OptionOfChar,
    OptionOfUsize,
    OptionOfStr,
    OptionOfPair,
}

pub(crate) fn method(name: &str, of: Receiver) -> Option<Called<Parameter, Returned>> {
    let read = |method, returned| {
        let method = reading::Alone::OfText(method);
        Called::Reading(Reading::Alone(method), returned)
    };
    let read_with = |method, parameter, returned| {
        let method = reading::With::OfText(method);
        Called::Reading(Reading::With(method, parameter), returned)
    };
    let of_string = |called| match of {
        Receiver::String => Some(called),
        Receiver::Str => None,
    };
    let inserted = |parameter| {
        let parameters = [Parameter::Usize, parameter];
        let method = Changing::WithTwo(changing::WithTwo::InsertText, parameters);
        of_string(Called::Changing(method))
    };
    Some(match name {
        "len" => Called::Reading(Reading::Alone(reading::Alone::Len), Returned::Usize),
        "is_empty" => read(Alone::IsEmpty, Returned::Bool),
        "to_string" => read(Alone::Itself, Returned::String),
        "as_str" => return of_string(read(Alone::Itself, Returned::Str)),
        "as_bytes" => read(Alone::Bytes, Returned::Bytes),
        "into_bytes" => return of_string(read(Alone::Bytes, Returned::VecOfBytes)),
        "trim" => read(Alone::Trimmed(Trimmed::BothEnds), Returned::Str),
        "trim_start" => read(Alone::Trimmed(Trimmed::Start), Returned::Str),
        "trim_end" => read(Alone::Trimmed(Trimmed::End), Returned::Str),
        "is_char_boundary" => read_with(With::IsCharBoundary, Parameter::Usize, Returned::Bool),
        "repeat" => read_with(With::Repeated, Parameter::Usize, Returned::String),
        "is_ascii" => read(Alone::IsAscii, Returned::Bool),
        "to_ascii_uppercase" => read(Alone::ToAscii(Case::Upper), Returned::String),
        "to_ascii_lowercase" => read(Alone::ToAscii(Case::Lower), Returned::String),
        "eq_ignore_ascii_case" => {
            read_with(With::EqIgnoreAsciiCase, Parameter::Text, Returned::Bool)
        }
        name if let Some(case) = Case::made(name) => {
            let method = Changing::Alone(changing::Alone::TextToAscii(case));
            return of_string(Called::Changing(method));
        }
        "insert" => return inserted(Parameter::Character),
        "insert_str" => return inserted(Parameter::Text),
        "truncate" => {
            let method = Changing::With(changing::With::TruncateText, Parameter::Usize);
            return of_string(Called::Changing(method));
        }
        "pop" => {
            let method = Taking::Alone(taking::Alone::LastChar);
            return of_string(Called::Taking(method, Returned::OptionOfChar));
        }
        "remove" => {
            let method = Taking::With(taking::With::Char, Parameter::Usize);
            return of_string(Called::Taking(method, Returned::Char));
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_by_with_each_type_of_pattern_then_returns_what_the_argument_is_in_go() {
        let cases = [
            (Sought::Text, By::Text),
            (Sought::Character, By::Text),
            (Sought::Characters, By::Chars(Chars::AnyOf)),
            (Sought::Holding, By::Chars(Chars::Holding)),
        ];
        for (sought, by) in cases {
            for (searching, expected) in [
                (Searching::Contains, With::Contains(by)),
                (
                    Searching::Position(End::Start),
                    With::Position(End::Start, by),
                ),
                (Searching::HasAt(End::End), With::HasAt(End::End, by)),
                (
                    Searching::Stripped(End::Start),
                    With::Stripped(End::Start, by),
                ),
                (
                    Searching::SplitOnce(End::End),
                    With::SplitOnce(End::End, by),
                ),
            ] {
                let found = searching.by(sought);
                assert_eq!(found, Some(expected), "{searching:?} {sought:?}");
            }
        }
    }

    #[test]
    fn when_split_with_each_type_of_pattern_then_returns_what_cuts_the_text() {
        let cases = [
            (Sought::Text, Split::At(Separator::Text)),
            (Sought::Character, Split::At(Separator::Character)),
            (Sought::Characters, Split::By(Chars::AnyOf)),
            (Sought::Holding, Split::By(Chars::Holding)),
        ];
        for (sought, expected) in cases {
            assert_eq!(Split::from(sought), expected, "{sought:?}");
        }
    }

    #[test]
    fn when_by_with_trimmed_text_then_returns_no_form_for_what_rust_has_not() {
        let any = Chars::AnyOf;
        let holding = Chars::Holding;
        let cases = [
            (Sought::Text, None, By::Text),
            (Sought::Character, Some(any), By::Chars(any)),
            (Sought::Characters, Some(any), By::Chars(any)),
            (Sought::Holding, Some(holding), By::Chars(holding)),
        ];
        for (sought, chars, by) in cases {
            let of_both = Searching::TrimmedOf.by(sought);
            assert_eq!(of_both, chars.map(With::TrimmedOf), "{sought:?}");
            for end in [End::Start, End::End] {
                let of_end = Searching::TrimmedAt(end).by(sought);
                assert_eq!(of_end, Some(With::TrimmedAt(end, by)), "{sought:?}");
            }
        }
    }

    #[test]
    fn when_method_with_name_then_returns_its_form_only_for_the_receivers_that_have_it() {
        let itself = Reading::Alone(reading::Alone::OfText(Alone::Itself));
        let len = Reading::Alone(reading::Alone::Len);
        let repeated = reading::With::OfText(With::Repeated);
        let repeated = Reading::With(repeated, Parameter::Usize);
        let last = Taking::Alone(taking::Alone::LastChar);
        let cases = [
            (
                "len",
                Receiver::Str,
                Some(Called::Reading(len, Returned::Usize)),
            ),
            (
                "to_string",
                Receiver::Str,
                Some(Called::Reading(itself, Returned::String)),
            ),
            (
                "as_str",
                Receiver::String,
                Some(Called::Reading(itself, Returned::Str)),
            ),
            ("as_str", Receiver::Str, None),
            (
                "repeat",
                Receiver::Str,
                Some(Called::Reading(repeated, Returned::String)),
            ),
            ("into_bytes", Receiver::Str, None),
            (
                "pop",
                Receiver::String,
                Some(Called::Taking(last, Returned::OptionOfChar)),
            ),
            ("pop", Receiver::Str, None),
            ("remove", Receiver::Str, None),
            ("insert", Receiver::Str, None),
            ("insert_str", Receiver::Str, None),
            ("truncate", Receiver::Str, None),
            ("make_ascii_uppercase", Receiver::Str, None),
            ("rsplit", Receiver::String, None),
        ];
        for (name, of, expected) in cases {
            assert_eq!(method(name, of), expected, "{name} of {of:?}");
        }
    }
}
