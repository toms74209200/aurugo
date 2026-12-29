use std::collections::HashSet;

pub fn add(a: &mut HashSet<Vec<u8>>, b: Vec<u8>) -> bool {
    a.insert(b)
}
