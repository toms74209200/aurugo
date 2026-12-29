use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Dot(u8),
    Line { from: u8, points: Vec<u8> },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats {
    count: u32,
    lines: Vec<u32>,
    name: String,
    by_size: HashMap<u8, u32>,
    best: Option<u32>,
}

#[derive(Default)]
pub struct Log {
    counts: HashMap<String, u32>,
    boxed: Box<HashMap<u8, u32>>,
    trace: Vec<u32>,
}

#[derive(Clone)]
pub struct Entries {
    values: Vec<u32>,
}

fn shown<V: Debug>(map: &HashMap<u8, V>) -> String {
    let mut shown = String::new();
    for key in 0..=20 {
        if let Some(value) = map.get(&key) {
            shown += &format!("{key}: {value:?}; ");
        }
    }
    shown
}

fn traced<T>(trace: &mut Vec<u32>, number: u32, value: T) -> T {
    trace.push(number);
    value
}

fn double(value: &mut u32) {
    *value *= 2;
}

fn ten() -> u32 {
    10
}

fn modify_value(map: &HashMap<u8, u32>) -> usize {
    map.len()
}

pub fn numbers() {
    let mut map: HashMap<u8, u32> = HashMap::new();
    for key in vec![1, 2, 1, 1, 3, 2] {
        map.entry(key).and_modify(|value| *value += 1).or_insert(1);
        map.entry(key + 10).and_modify(double).or_insert_with(ten);
        map.entry(key + 5).and_modify(|value| { *value += 3; }).or_default();
    }
    println!("{} {}", shown(&map), modify_value(&map));
    map.entry(1).and_modify(|value| *value = 0);
    map.entry(20).and_modify(|value| *value = 0);
    map.entry(2).and_modify(double).and_modify(|value| *value += 1);
    map.entry(3).and_modify(|value| *value += 4).and_modify(double).and_modify(|value| *value -= 3);
    map.entry(4).and_modify(double).and_modify(|value| *value += 1).or_insert(7);
    map.entry(4).and_modify(double).and_modify(|value| *value += 1).or_insert(7);
    println!("{}", shown(&map));
}

pub fn results() {
    let mut map = HashMap::new();
    for key in vec![1u8, 2, 1] {
        *map.entry(key).and_modify(|value| *value *= 2).or_insert(5) += 1;
        println!("{}", shown(&map));
        *map.entry(key).and_modify(double).or_default() = 9;
        println!("{}", shown(&map));
        let named = map.entry(key + 1).and_modify(|value| *value += 1).or_insert(3);
        *named += 10;
        *named *= 2;
        println!("{}", shown(&map));
        let read = *map.entry(key).and_modify(|value| *value += 4).or_insert_with(ten);
        println!("{read} {}", map.entry(7).and_modify(double).or_insert(1));
    }
    let sum = *map.entry(1).and_modify(double).or_insert(0) + *map.entry(1).and_modify(double).or_insert(0);
    println!("{sum}");
    if *map.entry(1).and_modify(|value| *value += 1).or_insert(0) % 2 == 1
        && *map.entry(9).and_modify(double).or_insert(2) == 2
        || *map.entry(9).and_modify(double).or_insert(2) == 4
    {
        println!("{}", shown(&map));
    }
    let start = 9;
    match start {
        value if value == *map.entry(9).and_modify(|value| *value += 1).or_insert(2) => println!("equal"),
        value => println!("{value} {}", map[&9]),
    }
}

