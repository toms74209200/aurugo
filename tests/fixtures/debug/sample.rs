use std::collections::HashMap;
use std::fmt::Debug;

#[derive(Debug, Clone)]
pub struct Point {
    pub x: i32,
    pub r#type: f64,
}

#[derive(Debug, Clone)]
pub struct Unit;

#[derive(Debug, Clone)]
pub struct Named {}

#[derive(Debug, Clone)]
pub struct Unnamed();

#[derive(Debug, Clone)]
pub struct Pair<A, B>(pub A, pub B);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Level {
    Low,
    high_level,
}

#[derive(Debug, Clone, Copy)]
pub enum Code {
    Missing = 404,
    Found = 200,
}

#[derive(Debug, Clone)]
pub enum Shape<T> {
    Dot,
    Empty(),
    Circle(T, Option<Box<Shape<T>>>),
    Rect {
        width: u8,
        corners: Vec<Pair<T, char>>,
    },
}

#[derive(Debug, Clone)]
pub struct List {
    value: i8,
    next: Option<Box<List>>,
}

#[derive(Debug)]
pub struct Borrowed<'a> {
    name: &'a str,
    points: &'a [Point],
    level: &'a Level,
}

pub fn every<T: Debug>(value: T) {
    println!("{value:?}");
    println!("{value:#?}");
    println!(
        "{value:5?}|{value:<5?}|{value:^5?}|{value:>5?}|{value:*<5?}|{value:値^6?}|{value:\n>5?}|"
    );
    println!("{value:05?}|{value:*^05?}|{value:+?}|{value:+06?}|{value:+08.2?}|");
    println!("{value:.0?}|{value:.1?}|{value:7.3?}|{value:*>7.1?}|");
    println!("{value:#5?}|{value:+#08.1?}|{value:\n^#4?}|");
}

fn inside<T: Debug + Clone>(value: T) {
    every(Some(value.clone()));
    every(Err::<u8, _>(value.clone()));
    every(vec![value.clone(), value.clone()]);
    every(Pair(value.clone(), (value.clone(),)));
    every(Shape::Rect {
        width: 7,
        corners: vec![Pair(value.clone(), '\'')],
    });
    every(Shape::Circle(
        value.clone(),
        Some(Box::new(Shape::Circle(value, None))),
    ));
}

pub fn leaves() {
    every(-5i32);
    every(200u8);
    every(true);
    every('"');
    every("a \"quoted\" 'text'\n");
    every(String::from("\t\\\0\r\u{7f}\u{200b}e\u{301} 値 😀"));
    every(());
    inside(7u16);
    inside(1.5f32);
    inside('\n');
    inside(());
    inside(false);
    inside("a\nb");
}

pub fn double(value: f64) {
    every(value);
}

pub fn single(value: f32) {
    every(value);
}

pub fn text(value: &str) -> String {
    format!("{value:?}")
}

pub fn character(value: char) -> String {
    format!("{value:?}")
}

