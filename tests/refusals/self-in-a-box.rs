struct Point {
    x: u8,
}

impl Point {
    fn x(self: Box<Self>) -> u8 {
        self.x
    }
}
