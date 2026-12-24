fn twice(mut change: impl FnMut() -> i32) -> i32 {
    change() + change()
}
fn sum(mut count: i32) -> i32 {
    let mut next = move || {
        count += 1;
        count
    };
    let mut total = 0;
    for _ in 0..2 {
        total += twice(next);
    }
    total
}
