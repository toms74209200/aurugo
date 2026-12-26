enum Never {}

fn holding<T>(capacity: usize, value: Option<T>) -> usize {
    let mut values = Vec::with_capacity(capacity);
    values.push(value);
    values.len()
}

fn held(capacity: usize, never: Option<Never>) -> usize {
    holding(capacity, never)
}
