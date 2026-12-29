fn both<F: FnMut() -> u8>(next: &F) -> (&F, &F) {
    (next, next)
}
fn sum(mut count: u8) -> u8 {
    let next = move || {
        count += 1;
        count
    };
    let (first, second) = both(&next);
    let mut one = *first;
    let mut other = *second;
    one() + other()
}
