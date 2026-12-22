#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Red,
    DarkGreen,
    Blue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shape {
    Dot,
    Square(u8),
    Line { from: Point, to: Point, r#type: Color },
    Label(String, &'static str),
    Empty {},
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i8,
    pub y: i8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawing {
    pub color: Color,
    pub shape: Shape,
}

#[derive(Debug, PartialEq)]
pub enum List {
    End,
    Pair(u8, &'static List),
    Inside(Holder),
}

#[derive(Debug, PartialEq)]
pub struct Holder {
    pub list: &'static List,
}

#[derive(PartialEq)]
pub enum Never {}

#[derive(PartialEq)]
pub enum Units {
    Plain,
    Braces {},
    Parentheses(),
}

pub fn dark(a: bool) -> Color {
    if a { Color::DarkGreen } else { Color::Blue }
}

pub fn is_red(a: Color) -> bool {
    a == Color::Red
}

pub fn square(a: u8) -> Shape {
    Shape::Square(a * 2)
}

pub fn line(x: i8, y: i8) -> Shape {
    let r#type = dark(x == y);
    Shape::Line { to: Point { x, y: checked(y) }, r#type, from: Point { x: checked(x), y } }
}

fn checked(a: i8) -> i8 {
    100 + a
}

pub fn label(a: String) -> Shape {
    Shape::Label(a, "end")
}

pub fn order(a: i8, b: i8) -> Shape {
    let first = Shape::Line {
        r#type: Color::Red,
        to: moved(a),
        from: { let c = checked(b); Point { x: c, y: c } },
    };
    first
}

fn moved(a: i8) -> Point {
    Point { x: a - 100, y: a }
}

pub fn drawing_of(shape: Shape) -> Drawing {
    let empty = Shape::Empty {};
    Drawing { shape, color: Color::Blue }
}

pub fn same(a: &Shape, b: &Shape) -> bool {
    a == b
}

pub fn same_drawing(a: Drawing, b: &Drawing) -> bool {
    &a == b && a.shape == b.shape && !(a.color != b.color)
}

pub fn literals(a: Shape) -> u8 {
    if a == (Shape::Empty {}) {
        0
    } else if Shape::Dot == a {
        1
    } else if a == Shape::Square(7) {
        2
    } else if &a == &Shape::Label("a".to_string(), "b") {
        3
    } else {
        4
    }
}

pub fn between_literals() -> u8 {
    let dots = if Shape::Dot == Shape::Dot { 1 } else { 0 };
    let other = if Shape::Dot == Shape::Square(1) { 10 } else { 20 };
    let borrowed = if &Shape::Square(1) != &Shape::Square(2) { 100 } else { 0 };
    let colors = if Color::Red == Color::Blue { 5 } else { 6 };
    dots + other + borrowed + colors
}

pub fn of_units(a: Units) -> bool {
    a == Units::Plain && Units::Braces {} == Units::Braces {} && Units::Parentheses() != Units::Plain
}

pub fn lists(a: &'static List) -> List {
    if a == &List::End { List::Pair(1, a) } else { List::Inside(Holder { list: a }) }
}

pub fn of_never(a: Never, b: Never) -> bool {
    a == b
}
