enum Shape {
    Circle(u8),
    Empty,
}

fn f(a: &mut Shape, other: &mut Shape) {
    let mut b = a;
    if let Shape::Circle(size) = b {
        *size += 1;
        b = other;
        *b = Shape::Empty;
    }
}
