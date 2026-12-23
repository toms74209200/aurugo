struct Point {
    x: u8,
}

fn copied(a: &[Point], b: &Vec<&Point>) -> bool {
    let c = b.clone();
    let d = a[0].clone();
    true
}
