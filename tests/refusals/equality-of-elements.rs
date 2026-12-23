struct Point {
    x: u8,
}

fn same(a: &Option<Vec<Point>>) -> bool {
    *a == None
}
