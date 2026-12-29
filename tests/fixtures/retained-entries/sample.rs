use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Dot(u8),
    Line { from: u8, points: Vec<u8> },
    Empty,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats {
    count: u32,
    lines: Vec<u32>,
    name: String,
    by_size: HashMap<u8, u32>,
    best: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Token {
    Number(u8),
    Word(String),
}

pub struct Cache {
    entries: HashMap<String, Stats>,
    seen: HashSet<u8>,
    limit: u32,
    removed: u32,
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

fn members(set: &HashSet<u8>) -> Vec<u8> {
    let mut found = Vec::new();
    for member in 0..=20 {
        if set.contains(&member) {
            found.push(member);
        }
    }
    found
}

fn numbered(count: u8) -> HashMap<u8, u32> {
    let mut map = HashMap::new();
    for key in 0..count {
        map.insert(key, key as u32 * 3);
    }
    map
}

fn raised(key: &u8, value: &mut u32) -> bool {
    *value += *key as u32;
    *value % 2 == 0
}

fn is_odd(member: &u8) -> bool {
    member % 2 == 1
}

fn retain_entries(name: &str) -> String {
    format!("the program's own {name}")
}

pub fn numbers() {
    let mut map = numbered(9);
    let limit = 10;
    map.retain(|key, value| *key != 1 && *value > limit - 5);
    println!("{}", shown(&map));
    map.retain(|&key, value| {
        *value += 1;
        key != 3
    });
    println!("{}", shown(&map));
    map.retain(raised);
    println!("{}", shown(&map));
    map.retain(|_, value| {
        *value = 7;
        true
    });
    println!("{} {}", shown(&map), retain_entries("function"));
    map.retain(|_, _| false);
    println!("{}", map.is_empty());
    map.retain(|_, _| true);
    println!("{}", map.len());
}

pub fn order_of_calls() {
    let mut map = numbered(12);
    let mut of_loop = Vec::new();
    for (key, value) in &map {
        of_loop.push((*key, *value));
    }
    let mut calls = Vec::new();
    map.retain(|key, value| {
        calls.push((*key, *value));
        *value += 1;
        *key % 3 != 0
    });
    println!("{} {}", calls.len(), calls == of_loop);
    let mut left = Vec::new();
    for (key, value) in &map {
        left.push((*key, *value - 1));
    }
    calls.retain(|(key, _)| key % 3 != 0);
    println!("{} {}", left.len(), left == calls);
    let mut set = HashSet::new();
    for member in 0..12 {
        set.insert(member);
    }
    let mut of_loop = Vec::new();
    for member in &set {
        of_loop.push(*member);
    }
    let mut calls = Vec::new();
    set.retain(|member| {
        calls.push(*member);
        is_odd(member)
    });
    println!("{} {} {:?}", calls.len(), calls == of_loop, members(&set));
}

pub fn texts() {
    let mut map = HashMap::new();
    for (key, text) in vec![(1, "a"), (2, "bb"), (3, "ccc"), (4, "")] {
        map.insert(key, text.to_string());
    }
    let mut lengths = 0;
    map.retain(|key, text| {
        if text.is_empty() {
            return false;
        }
        text.push('!');
        if *key == 2 {
            *text = format!("<{text}>");
        }
        lengths += text.len();
        !text.starts_with('c')
    });
    println!("{} {lengths}", shown(&map));
}

pub fn vectors() {
    let mut map: HashMap<u8, Vec<u8>> = HashMap::new();
    for key in 0..5 {
        map.entry(key).or_default().extend(0..key);
    }
    let before = map.clone();
    map.retain(|key, values| {
        values.push(*key + 10);
        values[0] += 1;
        values.retain(|value| *value != 2);
        values.len() != 2
    });
    println!("{}\n{}", shown(&map), shown(&before));
    map.retain(|&key, values| {
        if key == 4 {
            *values = vec![key; 2];
        } else {
            values.clear();
        }
        true
    });
    println!("{}", shown(&map));
}

pub fn structs() {
    let mut map: HashMap<u8, Stats> = HashMap::new();
    for key in 0..5 {
        map.entry(key).or_default().count = key as u32;
    }
    map.retain(|key, stats| {
        stats.count += 1;
        stats.lines.push(stats.count);
        stats.name += "n";
        *stats.by_size.entry(*key).or_insert(0) += 2;
        let best = &mut stats.best;
        *best = Some(stats.count);
        stats.count != 3
    });
    println!("{}", shown(&map));
    map.retain(|key, Stats { count, lines, by_size, .. }| {
        *count *= 2;
        lines.push(*count);
        by_size.retain(|size, _| size == key && *size != 1);
        *count < 10
    });
    println!("{}", shown(&map));
    map.retain(|key, stats| {
        match key {
            0 => *stats = Stats::default(),
            1 => stats.lines = Vec::new(),
            _ => stats.best = None,
        }
        true
    });
    println!("{}", shown(&map));
}

pub fn enums() {
    let mut map = HashMap::new();
    map.insert(1, Shape::Dot(1));
    map.insert(2, Shape::Line { from: 2, points: vec![2] });
    map.insert(3, Shape::Empty);
    map.insert(4, Shape::Dot(9));
    let mut dots = 0;
    map.retain(|key, shape| {
        match shape {
            Shape::Dot(size) => {
                *size += 1;
                dots += 1;
                if *size > 9 {
                    return false;
                }
            }
            Shape::Line { from, points } => {
                *from += *key;
                points.push(*from);
            }
            Shape::Empty => *shape = Shape::Dot(*key),
        }
        true
    });
    println!("{} {dots}", shown(&map));
    map.retain(|_, shape| matches!(shape, Shape::Dot(size) if *size > 2));
    println!("{}", shown(&map));
}

pub fn options() {
    let mut map = HashMap::new();
    for key in 0..5u8 {
        map.insert(key, if key % 2 == 0 { Some(key) } else { None });
    }
    map.retain(|key, option| {
        if let Some(value) = option {
            *value += 1;
        } else {
            *option = Some(*key * 10);
        }
        option.is_some_and(|value| value != 3)
    });
    println!("{}", shown(&map));
}

pub fn boxes() {
    let mut map = HashMap::new();
    for key in 0..4u8 {
        map.insert(key, Box::new(key));
    }
    let before = map.clone();
    map.retain(|key, boxed| {
        **boxed += 1;
        if *key == 2 {
            *boxed = Box::new(20);
        }
        **boxed != 1
    });
    println!("{} {}", shown(&map), shown(&before));
}

pub fn tuples() {
    let mut map = HashMap::new();
    for key in 0..4u8 {
        map.insert((key, key + 1), (key, vec![key]));
    }
    let mut sum = 0;
    map.retain(|(first, second), (number, list)| {
        *number += 1;
        list.push(*number);
        sum += first * second;
        list.len() == 2 && *number != 2
    });
    println!("{sum} {:?} {:?} {:?}", map[&(0, 1)], map.get(&(1, 2)), map[&(3, 4)]);
}

pub fn nested() {
    let mut map: HashMap<u8, HashMap<u8, u32>> = HashMap::new();
    let mut sets: HashMap<u8, HashSet<u8>> = HashMap::new();
    for number in 0..9 {
        map.entry(number % 3).or_default().insert(number, 1);
        sets.entry(number % 3).or_default().insert(number);
    }
    map.retain(|outer, inner| {
        inner.retain(|key, value| {
            *value += *key as u32;
            *key != *outer
        });
        inner.insert(20, 0);
        *outer != 1
    });
    println!("{} {} {}", map.len(), shown(&map[&0]), shown(&map[&2]));
    map.get_mut(&0).unwrap().retain(|_, value| {
        *value += 1;
        *value > 4
    });
    map.entry(7).or_default().retain(|_, _| true);
    println!("{} {}", shown(&map[&0]), map[&7].len());
    sets.retain(|key, set| {
        set.retain(|member| *member != 8 && member != key);
        set.len() == 2
    });
    if let Some(set) = sets.get_mut(&1) {
        set.retain(|member| *member < 6);
    }
    println!("{} {:?} {:?}", sets.len(), members(&sets[&0]), members(&sets[&1]));
    let mut boxed = Box::new(numbered(4));
    let mut list = vec![numbered(3), numbered(5)];
    boxed.retain(|key, _| *key > 1);
    let index = 1;
    list[index].retain(|key, _| *key > 2);
    println!("{} {} {}", shown(&boxed), shown(&list[0]), shown(&list[1]));
}

pub fn keys() {
    let mut tokens = HashMap::new();
    let mut set = HashSet::new();
    for (number, text) in vec![(1, "a"), (2, "bc"), (3, "d")] {
        tokens.insert(Token::Number(number), 1);
        tokens.insert(Token::Word(text.to_string()), 2);
        set.insert(text.to_string());
    }
    let mut kept = 0;
    tokens.retain(|token, value| {
        *value += 1;
        let is_kept = match token {
            Token::Number(number) => *number > 1,
            Token::Word(text) => text.len() == 1,
        };
        kept += is_kept as u32;
        is_kept
    });
    println!("{} {kept} {:?}", tokens.len(), tokens[&Token::Word("a".to_string())]);
    println!("{:?}", tokens.get(&Token::Number(1)));
    set.retain(|text| text != "a");
    println!("{} {}", set.len(), set.contains("bc"));
}

impl Cache {
    fn thin(&mut self, others: &HashMap<u8, u32>) -> u32 {
        let before = self.entries.len();
        let limit = self.limit;
        self.entries.retain(|name, stats| {
            stats.count += others.get(&(name.len() as u8)).copied().unwrap_or(0);
            self.removed += (stats.count > limit) as u32;
            stats.count <= limit
        });
        self.seen.retain(|member| !others.contains_key(member));
        (before - self.entries.len()) as u32
    }
}

pub fn fields() {
    let mut cache = Cache { entries: HashMap::new(), seen: HashSet::new(), limit: 8, removed: 0 };
    for name in vec!["a", "bb", "ccc"] {
        cache.entries.entry(name.to_string()).or_default().count = 1;
        cache.seen.insert(name.len() as u8 * 2);
    }
    let removed = cache.thin(&numbered(5));
    println!("{removed} {} {} {:?}", cache.removed, cache.entries.len(), members(&cache.seen));
    let sum = cache.entries["bb"].count + cache.thin(&numbered(3));
    println!("{sum} {}", cache.entries["a"].count);
}

fn retained<K: Eq + Hash, V>(map: &mut HashMap<K, V>, keep: impl FnMut(&K, &mut V) -> bool) -> usize {
    map.retain(keep);
    map.len()
}

fn thinned<T: Eq + Hash + Clone>(set: &mut HashSet<T>, removed: &mut Vec<T>, mut keep: impl FnMut(&T) -> bool) {
    set.retain(|member| {
        let is_kept = keep(member);
        if !is_kept {
            removed.push(member.clone());
        }
        is_kept
    });
}

pub fn given_closures() {
    let mut map = numbered(6);
    println!("{} {}", retained(&mut map, raised), shown(&map));
    let mut calls = 0;
    let counting = |_: &u8, value: &mut u32| {
        calls += 1;
        *value += 1;
        *value != 1
    };
    println!("{} {}", retained(&mut map, counting), shown(&map));
    println!("{calls}");
    let least = 2;
    let above = move |member: &u8| *member > least;
    let mut set = HashSet::new();
    for member in 0..5 {
        set.insert(member);
    }
    let mut removed = Vec::new();
    thinned(&mut set, &mut removed, above);
    println!("{:?} {}", members(&set), removed.len());
    set.retain(above);
    set.retain(is_odd);
    println!("{:?}", members(&set));
}

pub fn operands() {
    let mut map = numbered(4);
    let mut total = 5;
    let sum = total + {
        map.retain(|_, value| {
            total += *value;
            *value > 3
        });
        total
    } + total;
    println!("{sum} {}", map.len());
    let length = map.len();
    let both = (length, map.len(), { map.retain(|key, _| *key == 3); map.len() }, map.len());
    println!("{both:?}");
    let mut set = HashSet::new();
    set.insert(1);
    set.insert(2);
    let mut left = 0;
    if set.len() == 2 && { set.retain(|member| { left += 1; *member == 2 }); left == 2 } && set.len() == 1 {
        println!("one of {left} is left");
    }
    let found = match left {
        2 if { set.retain(|_| false); set.is_empty() } => "none",
        _ => "some",
    };
    println!("{found}");
    let mut maps = vec![numbered(3), numbered(3)];
    let mut index = 0;
    maps[index].retain(|_, _| {
        index = 1;
        false
    });
    println!("{index} {} {}", maps[0].len(), maps[1].len());
    let mut lists = numbered(3);
    let thinned: Vec<usize> = (0..3u8)
        .map(|removed| {
            lists.retain(|key, _| *key != removed);
            lists.len()
        })
        .collect();
    println!("{thinned:?}");
}

pub fn division_by_zero(divisor: u32) {
    let mut map = numbered(3);
    map.retain(|_, value| {
        *value /= divisor;
        true
    });
}

pub fn overflow(member: u8) {
    let mut set = HashSet::new();
    set.insert(member);
    set.retain(|member| *member + 1 > 0);
}
