use std::collections::{HashMap, HashSet};

pub fn with_entries(mut a: HashSet<(u8, u8)>, b: HashMap<u8, u8>) -> usize {
    a.extend(b);
    a.len()
}
