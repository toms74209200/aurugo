enum Shape {
    Circle(u8),
    Empty,
}

fn f(a: &mut Shape, other: &mut u8) {
    let mut kept = other;
    if let Shape::Circle(size) = a {
        kept = size;
    }
    *kept = 1;
}
