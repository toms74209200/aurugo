use std::collections::HashMap;

use kinds::Plain;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Start;

#[derive(Clone, PartialEq)]
pub struct End {}

#[derive(Clone, PartialEq)]
pub struct Stop();

#[derive(Clone, PartialEq)]
pub struct Steps {
    pub start: Start,
    pub end: End,
    pub stop: Stop,
}

pub trait Named {
    fn name(&self) -> String;

    fn length(&self) -> usize {
        self.name().len()
    }
}

pub trait Counting {
    fn count(&mut self) -> u8;
}

mod kinds {
    pub struct Plain;

    impl Plain {
        pub fn new() -> Self {
            Self
        }
    }
}

impl Start {
    pub fn new() -> Self {
        Start
    }

    pub fn next(self) -> End {
        End {}
    }

    pub fn is_first(&self) -> bool {
        true
    }
}

impl End {
    pub fn new() -> Self {
        Self {}
    }
}

impl Stop {
    pub fn new() -> Self {
        Self()
    }
}

impl Named for Start {
    fn name(&self) -> String {
        "start".to_string()
    }
}

impl Named for End {
    fn name(&self) -> String {
        "end".to_string()
    }

    fn length(&self) -> usize {
        1
    }
}

impl Named for Plain {
    fn name(&self) -> String {
        "plain".to_string()
    }
}

impl Counting for Stop {
    fn count(&mut self) -> u8 {
        2
    }
}

impl From<Start> for End {
    fn from(_start: Start) -> Self {
        End {}
    }
}

fn length_of<T: Named>(named: &T) -> usize {
    named.length()
}

fn copied<T: Clone>(value: &T) -> T {
    value.clone()
}

fn both(start: Start, _end: End) -> Start {
    start
}

fn checked(is_fine: bool) -> Result<u8, Stop> {
    if is_fine { Ok(1) } else { Err(Stop()) }
}

pub fn literals() {
    let start = Start;
    println!("{}", start.is_first());
    println!("{}", Start.is_first());
    println!("{}", Start {}.name());
    println!("{}", both(Start, End {}).name());
    println!("{}", Start::new().next().name());
    println!("{} {}", End::new().length(), Start.length());
}

pub fn comparisons() {
    let start = Start;
    println!("{} {}", start == Start, Start != start);
    println!("{}", End {} == End::new());
    println!("{}", Stop() == Stop::new());
    let steps = Steps { start, end: End {}, stop: Stop() };
    let other = steps.clone();
    println!("{}", steps == other);
    println!("{}", copied(&start) == copied(&Start));
    if start == Start {
        println!("same");
    }
}

pub fn keys() {
    let mut found = HashMap::new();
    found.insert(Start, 1);
    found.insert(Start, 2);
    println!("{} {}", found.len(), found[&Start]);
}

pub fn objects() {
    let named: Vec<Box<dyn Named>> = vec![Box::new(Start), Box::new(End {}), Box::new(Plain)];
    for one in &named {
        println!("{} {}", one.name(), one.length());
    }
    let one: &dyn Named = &Start;
    println!("{}", one.name());
    let mut counting: Box<dyn Counting> = Box::new(Stop());
    println!("{}", counting.count());
    println!("{} {}", length_of(&Start), length_of(&Plain::new()));
}

pub fn conversions() {
    let end: End = Start.into();
    println!("{}", end.name());
    for is_fine in vec![true, false] {
        match checked(is_fine) {
            Ok(value) => println!("{value}"),
            Err(stop) => println!("{}", stop == Stop()),
        }
    }
    let starts = vec![Start; 3];
    println!("{} {}", starts.len(), Some(Start) == None);
}
