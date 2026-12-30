use crate::collections::{Called, Changing, Reading, Taking, changing, reading, taking};
use crate::primitive::{Arithmetic, Bitwise};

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
    OtherSet,
    Predicate(Receiver<V>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Returned<V> {
    Usize,
    Bool,
    OptionOfValue(V),
    OptionOfReference(V),
    Each(Item<V>, Held),
    MapInTurn(V),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Item<V> {
    Key,
    Value(V),
    Entry(V),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Held {
    Lent,
    AsReceiver,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Combination {
    Union,
    Intersection,
    Difference,
    SymmetricDifference,
}

impl Combination {
    pub(crate) fn by(operator: Arithmetic) -> Option<Self> {
        match operator {
            Arithmetic::Bitwise(Bitwise::Or) => Some(Combination::Union),
            Arithmetic::Bitwise(Bitwise::And) => Some(Combination::Intersection),
            Arithmetic::Subtract => Some(Combination::Difference),
            Arithmetic::Bitwise(Bitwise::ExclusiveOr) => Some(Combination::SymmetricDifference),
            Arithmetic::Add
            | Arithmetic::Multiply
            | Arithmetic::Divide(_)
            | Arithmetic::Shift(_) => None,
        }
    }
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
    let with_other = |method, returned| {
        let method = Reading::With(method, Parameter::OtherSet);
        Called::Reading(method, returned)
    };
    let combined = |by| {
        let returned = Returned::Each(Item::Key, Held::Lent);
        with_other(reading::With::Combined(by), returned)
    };
    let keys = |held| {
        let returned = Returned::Each(Item::Key, held);
        alone(reading::Alone::Members, returned)
    };
    let values = |value, held| {
        let returned = Returned::Each(Item::Value(value), held);
        alone(reading::Alone::Values, returned)
    };
    let entries = |value, held| {
        let returned = Returned::Each(Item::Entry(value), held);
        alone(reading::Alone::Entries, returned)
    };
    Some(match (name, of) {
        ("len", _) => alone(reading::Alone::Len, Returned::Usize),
        ("is_empty", _) => alone(reading::Alone::IsEmpty, Returned::Bool),
        ("iter", Receiver::Set) | ("keys", Receiver::MapTo(_)) => keys(Held::Lent),
        ("values", Receiver::MapTo(value)) => values(value, Held::Lent),
        ("iter", Receiver::MapTo(value)) => entries(value, Held::Lent),
        ("into_keys", Receiver::MapTo(_)) => keys(Held::AsReceiver),
        ("into_values", Receiver::MapTo(value)) => values(value, Held::AsReceiver),
        ("into_iter", Receiver::MapTo(value)) => entries(value, Held::AsReceiver),
        ("drain", Receiver::MapTo(value)) => {
            let method = Taking::Alone(taking::Alone::Entries);
            Called::Taking(method, Returned::MapInTurn(value))
        }
        ("contains_key", Receiver::MapTo(_)) | ("contains", Receiver::Set) => {
            sought(reading::With::HasKey, Returned::Bool)
        }
        ("union", Receiver::Set) => combined(Combination::Union),
        ("intersection", Receiver::Set) => combined(Combination::Intersection),
        ("difference", Receiver::Set) => combined(Combination::Difference),
        ("symmetric_difference", Receiver::Set) => combined(Combination::SymmetricDifference),
        ("is_subset", Receiver::Set) => with_other(reading::With::IsSubset, Returned::Bool),
        ("is_superset", Receiver::Set) => with_other(reading::With::IsSuperset, Returned::Bool),
        ("is_disjoint", Receiver::Set) => with_other(reading::With::IsDisjoint, Returned::Bool),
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
        ("retain", _) => {
            let retained = match of {
                Receiver::MapTo(_) => changing::With::RetainEntries,
                Receiver::Set => changing::With::RetainMembers,
            };
            Called::Changing(Changing::With(retained, Parameter::Predicate(of)))
        }
        _ => return None,
    })
}
