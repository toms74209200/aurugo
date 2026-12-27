fn joined(a: Vec<u8>, last: Option<u8>) -> Vec<u8> {
    a.into_iter()
        .chain(last)
        .collect()
}
