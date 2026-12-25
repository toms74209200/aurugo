fn first(a: &[u8]) -> Option<&u8> {
    let b = Some(a.iter());
    b?.next()
}
