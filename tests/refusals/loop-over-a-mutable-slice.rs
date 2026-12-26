fn increment(a: &mut [u8]) {
    for value in a {
        *value += 1;
    }
}
