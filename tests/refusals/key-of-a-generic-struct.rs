use std::collections::HashMap;

struct Index<K> {
    entries: HashMap<K, bool>,
}

fn length(index: Index<Vec<u8>>) -> usize {
    index.entries.len()
}
