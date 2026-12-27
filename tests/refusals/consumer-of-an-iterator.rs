fn largest(a: &[u8]) -> Option<&u8> {
    a.iter()
        .filter(|b| **b > 1)
        .max()
}
