fn increase(a: &mut Vec<u8>) {
    let is_big = |b: &u8| *b > 1;
    for b in a.iter_mut().filter(|b| is_big(b)) {
        *b += 1;
    }
    for b in a.iter_mut().filter(|b| {
        let pair = (b, 1);
        **pair.0 > pair.1
    }) {
        *b += 1;
    }
}
