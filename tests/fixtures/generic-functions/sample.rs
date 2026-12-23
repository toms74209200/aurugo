use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;
use std::ops::Add;
use std::ops::AddAssign;
use std::ops::Div;
use std::ops::DivAssign;
use std::ops::Mul;
use std::ops::MulAssign;
use std::ops::Rem;
use std::ops::RemAssign;
use std::ops::Sub;
use std::ops::SubAssign;

#[derive(Clone, PartialEq)]
pub struct Member {
    pub name: String,
    pub scores: Vec<u8>,
}

#[derive(Clone, PartialEq)]
pub enum Token {
    Word(String),
    Numbers(Vec<i32>),
    End,
}

pub trait Area {
    fn area(&self) -> u32;

    fn doubled(&self) -> u32 {
        self.area() * 2
    }
}

pub trait Named {
    fn name(&self) -> String;
}

pub struct Square {
    pub side: u32,
}

impl Area for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
}

impl Named for Square {
    fn name(&self) -> String {
        "square".to_string()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Flat {
    Line,
    Point,
}

impl Area for Flat {
    fn area(&self) -> u32 {
        0
    }
}

impl Named for Flat {
    fn name(&self) -> String {
        match self {
            Flat::Line => "line".to_string(),
            Flat::Point => "point".to_string(),
        }
    }
}

pub fn largest<T: PartialOrd + Copy>(values: &[T], least: T) -> T {
    let mut largest = least;
    for value in values {
        if *value > largest {
            largest = *value;
        }
    }
    largest
}

pub fn largest_of_each(small: &[u8], large: &[i64]) -> i64 {
    let a = largest(small, 3);
    let b = largest(large, -9);
    if a == 3 && largest(&vec![1u8, 2], 0) == 2 { b } else { b - 1 }
}

pub fn later<'a>(a: &'a str, b: &'a str) -> &'a str {
    largest(&vec![a, b], "m")
}

pub fn either<T>(first: bool, a: T, b: T) -> T {
    if first { a } else { b }
}

pub fn either_token(first: bool) -> Token {
    either(first, Token::Word("a".to_string()), Token::End)
}

pub fn either_number(first: bool) -> u16 {
    either(first, 1, 65535)
}

pub fn either_vector(first: bool) -> Vec<u8> {
    either(first, vec![1], Vec::new())
}

pub fn total<T>(values: &[T], zero: T) -> T
where
    T: Add<Output = T> + Copy,
{
    let mut total = zero;
    for value in values {
        total = total + *value;
    }
    total
}

pub fn total_of_bytes(values: &[u8]) -> u8 {
    total(values, 0)
}

pub fn total_of_words(values: &[i64]) -> i64 {
    total(values, 1)
}

pub fn without<T: SubAssign + Copy + PartialEq>(mut value: T, by: T, none: T) -> T {
    value -= by;
    if value == none { by } else { value }
}

pub fn without_bytes(value: u8, by: u8) -> u8 {
    without(value, by, 0)
}

pub fn position<T: PartialEq>(values: &[T], wanted: &T) -> Option<usize> {
    let mut index = 0;
    for value in values {
        if value == wanted {
            return Some(index);
        }
        index += 1;
    }
    None
}

pub fn has<T: PartialEq>(values: &[T], wanted: &T) -> bool {
    position(values, wanted) != None
}

pub fn has_each(numbers: &[Vec<u8>], members: &[Member], tokens: &[Token], words: &[String]) -> u8 {
    let mut found = 0;
    if has(numbers, &vec![1, 2]) {
        found += 1;
    }
    if has(members, &Member { name: "a".to_string(), scores: vec![3] }) {
        found += 2;
    }
    if has(tokens, &Token::Numbers(vec![4])) {
        found += 4;
    }
    if has(words, &"b".to_string()) {
        found += 8;
    }
    found
}

pub fn twice<T: Clone>(value: &T) -> Vec<T> {
    vec![value.clone(), value.clone()]
}

pub fn kept<T: Clone + Debug>(value: Option<T>, other: T) -> Vec<T> {
    let mut values = vec![other; 2];
    match value.clone() {
        Some(value) => values.push(value),
        None => {}
    }
    values
}

pub fn copies_are_apart(members: &Vec<Member>) -> usize {
    let mut copies = twice(members);
    copies[0][0].scores.push(9);
    let mut inside = twice(&copies[0][0].scores);
    inside[1].push(8);
    copies[0][0].scores.len() * 100 + copies[1][0].scores.len() * 10 + inside[0].len() + members[0].scores.len()
}

pub fn counted<K: Hash + Eq + Clone, V>(values: &[K], mut found: HashMap<K, V>, value: V) -> HashMap<K, V> {
    match values.get(0) {
        Some(first) => {
            found.insert(first.clone(), value);
        }
        None => {}
    }
    found
}

pub fn size<K, V>(values: &HashMap<K, V>) -> usize {
    values.len()
}

pub fn sizes(words: &[String]) -> usize {
    let found = counted(words, HashMap::new(), vec![1u8]);
    size(&found) + size(&counted(&vec![1u8], HashMap::new(), true))
}

pub fn areas<T: Area + Named, U: Area>(first: &T, second: U) -> String {
    if first.area() + first.doubled() > second.area() {
        first.name()
    } else {
        "small".to_string()
    }
}

pub fn areas_of_each(side: u32) -> Vec<String> {
    let square = Square { side };
    vec![
        areas(&square, Flat::Line),
        areas(&Flat::Point, Square { side }),
        areas(&Flat::Line, Flat::Point),
    ]
}

pub fn boxed<T: Area + 'static>(value: T) -> Box<dyn Area> {
    Box::new(value)
}

pub fn nothing<T>() -> Option<T> {
    None
}

pub fn from_the_result(some: bool) -> Vec<u8> {
    let nothing: Option<Vec<u8>> = nothing();
    match nothing {
        Some(found) => found,
        None => if some { vec![1] } else { Vec::new() },
    }
}

impl Member {
    pub fn paired<T>(&self, value: T) -> HashMap<String, T> {
        let mut found = HashMap::new();
        found.insert(self.name.clone(), value);
        found
    }

