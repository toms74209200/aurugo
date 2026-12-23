#[derive(Clone, Copy)]
struct Point {
    x: u8,
}

impl std::ops::Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
        }
    }
}
