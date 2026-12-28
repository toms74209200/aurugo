fn f(a: u8, b: &[u8]) -> usize {
    (a..).zip(b)
        .count()
}
