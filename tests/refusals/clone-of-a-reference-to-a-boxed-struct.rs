struct Point {
    x: u8,
}

fn copied(point: &Box<Point>) -> u8 {
    let copy = point.clone();
    copy.x
}
