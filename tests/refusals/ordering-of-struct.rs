#[derive(PartialEq, PartialOrd)]
struct Point {
    x: u8,
    y: u8,
}

fn before(a: &Point, b: &Point) -> bool {
    a < b
}
