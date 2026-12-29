fn increase(a: &mut Vec<u8>) {
    for b in a.iter_mut().filter(|b| **b > 1) {
        *b += 1;
    }
}
