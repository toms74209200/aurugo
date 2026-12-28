fn f(a: &[u8]) {
    for (b, c) in a.iter().map(|b| b / 2)
        .zip(1..=3) {}
}
