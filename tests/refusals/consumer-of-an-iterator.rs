fn larger(a: &[u8]) -> usize {
    a.iter()
        .filter(|b| **b > 1)
        .count()
}
