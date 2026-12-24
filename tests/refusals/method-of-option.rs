fn f(a: Option<u8>) -> Option<u8> {
    let b = a.is_some();
    if b { a } else { a.or(None) }
}
