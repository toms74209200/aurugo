struct Nested<T> {
    value: T,
    inside: Vec<Nested<Option<T>>>,
}
