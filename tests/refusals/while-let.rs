fn f(mut a: Option<u8>) -> u8 {
    while let Some(b) = a {
        a = None;
    }
    1
}
