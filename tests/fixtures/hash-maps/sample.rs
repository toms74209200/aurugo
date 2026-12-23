use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Kind {
    Plain,
    Named(String),
    At { x: i8, y: i8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    Red,
    Green,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Place {
    pub name: String,
    pub floor: Option<u8>,
    pub inside: Option<&'static Place>,
}

pub struct Index {
    pub name: String,
    pub lines: HashMap<String, Vec<u32>>,
}

pub fn empty() -> HashMap<u8, bool> {
    HashMap::new()
}

pub fn by_its_path() -> std::collections::HashMap<u8, u8> {
    let mut a = std::collections::HashMap::new();
    a.insert(1, 2);
    a
}

pub fn inserted(a: u8) -> HashMap<u8, u8> {
    let mut b = HashMap::new();
    b.insert(a, 1);
    b.insert(3, 2);
    b.insert(a / 2, 3);
    b
}

pub fn replaced(a: u8) -> Option<u8> {
    let mut b = HashMap::new();
    b.insert(1, 10);
    b.insert(a, 20)
}

pub fn values_of_changes(a: u8) -> Vec<Option<u8>> {
    let mut b = HashMap::new();
    let first = b.insert(a, 1);
    vec![first, b.insert(a, 2), b.remove(&a), b.remove(&a), b.insert(a, 3)]
}

pub fn removed(a: &str) -> HashMap<String, u8> {
    let mut b = HashMap::new();
    b.insert("a".to_string(), 1);
    b.insert("b".to_string(), 2);
    b.remove(a);
    b.remove(&"c".to_string());
    b
}

pub fn found(a: &HashMap<String, u8>, b: &str) -> u8 {
    match a.get(b) {
        Some(c) => *c,
        None => 77,
    }
}

pub fn found_by_string(a: &HashMap<String, u8>, b: &String) -> bool {
    a.contains_key(b) && a[b] > 1
}

pub fn entry(a: &HashMap<String, u8>, b: &str) -> u8 {
    a[b]
}

pub fn by_number(a: &HashMap<i32, i32>, b: i32) -> i32 {
    a[&b] + a[&-1] + a[&(b - 1)]
}

pub fn sizes(a: u8) -> Vec<usize> {
    let mut b = HashMap::new();
    let mut sizes = vec![b.len()];
    b.insert(a, a);
    b.insert(1, 1);
    sizes.push(b.len());
    b.clear();
    sizes.push(b.len());
    if b.is_empty() {
        sizes.push(9);
    }
    b.insert(1, 1);
    if !b.is_empty() {
        sizes.push(b.len());
    }
    sizes
}

pub fn sizes_between_changes(a: u8) -> Vec<usize> {
    let mut b: HashMap<u8, u8> = HashMap::new();
    b.insert(1, 1);
    let r = &b;
    vec![
        r.len(),
        {
            b.insert(a, 1);
            b.len()
        },
        {
            b.remove(&1);
            b.len()
        },
        b.len(),
    ]
}

pub fn sums(a: &HashMap<u8, u8>) -> Vec<u16> {
    let mut keys = 0;
    let mut values = 0;
    let mut turns = 0;
    for (key, value) in a {
        for _ in 0..*key {
            keys += 1;
        }
        for _ in 0..*value {
            values += 1;
        }
    }
    for (key, _) in a {
        for _ in 0..*key {
            keys += 1;
        }
    }
    for (_, value) in a {
        for _ in 0..*value {
            values += 1;
        }
    }
    for (_, _) in a {
        turns += 1;
    }
    vec![keys, values, turns]
}

pub fn halved(a: HashMap<u8, u8>) -> HashMap<u8, u8> {
    let mut b = HashMap::new();
    for (key, mut value) in a {
        value /= 2;
        b.insert(key, value);
    }
    b
}

pub fn above(a: &HashMap<u8, u8>, limit: u8) -> bool {
    'search: for (_, value) in a {
        if *value <= limit {
            continue 'search;
        }
        return true;
    }
    false
}

pub fn count(a: &[&str]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in a {
        let before = match counts.get(*word) {
            Some(count) => *count,
            None => 0,
        };
        counts.insert(word.to_string(), before + 1);
    }
    counts
}

pub fn count_of_borrowed(a: &[&'static str]) -> HashMap<&'static str, usize> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in a {
        if counts.contains_key(word) {
            counts.insert(*word, counts[word] + 1);
        } else {
            counts.insert(*word, 1);
        }
    }
    counts
}

pub fn indexed(a: &Vec<Vec<String>>) -> Index {
    let mut index = Index {
        name: "words".to_string(),
        lines: HashMap::new(),
    };
    let mut line = 0;
    for words in a {
        line += 1;
        for word in words {
            let mut lines = match index.lines.remove(word) {
                Some(lines) => lines,
                None => Vec::new(),
            };
            lines.push(line);
            index.lines.insert(word.clone(), lines);
        }
    }
    index
}

pub fn of_kinds(a: Kind) -> Vec<u8> {
    let mut b = HashMap::new();
    b.insert(Kind::Plain, 1);
    b.insert(Kind::Named("a".to_string()), 2);
    let old = b.insert(Kind::At { x: 1, y: -1 }, 3);
    let removed = b.remove(&Kind::Plain);
    let found = match b.get(&a) {
        Some(c) => *c,
        None => 0,
    };
    b.insert(a, 4);
    vec![found, b[&Kind::Named("a".to_string())], if b.contains_key(&Kind::Plain) { 1 } else { 0 }]
}

pub fn of_colors(a: Color) -> Option<u8> {
    let mut b = HashMap::new();
    b.insert(Color::Red, 1);
    b.remove(&a);
    b.insert(a, 5);
    b.remove(&Color::Red)
}

pub fn to_kinds(a: Color) -> HashMap<Color, Kind> {
    let mut b = HashMap::new();
    let old = b.insert(a, Kind::Plain);
    let older = b.insert(Color::Green, Kind::Named("b".to_string()));
    b
}

pub fn of_places(a: Place, b: &Place) -> bool {
    let mut c = HashMap::new();
    c.insert(a, true);
    c.contains_key(b)
}

pub fn of_options(a: Option<Result<u8, bool>>) -> usize {
    let mut b = HashMap::new();
    b.insert(None, 1u8);
    b.insert(Some(Ok(1)), 1);
    b.insert(Some(Err(true)), 1);
    b.insert(a, 1);
    b.len()
}

pub fn nested(a: u8) -> HashMap<u8, HashMap<u8, Vec<u8>>> {
    let mut b = HashMap::new();
    let mut c = HashMap::new();
    c.insert(a, vec![a, 1]);
    b.insert(1, c.clone());
    c.insert(2, vec![]);
    b.insert(2, c);
    b
}

pub fn in_a_vec(a: usize, b: u8) -> Vec<HashMap<u8, u8>> {
    let mut maps = vec![HashMap::new(); 2];
    maps[a].insert(b, 1);
    maps[a].insert({
        maps_used(b)
    }, b / 2);
    let old = maps[1].remove(&b);
    maps[0].clear();
    maps
}

fn maps_used(a: u8) -> u8 {
    a + 1
}

pub fn first_of_many(a: &HashMap<u8, Vec<u8>>, b: u8) -> u8 {
    a[&b][0]
}
