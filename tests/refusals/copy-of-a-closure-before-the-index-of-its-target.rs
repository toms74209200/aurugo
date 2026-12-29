fn taken(mut next: impl FnMut() -> usize) -> usize {
    next()
}
fn put(mut values: Vec<usize>) -> Vec<usize> {
    let mut count = 0;
    let mut next = move || {
        count += 1;
        count
    };
    values[next()] = taken(next);
    values
}
