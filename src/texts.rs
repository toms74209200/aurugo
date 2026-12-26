use crate::collections::reading;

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

pub(crate) fn method(name: &str, of: Receiver) -> Option<(reading::Alone, Returned)> {
    let of_text = reading::Alone::OfText;
    Some(match (name, of) {
        ("len", _) => (reading::Alone::Len, Returned::Usize),
        ("is_empty", _) => (of_text(Alone::IsEmpty), Returned::Bool),
        ("to_string", _) => (of_text(Alone::Itself), Returned::String),
        ("as_str", Receiver::String) => (of_text(Alone::Itself), Returned::Str),
        ("as_bytes", _) => (of_text(Alone::Bytes), Returned::Bytes),
        ("into_bytes", Receiver::String) => (of_text(Alone::Bytes), Returned::VecOfBytes),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_method_with_name_then_returns_its_form_only_for_the_receivers_that_have_it() {
        let itself = reading::Alone::OfText(Alone::Itself);
        let cases = [
            (
                "len",
                Receiver::Str,
                Some((reading::Alone::Len, Returned::Usize)),
            ),
            ("to_string", Receiver::Str, Some((itself, Returned::String))),
            ("as_str", Receiver::String, Some((itself, Returned::Str))),
            ("as_str", Receiver::Str, None),
            ("into_bytes", Receiver::Str, None),
            ("chars", Receiver::String, None),
        ];
        for (name, of, expected) in cases {
            assert_eq!(method(name, of), expected, "{name} of {of:?}");
        }
    }
}
