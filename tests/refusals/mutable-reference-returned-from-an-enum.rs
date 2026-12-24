enum Shape {
    Circle(u8),
    Empty,
}

fn size<'a>(a: &'a mut Shape, other: &'a mut u8) -> &'a mut u8 {
    match a {
        Shape::Circle(size) => size,
        Shape::Empty => other,
    }
}
