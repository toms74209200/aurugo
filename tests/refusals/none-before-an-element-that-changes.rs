fn increase_last(a: &mut Vec<u8>) {
    let mut last = None;
    for b in a.iter_mut() {
        last = Some(b);
    }
    if let Some(b) = last {
        *b += 1;
    }
}
