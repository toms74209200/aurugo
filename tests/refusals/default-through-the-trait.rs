#[derive(Default)]
pub struct Point {
    x: u8,
}
pub fn origin() -> Point {
    <Point as Default>::default()
}
