fn increase(a: &mut Vec<u8>) {
    for b in a.iter_mut().filter(|b| {
        let both = vec![b, &5];
        *both[0] > *both[1]
    }) {
        *b += 1;
    }
}
