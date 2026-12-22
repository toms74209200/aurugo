use crate::primitive::Integer;
use crate::program::{StrMethod, Type};

pub(crate) fn str_method(name: &str) -> Option<(StrMethod, Type)> {
    match name {
        "len" => Some((StrMethod::Len, Type::Integer(Integer::Usize))),
        "is_empty" => Some((StrMethod::IsEmpty, Type::Bool)),
        "to_string" => Some((StrMethod::ToString, Type::String)),
        _ => None,
    }
}
