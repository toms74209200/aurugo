use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Token {
    End,
    Number(u8),
    Word { text: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    lines: Vec<u32>,
    count: u32,
}

fn counts() -> HashMap<u8, u32> {
    (0..9u8).map(|n| (n * 7 % 11, (n as u32) * 3 % 7)).collect()
}

fn traced(what: &str, number: usize) -> usize {
    println!("  {what} {number}");
    number
}

fn have_one_order<K: Clone + Eq + Hash + Debug, V: Clone + PartialEq + Debug>(
    map: &HashMap<K, V>,
) -> bool {
    let keys: Vec<K> = map.keys().cloned().collect();
    let values: Vec<V> = map.values().cloned().collect();
    let mut looped = Vec::new();
    for (key, value) in map {
        looped.push((key.clone(), value.clone()));
    }
    let mut from_keys = Vec::new();
    for key in map.keys() {
        from_keys.push((key.clone(), map[key].clone()));
    }
    let entries: Vec<(K, V)> = map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let paired: Vec<(K, V)> = keys.into_iter().zip(values).collect();
    let shown: Vec<String> = map.iter().map(|(k, v)| format!("{k:?}: {v:?}")).collect();
    let shown = format!("{{{}}}", shown.join(", "));
    looped == entries && from_keys == entries && paired == entries && shown == format!("{map:?}")
}

pub fn one_order() {
    let mut map = counts();
    println!("{}", have_one_order(&map));
    println!(
        "{}",
        map.keys().zip(map.values()).all(|(k, v)| map[k] == *v)
    );
    let copy = map.clone();
    println!(
        "{}",
        map.iter()
            .zip(copy.iter())
            .all(|((a, b), (c, d))| a == c && b == d)
    );
    let before: Vec<u8> = map.keys().copied().filter(|key| *key != 7).collect();
    map.remove(&7);
    println!(
        "{} {}",
        before == map.keys().copied().collect::<Vec<_>>(),
        have_one_order(&map)
    );
    let texts: HashMap<String, Option<char>> = map
        .iter()
        .map(|(key, value)| (format!("k{key}"), if *value > 3 { Some('a') } else { None }))
        .collect();
    println!("{}", have_one_order(&texts));
    let pairs: HashMap<(u8, bool), Vec<u32>> = map
        .iter()
        .map(|(&key, &value)| ((key, value > 2), vec![value]))
        .collect();
    println!("{}", have_one_order(&pairs));
}

pub fn consumed() {
    let map = counts();
    println!("{} {}", map.keys().count(), map.iter().count());
    println!("{:?} {:?}", map.keys().max(), map.values().min());
    println!("{:?}", map.keys().copied().max());
    println!("{}", map.values().sum::<u32>());
    println!("{}", map.values().map(|v| *v as u64 + 1).product::<u64>());
    println!("{}", map.keys().fold(0, |sum, key| sum + *key as u32));
    println!("{}", map.values().any(|&value| value == 6));
    println!("{}", map.values().all(|value| *value < 7));
    println!("{:?}", map.iter().find(|(key, _)| **key == 7));
    println!("{:?}", map.iter().find(|(key, _)| **key == 99));
    println!("{}", map.keys().position(|key| *key == 7).is_some());
    println!("{}", map.iter().last().is_some());
    println!("{:?}", map.iter().nth(20));
    let sizes: HashMap<&str, usize> = vec![("a", 3), ("b", 4)].into_iter().collect();
    println!("{}", sizes.values().sum::<usize>() * sizes.keys().count());
    let mut total = 0;
    map.values().for_each(|value| total += value);
    println!("{total}");
}

pub fn patterns() {
    let map = counts();
    println!("{}", map.iter().filter(|(_, n)| **n > 1).count());
    println!("{}", map.iter().filter(|&(_, n)| *n > 1).count());
    println!("{}", map.iter().filter(|&(&k, _)| k > 1).count());
    println!("{}", map.iter().filter(|e| *e.1 > 1 && e.0 < &9).count());
    println!("{}", map.iter().map(|(&k, &v)| k as u32 * v).sum::<u32>());
    println!("{}", map.iter().map(|entry| *entry.0 as u32).sum::<u32>());
    let largest = map.iter().max_by_key(|(k, v)| **v * 100 + **k as u32);
    let smallest = map.iter().min_by_key(|&(k, v)| *v * 100 + *k as u32);
    println!("{largest:?} {smallest:?}");
    let points: HashMap<Point, u8> = vec![(Point { x: 1, y: 2 }, 3), (Point { x: 4, y: 5 }, 6)]
        .into_iter()
        .collect();
    println!("{:?}", points.iter().max_by_key(|(Point { y, .. }, _)| *y));
}

pub fn loops() {
    let map = counts();
    let mut sum = 0;
    for key in map.keys() {
        sum += *key as u32;
    }
    for &value in map.values() {
        if value == 1 {
            continue;
        }
        sum += value;
    }
    println!("{sum}");
    for (key, value) in map.iter() {
        sum += *key as u32 * value;
    }
    for (_, &value) in map.iter() {
        sum += value;
    }
    println!("{sum}");
    for entry in map.iter() {
        sum += *entry.0 as u32 + entry.1;
    }
    for _ in map.iter() {
        sum += 1;
    }
    println!("{sum}");
    let mut places = 0;
    for (at, (key, value)) in map.iter().enumerate() {
        places += at * 2 + *key as usize + *value as usize;
    }
    for (at, _) in map.values().enumerate() {
        places += at;
    }
    println!("{places}");
    for (key, value) in map.keys().zip(map.values()) {
        sum += *key as u32 * value;
    }
    let boxed = Box::new(map);
    for (key, value) in boxed.iter().filter(|(key, _)| **key > 3) {
        sum += *key as u32 + value;
    }
    println!("{sum}");
    'outer: for value in boxed.values() {
        for key in boxed.keys() {
            if *key == 7 && *value == 6 {
                println!("found");
                break 'outer;
            }
        }
    }
}

