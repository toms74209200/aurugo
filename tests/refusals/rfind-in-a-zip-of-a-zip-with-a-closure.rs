fn last_even(values: &[i32], others: &[i32]) -> Option<i32> {
    let doubled = values.iter().map(|value| value * 2);
    let mut pairs = doubled.zip(others).zip(values);
    let found = pairs
        .rfind(|((value, _), _)| value % 2 == 0);
    found.map(|((value, _), _)| value)
}
