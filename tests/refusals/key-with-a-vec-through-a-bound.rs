use std::collections::HashMap;
use std::hash::Hash;

fn counted<K: Hash + Eq>(key: K) -> usize {
    let mut found = HashMap::new();
    found.insert(key, true);
    found.len()
}

fn counted_bytes(key: Vec<u8>) -> usize {
    counted(key)
}
