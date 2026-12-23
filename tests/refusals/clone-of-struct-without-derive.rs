struct Point {
    x: u8,
}

fn copied(a: &Point) -> Point {
    a.clone()
}
