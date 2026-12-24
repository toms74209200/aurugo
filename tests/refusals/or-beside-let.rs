fn f(a: Option<u8>, b: bool) -> u8 {
    if let Some(c) = a
        || b
    {
        return 1;
    }
    2
}
