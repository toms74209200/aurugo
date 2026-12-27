fn total(a: &[u8], b: &[u8], change: impl Fn(&u8) -> u8) -> u8 {
    let changed = a.iter().map(change);
    changed.zip(b).map(|(x, y)| x + y).sum()
}
