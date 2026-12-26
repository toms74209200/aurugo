enum One {
    A,
}

fn holding<T>(capacity: usize, value: T) -> usize {
    let mut values = Vec::with_capacity(capacity);
    values.push(value);
    values.len()
}

pub fn uncalled<T>(capacity: usize, _value: T) -> usize {
    holding(capacity, One::A)
}
