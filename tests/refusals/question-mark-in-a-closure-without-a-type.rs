fn sum(a: Option<u8>) -> Option<u8> {
    let add = |b: Option<u8>| {
        let c = b?;
        Some(c)
    };
    add(a)
}
