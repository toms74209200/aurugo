use shapes::{Inner, Outer};

pub struct Marker;

pub struct Empty {}

pub struct Word(pub String);

pub struct Span(pub u8, pub u8, pub u8);

pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Person {
    pub name: String,
    pub scores: Vec<u8>,
    pub home: Option<Point>,
    pub mood: Mood,
    pub shape: Shape,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Fine,
    Bad,
}

pub enum Shape {
    Dot,
    At(Point),
    Line { from: Point, to: Point },
    Named(Word, Marker),
}

pub struct Pair<A, B> {
    pub first: A,
    pub second: B,
}

pub struct Tree {
    pub left: Option<&'static Tree>,
    pub value: u8,
    pub mood: Mood,
}

mod shapes {
    pub struct Inner(pub u8);

    pub struct Outer {
        pub inner: Inner,
        pub is_open: bool,
    }

    impl Outer {
        pub fn weight(&self) -> u8 {
            match self {
                Self { is_open: false, .. } => 0,
                Self { inner: Inner(n), .. } if *n > 9 => 9,
                Outer { inner, is_open: _ } => inner.0,
            }
        }
    }
}

impl Span {
    fn first(self) -> u8 {
        match self {
            Self(first, ..) => first,
        }
    }
}

fn quadrant(p: Point) -> i32 {
    match p {
        Point { x: 0, y: 0 } => 0,
        Point { x: 0, .. } | Point { y: 0, .. } => -1,
        Point { x: 1.., y } if y > 0 => y,
        Point { x, y: 1.. } => x,
        Point { x, y } => x * y,
    }
}

fn sum(p: Point) -> i32 {
    match p {
        Point { x, y } => x + y,
    }
}

fn next() -> Point {
    println!("made");
    Point { x: 3, y: 4 }
}

fn made() -> i32 {
    match next() {
        Point { y, x: first } => first * 10 + y,
    }
}

fn unread() -> i32 {
    match next() {
        Point { x: _, .. } => 1,
    }
}

fn text(word: &Word) -> &str {
    match word {
        Word(text) => text,
    }
}

fn units(marker: Marker, empty: Empty) -> u8 {
    let first = match marker {
        Marker => 1,
    };
    first
        + match empty {
            Empty {} => 2,
        }
}

fn places(span: &Span) -> u8 {
    match span {
        Span(1, .., 3) => 1,
        Span(.., 9) => 2,
        Span { 0: 5, 2: last, .. } => *last,
        Span(a, b, c) => a + b + c,
    }
}

fn told(person: Person) -> String {
    match person {
        Person { mood: Mood::Bad, name, .. } => name + " is not fine",
        Person { home: Some(Point { x: 0, y }), .. } if y > 5 => "far".to_string(),
        Person { home: Some(Point { x: 1, .. }), name, scores, .. } if scores.len() == 2 => name,
        Person { home: None, scores, name, .. } => {
            if scores.len() > 1 { name } else { "none".to_string() }
        }
        Person { shape: Shape::Dot, .. } => "dot".to_string(),
        Person { shape: Shape::At(Point { x, y: 0 }), .. } if x < 0 => "left".to_string(),
        Person { shape: Shape::Line { from: Point { x, .. }, to: Point { x: end, .. } }, .. } => {
            if x == end { "up".to_string() } else { "along".to_string() }
        }
        Person { shape: Shape::Named(Word(word), Marker), .. } => word,
        Person { name, .. } => name,
    }
}

fn either(p: Pair<Option<u8>, Option<u8>>) -> u8 {
    match p {
        Pair { first: Some(n), second: None } | Pair { first: None, second: Some(n) } => n,
        Pair { first: Some(a), second: Some(b) } if a == b => a + b,
        Pair { first: Some(1 | 2), .. } => 50,
        Pair { .. } => 0,
    }
}

fn swapped(p: Pair<bool, Mood>) -> u8 {
    match p {
        Pair { first: true, second: Mood::Fine } => 1,
        Pair { first: false, second: Mood::Fine } => 2,
        Pair { second: Mood::Bad, .. } => 3,
    }
}

