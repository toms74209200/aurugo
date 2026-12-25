struct Iterator {
    a: u8,
}

fn total(a: &[u8], b: Iterator) -> u8 {
    a.iter().map(|c| c + b.a).sum()
}