pub fn values_of_every_kind() {
    let mut texts: HashMap<u8, String> = HashMap::new();
    let mut lists: HashMap<u8, Vec<u8>> = HashMap::new();
    let mut stats: HashMap<u8, Stats> = HashMap::new();
    let mut shapes = HashMap::new();
    let mut options = HashMap::new();
    let mut boxes: HashMap<u8, Box<u8>> = HashMap::new();
    let mut maps: HashMap<u8, HashMap<u8, u32>> = HashMap::new();
    let mut sets: HashMap<u8, HashSet<u8>> = HashMap::new();
    let mut tuples = HashMap::new();
    for number in vec![0u8, 1, 2, 3, 4] {
        let key = number % 2;
        texts.entry(key).and_modify(|text| text.push('!')).or_default().push_str("a");
        lists.entry(key).and_modify(|list| list.push(number)).or_insert(vec![9]).push(number);
        lists.entry(key).and_modify(|list| *list = vec![number; 2]);
        stats
            .entry(key)
            .and_modify(|stats| {
                stats.count += 1;
                stats.lines.push(stats.count);
                stats.name += "n";
                stats.by_size.entry(number).and_modify(double).or_insert(1);
                stats.best = Some(stats.count);
            })
            .or_default()
            .count += 1;
        let shape = shapes
            .entry(key)
            .and_modify(|shape| match shape {
                Shape::Dot(size) => *shape = Shape::Line { from: *size, points: vec![number] },
                Shape::Line { from, points } => {
                    *from += 1;
                    points.push(number);
                }
            })
            .or_insert(Shape::Dot(number));
        if let Shape::Line { points, .. } = shape {
            points.push(20);
        }
        options
            .entry(key)
            .and_modify(|option| {
                if let Some(value) = option {
                    *value += 1;
                } else {
                    *option = Some(number);
                }
            })
            .or_insert(None);
        **boxes.entry(key).and_modify(|boxed| **boxed += 1).or_insert(Box::new(number)) += 10;
        boxes.entry(key).and_modify(|boxed| *boxed = Box::new(**boxed + 20));
        maps.entry(key).and_modify(|map| { map.insert(number, 1); }).or_default().insert(20, 1);
        sets.entry(key).and_modify(|set| set.retain(|member| *member != 20)).or_default().insert(number + 18);
        tuples
            .entry(key)
            .and_modify(|(count, list): &mut (u8, Vec<u8>)| {
                *count += 1;
                list.push(*count);
            })
            .or_insert((0, Vec::new()));
    }
    println!("{}\n{}", shown(&texts), shown(&lists));
    println!("{} {:?}", stats[&0].count, stats[&0].lines);
    println!("{} {:?} {}", stats[&0].name, stats[&0].best, shown(&stats[&0].by_size));
    println!("{}\n{}", shown(&shapes), shown(&options));
    println!("{}\n{}", shown(&boxes), shown(&tuples));
    println!("{} {}", shown(&maps[&0]), shown(&maps[&1]));
    println!("{} {}", sets[&0].len(), sets[&0].contains(&20));
}

pub fn order_of_calls() {
    let mut map: HashMap<u8, u32> = HashMap::new();
    let mut maps = vec![HashMap::new()];
    let mut trace = Vec::new();
    for _ in 0..2 {
        map.entry(traced(&mut trace, 1, 1))
            .and_modify(|value| {
                *value += 1;
                trace.push(2);
            })
            .or_insert(traced(&mut trace, 3, 5));
        map.entry(traced(&mut trace, 4, 2))
            .and_modify({
                trace.push(5);
                double
            })
            .and_modify({
                trace.push(6);
                |value: &mut u32| *value += 1
            })
            .or_insert_with({
                trace.push(7);
                ten
            });
        *map.entry(traced(&mut trace, 8, 3))
            .and_modify(|_| trace.push(9))
            .or_default() += 4;
        map.entry(traced(&mut trace, 10, 7)).and_modify(|_| trace.push(11));
        map.entry(traced(&mut trace, 12, 3))
            .and_modify(|value| trace.push(*value))
            .and_modify(double);
        let read = *maps[traced(&mut trace, 14, 0)].entry(1).and_modify(double).or_insert(2);
        trace.push(read);
        println!("{trace:?} {}", shown(&map));
        trace.clear();
    }
}

pub fn changed_operands() {
    let mut maps = vec![HashMap::new(), HashMap::new()];
    let mut index = 0;
    let mut key = 0;
    let mut total = 1;
    for _ in 0..3 {
        maps[index]
            .entry(key)
            .and_modify(|value| {
                *value += 1;
                index = 1;
                key += 1;
                total += *value;
            })
            .or_insert(total);
        println!("{index} {key} {total} {} {}", shown(&maps[0]), shown(&maps[1]));
        index = 0;
        maps[index].entry(key).and_modify(|value| {
            *value += total;
            index = 1;
            key = 0;
        });
        println!("{index} {key} {total} {} {}", shown(&maps[0]), shown(&maps[1]));
    }
    let mut map = maps.remove(0);
    let sum = total
        + *map
            .entry(key)
            .and_modify(|value| {
                total += 1;
                *value += total;
            })
            .or_insert(1)
        + total;
    println!("{sum} {total} {}", shown(&map));
    let both = (total, map.len(), *map.entry(9).and_modify(|_| total = 0).or_insert(total), total);
    let after = (total, map.len(), *map.entry(9).and_modify(|_| total = 0).or_insert(total), total);
    println!("{both:?} {after:?}");
    let found: Vec<u32> = (0..3u8)
        .map(|key| *map.entry(key).and_modify(|value| *value += u32::MIN + 1).or_insert(8))
        .collect();
    println!("{found:?} {}", shown(&map));
}

fn pushed(map: &mut HashMap<u8, Vec<u8>>, last: Option<u8>) -> Option<usize> {
    map.entry(1).and_modify(|list| list.push(9)).or_default().push(last?);
    Some(map[&1].len())
}

fn inserted(map: &mut HashMap<u8, u32>, value: Option<u32>) -> Option<u32> {
    let value = map.entry(1).and_modify(|value| *value += 1).or_insert(value?);
    *value += 1;
    Some(*value)
}

