fn total(a: &[u32], b: &str) -> u32 {
    let pairs = a.iter().map(|c| c / 2).zip(b.chars());
    pairs
        .flat_map(|(c, _)| vec![c, c])
        .skip(1)
        .sum()
}
