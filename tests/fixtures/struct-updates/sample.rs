#[derive(Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i8,
    pub y: i8,
}

#[derive(Clone, PartialEq)]
pub struct Shape {
    pub name: String,
    pub sizes: Vec<u8>,
    pub origin: Point,
    pub turns: u8,
}

pub struct Word(String, u8, bool);

pub struct Held<T> {
    value: T,
    items: Vec<T>,
    count: u8,
}

#[derive(Clone, Copy)]
pub struct Chain<'a> {
    value: u8,
    next: Option<&'a Chain<'a>>,
}

mod kept {
    #[derive(Clone, Copy)]
    pub struct Settings {
        pub width: u8,
        pub height: u8,
    }
}

fn trace(value: i8) -> i8 {
    println!("trace {value}");
    value
}

fn show_point(what: &str, point: Point) {
    println!("{what} {} {}", point.x, point.y);
}

fn show(what: &str, shape: &Shape) {
    println!("{what} {} {} {}", shape.name, shape.sizes.len(), shape.turns);
    show_point(what, shape.origin);
}

impl Point {
    fn new() -> Self {
        println!("new");
        Self { x: 10, y: 20 }
    }

    fn right(self) -> Self {
        Self { x: self.x + 1, ..self }
    }

    fn above(&self) -> Self {
        Point { y: self.y + 1, ..*self }
    }

    fn turn(&mut self) -> i8 {
        *self = Point { x: self.y, ..*self };
        self.y = 5;
        self.x
    }

    fn started() -> Self {
        Self { x: 1, ..Self::new() }
    }
}

impl Shape {
    fn new(name: &str) -> Self {
        Shape {
            name: name.to_string(),
            sizes: vec![1, 2],
            origin: Point { x: 1, y: 2 },
            turns: 0,
        }
    }

    fn named(self, name: &str) -> Self {
        Shape { name: name.to_string(), ..self }
    }
}

pub fn places() {
    let point = Point { x: 1, y: 2 };
    show_point("one field", Point { x: 3, ..point });
    show_point("all fields", Point { ..point });
    show_point("no field", Point { x: 4, y: 5, ..point });
    let shape = Shape::new("a");
    show_point("inside", Point { x: 6, ..shape.origin });
    let borrowed = &shape;
    show_point("borrowed", Point { y: 7, ..borrowed.origin });
    show_point("behind", Point { y: 8, ..*&point });
    let points = vec![point, Point { x: 9, y: 9 }];
    show_point("element", Point { x: 0, ..points[1] });
}

pub fn values() {
    show_point("call", Point { x: trace(1), ..Point::new() });
    show_point("all of a call", Point { ..Point::new() });
    show_point("none of a call", Point { x: 1, y: trace(2), ..Point::new() });
    show_point("associated", Point::started());
    show_point("literal", Point { x: 1, ..Point { x: trace(2), y: trace(3) } });
    show_point("update", Point { x: 1, ..Point { y: 2, ..Point::new() } });
    let first = Point { x: 1, y: 1 };
    let second = Point { x: 2, y: 2 };
    let chosen = Point { x: 0, ..if first == second { first } else { second } };
    show_point("chosen", chosen);
    let block = Point { x: trace(1), ..{ trace(2); first } };
    show_point("block", block);
}

pub fn order() {
    let mut point = Point { x: 1, y: 2 };
    let other = Point { x: { point.y = 3; 4 }, ..point };
    show_point("changed by a field", other);
    let other = Point { x: point.y, ..{ point.y = 5; point } };
    show_point("changed by the base", other);
    let other = Point { x: point.turn(), ..point };
    show_point("changed by a method", other);
    let both = both(Point { x: 0, ..point }, { point.y = 9; point.y });
    println!("changed after {both}");
    let last = Point { x: trace(1), ..Point { x: trace(2), ..Point { x: 0, y: trace(3) } } };
    show_point("last", last);
}

fn both(point: Point, value: i8) -> i8 {
    point.y + value
}

pub fn moves() {
    let shape = Shape::new("a");
    let other = Shape { name: "b".to_string(), sizes: vec![], ..shape };
    show("copied", &other);
    show("still whole", &shape);
    let mut other = Shape { name: "c".to_string(), ..shape };
    other.sizes.push(3);
    show("moved", &other);
    println!("still usable {} {}", shape.name, shape.turns);
    let mut other = Shape { turns: 1, ..other.clone() };
    let last = Shape { turns: 2, ..other.clone() };
    other.sizes[0] = 9;
    other.origin.x = 8;
    println!("apart {} {}", other.sizes[0], last.sizes[0]);
    show("last", &last);
    show("named", &last.named("d"));
    let mut point = Point { x: 1, y: 2 };
    let copy = Point { ..point };
    point.x = 7;
    show_point("copy", copy);
    show_point("changed", point);
    point = Point { y: 0, ..point };
    show_point("assigned", point);
    show_point("methods", point.right().above());
}

fn repeated<T: Clone>(held: &Held<T>) -> Held<T> {
    Held { count: 2, ..copied(held) }
}

fn copied<T: Clone>(held: &Held<T>) -> Held<T> {
    Held { value: held.value.clone(), items: held.items.clone(), count: held.count }
}

fn started<T>(value: T) -> Held<T> {
    Held::<T> { count: 1, ..Held { value, items: Vec::new(), count: 0 } }
}

pub fn generics() {
    let mut held = started(vec![1u8]);
    held.items.push(vec![2, 3]);
    let mut other = repeated(&held);
    other.items[0].push(4);
    println!("{} {}", held.items[0].len(), other.items[0].len());
    println!("{} {}", held.count, other.count);
    let last = Held { value: vec![5, 6], ..other };
    println!("{} {}", last.value.len(), last.items.len());
    println!("{}", other.value.len());
}

pub fn unnamed() {
    let word = Word("a".to_string(), 1, true);
    let other = Word { 1: 2, ..word };
    println!("{} {} {}", other.0, other.1, other.2);
    println!("{} {}", word.1, word.2);
}

fn after(chain: &Chain) -> u8 {
    match chain.next {
        Some(next) => next.value,
        None => 0,
    }
}

pub fn chains() {
    let last = Chain { value: 1, next: None };
    let first = Chain { value: 2, next: Some(&last) };
    let mut other = Chain { value: 3, ..first };
    println!("{}", after(&other));
    other.next = None;
    println!("{} {}", after(&first), after(&other));
    println!("{}", other.value);
}

pub fn modules() {
    let settings = kept::Settings { width: 1, height: 2 };
    let other = kept::Settings { width: 3, ..settings };
    println!("{} {}", other.width, other.height);
}
