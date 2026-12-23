#[derive(Default)]
pub struct Point {
    x: u8,
    y: u8,
}

pub fn started() -> Point {
    Point {
        x: 1,
        ..Default::default()
    }
}
