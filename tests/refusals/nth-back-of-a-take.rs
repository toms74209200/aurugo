fn second_to_last(values: &[i32], count: usize) -> Option<&i32> {
    let seen = values.iter().inspect(|value| println!("sees {value}"));
    let mut first = seen.take(count);
    first.nth_back(1)
}
