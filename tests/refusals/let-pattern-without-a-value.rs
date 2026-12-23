struct Point {
    x: u8,
}

fn f() -> u8 {
    let Point { .. };
    1
}
