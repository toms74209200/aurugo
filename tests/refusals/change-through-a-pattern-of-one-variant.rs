enum Shape {
    Circle(u8),
}

fn grow(a: &mut Shape) {
    let Shape::Circle(size) = a;
    *size += 1;
}
