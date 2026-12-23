fn f(a: Option<&u8>) -> u8 {
    match a {
        Some(&mut b) => b,
        None => 0,
    }
}
