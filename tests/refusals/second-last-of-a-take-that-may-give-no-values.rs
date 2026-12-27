fn second_last(values: &[i32], count: usize) -> Option<i32> {
    let doubled = values.iter().map(|value| {
        println!("doubles {value}");
        value * 2
    });
    doubled.take(count).rev().nth(1)
}
