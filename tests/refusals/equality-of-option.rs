struct Point {
    x: u8,
}

fn same(a: &Option<Point>, b: &Option<Point>) -> bool {
    a == b
}
