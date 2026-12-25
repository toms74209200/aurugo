pub struct Point {
    x: u8,
}
impl Default for Point {
    fn default() -> Self {
        Point { x: 1 }
    }
}
impl Point {
    fn default() -> Point {
        Point { x: 2 }
    }
}
pub fn origin() -> u8 {
    Point::default().x
}
