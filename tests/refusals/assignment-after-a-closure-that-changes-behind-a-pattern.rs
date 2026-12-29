fn moved_on<'a>(mut count: &'a mut Option<u8>, next: &'a mut Option<u8>) {
    let mut step = || {
        if let Some(n) = count {
            *n += 1;
        }
    };
    count = next;
    step();
    *count = None;
}
