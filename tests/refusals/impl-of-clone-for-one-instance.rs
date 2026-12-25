struct Pair<T> {
    value: T,
}

impl Clone for Pair<u8> {
    fn clone(&self) -> Self {
        Pair { value: 0 }
    }
}
