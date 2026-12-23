fn f(a: Option<u8>) -> u8 {
    let Some(b) = a else {
        return 1;
    };
    b
}
