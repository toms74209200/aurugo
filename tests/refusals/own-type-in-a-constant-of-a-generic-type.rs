struct Wrapper<T> {
    value: Option<T>,
}

impl<T> Wrapper<T> {
    const EMPTY: Self = Wrapper { value: None };
}
