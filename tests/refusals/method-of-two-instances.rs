struct Pair<T> {
    first: T,
    second: T,
}

impl Pair<u8> {
    fn sum(&self) -> u8 {
        self.first + self.second
    }
}

impl Pair<u16> {
    fn sum(&self) -> u16 {
        self.first + self.second
    }
}
