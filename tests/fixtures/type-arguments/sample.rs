use std::collections::HashMap;

pub struct Pair<A, B> {
    pub first: A,
    pub second: B,
}

impl<A, B> Pair<A, B> {
    pub fn new(first: A, second: B) -> Self {
        Pair::<A, B> { first, second }
    }

    pub fn with_first<C>(self, first: C) -> Pair<C, B> {
        Pair::<C, B>::new(first, self.second)
    }
}

pub enum Tree<T> {
    Leaf,
    Node(T),
}

impl<T> Tree<T> {
    pub fn is_leaf(&self) -> bool {
        match self {
            Tree::Leaf => true,
            _ => false,
        }
    }
}

pub fn empty<T>() -> Vec<T> {
    Vec::<T>::new()
}

pub fn either<T>(is_first: bool, first: T, second: T) -> T {
    if is_first { first } else { second }
}

pub fn wrapping(value: u8) -> bool {
    let large = either::<u64>(value > 100, 5_000_000_000, 1);
    large > 100
}

pub fn lengths() -> usize {
    let mut lines = empty::<Vec<u8>>();
    lines.push(vec![1, 2]);
    let mut counts = HashMap::<u8, usize>::new();
    counts.insert(1, lines.len());
    counts.len() + lines[0].len()
}

pub fn second(value: u8) -> i64 {
    let pair = Pair::<bool, i64>::new(value > 1, -5);
    let changed = pair.with_first::<u8>(1);
    changed.second
}

pub fn count_missing() -> u8 {
    let mut count = 0;
    let values = vec![Option::<u8>::None, None::<u8>, Some::<u8>(3)];
    for value in &values {
        count += match value {
            None => 1,
            Some(_) => 0,
        };
    }
    count
}

pub fn parsed(value: u8) -> Result<u8, String> {
    let ok = Ok::<u8, String>(value);
    let failed = Err::<u8, String>("too large".to_string());
    if value < 10 { ok } else { failed }
}

pub fn leaves() -> bool {
    let node = Tree::<u8>::Node(1);
    Tree::<Vec<u8>>::Leaf.is_leaf() && !Tree::is_leaf(&node)
}