pub fn early_ends() {
    let mut lists = HashMap::new();
    let mut numbers = HashMap::new();
    for given in vec![None, Some(1), None, Some(2)] {
        println!("{:?} {}", pushed(&mut lists, given), shown(&lists));
        println!("{:?} {}", inserted(&mut numbers, given.map(|value| value as u32)), shown(&numbers));
    }
    for limit in vec![3, 30] {
        numbers.entry(1).and_modify(|value| {
            *value += 5;
            if *value < limit {
                return;
            }
            *value = 0;
        });
        println!("{}", shown(&numbers));
    }
}

impl Log {
    fn count(&mut self, word: &str) -> u32 {
        let trace = &mut self.trace;
        *self
            .counts
            .entry(word.to_string())
            .and_modify(|count| {
                *count += 1;
                trace.push(*count);
            })
            .or_insert(1)
    }
}

fn changed<K: Eq + Hash + Clone, V: Clone>(map: &mut HashMap<K, V>, key: &K, value: &V, change: impl Fn(&mut V)) {
    map.entry(key.clone()).and_modify(change).or_insert(value.clone());
}

fn raised(map: &mut HashMap<u8, u32>, key: &u8, change: impl FnMut(&mut u32)) -> u32 {
    let value = map.entry(*key).and_modify(change).or_insert(1);
    *value += 1;
    *value
}

impl Entries {
    fn entry(mut self, value: u32) -> Entries {
        self.values.push(value);
        self
    }

    fn and_modify(mut self, change: impl Fn(&mut u32)) -> Entries {
        for index in 0..self.values.len() {
            change(&mut self.values[index]);
        }
        self
    }

    fn or_insert(self, value: u32) -> usize {
        self.values.len() + value as usize
    }
}

pub fn places() {
    let mut log = Log::default();
    for word in vec!["a", "bc", "a", "a"] {
        println!("{}", log.count(word));
        log.boxed.entry(word.len() as u8).and_modify(|value| *value += 1).or_insert(1);
        let boxed = &mut log.boxed;
        boxed.entry(1).and_modify(double);
    }
    println!("{} {} {:?}", log.counts.len(), shown(&log.boxed), log.trace);
    let mut outer: HashMap<u8, HashMap<u8, u32>> = HashMap::new();
    for key in 0..4u8 {
        outer.entry(key % 2).or_default().entry(1).and_modify(double).or_insert(3);
        outer.entry(1).and_modify(|map| { map.entry(2).and_modify(double).or_insert(1); });
        if let Some(map) = outer.get_mut(&1) {
            map.entry(1).and_modify(|value| *value += 1);
        }
    }
    outer.get_mut(&0).unwrap().entry(1).and_modify(double);
    println!("{} {}", shown(&outer[&0]), shown(&outer[&1]));
    let mut words = HashMap::new();
    let word = "k".to_string();
    changed(&mut words, &word, &1, |value| *value += 1);
    changed(&mut words, &word, &1, |value| *value += 1);
    let last = words.entry(word).and_modify(|value| *value += 5).or_insert(0);
    println!("{last}");
    let mut map = HashMap::new();
    for key in vec![1, 2, 1] {
        let mut runs = 0;
        let value = raised(&mut map, &key, |value| {
            *value *= 2;
            runs += 1;
        });
        println!("{value} {runs} {}", shown(&map));
    }
}

pub fn boxes_beside_changes() {
    let mut boxes: HashMap<u8, Box<u32>> = HashMap::new();
    for _ in 0..2 {
        let changed = (
            **boxes.entry(1).or_default(),
            **boxes.entry(1).and_modify(|boxed| **boxed += 1).or_default(),
            {
                boxes.entry(1).and_modify(|boxed| **boxed += 1);
                **boxes.entry(1).or_default() += 1;
                3
            },
            *boxes[&1],
        );
        println!("{changed:?}");
        let is_changed = **boxes.entry(1).or_default() + 1 == **boxes.entry(1).and_modify(|boxed| **boxed += 1).or_default();
        println!("{is_changed}");
    }
}

pub fn own_methods() {
    let entries = Entries { values: Vec::new() };
    println!("{}", entries.clone().entry(1).and_modify(|value| *value += 1).or_insert(4));
    let more = entries.entry(1).entry(2).and_modify(double).and_modify(|value| *value += 1);
    more.clone().entry(5).and_modify(double);
    println!("{:?}", more.values);
}

pub fn division_by_zero(divisor: u32, is_there: bool) {
    let mut map = HashMap::new();
    if is_there {
        map.insert(1, 8);
    }
    map.entry(1).and_modify(|value| *value /= divisor).or_insert(1);
}

pub fn overflow(value: u8) {
    let mut map = HashMap::new();
    map.insert(1, value);
    map.entry(1).and_modify(|value| *value += 1);
}
