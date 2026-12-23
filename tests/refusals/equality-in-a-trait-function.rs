trait Same {
    fn is_same(&self) -> bool;
}

struct Pair<T> {
    first: T,
    second: T,
}

impl<T: PartialEq> Same for Pair<T> {
    fn is_same(&self) -> bool {
        self.first == self.second
    }
}
