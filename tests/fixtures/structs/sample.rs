pub struct Shape {
    pub name: String,
    pub origin: Point,
    pub r#type: u8,
}

pub struct Point {
    pub x: i8,
    pub y: i8,
}

pub struct Nothing {}

pub fn either(first: bool, a: Shape, b: Shape) -> Shape {
    if first { a } else { b }
}

pub fn borrowed(first: bool, a: Point, b: Point) -> bool {
    let r = &a;
    let s: &Point = if first { r } else { &b };
    let nothing = s;
    first
}

pub fn same(a: &Shape) -> &Shape {
    a
}

pub fn empty(a: Nothing) -> Nothing {
    let b = a;
    b
}
