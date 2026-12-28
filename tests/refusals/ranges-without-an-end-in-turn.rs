fn f(a: u8) -> Option<u8> {
    (0..a)
        .flat_map(|b| b..)
        .next()
}
