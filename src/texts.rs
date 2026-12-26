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
    Trimmed(Trimmed),
    IsAscii,
    ToAscii(Case),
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
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Parameter {
    Index,
    Count,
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
        let parameters = [Parameter::Index, parameter];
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
        "is_char_boundary" => read_with(With::IsCharBoundary, Parameter::Index, Returned::Bool),
        "repeat" => read_with(With::Repeated, Parameter::Count, Returned::String),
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
            let method = Changing::With(changing::With::TruncateText, Parameter::Count);
            return of_string(Called::Changing(method));
        }
        "pop" => {
            let method = Taking::Alone(taking::Alone::LastChar);
            return of_string(Called::Taking(method, Returned::OptionOfChar));
        }
        "remove" => {
            let method = Taking::With(taking::With::Char, Parameter::Index);
            return of_string(Called::Taking(method, Returned::Char));
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_method_with_name_then_returns_its_form_only_for_the_receivers_that_have_it() {
        let itself = Reading::Alone(reading::Alone::OfText(Alone::Itself));
        let len = Reading::Alone(reading::Alone::Len);
        let repeated = reading::With::OfText(With::Repeated);
        let repeated = Reading::With(repeated, Parameter::Count);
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
            ("chars", Receiver::String, None),
        ];
        for (name, of, expected) in cases {
            assert_eq!(method(name, of), expected, "{name} of {of:?}");
        }
    }
}