fn depth(tree: &Tree) -> u8 {
    match tree {
        Tree { left: None, value, .. } => *value,
        Tree { left: Some(Tree { left: None, value: 1, .. }), .. } => 100,
        Tree { left: Some(Tree { left: Some(inner), mood: Mood::Fine, .. }), value, .. } => {
            depth(inner) + value
        }
        Tree { left: Some(left), .. } => depth(left),
    }
}

fn corner(shape: &Shape) -> i32 {
    match shape {
        Shape::At(Point { x, y }) => x - y,
        Shape::Line { to: Point { x, .. }, .. } => *x,
        Shape::Named(Word(_), _) | Shape::Dot => 0,
    }
}

fn at(x: i32, y: i32) -> Point {
    Point { x, y }
}

pub fn points() {
    for p in vec![at(0, 0), at(0, 1), at(2, 0), at(2, 3), at(-2, 3), at(-2, -3)] {
        println!("{}", quadrant(p));
    }
    println!("{} {} {}", sum(at(1, 2)), made(), unread());
    println!("{} {}", text(&Word("a".to_string())), units(Marker, Empty {}));
    for span in vec![Span(1, 2, 3), Span(4, 4, 9), Span(5, 0, 7), Span(1, 2, 4)] {
        println!("{}", places(&span));
        println!("{}", span.first());
    }
}

fn made_of(home: Option<Point>, mood: Mood, scores: Vec<u8>, shape: Shape) -> Person {
    Person { name: "name".to_string(), scores, home, mood, shape }
}

pub fn persons() {
    let persons = vec![
        made_of(None, Mood::Bad, vec![], Shape::Dot),
        made_of(Some(at(0, 6)), Mood::Fine, vec![], Shape::Dot),
        made_of(Some(at(1, 6)), Mood::Fine, vec![1, 2], Shape::Dot),
        made_of(None, Mood::Fine, vec![1, 2], Shape::Dot),
        made_of(None, Mood::Fine, vec![1], Shape::Dot),
        made_of(Some(at(0, 1)), Mood::Fine, vec![1], Shape::Dot),
        made_of(Some(at(0, 1)), Mood::Fine, vec![], Shape::At(at(-1, 0))),
        made_of(Some(at(0, 1)), Mood::Fine, vec![], Shape::At(at(1, 0))),
        made_of(
            Some(at(0, 1)),
            Mood::Fine,
            vec![],
            Shape::Line { from: at(1, 2), to: at(1, 5) },
        ),
        made_of(
            Some(at(0, 1)),
            Mood::Fine,
            vec![],
            Shape::Line { from: at(1, 2), to: at(2, 5) },
        ),
        made_of(
            Some(at(0, 1)),
            Mood::Fine,
            vec![],
            Shape::Named(Word("word".to_string()), Marker),
        ),
    ];
    for person in persons {
        println!("{}", corner(&person.shape));
        println!("{}", told(person));
    }
}

pub fn pairs() {
    for first in vec![None, Some(1), Some(3)] {
        for second in vec![None, Some(3), Some(4)] {
            println!("{}", either(Pair { first, second }));
        }
    }
    for first in vec![true, false] {
        for second in vec![Mood::Fine, Mood::Bad] {
            println!("{}", swapped(Pair { first, second }));
        }
    }
    let inner = Inner(12);
    println!("{}", Outer { inner, is_open: true }.weight());
    println!("{}", Outer { inner: Inner(4), is_open: true }.weight());
    println!("{}", Outer { inner: Inner(4), is_open: false }.weight());
}

pub fn trees() {
    let leaf = &Tree { left: None, value: 1, mood: Mood::Fine };
    let other = &Tree { left: None, value: 2, mood: Mood::Fine };
    println!("{} {}", depth(leaf), depth(other));
    println!("{}", depth(&Tree { left: Some(leaf), value: 1, mood: Mood::Fine }));
    println!("{}", depth(&Tree { left: Some(other), value: 1, mood: Mood::Fine }));
}
