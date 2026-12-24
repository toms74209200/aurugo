struct Pair<T> {
    value: T,
}

impl<T: Clone + PartialEq> PartialEq for Pair<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value.clone() == other.value
    }
}
