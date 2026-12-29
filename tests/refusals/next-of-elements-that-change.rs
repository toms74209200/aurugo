fn increase(a: &mut Vec<u8>) {
    if let Some(b) = a.iter_mut().next() {
        *b += 1;
    }
}
