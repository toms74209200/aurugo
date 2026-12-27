fn first(a: &[u32], b: &str) -> Option<u32> {
    let pairs = a.iter().map(|c| c / 2).zip(b.chars());
    pairs
        .flat_map(|(c, _)| vec![c, c])
        .nth(0)
}
