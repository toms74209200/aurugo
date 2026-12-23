struct Point {
    x: u8,
}

fn f() -> u8 {
    let point = Box::new(Point { x: 1 });
    point.x
}
