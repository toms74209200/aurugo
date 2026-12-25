use std::fmt;

pub fn shown(value: &impl fmt::Display) -> String {
    value.to_string()
}
