fn f(mut a: Option<u8>) -> Option<u8> {
    match a {
        Some(ref mut b) => *b = 1,
        None => {}
    }
    a
}
