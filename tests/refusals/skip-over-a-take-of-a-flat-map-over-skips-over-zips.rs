fn second(a: &[u32], b: &str, count: usize) -> Option<u32> {
    let flat = a.iter().flat_map(|c| {
        let pairs = a.iter().map(move |d| c + d).zip(b.chars());
        pairs.flat_map(|(d, _)| vec![d, d]).skip(1)
    });
    for value in flat.take(count).skip(2) {
        return Some(value);
    }
    None
}
