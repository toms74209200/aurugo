use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    Red,
    Green,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Shape {
    Dot,
    Line(u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i8,
    pub y: i8,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stats {
    pub count: usize,
    pub names: Vec<String>,
    pub by_size: HashMap<u8, usize>,
    pub text: String,
    pub boxed: Box<u8>,
}

impl Stats {
    fn record(&mut self, name: &str) {
        self.count += 1;
        self.names.push(name.to_string());
    }

    fn next(&mut self) -> usize {
        self.count += 1;
        self.count
    }
}

#[derive(Debug, PartialEq)]
pub struct Loud {
    pub value: u8,
}

impl Default for Loud {
    fn default() -> Self {
        print!("default ");
        Loud { value: 3 }
    }
}

impl Loud {
    fn raised(&mut self, by: u8) -> u8 {
        self.value += by;
        self.value
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Light {
    Off,
    On(u8),
}

impl Light {
    fn turn(&mut self) {
        *self = match self {
            Light::Off => Light::On(1),
            Light::On(_) => Light::Off,
        };
    }
}

#[derive(Debug, Default)]
pub struct Tree {
    pub branches: HashMap<char, Tree>,
    pub words: usize,
}

impl Tree {
    fn insert(&mut self, word: &str) {
        match word.chars().next() {
            None => self.words += 1,
            Some(first) => {
                self.branches.entry(first).or_default().insert(&word[first.len_utf8()..]);
            }
        }
    }
}

pub struct Words {
    pub seen: HashMap<String, u32>,
    pub last: String,
}

impl Words {
    fn add(&mut self, word: &str) -> u32 {
        self.last = word.to_string();
        *self.seen.entry(self.last.clone()).or_insert(0) += 1;
        self.seen[word]
    }
}

pub struct Shelf {
    pub names: Vec<u8>,
}

impl Shelf {
    fn entry(&self, name: u8) -> &Shelf {
        println!("entry {name}");
        self
    }

    fn or_insert(&self, name: u8) -> bool {
        self.names.contains(&name)
    }

    fn get_mut(&self, index: usize) -> Option<u8> {
        self.names.get(index).copied()
    }
}

fn t<T>(name: &str, value: T) -> T {
    print!("{name} ");
    value
}

pub fn uses() {
    let mut counts = HashMap::new();
    for word in vec!["a", "b", "a"] {
        *counts.entry(word.to_string()).or_insert(0u32) += 1;
    }
    println!("{} {}", counts["a"], counts["b"]);
    let mut groups: HashMap<usize, Vec<&str>> = HashMap::new();
    for word in vec!["a", "bb", "c", "dd"] {
        groups.entry(word.len()).or_default().push(word);
    }
    println!("{:?} {:?}", groups[&1], groups[&2]);
    let mut nested: HashMap<u8, HashMap<u8, u32>> = HashMap::new();
    for (a, b) in vec![(1, 2), (1, 2), (2, 3), (1, 4)] {
        *nested.entry(a).or_default().entry(b).or_insert(0) += 1;
    }
    println!("{} {} {}", nested[&1][&2], nested[&1][&4], nested[&2][&3]);
    *nested.get_mut(&1).unwrap().get_mut(&2).expect("no value") += 5;
    println!("{}", nested[&1][&2]);
    let mut words = Words { seen: HashMap::new(), last: String::new() };
    println!("{} {} {}", words.add("a"), words.add("b"), words.add("a"));
    let mut tree = Tree::default();
    for word in vec!["ab", "ac", "b", "ab"] {
        tree.insert(word);
    }
    println!("{} {}", tree.branches[&'a'].branches[&'b'].words, tree.branches[&'b'].words);
    let shelf = Shelf { names: vec![4] };
    println!("{} {:?}", shelf.entry(1).or_insert(4), shelf.get_mut(0).unwrap());
}

pub fn keys(number: i8) {
    let mut points = HashMap::new();
    *points.entry(Point { x: number, y: 1 }).or_insert(0) += 1;
    *points.entry(Point { x: 3, y: number - 2 }).or_insert(5) += 1;
    println!("{:?}", points);
    let mut colors: HashMap<Color, i8> = HashMap::new();
    *colors.entry(Color::Red).or_default() -= 1;
    *colors.entry(Color::Green).or_insert(3) <<= 1;
    println!("{} {}", colors[&Color::Red], colors[&Color::Green]);
    let mut shapes: HashMap<(Shape, char), Vec<Shape>> = HashMap::new();
    shapes.entry((Shape::Line(1), 'a')).or_default().push(Shape::Dot);
    shapes.entry((Shape::Line(1), 'a')).or_default().push(Shape::Line(2));
    println!("{:?}", shapes);
    let key = "é".to_string();
    let mut texts: HashMap<String, HashMap<String, u8>> = HashMap::new();
    *texts.entry(key.clone()).or_default().entry(key.clone() + "x").or_insert(1) += 1;
    println!("{:?}", texts);
}

pub fn values() {
    let mut flags = HashMap::new();
    *flags.entry(1).or_insert(false) |= true;
    *flags.entry(2).or_default() ^= true;
    *flags.entry(3).or_insert(true) &= false;
    println!("{} {} {}", flags[&1], flags[&2], flags[&3]);
    let mut floats: HashMap<u8, f64> = HashMap::new();
    *floats.entry(1).or_insert(0.0) += 1.5;
    *floats.entry(2).or_insert(-0.0) += -0.0;
    *floats.entry(3).or_default() += -0.0;
    println!("{} {} {}", floats[&1], floats[&2], floats[&3]);
    let mut texts: HashMap<u8, String> = HashMap::new();
    *texts.entry(1).or_default() += "ab";
    texts.entry(1).or_default().push('c');
    texts.entry(1).or_default().insert(0, 'd');
    texts.entry(2).or_insert("q".to_string()).push_str("r");
    println!("{} {}", texts[&1], texts[&2]);
    let mut lights = HashMap::new();
    for _ in 0..3 {
        lights.entry('a').or_insert(Light::Off).turn();
        println!("{:?}", lights);
    }
    if let Light::On(_) = lights.get_mut(&'a').unwrap() {
        println!("on");
    }
    let mut pairs: HashMap<u8, (u8, Vec<u8>)> = HashMap::new();
    pairs.entry(1).or_default().0 += 1;
    pairs.entry(1).or_default().1.push(1);
    println!("{:?}", pairs);
    let mut options: HashMap<u8, Option<u8>> = HashMap::new();
    println!("{}", options.entry(1).or_default().is_none());
    *options.entry(1).or_default() = Some(3);
    println!("{:?}", options);
    let mut boxes: HashMap<u8, Box<u8>> = HashMap::new();
    **boxes.entry(1).or_insert(Box::new(4)) += 1;
    println!("{:?}", boxes);
}

pub fn vectors() {
    let mut v: HashMap<u8, Vec<u8>> = HashMap::new();
    v.entry(1).or_default().extend(vec![5, 6, 7]);
    v.entry(1).or_default().extend_from_slice(&vec![8]);
    v.entry(1).or_default()[t("index", 1)] = t("value", 9);
    v.entry(1).or_default()[t("index", 1)] += t("value", 9);
    println!("{:?}", v);
    v.entry(1).or_default().swap(t("first", 1), t("second", 0));
    v.get_mut(&1).unwrap()[1..3].reverse();
    println!("{:?}", v);
    v.entry(1).or_default().insert(t("index", 1), t("value", 0));
    v.entry(1).or_default().retain(|element| *element != 7);
    println!("{:?}", v);
    let last = v.entry(1).or_default().pop();
    let first = v.get_mut(&1).unwrap().remove(0);
    println!("{last:?} {first} {:?}", v);
    let mut other = vec![2, 3];
    v.entry(1).or_default().append(&mut other);
    v.entry(1).or_default().truncate(3);
    println!("{:?} {:?}", v, other);
    let before = v[&1].clone();
    v.get_mut(&1).unwrap()[0] = 77;
    v.get_mut(&1).unwrap().push(78);
    println!("{before:?} {:?}", v);
    v.get_mut(&1).unwrap().clear();
    println!("{:?}", v);
}

pub fn structs() {
    let mut s: HashMap<&str, Stats> = HashMap::new();
    s.entry("a").or_default().record("x");
    println!("{}", s.get_mut("a").unwrap().next());
    s.entry("a").or_default().names.push("y".to_string());
    s.entry("a").or_default().names[0] += "z";
    s.entry("a").or_default().text += "text";
    *s.entry("a").or_default().by_size.entry(1).or_insert(2) += 3;
    println!("{:?}", s.entry("a").or_default().by_size.insert(1, 6));
    *s.get_mut("a").unwrap().boxed += 4;
    let before = s["a"].clone();
    *s.get_mut("a").unwrap().boxed += 4;
    s.get_mut("a").unwrap().by_size.remove(&1);
    println!("{before:?}\n{:?}", s);
    let made = |count| Stats { count, ..Default::default() };
    s.entry("b").or_insert_with(|| made(9)).count += 1;
    s.entry("b").or_insert_with(|| made(99)).count += 1;
    println!("{}", s["b"].count);
}

pub fn read() {
    let mut m: HashMap<u8, u8> = HashMap::new();
    while *m.entry(1).or_insert(0) < 3 {
        *m.entry(1).or_insert(0) += 1;
    }
    let skipped = false && *m.entry(2).or_insert(1) == 1;
    println!("{skipped} {}", m.len());
    let reached = true && *m.entry(2).or_insert(1) == 1;
    println!("{reached} {}", m.len());
    let sum = *m.entry(3).or_insert(t("first", 1)) * 10 + *m.entry(3).or_insert(t("second", 5));
    println!("{sum} {}", m.entry(3).or_insert(2).pow(3));
    let mut row = vec![0, 0];
    row[t("index", 1)] = *m.entry(4).or_insert(t("value", 7));
    println!("{row:?} {}", m.entry(4).or_insert(0));
    let shared: &u8 = m.entry(5).or_insert(8);
    println!("{shared}");
    match m.entry(5).or_insert(1) {
        8 => println!("eight"),
        _ => println!("other"),
    }
    let mut calls = 0;
    for _ in 0..2 {
        m.entry(6).or_insert_with(|| {
            calls += 1;
            calls
        });
    }
    println!("{calls} {}", m[&6]);
}

pub fn orders() {
    let mut a: Vec<HashMap<u8, usize>> = vec![HashMap::new(), HashMap::new()];
    *a[t("map", 0)].entry(t("key", 1)).or_insert(t("default", 2)) += t("value", 3);
    println!("{:?}", a);
    *a[t("map", 0)].entry(t("key", 1)).or_insert(t("default", 2)) = t("value", 4);
    println!("{:?}", a);
    *a[t("map", 0)].entry(t("key", 1)).or_insert(t("default", 2)) += &t("value", 3);
    println!("{:?}", a);
    *a[t("map", 0)].get_mut(&t("key", 1)).unwrap() -= t("value", 3);
    println!("{:?}", a);
    *a[t("map", 0)].get_mut(&t("key", 1)).expect(t("message", "")) = t("value", 9);
    println!("{:?}", a);
    for _ in 0..2 {
        *a[t("map", 1)].entry(t("key", 2)).or_insert_with(|| t("default", 1)) += t("value", 1);
        println!("{:?}", a[1]);
    }
    *a[1].entry(3).or_insert(10) += a.len();
    println!("{}", a[1][&3]);
    let mut m: HashMap<u8, usize> = HashMap::new();
    *m.entry(1).or_insert(10) += m.len();
    *m.entry(2).or_insert(t("default", 10)) = m.len();
    println!("{} {}", m[&1], m[&2]);
    let mut s: HashMap<usize, Stats> = HashMap::new();
    s.entry(1).or_default().count = s.len();
    s.entry(t("key", 1)).or_insert(t("default", Stats::default())).count += t("value", 5);
    s.entry(t("key", 1)).or_insert(t("default", Stats::default())).text += t("value", "5");
    println!("{:?}", s);
    let mut texts: HashMap<u8, String> = HashMap::new();
    *texts.entry(t("key", 1)).or_insert(t("default", "a".to_string())) += t("value", "b");
    println!("{:?}", texts);
    let mut loud: HashMap<u8, Loud> = HashMap::new();
    println!("{}", loud.entry(1).or_default().raised(t("by", 1)));
    println!("{}", loud.entry(1).or_default().raised(t("by", 1)));
    *loud.entry(2).or_default() = Loud { value: t("value", 1) };
    loud.entry(1).or_insert(Loud::default());
    println!("{}", loud.len());
}

pub fn changed_keys(start: u8) {
    let mut key = start;
    let mut m: HashMap<u8, u8> = HashMap::new();
    *m.entry(key).or_insert(0) += {
        key += 1;
        key
    };
    println!("{:?}", m);
    *m.entry(key).or_insert(key) += &{
        key += 1;
        key
    };
    println!("{} {}", m[&(key - 1)], m.len());
    *m.entry({
        key += 1;
        key
    })
    .or_insert({
        key += 1;
        key
    }) *= {
        key += 1;
        key
    };
    println!("{key} {}", m[&(key - 1)]);
}

fn found(value: Option<u8>) -> Option<u8> {
    print!("found ");
    value
}

fn borrowed(value: &Option<u8>) -> Option<&u8> {
    value.as_ref()
}

fn text(value: Option<u8>) -> Option<&'static str> {
    value.map(|_| "text")
}

fn assigned(m: &mut HashMap<u8, u8>, value: Option<u8>) -> Option<()> {
    *m.entry(1).or_insert(0) = found(value)?;
    Some(())
}

fn added(m: &mut HashMap<u8, u8>, value: Option<u8>) -> Option<()> {
    *m.entry(1).or_insert(0) += found(value)?;
    Some(())
}

fn added_by_reference(m: &mut HashMap<u8, u8>, value: Option<u8>) -> Option<()> {
    *m.entry(1).or_insert(0) += borrowed(&value)?;
    Some(())
}

fn made(m: &mut HashMap<u8, u8>, value: Option<u8>) -> Option<()> {
    *m.entry(1).or_insert(found(value)?) += 1;
    Some(())
}

fn pushed(m: &mut HashMap<u8, Vec<u8>>, value: Option<u8>) -> Option<()> {
    m.entry(1).or_default().push(found(value)?);
    Some(())
}

fn appended(m: &mut HashMap<u8, String>, value: Option<u8>) -> Option<()> {
    *m.entry(1).or_default() += text(value)?;
    Some(())
}

fn inside(m: &mut HashMap<u8, HashMap<u8, u8>>, value: Option<u8>) -> Option<()> {
    *m.entry(1).or_default().entry(found(value)?).or_insert(0) += 1;
    Some(())
}

fn of_a_field(m: &mut HashMap<u8, Stats>, value: Option<u8>) -> Option<()> {
    m.entry(1).or_default().text.push_str(text(value)?);
    Some(())
}

pub fn early_exits() {
    for value in vec![None, Some(4)] {
        let mut bytes = HashMap::new();
        println!("assigned {:?} {:?}", assigned(&mut bytes, value), bytes);
        let mut bytes = HashMap::new();
        println!("added {:?} {:?}", added(&mut bytes, value), bytes);
        let mut bytes = HashMap::new();
        println!("by reference {:?} {:?}", added_by_reference(&mut bytes, value), bytes);
        let mut bytes = HashMap::new();
        println!("made {:?} {:?}", made(&mut bytes, value), bytes);
        let mut vectors = HashMap::new();
        println!("pushed {:?} {:?}", pushed(&mut vectors, value), vectors);
        let mut texts = HashMap::new();
        println!("appended {:?} {:?}", appended(&mut texts, value), texts);
        let mut maps = HashMap::new();
        println!("inside {:?} {:?}", inside(&mut maps, value), maps);
        let mut stats = HashMap::new();
        println!("of a field {:?} {:?}", of_a_field(&mut stats, value), stats);
    }
    let mut m: HashMap<u8, u8> = HashMap::new();
    for number in vec![1, 2, 3] {
        *m.entry(number).or_insert(0) += if number == 2 { continue } else { 1 };
        *m.entry(number + 10).or_insert(0) += &(if number == 3 { break } else { 1 });
    }
    println!("{} {:?} {:?}", m.len(), m.get(&2), m.get(&13));
}

pub fn missing(m: &mut HashMap<u8, u8>) {
    *m.get_mut(&t("key", 9)).unwrap() += t("value", 1);
}

pub fn missing_with_a_message(m: &mut HashMap<u8, u8>, name: &str) {
    *m.get_mut(&t("key", 9)).expect(&format!("no {name}")) = t("value", 1);
}

pub fn missing_before_an_argument(m: &mut HashMap<u8, Vec<u8>>) {
    m.get_mut(&t("key", 9)).unwrap().push(t("value", 1));
}

pub fn overflow(m: &mut HashMap<u8, u8>) {
    *m.entry(t("key", 1)).or_insert(t("default", 255)) += t("value", 1);
}

pub fn overflow_before_the_entry(m: &mut HashMap<u8, Stats>, number: usize) {
    m.entry(t("key", 1)).or_insert(t("default", Stats::default())).count = number - 1;
}

pub fn overflow_in_the_default(m: &mut HashMap<u8, u8>, number: u8) {
    m.entry(1).or_insert(t("default", 1));
    m.entry(1).or_insert_with(|| number - 1);
    *m.entry(1).or_insert(number - 1) = t("value", 2);
}

pub fn no_map(maps: &mut Vec<HashMap<u8, u8>>) {
    *maps[t("map", 3)].entry(t("key", 1)).or_insert(0) += t("value", 1);
}
