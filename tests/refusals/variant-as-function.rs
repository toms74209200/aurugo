enum Shape {
    Square(u8),
}

fn width(a: u8) -> u8 {
    let square = Shape::Square;
    a
}
