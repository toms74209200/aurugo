fn increase(a: &mut Vec<u8>) {
    let all = a.iter_mut().collect::<Vec<_>>();
    for b in all {
        *b += 1;
    }
}
