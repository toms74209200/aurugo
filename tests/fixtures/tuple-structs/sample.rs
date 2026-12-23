use std::collections::HashMap;

use words::Phrase;
use words::Term as Token;

#[derive(Debug, Clone, PartialEq)]
pub struct Word(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point(pub i8, pub(crate) i8);

#[derive(Clone, PartialEq)]
pub struct Line(Point, Point,);

#[derive(Clone, PartialEq)]
pub struct List(Vec<u8>, Word);

pub struct Nothing();

#[derive(Clone, PartialEq)]
pub struct Pair<A, B>(A, B);

pub struct Sorted<T>(Vec<T>)
where
    T: PartialOrd;

pub struct Text<'a>(&'a str);

pub struct Chain<'a>(u8, Option<&'a Chain<'a>>);

pub enum Shape {
    Dot(i8),
    Line(Line),
}

mod words {
    pub struct Term(pub String, u8);

    impl Term {
        pub fn new(text: &str) -> Self {
            Self(text.to_string(), 1)
        }

        pub fn count(&self) -> u8 {
            self.1
        }
    }

    pub struct Phrase(pub Term);
}

fn trace(value: i8) -> i8 {
    println!("trace {value}");
    value
}

fn show(what: &str, point: Point) {
    println!("{what} {} {}", point.0, point.1);
}

pub fn literals() {
    let word = Word("a".to_string());
    println!("word {}", word.0);
    show("in order", Point(trace(1), trace(2)));
    show("by position", Point { 1: trace(3), 0: trace(4) });
    let ends = Line(Point(5, 6), Point { 0: 7, 1: 8 });
    println!("{} {} {}", ends.0.0, ends.0.1, ends.1 .0);
    println!("{}", ends.1.1);
    let made = Shape::Dot { 0: trace(9) };
    match made {
        Shape::Dot(value) => println!("dot {value}"),
        Shape::Line(line) => show("line", line.0),
    }
    let nothing = Nothing();
    println!("nothing {}", size(&nothing));
}

fn size(_nothing: &Nothing) -> u8 {
    0
}

pub fn order() {
    let mut value = 1;
    let point = Point(value, {
        value = 2;
        value
    });
    show("changed between", point);
    let mut from = Point(1, 2);
    let point = Point { 1: from.0, 0: { from.0 = trace(5); from.0 } };
    show("changed by the first", point);
}

pub fn places() {
    let mut point = Point(1, 2);
    point.0 = 3;
    point.1 += 4;
    show("assigned", point);
    let mut line = Line(point, point);
    line.0.1 = 5;
    line.1.0 -= 1;
    show("first", line.0);
    show("second", line.1);
    show("still", point);
    let mut list = List(vec![1, 2], Word("b".to_string()));
    list.0.push(3);
    list.0[0] = 9;
    list.1.0 += "c";
    println!("list {} {} {}", list.0.len(), list.0[0], list.1.0);
    for item in &list.0 {
        println!("item {item}");
    }
    let mut lists = vec![list.clone(), list];
    lists[0].0.push(4);
    lists[1].1 = Word("d".to_string());
    println!("lists {} {}", lists[0].0.len(), lists[1].0.len());
    println!("lists {} {}", lists[0].1.0, lists[1].1.0);
}

impl Word {
    pub fn new(text: &str) -> Self {
        Self(text.to_string())
    }

    pub fn get(&self) -> &str {
        &self.0
    }

    pub fn add(&mut self, more: &str) {
        self.0 += more;
    }

    pub fn into(self) -> String {
        self.0
    }

    pub fn field0(&self) -> usize {
        self.0.len()
    }
}

impl Point {
    pub fn x(self) -> i8 {
        self.0
    }

    pub fn turn(&mut self) {
        *self = Self { 0: self.1, 1: self.0 };
    }
}

pub fn methods() {
    let mut word = Word::new("a");
    word.add("b");
    println!("{} {} {}", word.get(), word.field0(), word.0.is_empty());
    println!("{}", word.into());
    let mut point = Point(1, 2);
    point.turn();
    show("turned", point);
    println!("{}", point.x());
}

pub fn copies() {
    let list = List(vec![1], Word("a".to_string()));
    let mut other = list.clone();
    println!("{}", list == other);
    other.0.push(2);
    println!("{} {}", list == other, list.0.len());
    println!("{}", list != other);
    println!("{}", Point(1, 2) == Point(1, 2));
    let mut found = HashMap::new();
    found.insert(Point(1, 2), "a");
    println!("{}", found.contains_key(&Point(1, 2)));
    println!("{}", found.contains_key(&Point(2, 1)));
}

impl<A: Clone, B: Clone> Pair<A, B> {
    fn first(&self) -> A {
        self.0.clone()
    }

    fn turned(self) -> Pair<B, A> {
        Pair(self.1, self.0)
    }
}

fn twice<T: Clone>(value: &T) -> Pair<T, T> {
    Pair(value.clone(), value.clone())
}

fn same<T: PartialEq>(pair: &Pair<T, T>) -> bool {
    pair.0 == pair.1
}

impl<T: PartialOrd> Sorted<T> {
    fn is_sorted(&self) -> bool {
        self.0.len() < 2 || self.0[0] <= self.0[1]
    }
}

pub fn generics() {
    let bytes = vec![1u8];
    let mut pair = twice(&bytes);
    println!("{}", same(&pair));
    pair.0.push(2);
    println!("{} {} {}", bytes.len(), pair.0.len(), pair.1.len());
    println!("{}", same(&pair));
    println!("{}", pair.first().len());
    let other = Pair::<u8, bool>(3, true).turned();
    println!("{} {}", other.0, other.1);
    println!("{}", Sorted(vec![2, 1]).is_sorted());
}

impl<'a> Text<'a> {
    fn inside(&self) -> &'a str {
        self.0
    }
}

pub fn lifetimes() {
    let text = "a".to_string();
    println!("{}", Text(&text).inside());
}

pub fn chains() {
    let last = Chain(1, None);
    let mut chain = Chain(2, Some(&last));
    chain.0 = 3;
    match chain.1 {
        Some(next) => println!("{} {}", chain.0, next.0),
        None => println!("{}", chain.0),
    }
    chain.1 = None;
    match chain.1 {
        Some(next) => println!("{}", next.0),
        None => println!("end {}", last.0),
    }
}

pub struct ParseError(String);

pub struct Failed(ParseError, u8);

impl From<ParseError> for Failed {
    fn from(error: ParseError) -> Self {
        Failed(error, 1)
    }
}

impl From<u8> for Word {
    fn from(value: u8) -> Self {
        Word(format!("{value}"))
    }
}

fn digit(text: &str) -> Result<u8, ParseError> {
    match text {
        "1" => Ok(1),
        _ => Err(ParseError(format!("not a digit: {text}"))),
    }
}

fn parsed(text: &str) -> Result<Word, Failed> {
    let value = digit(text)?;
    Ok(value.into())
}

pub fn errors() {
    for text in vec!["1", "a"] {
        match parsed(text) {
            Ok(word) => println!("{}", word.0),
            Err(error) => println!("{} {}", error.0.0, error.1),
        }
    }
    println!("{}", Word::from(7).0);
}

pub fn modules() {
    let token = Token::new("a");
    println!("{} {}", token.0, token.count());
    let phrase = Phrase(token);
    println!("{}", phrase.0.0);
    println!("{}", words::Phrase(words::Term::new("b")).0.0);
}
