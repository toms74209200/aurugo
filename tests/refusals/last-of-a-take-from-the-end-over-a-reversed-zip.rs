fn last_seen(values: &[i32], others: &[i32]) -> Option<(i32, i32)> {
    let seen = values
        .iter()
        .copied()
        .inspect(|value| println!("sees {value}"));
    seen.zip(others.iter().copied()).rev().take(2).rev().last()
}
