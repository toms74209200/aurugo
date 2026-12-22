struct Point {
    x: u8,
    y: u8,
}

fn moved(a: Point) -> Point {
    Point {
        x: 1,
        ..a
    }
}