pub fn lazy() {
    let map = counts();
    let keys: Vec<u8> = map.keys().copied().collect();
    let place = |key: &u8| {
        let place = keys.iter().position(|other| other == key);
        traced("key", place.unwrap())
    };
    println!("{}", map.keys().any(|key| place(key) == 2));
    println!("{}", map.iter().all(|(key, _)| place(key) < 1));
    let found = map.iter().find(|(key, _)| place(key) == 1);
    println!("{}", found.is_some());
    println!("{}", map.keys().map(place).take(2).count());
    let mut left = map.keys().map(|key| place(key) + 10);
    println!("{:?}", left.next());
    println!("{:?} {}", left.nth(1), left.count());
    let numbered = map.keys().zip(map.iter().map(|(key, _)| place(key)));
    println!("{}", numbered.take_while(|(_, at)| *at < 2).count());
}

pub fn new_targets() {
    let first = counts();
    let mut second = HashMap::new();
    second.insert(1, 100);
    let mut map = &first;
    let mut values = map.values();
    map = &second;
    println!("{}", values.next().is_some());
    println!("{} {}", values.count(), map.len());
    let sums = map.iter().map(|(key, value)| *key as u32 + value);
    map = &first;
    println!("{:?} {}", sums.max(), map.keys().count());
    let (one, two) = (1, 2);
    let mut added = &one;
    let more = map.values().map(|value| value + *added);
    added = &two;
    println!("{} {added}", more.sum::<u32>());
    let mut sum = 0;
    for (key, value) in map.iter() {
        map = &second;
        sum += *key as u32 + value;
    }
    for value in map.values() {
        map = &first;
        sum += value;
    }
    println!("{sum} {}", map.len());
    let kept: Vec<&u32> = map.values().collect();
    map = &second;
    println!("{} {}", kept.into_iter().sum::<u32>(), map.len());
}

struct Table {
    counts: HashMap<u8, u32>,
}

impl Table {
    fn counts(&self) -> &HashMap<u8, u32> {
        println!("  counts");
        &self.counts
    }

    fn total(&self) -> u32 {
        self.counts().values().sum::<u32>() + self.counts.keys().map(|key| *key as u32).sum::<u32>()
    }
}

