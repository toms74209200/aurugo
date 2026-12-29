use crate::collections::{Reading, Taking, reading, taking};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Called<P, R> {
    Reading(Reading<P>, R),
    Taking(Taking<P>, R),
}

impl<P, R> Called<P, R> {
    pub(crate) fn given<A>(self, arguments: &[A]) -> Option<Called<(P, &A), R>> {
        Some(match self {
            Called::Reading(method, returned) => {
                Called::Reading(method.given(arguments)?, returned)
            }
            Called::Taking(method, returned) => Called::Taking(method.given(arguments)?, returned),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Receiver<V> {
    MapTo(V),
    Set,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Parameter<V> {
    Key,
    Value(V),
    Sought,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Returned<V> {
    Usize,
    Bool,
    OptionOfValue(V),
    OptionOfReference(V),
}

pub(crate) fn method<V: Copy>(
    name: &str,
    of: Receiver<V>,
) -> Option<Called<Parameter<V>, Returned<V>>> {
    let alone = |method, returned| Called::Reading(Reading::Alone(method), returned);
    let sought = |method, returned| {
        let method = Reading::With(method, Parameter::Sought);
        Called::Reading(method, returned)
    };
    Some(match (name, of) {
        ("len", _) => alone(reading::Alone::Len, Returned::Usize),
        ("is_empty", _) => alone(reading::Alone::IsEmpty, Returned::Bool),
        ("contains_key", Receiver::MapTo(_)) | ("contains", Receiver::Set) => {
            sought(reading::With::HasKey, Returned::Bool)
        }
        ("get", Receiver::MapTo(value)) => {
            sought(reading::With::Value, Returned::OptionOfReference(value))
        }
        ("insert", Receiver::MapTo(value)) => {
            let parameters = [Parameter::Key, Parameter::Value(value)];
            let method = Taking::WithTwo(taking::WithTwo::Replaced, parameters);
            Called::Taking(method, Returned::OptionOfValue(value))
        }
        ("insert", Receiver::Set) => {
            let method = Taking::With(taking::With::Added, Parameter::Key);
            Called::Taking(method, Returned::Bool)
        }
        ("remove", Receiver::Set) => {
            let method = Taking::With(taking::With::Member, Parameter::Sought);
            Called::Taking(method, Returned::Bool)
        }
        ("remove", Receiver::MapTo(value)) => {
            let method = Taking::With(taking::With::Entry, Parameter::Sought);
            Called::Taking(method, Returned::OptionOfValue(value))
        }
        _ => return None,
    })
}
