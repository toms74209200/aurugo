use std::collections::HashSet;

pub fn largest(a: &HashSet<u8>) -> Option<&u8> {
    a.iter().max()
}
