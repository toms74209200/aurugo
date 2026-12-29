fn sum() -> i32 {
    let mut count = 0;
    let next = move || {
        count += 1;
        count
    };
    let mut total = 0;
    let every = vec![&next];
    for borrowed in every.iter() {
        let mut other = **borrowed;
        total += other();
    }
    total
}
