use crate::collections::reading;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Alone {
    IsEmpty,
    Itself,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Returned {
    Usize,
    Bool,
    String,
}

pub(crate) fn method(name: &str) -> Option<(reading::Alone, Returned)> {
    let of_text = reading::Alone::OfText;
    match name {
        "len" => Some((reading::Alone::Len, Returned::Usize)),
        "is_empty" => Some((of_text(Alone::IsEmpty), Returned::Bool)),
        "to_string" => Some((of_text(Alone::Itself), Returned::String)),
        _ => None,
    }
}
