fn shrunk(a: Vec<u8>) -> Vec<u8> {
    let mut b = a;
    b.shrink_to_fit();
    b
}
