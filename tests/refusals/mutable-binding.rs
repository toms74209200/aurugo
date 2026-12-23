fn f(a: Option<u8>) -> u8 {
    match a {
        Some(mut b) => {
            b = b + 1;
            b
        }
        None => 0,
    }
}
