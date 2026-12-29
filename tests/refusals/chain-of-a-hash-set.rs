use std::collections::HashSet;

pub fn both(a: &[u8], b: &HashSet<u8>) -> usize {
    a.iter().chain(b).count()
}
