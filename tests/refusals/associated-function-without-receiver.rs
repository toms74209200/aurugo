struct Point {
    x: u8,
}

impl Point {
    fn doubled(&self) -> u8 {
        self.x * 2
    }
}

fn f() -> u8 {
    Point::doubled()
}
