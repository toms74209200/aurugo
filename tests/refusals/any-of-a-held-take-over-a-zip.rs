fn has_large(a: &[u32], b: &str) -> bool {
    let pairs = a.iter().map(|c| c / 2).zip(b.chars());
    let mut first = pairs.take(2);
    first.any(|(c, _)| c > 1)
}
