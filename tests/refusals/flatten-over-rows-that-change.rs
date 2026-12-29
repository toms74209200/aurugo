fn increase(a: &mut Vec<Vec<u8>>) {
    for b in a.iter_mut().flatten() {
        *b += 1;
    }
}
