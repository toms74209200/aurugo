fn increased(a: &mut Vec<u8>) {
    for b in a.into_iter() {
        *b += 1;
    }
}
