fn same<F: FnMut()>(step: F) -> F {
    step
}
fn moved_on<'a>(mut count: &'a mut u8, next: &'a mut u8) {
    let mut step = same(|| *count += 1);
    count = next;
    step();
    *count += 10;
}
