fn sum(mut count: i32) -> i32 {
    let mut next = move || {
        count += 1;
        count
    };
    let mut other = move || next();
    other() + next()
}
