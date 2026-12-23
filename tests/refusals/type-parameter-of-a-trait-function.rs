trait Visit {
    fn visit<T>(&self, value: T) -> T;
}
