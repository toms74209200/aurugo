enum Shape {
    Circle(u8),
    Empty,
}

fn grow(a: &mut (Shape, u8)) {
    match a {
        (Shape::Circle(size), _) | (Shape::Empty, size) => *size += 1,
    }
}
