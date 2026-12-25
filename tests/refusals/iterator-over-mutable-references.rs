fn increased(mut a: Vec<u8>) -> Vec<u8> {
    for b in a.iter_mut() {
        *b += 1;
    }
    a
}
