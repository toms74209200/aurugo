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
    Sought,
    Extension,
    Cloned,
    Emptied,
    Predicate,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Returned {
    Usize,
    Bool,
    Element,
    OptionOfElement,
    OptionOfReference,
    Cloned,
}

pub(crate) fn method(name: &str, of: Receiver) -> Option<Called<Parameter, Returned>> {
    let read = |method, returned| Called::Reading(Reading::Alone(method), returned);
    let of_vec = |called| match of {
        Receiver::Vec => Some(called),
        Receiver::Slice => None,
    };
    let changed = |method, parameter| {
        let method = Changing::With(method, parameter);
        of_vec(Called::Changing(method))
    };
    let taken_at = |method| {
        let method = Taking::With(method, Parameter::Index);
        of_vec(Called::Taking(method, Returned::Element))
    };
    Some(match name {
        "len" => read(reading::Alone::Len, Returned::Usize),
        "is_empty" => read(reading::Alone::IsEmpty, Returned::Bool),
        "first" => read(reading::Alone::First, Returned::OptionOfReference),
        "last" => read(reading::Alone::Last, Returned::OptionOfReference),
        "to_vec" => read(reading::Alone::ToVec, Returned::Cloned),
        "contains" => {
            let method = Reading::With(reading::With::Contains, Parameter::Sought);
            Called::Reading(method, Returned::Bool)
        }
        "get" => {
            let method = Reading::With(reading::With::Element, Parameter::Index);
            Called::Reading(method, Returned::OptionOfReference)
        }
        "push" => return changed(changing::With::Push, Parameter::Element),
        "insert" => {
            let parameters = [Parameter::Index, Parameter::Element];
            let method = Changing::WithTwo(changing::WithTwo::Insert, parameters);
            return of_vec(Called::Changing(method));
        }
        "truncate" => return changed(changing::With::Truncate, Parameter::Index),
        "extend" => return changed(changing::With::Extend, Parameter::Extension),
        "extend_from_slice" => return changed(changing::With::ExtendCloned, Parameter::Cloned),
        "append" => return changed(changing::With::Append, Parameter::Emptied),
        "retain" => return changed(changing::With::Retain, Parameter::Predicate),
        "swap" => {
            let method = Changing::WithTwo(changing::WithTwo::Swap, [Parameter::Index; 2]);
            Called::Changing(method)
        }
        "reverse" => Called::Changing(Changing::Alone(changing::Alone::Reverse)),
        "remove" => return taken_at(taking::With::Element),
        "swap_remove" => return taken_at(taking::With::ElementBySwap),
        "pop" => {
            let method = Taking::Alone(taking::Alone::Last);
            return of_vec(Called::Taking(method, Returned::OptionOfElement));
        }
        _ => return None,
    })
}