    pub fn put<T: PartialEq>(&mut self, a: &T, b: &T) -> usize {
        if a == b {
            self.scores.push(1);
        }
        self.scores.len()
    }

    pub fn only<T: Clone>(value: &Vec<T>) -> Vec<T> {
        value.clone()
    }
}

impl Token {
    pub fn or<T>(self, value: T, other: T) -> T {
        match self {
            Token::End => other,
            _ => value,
        }
    }
}

pub fn methods(mut member: Member) -> usize {
    let found = member.paired(Token::End);
    let numbers = member.paired(3u8);
    let length = member.put(&member.scores.clone(), &vec![1]);
    let same = member.put(&1u8, &1);
    let empty: Vec<u8> = Member::only(&Vec::new());
    found.len() + numbers.len() + length * 10 + same * 100 + empty.len() + Token::End.or(1usize, 0)
}

pub fn added<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

pub fn added_in_place<T: AddAssign>(mut a: T, b: T) -> T {
    a += b;
    a
}

pub fn subtracted<T: Sub<Output = T>>(a: T, b: T) -> T {
    a - b
}

pub fn subtracted_in_place<T: SubAssign>(mut a: T, b: T) -> T {
    a -= b;
    a
}

pub fn multiplied<T: Mul<Output = T>>(a: T, b: T) -> T {
    a * b
}

pub fn multiplied_in_place<T: MulAssign>(mut a: T, b: T) -> T {
    a *= b;
    a
}

pub fn divided<T: Div<Output = T>>(a: T, b: T) -> T {
    a / b
}

pub fn divided_in_place<T: DivAssign>(mut a: T, b: T) -> T {
    a /= b;
    a
}

pub fn remaining<T: Rem<Output = T>>(a: T, b: T) -> T {
    a % b
}

pub fn remaining_in_place<T: RemAssign>(mut a: T, b: T) -> T {
    a %= b;
    a
}

pub fn negated<T: std::ops::Neg<Output = T>>(a: T) -> T {
    -a
}

pub fn distance<T>(a: T, b: T) -> T
where
    T: Sub<Output = T> + PartialOrd,
{
    if a < b { b - a } else { a - b }
}

pub fn changed<T: AddAssign + MulAssign + Copy>(mut values: Vec<T>, by: T) -> Vec<T> {
    values[0] += by;
    values[1] *= by;
    values
}

pub fn partial_order<T: PartialOrd>(a: T, b: T) -> Vec<bool> {
    vec![a < b, a <= b, a > b, a >= b, a == b, a != b]
}

pub fn order<T: Send + Ord + Sync>(a: &T, b: &T) -> Vec<bool> {
    vec![a < b, a <= b, a > b, a >= b, a == b, a != b]
}

pub fn equality<T: Eq + Sized>(a: T, b: T) -> Vec<bool> {
    vec![a == b, a != b]
}

pub fn partial_equality<T: PartialEq + Debug>(a: &T, b: &T) -> Vec<bool> {
    vec![a == b, a != b]
}

pub fn equality_of_keys<T: Eq + Hash>(a: T, b: T) -> Vec<bool> {
    vec![a == b, a != b]
}

pub fn named_keys<T: Hash + Eq + Named + Area + Copy>(value: &T, other: &T) -> String {
    let mut names = HashMap::new();
    names.insert(*value, value.name());
    names.insert(*other, other.name());
    names[value].clone()
}

pub fn name_of_a_flat() -> String {
    named_keys(&Flat::Line, &Flat::Point)
}

pub fn larger_area<T: Ord + Area>(a: &T, b: &T) -> u32 {
    if a < b { b.area() } else { a.area() }
}

pub fn area_of_the_sum<T: Add<Output = T> + Area>(a: T, b: T) -> u32 {
    (a + b).area()
}

pub struct Both<T: Area + Named> {
    pub inside: T,
}

impl<T: Named + Area> Area for Both<T> {
    fn area(&self) -> u32 {
        self.inside.area() + 1
    }
}

pub fn boxed_both(side: u32) -> Box<dyn Area> {
    Box::new(Both { inside: Square { side } })
}
