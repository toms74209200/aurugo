fn largest(a: &[u8], names: &str) -> Option<u8> {
    let named = a.iter().map(|b| *b + 1).zip(names.chars());
    let rest = named.flat_map(|(b, _)| vec![b]).skip(1);
    a.iter().copied().chain(rest).max()
}
