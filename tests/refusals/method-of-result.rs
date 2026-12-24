fn f(a: Result<u8, bool>) -> u8 {
    let b = a.is_ok();
    a.unwrap_or_default()
}
