fn same<F: FnMut() -> u8>(next: F) -> F {
    next
}
fn sum(mut count: u8) -> u8 {
    let mut next = same(move || {
        count += 1;
        count
    });
    let mut again = next;
    again() + next()
}
