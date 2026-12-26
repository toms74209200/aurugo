use crate::collections::{Called, Changing, Reading, Taking, changing, reading, taking};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Receiver {
    Vec,
    Slice,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Parameter {
    Index,
    Element,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Returned {
    Usize,
    Bool,
    OptionOfElement,
    OptionOfReference,
}

pub(crate) fn method(name: &str, of: Receiver) -> Option<Called<Parameter, Returned>> {
    let read = |method, returned| Called::Reading(Reading::Alone(method), returned);
    let of_vec = |called| match of {
        Receiver::Vec => Some(called),
        Receiver::Slice => None,
    };
    Some(match name {
        "len" => read(reading::Alone::Len, Returned::Usize),
        "is_empty" => read(reading::Alone::IsEmpty, Returned::Bool),
        "get" => {
            let method = Reading::With(reading::With::Element, Parameter::Index);
            Called::Reading(method, Returned::OptionOfReference)
        }
        "push" => {
            let method = Changing::With(changing::With::Push, Parameter::Element);
            return of_vec(Called::Changing(method));
        }
        "pop" => {
            let method = Taking::Alone(taking::Alone::Last);
            return of_vec(Called::Taking(method, Returned::OptionOfElement));
        }
        _ => return None,
    })
}
