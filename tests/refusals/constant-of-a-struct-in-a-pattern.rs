#[derive(PartialEq, Eq)]
struct Point {
    x: u8,
}

const ORIGIN: Point = Point { x: 0 };

fn is_origin(a: Point) -> bool {
    match a {
        ORIGIN => true,
        _ => false,
    }
}
