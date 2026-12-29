use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Token {
    End,
    Number(u32),
    Word { text: String, is_quoted: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    x: i8,
    y: i8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Tagged<T>(T, u8);

#[derive(Debug, Clone, Default, PartialEq)]
struct Graph {
    names: HashSet<String>,
    edges: HashMap<u32, HashSet<u32>>,
    boxed: Box<HashSet<char>>,
}

#[derive(Debug, Clone, PartialEq)]
enum State {
    Idle,
    Seen(HashSet<u8>),
    Both { old: HashSet<u8>, new: HashSet<u8> },
}

struct Visited<T> {
    seen: HashSet<T>,
    repeats: usize,
}

impl<T: Hash + Eq> Visited<T> {
    fn new() -> Self {
        Visited {
            seen: HashSet::new(),
            repeats: 0,
        }
    }

    fn visit(&mut self, value: T) -> bool {
        let is_new = self.seen.insert(value);
        if !is_new {
            self.repeats += 1;
        }
        is_new
    }
}

fn found<T: Hash + Eq + Clone>(set: &HashSet<T>, candidates: &[T]) -> Vec<T> {
    let mut found = Vec::new();
    for candidate in candidates {
        if set.contains(candidate) {
            found.push(candidate.clone());
        }
    }
    found
}

fn bytes(set: &HashSet<u8>) -> Vec<u8> {
    let mut found = Vec::new();
    for byte in 0..=255 {
        if set.contains(&byte) {
            found.push(byte);
        }
    }
    found
}

pub fn answers() {
    let mut set = HashSet::new();
    println!("{} {}", set.len(), set.is_empty());
    let first = set.insert(1u8);
    let again = set.insert(1);
    println!("{first} {again} {} {}", set.len(), set.is_empty());
    let there = set.remove(&1);
    let gone = set.remove(&1);
    println!("{there} {gone} {:?}", bytes(&set));
    println!("{} {}", set.contains(&1), std::collections::HashSet::<u8>::default().is_empty());
}

pub fn statements() {
    let mut set: HashSet<u8> = HashSet::default();
    set.insert(1);
    set.insert(2);
    let _ = set.insert(3);
    set.remove(&2);
    set.remove(&9);
    println!("{:?}", bytes(&set));
    set.clear();
    println!("{}", set.is_empty());
    set.insert(4);
    println!("{:?}", bytes(&set));
}

fn shown(length: usize, is_new: bool, after: usize, is_there: bool) -> String {
    format!("{length} {is_new} {after} {is_there}")
}

pub fn operands() {
    let mut set: HashSet<u8> = HashSet::new();
    let mut other: HashSet<u8> = HashSet::new();
    other.insert(1);
    set.insert({
        other.remove(&1);
        2
    });
    println!("{:?} {:?}", bytes(&set), bytes(&other));
    println!("{}", shown(set.len(), set.insert(3), set.len(), set.contains(&3)));
    println!("{}", shown(set.len(), set.remove(&3), set.len(), set.contains(&3)));
    println!("{}", set.insert(1) && set.contains(&1));
    println!("{}", set.contains(&5) || set.insert(5) || set.insert(6));
    println!("{:?}", bytes(&set));
    println!("{}", set.len() + { set.insert(7); set.len() });
    let pair = (set.insert(8), set.len(), set.insert(8), set.remove(&8), set.len());
    println!("{pair:?}");
    println!("{}", set.insert(9) == set.insert(9));
}

pub fn conditions() {
    let mut set = HashSet::new();
    if set.insert(1u8) {
        println!("new");
    }
    if !set.insert(1) {
        println!("old");
    } else {
        println!("new");
    }
    let mut next = 1;
    while !set.insert(next) || next < 4 {
        next += 1;
    }
    println!("{next} {:?}", bytes(&set));
    while set.remove(&next) {
        next -= 1;
    }
    println!("{next}");
    for value in vec![1, 1, 2, 3] {
        let text = match value {
            value if set.insert(value) => "first",
            2 => "second",
            _ => "again",
        };
        println!("{value} {text}");
    }
    let option = Some(9);
    if let Some(value) = option
        && set.insert(value)
        && set.len() > 2
    {
        println!("{value} of {}", set.len());
    }
}

pub fn places() {
    let mut graph = Graph::default();
    graph.names.insert("a".to_string());
    println!("{} {}", graph.names.insert("a".to_string()), graph.names.contains("a"));
    println!("{}", graph.edges.entry(1).or_default().insert(2));
    graph.edges.entry(1).or_default().insert(3);
    if graph.edges.entry(1).or_default().insert(3) {
        println!("not reached");
    }
    graph.edges.entry(2).or_insert_with(HashSet::new).insert(1);
    if let Some(edges) = graph.edges.get_mut(&1) {
        println!("{} {}", edges.remove(&2), edges.len());
        edges.clear();
        edges.insert(7);
    }
    println!("{} {}", graph.edges[&1].contains(&7), graph.edges[&1].len());
    println!("{}", graph.boxed.insert('a') && !graph.boxed.insert('a'));

    let copy = graph.clone();
    graph.names.insert("b".to_string());
    graph.boxed.insert('b');
    graph.edges.entry(1).or_default().insert(8);
    println!("{} {} {}", copy.names.len(), copy.boxed.len(), copy.edges[&1].len());
    println!("{} {}", graph == copy, copy == copy.clone());

    let mut sets = vec![HashSet::new(), HashSet::new()];
    sets[1].insert(1u8);
    sets[0].insert(2);
    println!("{:?} {:?}", bytes(&sets[0]), bytes(&sets[1]));

    let mut state = State::Idle;
    println!("{state:?}");
    for value in vec![1, 1, 2] {
        state = match state {
            State::Idle => State::Seen(HashSet::new()),
            State::Seen(mut seen) => {
                seen.insert(value);
                let mut new = seen.clone();
                new.insert(value + 10);
                State::Both { old: seen, new }
            }
            State::Both { old, new } => State::Both { old: new, new: old },
        };
    }
    if let State::Both { old, new } = &mut state {
        old.insert(100);
        println!("{} {:?} {:?}", new.remove(&1), bytes(old), bytes(new));
    }
    println!("{}", state == state.clone());
}

fn add_twice(set: &mut HashSet<u8>, value: u8) -> (bool, bool) {
    (set.insert(value), set.insert(value))
}

fn renew(set: &mut HashSet<u8>) {
    *set = HashSet::new();
    set.insert(42);
}

fn without(mut set: HashSet<u8>, value: &u8) -> HashSet<u8> {
    set.remove(value);
    set
}

pub fn references() {
    let mut set = HashSet::new();
    println!("{:?}", add_twice(&mut set, 1));
    let kept = set.clone();
    let lent = &mut set;
    lent.insert(2);
    lent.clear();
    lent.insert(3);
    println!("{:?} {:?}", bytes(&set), bytes(&kept));
    renew(&mut set);
    println!("{:?} {:?}", bytes(&set), bytes(&without(kept, &1)));
    let moved = set;
    set = HashSet::new();
    set.insert(5);
    println!("{:?} {:?}", bytes(&set), bytes(&moved));
}

pub fn closures() {
    let mut set = HashSet::new();
    let mut add = |value: u8| set.insert(value);
    println!("{} {} {}", add(1), add(1), add(2));
    println!("{:?}", bytes(&set));

    let mut kept = set.clone();
    let mut add = move |value: u8| {
        kept.insert(value);
        kept.len()
    };
    println!("{} {} {}", add(1), add(7), set.len());

    let mut visited = Visited::new();
    let mut count = 0;
    for word in vec!["a", "b", "a", "a"] {
        if visited.visit(word) {
            count += 1;
        }
    }
    println!("{count} {} {}", visited.repeats, visited.seen.contains("b"));
}

fn distinct(values: &Vec<i32>) -> Vec<i32> {
    let mut seen = HashSet::new();
    values.iter().filter(|value| seen.insert(**value)).copied().collect()
}

pub fn iterators() {
    let values = vec![3, 1, 3, -2, 1, 5];
    println!("{:?}", distinct(&values));
    let mut seen = HashSet::new();
    println!("{:?} {}", values.iter().position(|value| !seen.insert(*value)), seen.len());
    let mut seen = HashSet::new();
    println!("{} {}", values.iter().all(|value| seen.insert(*value)), seen.len());
    let mut seen = HashSet::new();
    let sizes: Vec<usize> = values
        .iter()
        .filter(|value| seen.insert(**value))
        .map(|value| *value as usize % 7)
        .take(2)
        .collect();
    println!("{sizes:?} {}", seen.len());
}

pub fn members() {
    let mut words: HashSet<String> = HashSet::new();
    words.insert("one".to_string());
    let (text, borrowed) = ("one".to_string(), "two");
    println!("{} {} {}", words.contains("one"), words.contains(&text), words.contains(borrowed));
    println!("{} {}", words.remove(text.as_str()), words.remove("one"));

    let mut slices: HashSet<&str> = HashSet::new();
    slices.insert(&text);
    println!("{} {}", slices.contains("one"), slices.contains(&borrowed));

    let mut tokens = HashSet::new();
    let word = |text: &str, is_quoted| Token::Word { text: text.to_string(), is_quoted };
    for token in vec![Token::End, Token::Number(1), word("a", true), word("a", false), Token::Number(1)] {
        println!("{}", tokens.insert(token));
    }
    println!("{} {}", tokens.contains(&word("a", true)), tokens.remove(&Token::Number(2)));
    println!("{} {}", tokens.remove(&Token::End), tokens.len());

    let mut points = HashSet::new();
    points.insert(Point { x: 1, y: -1 });
    println!("{}", points.contains(&Point { x: -1, y: 1 }));
    println!("{}", points.contains(&Point { x: 1, y: -1 }));

    let mut pairs: HashSet<(usize, Option<char>)> = HashSet::new();
    println!("{} {}", pairs.insert((1, None)), pairs.insert((1, Some('a'))));
    println!("{}", pairs.remove(&(1, None)));

    let mut tagged = HashSet::new();
    tagged.insert(Tagged("a".to_string(), 1));
    println!("{}", tagged.insert(Tagged("a".to_string(), 1)));

    let mut results: HashSet<Result<u8, bool>> = HashSet::new();
    println!("{} {}", results.insert(Ok(1)), results.insert(Err(true)));

    let mut ranges: HashSet<Range<u8>> = HashSet::new();
    println!("{} {}", ranges.insert(0..2), ranges.contains(&(0..2)));

    let mut units = HashSet::new();
    println!("{} {}", units.insert(()), units.insert(()));

    let numbers = vec![70_000u32, 7, 70_000];
    let mut borrowed = HashSet::new();
    for number in &numbers {
        println!("{}", borrowed.insert(number));
    }
}

pub fn comparisons() {
    let mut a = HashSet::new();
    let mut b = HashSet::new();
    for value in 0..50u8 {
        a.insert(value);
        b.insert(49 - value);
    }
    println!("{} {}", a == b, a != b);
    b.remove(&7);
    println!("{} {}", a == b, a != b);
    b.insert(70);
    println!("{} {}", a == b, a.len() == b.len());
    println!("{}", vec![Some(a.clone())] == vec![Some(a)]);
}

pub fn loops() {
    let mut set = HashSet::new();
    for value in vec![5u8, 1, 200, 1] {
        set.insert(value);
    }
    let mut sum = 0;
    for value in &set {
        sum += *value as u32;
    }
    let mut turns = 0;
    for _ in &set {
        turns += 1;
    }
    println!("{sum} {turns}");
    let mut rest = set.clone();
    for value in &set {
        if value % 2 == 1 {
            rest.remove(value);
        }
    }
    println!("{:?}", bytes(&rest));
    let mut largest = 0;
    for value in set {
        if largest < value {
            largest = value;
        }
    }
    println!("{largest}");
    let mut pairs = HashSet::new();
    pairs.insert((1u8, "a".to_string()));
    pairs.insert((2, "b".to_string()));
    let mut found_b = 0;
    for (number, text) in pairs {
        if text == "b" {
            found_b = number;
        }
    }
    println!("{found_b}");
    let mut graph = Graph::default();
    graph.names.insert("only".to_string());
    for name in &graph.names {
        println!("{name}");
    }
}

pub fn texts() {
    let mut set: HashSet<&str> = HashSet::new();
    println!("{set:?} {set:#?}");
    set.insert("a\n\"");
    println!("{set:?} {set:#?}");
    let mut graph = Graph::default();
    graph.boxed.insert('\'');
    graph.edges.entry(1).or_default().insert(2);
    println!("{graph:?}");
    println!("{graph:#?}");
    let mut nested = HashSet::new();
    nested.insert(Some(Token::Number(3)));
    println!("{nested:?} {:04?}", graph.edges[&1]);
}

fn listed<T: Clone>(set: &HashSet<T>) -> Vec<T> {
    let mut listed = Vec::new();
    for member in set {
        listed.push(member.clone());
    }
    listed
}

fn is_steady<T: Hash + Eq + Clone + Debug>(members: &[T]) -> bool {
    let mut set = HashSet::new();
    for member in members {
        set.insert(member.clone());
    }
    let order = listed(&set);
    let mut text = String::from("{");
    for member in &order {
        if text.len() > 1 {
            text.push_str(", ");
        }
        text.push_str(&format!("{member:?}"));
    }
    text.push('}');
    let is_shown_in_order = format!("{set:?}") == text;
    let mut moved = Vec::new();
    for member in set {
        moved.push(member);
    }
    is_shown_in_order && moved == order && found_all(&order, members)
}

fn found_all<T: Hash + Eq + Clone>(order: &Vec<T>, members: &[T]) -> bool {
    let mut set = HashSet::new();
    for member in order {
        set.insert(member.clone());
    }
    found(&set, members).len() == members.len()
}

pub fn order() {
    println!("{}", is_steady(&vec![200u8, 3, 100, 0, 255, 7]));
    println!("{}", is_steady(&vec!["b", "", "ab", "é"]));
    println!("{}", is_steady(&vec![Some('b'), None, Some('a')]));
    println!("{}", is_steady(&vec![(1u8, true), (0, true), (1, false)]));
    println!("{}", is_steady(&vec![Token::Number(2), Token::End, Token::Number(1)]));
}
