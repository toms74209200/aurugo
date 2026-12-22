#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape {
    pub name: String,
    pub origin: Point,
    pub r#type: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i8,
    pub y: i8,
}

#[derive(PartialEq)]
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

pub fn moved(a: &Point, by: i8) -> Point {
    Point { x: a.x + by, y: a.y + by }
}

pub fn named_shape(name: String, x: i8) -> Shape {
    let y = x;
    let r#type = 200;
    Shape { r#type, name, origin: Point { x, y } }
}

pub fn order_of_fields(a: i8, b: i8) -> Point {
    Point { y: checked(a), x: { let x = checked(b); x / 2 } }
}

pub fn order_of_plain_fields(a: i8, b: i8) -> Point {
    Point { y: checked(a), x: 0 - checked(b) }
}

pub fn parts_of_literals(a: i8) -> i8 {
    let shape = &Shape { name: "a".to_string(), origin: moved(&Point { x: a, y: a }, 1), r#type: 1 };
    Point { x: a, y: 2 }.y * shape.origin.x
}

pub fn conditions(a: Point) -> u8 {
    if (Point { x: 1, y: 2 }).x == a.x {
        1
    } else if moved(&Point { x: 1, y: 2 }, 1).y == a.y {
        2
    } else if !(!(Point { x: 1, y: 2 }.y == a.x)) {
        3
    } else {
        if { Point { x: a.y, y: 0 } }.x == 5 { 4 } else { 5 }
    }
}

pub fn literals_in_branches(first: bool) -> Point {
    let a = if first { Point { x: 1, y: 2 } } else { Point { x: 3, y: 4 } };
    { a }
}

pub fn equal(a: Shape, b: &Shape) -> bool {
    &a == b && a.origin == b.origin && !(a != Shape { name: b.name.to_string(), origin: a.origin, r#type: 3 })
}

pub fn equal_to_literals(a: Point) -> u8 {
    let one = Point { x: 1, y: 1 };
    let nothing = Nothing {} == Nothing {};
    if a == (Point { x: 0, y: 0 }) {
        0
    } else if a == one && nothing {
        1
    } else if a != (Point { x: a.y, y: a.x }) {
        2
    } else {
        3
    }
}

pub fn order_of_equality(a: i8, b: i8) -> bool {
    order_of_plain_fields(a, 0) == { let c = checked(b); Point { x: c, y: c } }
}
