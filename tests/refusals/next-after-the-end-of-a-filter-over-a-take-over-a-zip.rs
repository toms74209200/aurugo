fn large(a: &[u8], b: &str) -> (Option<char>, Option<char>) {
    let pairs = a.iter().map(|c| c / 2).zip(b.chars()).take(3).inspect(|_| {});
    let mut large = pairs.filter_map(|(c, d)| if c > 1 { Some(d) } else { None });
    (large.next(), large.next())
}
