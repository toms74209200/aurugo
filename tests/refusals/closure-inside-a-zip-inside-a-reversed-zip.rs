fn from_the_end(values: &[i32], others: &[i32], more: &[i32]) {
    let doubled = values.iter().map(|value| {
        println!("doubles {value}");
        value * 2
    });
    let pairs = doubled.zip(others).zip(more);
    for ((value, other), one) in pairs.rev() {
        println!("{value} {other} {one}");
    }
}
