struct Point {
    x: u8,
}

impl Point {
    fn is_low(&self) -> bool {
        self.x < 9
    }

    fn isLow(&self) -> bool {
        self.x < 8
    }
}
