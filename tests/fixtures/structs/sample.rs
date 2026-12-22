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

pub fn sum(a: Point) -> i8 {
    a.x + a.y * 2
}

pub fn lower(a: &Shape) -> i8 {
    let b = -a.origin.y;
    let origin = &a.origin;
    if origin.x < b { origin.x } else { same(a).origin.y / 2 }
}

pub fn length(a: &Shape) -> usize {
    let name = &a.name;
    a.name.len() * 10 + (&a.name).len() + named(&a.name, name)
}

fn named(a: &str, b: &String) -> usize {
    if a == b { 1 } else { 0 }
}

pub fn of_branches(first: bool, a: Shape, b: Shape) -> i8 {
    let x = if first { &a } else { &b }.origin.x;
    let y = { let c = b; c }.origin.y;
    y - x
}

pub fn field_at_the_end(first: bool, a: Point, b: Point) -> i8 {
    if first { a } else { b }.y
}

pub fn order(a: Shape, b: Shape) -> bool {
    checked(a.origin.x) == { let c = checked(b.origin.y); c } && !(b.r#type == 1)
}

fn checked(a: i8) -> i8 {
    100 + a
}
