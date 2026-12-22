#[derive(Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i8,
    pub y: i8,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Left,
    Right(u8),
}

pub fn copied(a: &Point) -> Point {
    *a
}

pub fn equal(a: &Point, b: Point) -> bool {
    *a == b && *&b == *a
}

pub fn field(a: &Point) -> i8 {
    -(*a).x * (*moved(a)).y
}

fn moved(a: &Point) -> &Point {
    a
}

pub fn same_side(a: &Side, b: &Side) -> bool {
    let c = *a;
    c == *b
}

pub fn text(a: &String, b: &str) -> usize {
    if *a == b { (*a).len() } else { 0 }
}

pub fn in_branches(first: bool, a: &Point, b: &Point) -> Point {
    *if first { a } else { b }
}
