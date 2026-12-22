fn f(a: u8, b: u8) -> u8 {
    match (a, b) {
        (0, c) => c,
        _ => a,
    }
}
