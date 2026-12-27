fn shown(a: &u8) -> u8 {
    println!("{a}");
    *a
}

fn total(a: &[u8], b: &[u8]) -> u8 {
    a.iter()
        .map(|x| shown(x))
        .zip(b)
        .map(|(x, y)| x + y)
        .sum()
}
