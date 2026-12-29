use std::collections::HashSet;

pub fn distinct(a: &[u8]) -> usize {
    let b: HashSet<u8> = a.iter().copied().collect();
    b.len()
}
