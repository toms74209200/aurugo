enum Shape {
    Circle(u8),
    Empty,
}

fn same(a: &mut u8) -> &mut u8 {
    a
}

fn f(a: &mut Shape) {
    if let Shape::Circle(size) = a {
        let kept = same(size);
        *kept = 1;
    }
}
