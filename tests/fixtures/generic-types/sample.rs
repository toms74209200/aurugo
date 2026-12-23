use std::collections::HashMap;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Pair<A, B> {
    pub first: A,
    pub second: B,
}

impl<A, B> Pair<A, B> {
    pub fn new(first: A, second: B) -> Self {
        Pair { first, second }
    }

    pub fn swapped(self) -> Pair<B, A> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }

    pub fn with_first<C>(self, first: C) -> Pair<C, B> {
        Pair {
            first,
            second: self.second,
        }
    }

    pub fn doubled(&self) -> Pair<A, A>
    where
        A: Clone,
    {
        Pair {
            first: self.first.clone(),
            second: self.first.clone(),
        }
    }
}

impl Pair<u8, u8> {
    pub fn sum(&self) -> u8 {
        self.first + self.second
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) -> usize {
        self.items.push(item);
        self.items.len()
    }

    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }
}

impl<T: Clone + PartialEq> Stack<T> {
    pub fn has(&self, wanted: &T) -> bool {
        for item in &self.items {
            if item == wanted {
                return true;
            }
        }
        false
    }

    pub fn pushed_twice(&self, item: &T) -> Self {
        let mut stack = self.clone();
        stack.push(item.clone());
        stack.push(item.clone());
        stack
    }
}

impl<T: Ord + Copy> Stack<T> {
    pub fn largest(&self) -> Option<T> {
        let mut largest = None;
        for item in &self.items {
            largest = match largest {
                Some(found) => {
                    if found < *item {
                        Some(*item)
                    } else {
                        Some(found)
                    }
                }
                None => Some(*item),
            };
        }
        largest
    }
}

pub struct Index<K, V> {
    entries: HashMap<K, Vec<V>>,
}

impl<K: Hash + Eq, V> Index<K, V> {
    pub fn new() -> Index<K, V> {
        Index {
            entries: HashMap::new(),
        }
    }

    pub fn put(&mut self, key: K, values: Vec<V>) -> bool {
        match self.entries.insert(key, values) {
            Some(_) => true,
            None => false,
        }
    }

    pub fn count(&self, key: &K) -> usize {
        match self.entries.get(key) {
            Some(values) => values.len(),
            None => 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tree<T> {
    Leaf,
    Node(T, Vec<Tree<T>>),
}

impl<T: Clone> Tree<T> {
    pub fn count(&self) -> usize {
        match self {
            Tree::Leaf => 0,
            Tree::Node(_, children) => {
                let mut count = 1;
                for child in children {
                    count += child.count();
                }
                count
            }
        }
    }

    pub fn value(&self) -> Option<T> {
        match self {
            Tree::Leaf => None,
            Tree::Node(value, _) => Some(value.clone()),
        }
    }
}

pub struct Link<'a, T> {
    pub value: T,
    pub next: Option<&'a Link<'a, T>>,
}

impl<'a, T: Clone> Link<'a, T> {
    pub fn values(&self) -> Vec<T> {
        let mut values = vec![self.value.clone()];
        let mut next = self.next;
        loop {
            match next {
                Some(link) => {
                    values.push(link.value.clone());
                    next = link.next;
                }
                None => return values,
            }
        }
    }
}

pub trait Area {
    fn area(&self) -> u32;
    fn is_empty(&self) -> bool {
        self.area() == 0
    }
}

#[derive(Clone)]
pub struct Square {
    pub side: u32,
}

impl Area for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
}

#[derive(Clone)]
pub struct Framed<T: Area> {
    pub inside: T,
    pub border: u32,
}

impl<T: Area> Area for Framed<T> {
    fn area(&self) -> u32 {
        self.inside.area() + self.border
    }
}

pub fn in_two_frames(side: u32, border: u32) -> Box<dyn Area> {
    let inside = Square { side };
    let framed = Framed { inside, border };
    let border = 1;
    Box::new(Framed {
        inside: framed,
        border,
    })
}

pub fn total<T: Area, U: Area>(first: &Framed<T>, second: &U) -> u32 {
    first.area() + second.area()
}

pub fn marked<T: Clone + PartialEq>(values: &[T], marked: &T) -> Vec<Pair<T, bool>> {
    let mut pairs = Vec::new();
    for value in values {
        pairs.push(Pair::new(value.clone(), value == marked));
    }
    pairs
}

pub fn lines() -> Stack<Vec<u8>> {
    let mut stack = Stack::new();
    stack.push(vec![1, 2]);
    stack.push(vec![3]);
    stack
}

pub fn longest(stack: &Stack<Vec<u8>>, others: Stack<Vec<u8>>) -> bool {
    stack == &others || stack.has(&vec![9])
}

pub fn by_pair(first: u8, second: &str) -> usize {
    let mut index = Index::new();
    let key = Pair::new(first, second.to_string());
    index.put(key.clone(), vec![true, false]);
    let other = Pair::new(2, "b".to_string());
    index.put(other, vec![true]);
    index.count(&key)
}

pub fn grown(leaf: Vec<u8>) -> Tree<Vec<u8>> {
    let mut children = vec![Tree::Leaf, Tree::Node(leaf, Vec::new())];
    children.push(Tree::Leaf);
    Tree::Node(vec![0], children)
}

pub fn same_trees(left: &Tree<Vec<u8>>, right: &Tree<Vec<u8>>) -> bool {
    let copy = left.clone();
    copy == *right
}

pub fn nested(a: u8) -> Pair<Pair<u8, Vec<u8>>, Pair<Vec<u8>, u8>> {
    let inside = Pair::new(a, vec![a]);
    let other = inside.clone().swapped();
    Pair::new(inside, other)
}
