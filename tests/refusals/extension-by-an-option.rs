fn extended(mut a: Vec<u8>, b: Option<u8>) -> Vec<u8> {
    a.extend(b);
    a
}
