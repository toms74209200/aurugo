struct Point {
    x: u8,
    y: u8,
}

fn corner(z: u8) -> Point {
    Point {
        x: 1,
        z,
    }
}