pub fn types() {
    let point = Point { x: -1, r#type: 2.0 };
    every(point.clone());
    every(&point);
    every(Unit);
    every(Named {});
    every(Unnamed());
    every(Level::Low);
    every(Level::high_level);
    every(Code::Missing);
    every(Pair(Code::Found, Level::Low));
    every(Shape::<u8>::Dot);
    every(Shape::<u8>::Empty());
    every(None::<Level>);
    every(Ok::<u8, Unit>(1));
    every(Vec::<Vec<u8>>::new());
    every(vec![vec![], vec![1u8], vec![2, 3]]);
    every((1u8, 'b', "c", (), Named {}));
    every(Box::new(Box::new(3i64)));
    every(List {
        value: 1,
        next: Some(Box::new(List {
            value: -2,
            next: None,
        })),
    });
    let points = vec![point.clone(), point];
    let level = Level::Low;
    every(Borrowed {
        name: "n",
        points: &points,
        level: &level,
    });
    every(Borrowed {
        name: "",
        points: &Vec::new(),
        level: &level,
    });
}

pub fn maps() {
    let mut numbers = HashMap::new();
    every(&numbers);
    numbers.insert(5u8, vec![Some(1.5f64)]);
    every(&numbers);
    let mut nested = HashMap::new();
    nested.insert(Level::Low, numbers);
    every(nested);
    let mut names = HashMap::new();
    names.insert(("a\n".to_string(), true), Point { x: 3, r#type: -0.0 });
    every(names);
}

pub fn referred(first: &mut Point, width: usize, value: u8) {
    first.x += 1;
    println!(
        "{first:?} {0:?} {value:1$?} {:>w$?} {2:0width$?}",
        first.x,
        width,
        'c',
        w = width
    );
    let list = vec![first.x, 3];
    eprintln!("{list:?} {:?}", list.len() == 2);
    let text = format!("{:?}{}", Some(&*first), "%d");
    println!("{text} {text:?}");
    if format!("{:?}", first) == "Point" {
        println!("never");
    }
    let shown = |level: Level| format!("{level:?}");
    println!("{}", shown(Level::Low) + &shown(Level::high_level));
}

#[derive(Debug)]
pub struct Café {
    pub é: u8,
    pub debug: bool,
    pub 大きさ: Option<char>,
}

impl Café {
    pub fn debug(&self) -> String {
        format!("{self:?}")
    }
}

#[derive(Debug)]
pub enum r#Kind {
    r#Match(u8),
    r#Loop { r#fn: u8 },
}

pub fn names(mut kind: Kind) {
    let café = Café {
        é: 1,
        debug: false,
        大きさ: Some('e'),
    };
    println!("{} {:?}", café.debug(), café.大きさ);
    match &mut kind {
        Kind::Match(number) => {
            *number += 1;
            println!("{number:?} {number:+?}");
        }
        other => println!("{other:?}"),
    }
    match &kind {
        Kind::Match(number) => println!("{:?} {:+?}", Some(number), (number,)),
        Kind::Loop { r#fn } => println!("{:#?}", (r#fn, &kind)),
    }
}

pub fn in_order(trace: &mut Vec<u8>) {
    println!("{1:?} {0:?} {1:?}", next(trace), next(trace));
}

fn next(trace: &mut Vec<u8>) -> Pair<usize, Vec<u8>> {
    trace.push(1);
    Pair(trace.len(), trace.clone())
}

pub fn too_wide(width: usize) {
    println!("{:width$?}", "ignored");
}

pub fn panics(which: u8) {
    let done: Result<Point, Shape<f32>> = match which {
        0 => Ok(Point { x: 1, r#type: 1e20 }),
        _ => Err(Shape::Circle(0.1, None)),
    };
    match which {
        0 => println!("{:?}", done.unwrap_err()),
        1 => println!("{:?}", done.unwrap()),
        2 => println!("{:?}", done.expect("wanted a point")),
        3 => println!("{:?}", Ok::<char, ()>('\'').expect_err("wanted an error")),
        4 => println!("{:?}", Err::<char, f64>(1e-7).unwrap_err()),
        5 => println!("{:?}", Err::<char, f64>(0.5).expect_err("no")),
        6 => println!("{}", generic::<u8, _>(Err(Level::high_level))),
        7 => println!("{}", generic::<u8, _>(Err(1.0f32))),
        8 => panic!("{done:?}"),
        _ => println!("done"),
    }
}

pub fn behind(which: u8, wanted: &Result<char, Level>, mut other: Result<char, Level>) {
    match which {
        0 => println!("{:?}", wanted.unwrap()),
        1 => println!("{:?}", wanted.expect("no char")),
        2 => println!("{:?}", wanted.unwrap_err()),
        3 => println!("{:?}", wanted.expect_err("no level")),
        4 => println!("{:?}", changed(&mut other).unwrap()),
        5 => println!("{:?}", changed(&mut other).expect("no char")),
        6 => println!("{:?}", changed(&mut other).unwrap_err()),
        7 => println!("{:?}", changed(&mut other).expect_err("no level")),
        8 => println!("{:?}", Box::new(other).unwrap()),
        9 => println!("{:?}", Box::new(other).expect("no char")),
        10 => println!("{:?}", Box::new(other).unwrap_err()),
        11 => println!("{:?}", Box::new(other).expect_err("no level")),
        _ => in_list(which, vec![*wanted, other]),
    }
}

fn changed(value: &mut Result<char, Level>) -> &mut Result<char, Level> {
    value
}

fn in_list(which: u8, list: Vec<Result<char, Level>>) {
    let is_known = |c: char| c == 'a';
    let is_low = |level: Level| level == Level::Low;
    let found: Vec<char> = match which {
        12 => list.iter().map(|value| value.unwrap()).collect(),
        13 => list
            .iter()
            .filter(|value| is_known(value.unwrap()))
            .map(|_| 'b')
            .collect(),
        14 => list
            .iter()
            .filter(|value| is_known(value.expect("no char")))
            .map(|_| 'c')
            .collect(),
        15 => list
            .iter()
            .filter(|value| is_low(value.unwrap_err()))
            .map(|_| 'd')
            .collect(),
        _ => list
            .iter()
            .filter(|value| is_low(value.expect_err("no level")))
            .map(|_| 'e')
            .collect(),
    };
    println!("{found:?}");
    for value in &list {
        println!("{:?}", value.expect("in a loop"));
    }
}

fn generic<T, E: Debug>(result: Result<T, E>) -> T {
    result.unwrap()
}
