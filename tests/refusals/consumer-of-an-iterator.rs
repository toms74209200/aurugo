fn largest(a: &[u8]) -> Option<&u8> {
    a.iter()
        .filter(|b| **b > 1)
        .reduce(|b, c| if b > c { b } else { c })
}
