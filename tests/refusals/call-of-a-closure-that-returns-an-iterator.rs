fn sum(a: &[u8]) -> u8 {
    let from = |b: usize| a[b..].iter();
    from(1).sum()
}
