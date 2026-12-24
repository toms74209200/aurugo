fn twice(mut change: impl FnMut() -> i32) -> i32 {
    change() + change()
}
fn sum(mut count: i32) -> i32 {
    let mut next = move || {
        count += 1;
        count
    };
    twice(next) + twice(next)
}
