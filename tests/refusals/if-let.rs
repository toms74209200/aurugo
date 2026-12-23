fn f(a: Option<u8>) -> u8 {
    if let Some(b) = a {
        return b;
    }
    1
}
