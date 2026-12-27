fn pairs(a: &[u8], b: &str) -> Vec<char> {
    a.iter()
        .map(|c| c / 2)
        .zip(b.chars())
        .take(3)
        .filter_map(|(c, d)| if c > 1 { Some(d) } else { None })
        .collect()
}
