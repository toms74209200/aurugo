fn holding<T>(capacity: usize, value: T) -> usize {
    let mut values = Vec::with_capacity(capacity);
    values.push(value);
    values.len()
}

fn borrowed<T>(capacity: usize, value: T) -> usize {
    holding(capacity, &value)
}

fn held(capacity: usize) -> usize {
    borrowed(capacity, 1u8) + borrowed(capacity, ())
}
