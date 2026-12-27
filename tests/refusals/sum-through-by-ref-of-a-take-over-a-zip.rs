fn total(a: &[u32], b: &str) -> u32 {
    let mut pairs = a.iter().map(|c| c / 2).zip(b.chars()).take(3);
    pairs
        .by_ref()
        .take_while(|(c, _)| *c < 9)
        .map(|(c, _)| c)
        .sum()
}
