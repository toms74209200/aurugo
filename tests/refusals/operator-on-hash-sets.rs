use std::collections::HashSet;

pub fn either(a: &HashSet<u8>, b: &HashSet<u8>) -> usize {
    let c = a | b;
    c.len()
}
