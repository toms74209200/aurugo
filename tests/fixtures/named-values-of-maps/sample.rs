use std::collections::HashMap;
use std::hash::Hash;

#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub count: u32,
    pub lines: Vec<usize>,
    pub by_size: HashMap<u8, u32>,
    pub best: Option<u32>,
}

impl Stats {
    fn record(&mut self, line: usize) {
        self.count += 1;
        self.lines.push(line);
    }

    fn last(&mut self) -> Option<usize> {
        self.lines.pop()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Dot(u8),
    Line(u8, Vec<u8>),
    Empty,
}

fn raise(value: &mut u32) -> u32 {
    *value += 1;
    *value
}

fn swap(first: &mut u32, second: &mut u32) {
    let kept = *first;
    *first = *second;
    *second = kept;
}

fn double_all(values: &mut [u8]) {
    let mut index = 0;
    while index < values.len() {
        values[index] *= 2;
        index += 1;
    }
}

fn renew(map: &mut HashMap<u8, u32>) {
    *map = HashMap::new();
    map.insert(9, 9);
}

fn turned(shape: &mut Shape) {
    *shape = match shape {
        Shape::Dot(size) => Shape::Line(*size, vec![*size]),
        Shape::Line(size, _) => Shape::Dot(*size + 1),
        Shape::Empty => Shape::Empty,
    };
}

pub fn words(text: &str) {
    let mut counts: HashMap<String, u32> = HashMap::new();
    for word in text.split(' ') {
        let count = counts.entry(word.to_string()).or_insert(0);
        *count += 1;
    }
    let mut places: HashMap<char, Vec<usize>> = HashMap::new();
    for (index, letter) in text.chars().enumerate() {
        let found = places.entry(letter).or_default();
        if found.len() < 2 {
            found.push(index);
        } else {
            found[1] = index;
        }
    }
    println!("{} {} {:?}", counts["b"], counts.len(), places[&'b']);
}

pub fn keys() {
    let mut map: HashMap<u8, u8> = HashMap::new();
    let mut key = 1;
    let value = map.entry(key).or_insert(5);
    key += 1;
    *value += key;
    println!("{key} {map:?}");
    let mut maps: Vec<HashMap<(u8, String), u8>> = vec![HashMap::new(), HashMap::new()];
    let mut index = 0;
    let mut name = (1, "a".to_string());
    let value = maps[index].entry(name.clone()).or_insert(1);
    index += 1;
    name.1.push('b');
    *value += 1;
    println!("{index} {name:?} {maps:?}");
    if let Some(value) = maps[index - 1].get_mut(&(1, "a".to_string())) {
        index = 7;
        *value += 1;
    }
    println!("{index} {maps:?}");
}

struct Held {
    key: u8,
    index: usize,
    boxed: Box<u8>,
    text: String,
}

pub fn keys_behind_boxes() {
    let mut map: HashMap<u8, u8> = HashMap::new();
    map.insert(1, 1);
    let text = "a".to_string();
    let mut held = Box::new(Held { key: 1, index: 0, boxed: Box::new(1), text });
    let read = &held;
    let value = map.entry(read.key).or_insert(0);
    held.key = 7;
    *value += 1;
    println!("{map:?}");
    let read = &held.boxed;
    if let Some(value) = map.get_mut(&**read) {
        *held.boxed = 7;
        *value += 1;
    }
    println!("{map:?}");
    let mut maybe = Some(Box::new(1));
    if let Some(read) = &maybe {
        let value = map.entry(**read).or_insert(0);
        if let Some(boxed) = &mut maybe {
            **boxed = 7;
        }
        *value += 1;
    }
    println!("{map:?}");
    let mut maps: Vec<HashMap<u8, u8>> = vec![HashMap::new(), HashMap::new(), HashMap::new()];
    let read = &held;
    let value = maps[read.index].entry(1).or_insert(0);
    held.index = 1;
    *value += 1;
    let read = &held;
    let value = maps[read.index..3][read.index].entry(2).or_insert(0);
    held.index = 0;
    *value += 1;
    println!("{maps:?}");
    let mut sizes: HashMap<String, usize> = HashMap::new();
    let read = &held;
    let size = sizes.entry(read.text.clone()).or_default();
    held.text.push('b');
    *size += held.text.len();
    println!("{sizes:?}");
}

pub fn keys_in_shared_storage() {
    let mut map: HashMap<u8, u8> = HashMap::new();
    let mut keys = vec![1, 2];
    let read = &keys[..];
    let value = map.entry(read[0]).or_insert(0);
    keys[0] = 7;
    *value += 1;
    let value = map.entry(keys.len() as u8 - 1).or_insert(0);
    keys.push(3);
    *value += 1;
    println!("{map:?}");
    let mut others: HashMap<u8, u8> = HashMap::new();
    others.insert(1, 1);
    let value = map.entry(others[&1]).or_insert(0);
    others.insert(1, 7);
    *value += 1;
    println!("{map:?} {others:?}");
}

pub fn made_and_removed() {
    let mut map: HashMap<u8, u8> = HashMap::new();
    let value = map.entry(1).or_insert(3);
    println!("{value}");
    println!("{map:?}");
    let value = map.entry(1).or_insert(4);
    *value += 1;
    map.remove(&1);
    println!("{map:?}");
    let value = map.entry(1).or_insert(4);
    *value += 1;
    map.insert(1, 9);
    println!("{map:?}");
    let value = map.get_mut(&1).unwrap();
    *value += 1;
    map.clear();
    println!("{map:?}");
    let value = map.entry(2).or_insert(4);
    *value += 1;
    map = HashMap::new();
    println!("{map:?}");
    let shared: &u8 = map.entry(2).or_insert(6);
    println!("{shared}");
}

pub fn parts() {
    let mut map: HashMap<u8, Stats> = HashMap::new();
    let stats = map.entry(1).or_default();
    stats.count += 1;
    stats.record(4);
    let lines = &mut stats.lines;
    lines.push(5);
    lines[0] = 6;
    let first = &mut lines[1];
    *first += 2;
    let sizes = &mut stats.by_size;
    let size = sizes.entry(3).or_insert(1);
    *size += 1;
    let same = &mut *stats;
    same.best = Some(2);
    let moved = same;
    let last = moved.last();
    println!("{last:?} {map:?}");
    let stats = map.get_mut(&1).unwrap();
    stats.by_size = HashMap::new();
    stats.by_size.insert(1, 1);
    let old = stats.clone();
    stats.lines[0] = 1;
    stats.lines.push(2);
    stats.by_size.insert(1, 2);
    println!("{old:?} {map:?}");
    let Stats { count, best, .. } = map.entry(1).or_default();
    *count = 0;
    *best = None;
    let lines = &mut map.entry(1).or_default().lines;
    lines.clear();
    println!("{map:?}");
}

pub fn shared_storage() {
    let mut lists: HashMap<u8, Vec<u8>> = HashMap::new();
    let list = lists.entry(1).or_insert(vec![3, 1, 2]);
    let before = list.clone();
    list[0] = 7;
    list.push(4);
    list[1] = 8;
    list.swap(0, 3);
    let part = &mut list[1..3];
    part.reverse();
    println!("{before:?} {lists:?}");
    let mut nested: HashMap<u8, HashMap<u8, u8>> = HashMap::new();
    let inner = nested.entry(1).or_default();
    inner.insert(1, 1);
    println!("{nested:?}");
    let inner = nested.entry(1).or_default();
    *inner = HashMap::new();
    let value = inner.entry(2).or_insert(2);
    *value += 1;
    println!("{nested:?}");
    let mut boxes: HashMap<u8, Box<Stats>> = HashMap::new();
    let boxed = boxes.entry(1).or_default();
    boxed.record(1);
    let count = &mut boxed.count;
    *count += 5;
    **boxed = Stats { best: Some(1), ..Stats::default() };
    println!("{boxes:?}");
}

pub fn found(map: &mut HashMap<u8, u32>, key: u8) -> u32 {
    if let Some(value) = map.get_mut(&key) {
        *value += 1;
    } else {
        map.insert(key, 10);
    }
    match map.get_mut(&key) {
        Some(value) if *value > 11 => *value = 0,
        Some(value) => *value += 1,
        None => println!("never"),
    }
    let Some(value) = map.get_mut(&(key + 1)) else {
        map.insert(key + 1, 1);
        return map[&key];
    };
    *value *= 2;
    if *value > 7 {
        return *value;
    }
    *value += 1;
    map[&(key + 1)] + 100
}

pub fn emptied() {
    let mut map: HashMap<u8, u32> = HashMap::new();
    map.insert(1, 1);
    let mut turns = 0;
    while let Some(value) = map.get_mut(&1) {
        turns += 1;
        *value += turns;
        if *value > 8 {
            map.remove(&1);
        }
    }
    map.insert(2, 0);
    while let Some(value) = map.get_mut(&2) && *value < 3 {
        *value += 1;
    }
    println!("{turns} {map:?} {}", matches!(map.get_mut(&2), Some(value) if *value == 3));
}

pub fn patterns() {
    let mut shapes: HashMap<u8, Shape> = HashMap::new();
    shapes.insert(1, Shape::Line(1, vec![]));
    if let Some(Shape::Line(size, more)) = shapes.get_mut(&1) {
        *size += 1;
        more.push(*size);
    }
    println!("{shapes:?}");
    match shapes.get_mut(&1) {
        Some(Shape::Line(size, _)) if *size > 5 => *size = 0,
        Some(shape @ Shape::Line(..)) => *shape = Shape::Dot(3),
        Some(_) | None => println!("never"),
    }
    println!("{shapes:?}");
    let shape = shapes.entry(1).or_insert(Shape::Empty);
    if let Shape::Dot(size) = shape {
        *size += 1;
    }
    match shape {
        Shape::Dot(size) => *size += 1,
        Shape::Line(..) | Shape::Empty => {}
    }
    println!("{shape:?}");
    turned(shape);
    turned(shape);
    turned(shapes.entry(1).or_insert(Shape::Empty));
    println!("{shapes:?}");
    match shapes.entry(2).or_insert(Shape::Empty) {
        Shape::Dot(_) => println!("never"),
        shape => *shape = Shape::Dot(1),
    }
    println!("{:?}", shapes[&2]);
    let mut stats: HashMap<u8, Stats> = HashMap::new();
    stats.insert(1, Stats { best: Some(1), ..Stats::default() });
    if let Some(one) = stats.get_mut(&1) && let Some(best) = &mut one.best {
        *best += 1;
        if *best > 1 {
            one.count = 4;
        }
    }
    if let Some(Stats { best: Some(best), lines, .. }) = stats.get_mut(&1) {
        lines.push(1);
        *best += 1;
    }
    println!("{stats:?}");
    let mut maybe: HashMap<u8, Option<u8>> = HashMap::new();
    maybe.insert(1, Some(1));
    if let Some(value) = maybe.get_mut(&1) && let Some(inside) = value {
        *inside += 1;
        if *inside == 2 {
            *value = None;
        }
    }
    println!("{maybe:?}");
}

pub fn passed() {
    let mut first: HashMap<u8, u32> = HashMap::new();
    let mut second: HashMap<u8, u32> = HashMap::new();
    let sum = raise(first.entry(1).or_insert(1)) + first[&1];
    println!("{sum} {first:?}");
    let value = first.entry(1).or_insert(0);
    println!("{}", raise(value) * 10 + raise(value));
    swap(value, second.entry(1).or_insert(50));
    swap(value, second.get_mut(&1).unwrap());
    *value += raise(second.entry(1).or_default());
    println!("{first:?} {second:?}");
    let mut lists: HashMap<u8, Vec<u8>> = HashMap::new();
    let list = lists.entry(1).or_insert(vec![1, 2, 3]);
    double_all(list);
    double_all(&mut list[1..]);
    let mut all = vec![0];
    all.append(lists.get_mut(&1).unwrap());
    println!("{all:?} {lists:?}");
    let mut nested: HashMap<u8, HashMap<u8, u32>> = HashMap::new();
    renew(nested.entry(1).or_default());
    println!("{nested:?}");
    let mut turns = 0;
    while raise(first.entry(1).or_insert(0)) < 110 {
        turns += 1;
    }
    println!("{turns} {first:?}");
}

pub fn closures(apply: impl Fn(&mut u32)) {
    let mut map: HashMap<u8, u32> = HashMap::new();
    let value = map.entry(1).or_insert(1);
    let mut add = |more| *value += more;
    add(1);
    add(2);
    *value *= 2;
    println!("{map:?}");
    let value = map.entry(1).or_insert(1);
    let mut next = move || {
        *value += 1;
        *value
    };
    println!("{} {}", next(), next());
    apply(map.entry(1).or_insert(1));
    if let Some(value) = map.get_mut(&1) {
        (0..3).for_each(|more| *value += more);
        apply(value);
    }
    println!("{map:?}");
}

fn left_early(map: &mut HashMap<u8, u32>, text: &str) -> Result<u32, std::num::ParseIntError> {
    let value = map.entry(1).or_insert(0);
    *value += 1;
    *value += text.parse::<u32>()?;
    'rows: for row in 0..4 {
        for column in 0..4 {
            if row * column == 4 {
                *value += 100;
                break 'rows;
            }
            if column > row {
                *value += 10;
                continue 'rows;
            }
            *value += 1;
        }
    }
    let end = loop {
        *value += 1;
        if *value % 5 == 0 {
            break *value;
        }
    };
    Ok(end)
}

fn replaced<K: Hash + Eq, V: Clone>(map: &mut HashMap<K, V>, key: K, new: V) -> V {
    let value = map.entry(key).or_insert(new.clone());
    let old = value.clone();
    *value = new;
    old
}

pub fn exits() {
    let mut map: HashMap<u8, u32> = HashMap::new();
    println!("{}", left_early(&mut map, "x").is_ok());
    println!("{map:?}");
    println!("{:?}", left_early(&mut map, "7").ok());
    println!("{map:?}");
    println!("{} {}", replaced(&mut map, 1, 5), replaced(&mut map, 2, 6));
    println!("{} {}", map[&1], map[&2]);
}

struct Index {
    lines: HashMap<String, Vec<usize>>,
    line: usize,
}

impl Index {
    fn add(&mut self, word: &str) -> usize {
        let lines = self.lines.entry(word.to_string()).or_default();
        self.line += 1;
        lines.push(self.line);
        lines.len()
    }
}

pub fn fields() {
    let lines = HashMap::new();
    let mut index = Index { lines, line: 0 };
    println!("{} {} {}", index.add("a"), index.add("b"), index.add("a"));
    println!("{:?} {:?}", index.lines["a"], index.lines["b"]);
}
