#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    pub value: u8,
    pub next: Option<&'static Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    pub name: String,
    pub middle: Option<String>,
    pub age: Result<u8, Option<&'static str>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Entry {
    Missing,
    Found(Option<Option<u8>>),
    Failed { reason: Result<u8, String> },
}

pub fn present(a: u8) -> Option<u8> {
    Some(a)
}

pub fn absent() -> Option<u8> {
    None
}

pub fn half(a: u8) -> Option<u8> {
    if a % 2 == 0 { Some(a / 2) } else { None }
}

pub fn with_paths(a: u8) -> Result<Option<u8>, bool> {
    match a {
        0 => Result::Ok(Option::None),
        1 => Result::Err(false),
        _ => Result::Ok(Option::Some(a)),
    }
}

pub fn or(a: Option<u8>, b: u8) -> u8 {
    match a {
        Some(c) => c,
        None => b,
    }
}

pub fn depth(a: Option<Option<Option<u8>>>) -> u8 {
    match a {
        None => 0,
        Some(None) => 1,
        Some(Some(None)) => 2,
        Some(Some(Some(b))) => b,
    }
}

pub fn wrap(a: Option<u8>) -> Option<Option<u8>> {
    Some(a)
}

pub fn text(a: Option<&'static str>) -> usize {
    match a {
        Some("") => 0,
        Some("one") => 1,
        Some(b) => b.len(),
        None => 99,
    }
}

pub fn is_empty(a: &Option<String>) -> bool {
    match a {
        Some(b) => b.is_empty(),
        None => false,
    }
}

pub fn kind(a: &Result<Option<u8>, String>) -> u8 {
    match a {
        Ok(Some(0)) => 0,
        Ok(Some(1 | 2)) => 12,
        Ok(Some(b)) => *b,
        Ok(None) => 100,
        Err(b) => if b.is_empty() { 101 } else { 102 },
    }
}

pub fn either(a: Result<u8, u8>) -> u8 {
    match a {
        Ok(b) | Err(b) => b,
    }
}

pub fn equal(a: Option<Option<u8>>, b: Option<Option<u8>>) -> bool {
    a == b
}

pub fn is_some_of_none(a: &Option<Option<u8>>) -> bool {
    *a == Some(None)
}

pub fn literals(a: u8) -> bool {
    Some(a) == Some(1) && Some(a) != None && Ok(a) != Err(a)
}

pub fn same_node(a: &Node, b: &Node) -> bool {
    a == b
}

pub fn chain(a: &'static Node) -> Node {
    Node {
        value: 3,
        next: Some(a),
    }
}

pub fn last(a: &Node) -> u8 {
    match a.next {
        None => a.value,
        Some(b) => last(b),
    }
}

pub fn new_person(name: String, a: u8) -> Person {
    Person {
        middle: if a == 0 { Some(name.to_string()) } else { None },
        name,
        age: match a {
            0 => Err(None),
            1 => Err(Some("")),
            _ => Ok(a),
        },
    }
}

pub fn same_person(a: &Person, b: &Person) -> bool {
    a == b
}

pub fn new_entry(a: u8) -> Entry {
    match a {
        0 => Entry::Missing,
        1 => Entry::Found(None),
        2 => Entry::Found(Some(None)),
        3 => Entry::Found(Some(Some(0))),
        4 => Entry::Failed { reason: Ok(0) },
        _ => Entry::Failed {
            reason: Err("".to_string()),
        },
    }
}

pub fn weight(a: &Entry) -> u8 {
    match a {
        Entry::Found(Some(Some(b))) | Entry::Failed { reason: Ok(b) } => *b,
        Entry::Found(Some(None)) => 50,
        Entry::Found(_) | Entry::Missing => 60,
        Entry::Failed { reason: Err(b) } => if b.is_empty() { 70 } else { 80 },
    }
}

pub fn same_entry(a: &Entry, b: &Entry) -> bool {
    a == b
}

pub fn borrowed(a: &'static String) -> Option<Option<&'static str>> {
    let b: Option<&'static str> = Some(a);
    if b == Some(a) { Some(Some(a)) } else { None }
}

pub fn later(a: u8) -> bool {
    let b = None;
    let c = Some(1);
    let d = if a == 0 { b } else { c };
    d == Some(a)
}

pub fn later_error(a: u8) -> Result<u8, bool> {
    let b = Ok(1);
    let c = Err(true);
    match a {
        0 => b,
        1 => c,
        _ => Ok(a),
    }
}

pub fn unknown(a: u8) -> bool {
    match None {
        Some(b) => Some(b) == Some(a),
        None => a == 0,
    }
}

pub fn deepest(a: Result<Result<u8, Option<bool>>, Result<bool, u8>>) -> u8 {
    match &a {
        Ok(Ok(b)) | Err(Err(b)) => *b,
        Ok(Err(Some(true))) => 200,
        Ok(Err(Some(false))) => 201,
        Ok(Err(None)) => 202,
        Err(Ok(b)) => if *b { 203 } else { 204 },
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Color {
    Red,
    Blue,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Point,
    Square(u8),
    Named { name: String },
}

pub fn new_color(a: u8) -> Option<Color> {
    match a {
        0 => Some(Color::Red),
        1 => Some(Color::Blue),
        _ => None,
    }
}

pub fn new_shape(a: u8) -> Result<Shape, Color> {
    match a {
        0 => Ok(Shape::Point),
        1 => Ok(Shape::Square(a)),
        2 => Ok(Shape::Named {
            name: "two".to_string(),
        }),
        _ => Err(Color::Blue),
    }
}

pub fn number_of_color(a: Option<Color>) -> u8 {
    match a {
        Some(Color::Red) => 1,
        Some(Color::Blue) => 2,
        None => 3,
    }
}

pub fn size(a: &Result<Shape, Color>) -> u8 {
    match a {
        Ok(Shape::Square(b)) => *b,
        Ok(Shape::Named { name }) => match name.len() {
            3 => 4,
            _ => 5,
        },
        Ok(Shape::Point) => 0,
        Err(Color::Red | Color::Blue) => 9,
    }
}

pub fn is_square(a: &Result<Shape, Color>, b: u8) -> bool {
    a == &Ok(Shape::Square(b)) || a != &Err(Color::Blue) && a == a
}

pub fn small(a: isize) -> bool {
    Some(a) == Some(1) || Some(-1) == Some(a)
}
