fn f(a: u8) -> usize {
    (0..a)
        .flat_map(|b| 0..b)
        .count()
}
