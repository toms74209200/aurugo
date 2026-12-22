fn f(a: u8) -> u8 {
    match a {
        b @ (1 | 2) => b,
        _ => 0,
    }
}