pub fn operands() {
    let mut other = HashMap::new();
    other.insert(3, 4);
    let maps = vec![counts(), other];
    println!("{}", maps[traced("at", 1)].keys().count());
    println!(
        "{}",
        traced("before", 1) + maps[traced("at", 0)].iter().count() + traced("after", 2)
    );
    let mut at = 0;
    let pairs = maps[{
        at += 1;
        at
    }]
    .iter()
    .zip(maps[at - 1].iter());
    println!("{}", pairs.count());
    println!("{}", counts().iter().count() + counts().values().count());
    println!("{}", Table { counts: counts() }.total());
    let mut nested = HashMap::new();
    nested.insert("a", counts());
    println!("{}", nested.get("a").unwrap().values().sum::<u32>());
    println!("{}", nested["a"].iter().map(|(_, v)| *v).sum::<u32>());
    let mut map = counts();
    let parts = (
        map.values().sum::<u32>(),
        {
            map.insert(100, 1000);
            map.keys().count()
        },
        map.values().sum::<u32>(),
        map.remove(&100),
        map.values().max().copied(),
    );
    println!("{parts:?}");
}

pub fn sources() {
    let map = counts();
    let mut other = HashMap::new();
    other.insert(7, 1000);
    other.insert(200, 5);
    let mut lent = other.clone();
    lent.extend(map.iter());
    println!("{} {} {}", lent.len(), lent[&7] < 1000, lent[&200]);
    let mut mapped = other.clone();
    mapped.extend(map.iter().map(|(key, value)| (*key + 1, value + 1)));
    println!("{}", mapped.values().sum::<u32>());
    let mut keys: Vec<u8> = vec![1];
    keys.extend(map.keys());
    keys.extend(other.keys().copied());
    println!("{}", keys.iter().map(|key| *key as u32).sum::<u32>());
    let mut entries: Vec<(&u8, &u32)> = Vec::new();
    entries.extend(map.iter());
    println!("{}", entries.len());
    let mut distinct: HashSet<u32> = HashSet::new();
    distinct.extend(map.values());
    distinct.extend(other.values());
    println!("{}", distinct.len());
    println!("{}", map.keys().chain(other.keys()).count());
    println!("{}", map.values().chain(&vec![1, 2]).sum::<u32>());
    println!("{}", vec!['a', 'b'].iter().zip(map.iter()).count());
    let mut by_value: HashMap<u32, Vec<u8>> = HashMap::new();
    for (key, value) in map.iter() {
        by_value.entry(*value).or_default().push(*key);
    }
    println!("{:?}", by_value.values().map(|keys| keys.len()).max());
    println!("{}", by_value.values().flatten().count());
    let letters: HashMap<char, String> = "héllo".chars().map(|c| (c, c.to_string())).collect();
    println!("{}", letters.keys().collect::<String>().len());
    println!("{}", letters.values().cloned().collect::<String>().len());
    let found = map
        .iter()
        .map(|(key, value)| if *key == 7 { Err(*value) } else { Ok(*key) })
        .collect::<Result<HashSet<u8>, u32>>();
    println!("{found:?}");
}

fn most<'a>(words: &HashMap<&'a str, u8>) -> Option<&'a str> {
    let most = words.iter().max_by_key(|(_, count)| **count);
    most.map(|(word, _)| *word)
}

pub fn kinds() {
    let mut tokens: HashMap<Token, Option<u8>> = HashMap::new();
    tokens.insert(Token::End, None);
    tokens.insert(Token::Number(4), Some(1));
    let text = "x".to_string();
    tokens.insert(Token::Word { text }, Some(9));
    let texts = tokens.iter().filter_map(|(token, value)| match token {
        Token::Word { text } => Some((text.clone(), *value)),
        Token::End | Token::Number(_) => None,
    });
    println!("{:?}", texts.collect::<Vec<_>>());
    println!("{}", tokens.values().flatten().count());
    let words: HashMap<&str, u8> = vec![("a", 1), ("b", 3)].into_iter().collect();
    println!(
        "{:?} {}",
        most(&words),
        words.keys().any(|word| *word == "a")
    );
    let boxes: HashMap<u8, Box<u32>> = counts().iter().map(|(k, v)| (*k, Box::new(*v))).collect();
    println!("{}", boxes.values().map(|value| **value).sum::<u32>());
    let halves: HashMap<u8, f64> = counts()
        .iter()
        .map(|(k, v)| (*k, *v as f64 / 2.0))
        .collect();
    println!("{}", halves.values().sum::<f64>());
    let mut nested: HashMap<u8, HashMap<u8, u32>> = HashMap::new();
    nested.insert(1, counts());
    nested.insert(2, counts());
    println!("{}", nested.values().flat_map(|map| map.keys()).count());
    for (key, map) in nested.iter() {
        println!("{}", *key > 0 && map.values().sum::<u32>() > 0);
    }
    let sets: HashMap<u8, HashSet<u8>> = nested
        .iter()
        .map(|(key, map)| (*key, map.keys().copied().collect()))
        .collect();
    println!("{}", sets.values().map(|set| set.len()).sum::<usize>());
}

