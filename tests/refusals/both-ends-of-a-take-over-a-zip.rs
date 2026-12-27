fn first_and_last(values: &[i32], others: &[i32]) {
    let seen = values.iter().inspect(|value| println!("sees {value}"));
    let mut pairs = seen.zip(others).take(3);
    println!("{:?}", pairs.next());
    println!("{:?}", pairs.rev().next());
}
