enum One {
    A,
}

fn holding<T>(capacity: usize, value: T) -> usize {
    let mut values = Vec::with_capacity(capacity);
    values.push(value);
    values.len()
}

fn held(capacity: usize) -> usize {
    holding(capacity, 1u8) + holding(capacity, One::A)
}
