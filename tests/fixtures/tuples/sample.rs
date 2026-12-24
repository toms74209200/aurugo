use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub at: (u8, i64),
    pub names: (String, Vec<i32>),
}

pub enum Shape {
    Line((i32, i32)),
    Dot,
}

pub fn divided(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b)
}

pub fn single(a: u8) -> (u8,) {
    (a,)
}

pub fn nested(a: i32) -> ((i32, bool), (char, (&'static str,))) {
    ((a, a > 1), ('x', ("one",)))
}

pub fn sum_of(pair: &(i32, i32)) -> i32 {
    pair.0 + pair.1
}

fn takes_byte(a: u8) -> u8 {
    a
}

pub fn known_later() -> u8 {
    let t = (1, 2);
    takes_byte(t.0) + (3, true).0
}

pub fn declared() -> f32 {
    let t: (f32, Option<i32>) = (0.1, None);
    t.0
}

pub fn changed(mut t: (i32, (u8, Vec<i32>))) -> (i32, (u8, Vec<i32>)) {
    let before = t.clone();
    t.0 = 5;
    t.1.0 += 1;
    t.1.1.push(before.0);
    (before.1.1[0], t.1)
}

pub fn elements(mut list: Vec<(i32, String)>, i: usize) -> Vec<(i32, String)> {
    list[i].0 = 7;
    list[i].1.push_str("!");
    list.push((list[0].0, list[i].1.clone()));
    list
}

pub fn copied(t: (i32, i32)) -> i32 {
    let mut u = t;
    u.0 += 1;
    t.0 * 100 + u.0
}

pub fn moved(t: (String, Vec<u8>)) -> (Vec<u8>, String) {
    (t.1, t.0)
}

fn next(calls: &str, n: i32) -> i32 {
    println!("{calls}");
    n
}

pub fn in_order(a: i32) -> (i32, i32, i32) {
    (
        next("first", 1),
        if a > 1 { next("second", a) } else { 0 },
        next("third", 3),
    )
}

pub fn same(a: &(i32, String), b: &(i32, String)) -> bool {
    a == b
}

pub fn same_lists(a: &(i32, Vec<i32>), b: &(i32, Vec<i32>)) -> bool {
    a == b && *a == (1, vec![2])
}

pub fn different(a: (u8, (u8, char))) -> bool {
    a != (1, (2, 'c'))
}

pub fn wrapped<T: Clone>(value: T, n: i32) -> (T, Option<(T, i32)>) {
    (value.clone(), Some((value, n)))
}

pub fn same_generic<T: PartialEq, U: PartialEq>(a: &(T, U), b: &(T, U)) -> bool {
    a == b
}

pub fn swapped<A, B>(pair: (A, B)) -> (B, A) {
    (pair.1, pair.0)
}

pub fn counted(words: Vec<(u8, u8)>) -> HashMap<(u8, u8), Vec<(i32, bool)>> {
    let mut counts = HashMap::new();
    for word in &words {
        if !counts.contains_key(word) {
            counts.insert(*word, Vec::new());
        }
        let found = counts[word].len();
        counts.insert((word.0, 0), vec![(found as i32, true)]);
    }
    counts
}

pub fn new_reading(first: u8) -> Reading {
    Reading {
        at: (first, -1),
        names: (String::from("n"), vec![1, 2]),
    }
}

pub fn changed_copy(reading: &Reading) -> (Reading, bool) {
    let mut copy = reading.clone();
    copy.names.1.push(3);
    copy.at.1 -= 1;
    let is_same = copy == *reading;
    (copy, is_same)
}

pub fn length(shape: &Shape) -> i32 {
    match shape {
        Shape::Line(ends) => ends.1 - ends.0,
        Shape::Dot => 0,
    }
}

pub fn found(list: &[(i32, char)], i: usize) -> Option<(i32, char)> {
    let t = match list.get(i) {
        Some(t) => *t,
        None => return None,
    };
    Some((t.0, 'y'))
}

pub fn checked(a: Result<(i32, i32), String>) -> Result<(i32, (i32, i32)), String> {
    let pair = a?;
    Ok((pair.0 + pair.1, pair))
}

pub fn borrowed<'a>(a: &'a str, b: &'a String) -> (&'a str, &'a str) {
    (a, b)
}

pub fn twelve() -> (u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, bool) {
    (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, true)
}

pub fn with_unit(a: ()) -> ((), i32) {
    (a, 1)
}

pub struct Total(pub i32);

impl From<(i32, i32)> for Total {
    fn from(pair: (i32, i32)) -> Total {
        Total(pair.0 + pair.1)
    }
}

impl From<(i32, bool)> for Total {
    fn from(pair: (i32, bool)) -> Total {
        Total(pair.0)
    }
}

pub fn totals(a: i32) -> (Total, Total) {
    (Total::from((a, true)), (a, 1).into())
}

pub struct Chain<'a> {
    pub next: Option<&'a (Chain<'a>, u8)>,
}

pub fn last(chain: &Chain, found: u8) -> u8 {
    match chain.next {
        Some(next) => last(&next.0, next.1),
        None => found,
    }
}

pub fn chained() -> u8 {
    last(
        &Chain {
            next: Some(&(
                Chain {
                    next: Some(&(Chain { next: None }, 3)),
                },
                2,
            )),
        },
        1,
    )
}

pub struct Corners(pub (u8, u8), pub(crate) (u8, u8));

pub fn corners_of(from: (u8, u8)) -> Corners {
    Corners(from, (from.1, from.0))
}

pub fn across(corners: &Corners) -> u8 {
    corners.1.0 * 10 + corners.0.0
}
