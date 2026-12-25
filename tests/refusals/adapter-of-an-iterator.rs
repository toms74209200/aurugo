fn last_first(a: &[u8]) -> Vec<u8> {
    a.iter()
        .rev()
        .copied()
        .collect()
}