pub fn copies() {
    let mut map = HashMap::new();
    let stats = |count: u32| Stats {
        lines: vec![count],
        count,
    };
    map.insert("a".to_string(), stats(1));
    map.insert("b".to_string(), stats(2));
    let first = map
        .values()
        .max_by_key(|stats| stats.count)
        .unwrap()
        .clone();
    let mut all: Vec<Stats> = map.values().cloned().collect();
    map.get_mut("b").unwrap().lines[0] = 70;
    map.get_mut("b").unwrap().lines.push(9);
    println!("{first:?} {:?}", map["b"]);
    all[0].lines[0] += 100;
    all[1].lines[0] += 100;
    println!("{:?} {:?}", map["a"], map["b"]);
    let lent: Vec<&Stats> = map.values().collect();
    println!(
        "{}",
        lent.iter().map(|stats| stats.lines.len()).sum::<usize>()
    );
    let longest = map.iter().max_by_key(|(_, stats)| stats.lines.len());
    let longest = longest.map(|(key, stats)| (key.clone(), stats.clone()));
    map.clear();
    println!("{longest:?} {:?}", map.iter().next());
}

pub fn changed_between() {
    let mut map = counts();
    let mut taken = 0;
    while let Some(key) = map.keys().next().copied() {
        taken += map.remove(&key).unwrap();
    }
    println!("{taken} {}", map.len());
    map = counts();
    for (key, value) in map.iter() {
        if *value > 5 {
            let key = *key;
            map.remove(&key);
            break;
        }
    }
    println!("{}", map.len());
    let small: Vec<u8> = map
        .iter()
        .filter(|(_, value)| **value < 2)
        .map(|(key, _)| *key)
        .collect();
    for key in &small {
        map.remove(key);
    }
    println!("{} {:?}", small.len(), map.values().min());
}

pub fn known_later() {
    let mut map = HashMap::new();
    let count = map.keys().count() + map.iter().count();
    map.insert("a", 1);
    let total: i64 = map.values().sum();
    println!("{count} {total}");
    let mut words = HashMap::new();
    for word in "a b a".split_whitespace() {
        *words.entry(word).or_insert(0) += 1;
    }
    let most = words.iter().max_by_key(|(_, count)| **count);
    println!("{most:?} {}", words.values().sum::<usize>());
}

struct Shelf {
    books: HashMap<u8, u32>,
}

impl Shelf {
    fn keys(&self) -> usize {
        self.books.keys().count() * 100
    }

    fn values(&self, more: u32) -> u32 {
        self.books.values().sum::<u32>() + more
    }

    fn iter(&self) -> Vec<u8> {
        vec![1, 2]
    }
}

fn values_of_map(entries_of: &HashMap<u8, u32>) -> usize {
    entries_of.values().count() + entries_of.iter().count()
}

pub fn own_methods() {
    let shelf = Shelf { books: counts() };
    println!("{} {} {:?}", shelf.keys(), shelf.values(1), shelf.iter());
    println!("{}", values_of_map(&shelf.books));
}

struct View<'a> {
    counts: &'a HashMap<u8, u32>,
    seen: Vec<&'a u32>,
}

impl<'a> View<'a> {
    fn largest(&self) -> Option<(&'a u8, &'a u32)> {
        self.counts.iter().max_by_key(|(key, _)| **key)
    }

    fn see(&mut self, least: u32) -> usize {
        self.seen = self
            .counts
            .values()
            .filter(|value| **value > least)
            .collect();
        self.seen.len()
    }
}

pub fn places() {
    let map = counts();
    let seen = Vec::new();
    let counts = &map;
    let mut view = View { counts, seen };
    println!("{:?} {}", view.largest(), view.see(2));
    println!("{}", view.seen.iter().map(|value| **value).sum::<u32>());
    let mut calls = 0;
    let mut count = |map: &HashMap<u8, u32>| {
        calls += 1;
        map.keys().count()
    };
    println!("{}", count(&map) + count(&map));
    println!("{calls}");
}

pub fn total(factor: u8) {
    let map: HashMap<u8, u8> = vec![(1, factor), (2, factor)].into_iter().collect();
    println!("{}", map.values().sum::<u8>());
}
