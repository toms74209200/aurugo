use crate::collections::{Reading, reading};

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
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Parameter {
    Index,
    Count,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Returned {
    Usize,
    Bool,
    Str,
    String,
    Bytes,
    VecOfBytes,
}

pub(crate) fn method(name: &str, of: Receiver) -> Option<(Reading<Parameter>, Returned)> {
    let alone = |method| Reading::Alone(reading::Alone::OfText(method));
    let with = |method, parameter| Reading::With(reading::With::OfText(method), parameter);
    let trimmed = |at| (alone(Alone::Trimmed(at)), Returned::Str);
    Some(match (name, of) {
        ("len", _) => (Reading::Alone(reading::Alone::Len), Returned::Usize),
        ("is_empty", _) => (alone(Alone::IsEmpty), Returned::Bool),
        ("to_string", _) => (alone(Alone::Itself), Returned::String),
        ("as_str", Receiver::String) => (alone(Alone::Itself), Returned::Str),
        ("as_bytes", _) => (alone(Alone::Bytes), Returned::Bytes),
        ("into_bytes", Receiver::String) => (alone(Alone::Bytes), Returned::VecOfBytes),
        ("trim", _) => trimmed(Trimmed::BothEnds),
        ("trim_start", _) => trimmed(Trimmed::Start),
        ("trim_end", _) => trimmed(Trimmed::End),
        ("is_char_boundary", _) => {
            let method = with(With::IsCharBoundary, Parameter::Index);
            (method, Returned::Bool)
        }
        ("repeat", _) => (with(With::Repeated, Parameter::Count), Returned::String),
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
        let cases = [
            ("len", Receiver::Str, Some((len, Returned::Usize))),
            ("to_string", Receiver::Str, Some((itself, Returned::String))),
            ("as_str", Receiver::String, Some((itself, Returned::Str))),
            ("as_str", Receiver::Str, None),
            ("repeat", Receiver::Str, Some((repeated, Returned::String))),
            ("into_bytes", Receiver::Str, None),
            ("chars", Receiver::String, None),
        ];
        for (name, of, expected) in cases {
            assert_eq!(method(name, of), expected, "{name} of {of:?}");
        }
    }
}
