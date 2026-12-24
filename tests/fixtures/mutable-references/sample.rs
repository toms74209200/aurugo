use std::collections::HashMap;

#[derive(Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
    tags: Vec<u8>,
    names: HashMap<u8, String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Light {
    Red,
    Green(u8),
}

fn origin() -> Point {
    Point {
        x: 1,
        y: 2,
        tags: vec![1, 2],
        names: HashMap::new(),
    }
}

fn increased(a: &mut i32) -> i32 {
    *a += 1;
    *a
}

fn swapped(a: &mut i32, b: &mut i32) {
    let kept = *a;
    *a = *b;
    *b = kept;
}

fn unread(_: &mut i32, _named: &mut i32) {}

pub fn numbers() {
    let mut a = 1;
    let mut b = 10;
    increased(&mut a);
    swapped(&mut a, &mut b);
    unread(&mut a, &mut b);
    println!("{a} {b}");
    let first = &mut a;
    *first *= 3;
    let copy = *first;
    increased(first);
    println!("{first} {copy} {}", *first + copy);
    println!("{} {a}", increased(&mut 41));
}

fn mixed(real: &mut f64, is_set: &mut bool, sign: &mut char, bits: &mut u8) {
    *real *= 2.5;
    *is_set = !*is_set;
    *sign = 'z';
    *bits ^= 3;
    if *is_set && *real > 1.0 && *sign == 'z' {
        *bits <<= 1;
    }
}

pub fn scalars() {
    let (mut real, mut is_set, mut sign, mut bits) = (1.5, false, 'a', 7);
    mixed(&mut real, &mut is_set, &mut sign, &mut bits);
    println!("{real} {is_set} {sign} {bits}");
}

fn written(text: &mut String) -> usize {
    text.push('a');
    *text += "b";
    text.push_str("c");
    if text.len() > 5 {
        *text = format!("<{text}>");
    }
    text.len()
}

fn renamed<'a>(name: &mut &'a str, other: &'a str) -> &'a str {
    let old = *name;
    *name = other;
    old
}

fn length(text: &str) -> usize {
    text.len()
}

fn read_as_text(text: &mut String) -> usize {
    let shared: &str = text;
    let same = shared.len();
    same + length(text) + length(&*text)
}

pub fn texts() {
    let mut text = String::new();
    println!("{} {}", written(&mut text), written(&mut text));
    let copy = text.clone();
    written(&mut text);
    println!("{text} {copy} {}", read_as_text(&mut text));
    let mut name = "old";
    let kept = name;
    println!("{} {name} {kept}", renamed(&mut name, "new"));
    println!("{name}");
}

fn filled(numbers: &mut Vec<i32>, counts: &mut HashMap<i32, i32>) -> Option<i32> {
    numbers.push(4);
    numbers[0] += numbers[1];
    let last = numbers.len() - 1;
    let place = &mut numbers[last];
    *place *= 2;
    counts.insert(numbers[0], *numbers.get(1)?);
    numbers.pop()
}

pub fn collections() {
    let mut numbers = vec![1, 2, 3];
    let mut counts = HashMap::new();
    let before = numbers.clone();
    let taken = filled(&mut numbers, &mut counts);
    println!("{} {} {}", taken.unwrap(), numbers[0], numbers.len());
    println!("{} {} {}", before[0], before.len(), counts[&3]);
    let nested = &mut vec![vec![1], vec![2, 3]];
    let row = &mut nested[1];
    row.push(9);
    row[0] = 7;
    let copy = nested.clone();
    nested[1][0] = 0;
    println!("{} {} {}", nested[1][0], nested[1][2], copy[1][0]);
}

fn moved(point: &mut Point) {
    point.x += 1;
    point.y = point.x * 10;
    point.tags.push(point.x as u8);
    point.names.insert(1, "one".to_string());
}

pub fn structs() {
    let mut a = origin();
    moved(&mut a);
    let copy = a.clone();
    moved(&mut a);
    a.tags[0] = 50;
    println!("{} {} {} {}", a.x, a.y, a.tags.len(), a.tags[0]);
    println!("{} {} {}", copy.x, copy.tags.len(), copy.tags[0]);
    println!("{} {}", a == copy, a.names[&1]);
    let whole = &mut a;
    *whole = copy.clone();
    println!("{} {}", *whole == copy, whole.x);
    whole.x = 100;
    println!("{} {}", a.x, copy.x);
}

fn switched(light: &mut Light) -> bool {
    let was_red = *light == Light::Red;
    *light = match light {
        Light::Red => Light::Green(1),
        Light::Green(_) => Light::Red,
    };
    was_red
}

fn cleared(number: &mut Option<i32>, result: &mut Result<i32, String>) -> i32 {
    let found = number.unwrap_or(7);
    if number.is_some() {
        *number = None;
    }
    if result.is_ok() {
        *result = Err("cleared".to_string());
    }
    found
}

pub fn enums() {
    let mut light = Light::Red;
    let copy = light;
    println!("{} {}", switched(&mut light), light == Light::Green(1));
    println!("{} {}", switched(&mut light), light == copy);
    let mut number = Some(3);
    let mut result = Ok(1);
    let old = number;
    println!("{}", cleared(&mut number, &mut result));
    println!("{}", cleared(&mut number, &mut result));
    println!("{} {}", number.is_none(), old.unwrap());
    println!("{}", result.is_err());
}

fn twice(a: &mut i32) {
    increased(a);
    increased(&mut *a);
    let again = &mut *a;
    increased(again);
    let last = again;
    *last += 10;
    let shared = &*a;
    println!("{shared}");
}

pub fn borrowed_again() {
    let mut a = origin();
    twice(&mut a.x);
    let all = &mut a;
    let part = &mut all.y;
    twice(part);
    *part += 1;
    let tags = &mut all.tags;
    tags.push(3);
    let tag = &mut tags[1];
    *tag += 40;
    println!("{} {} {} {}", a.x, a.y, a.tags[1], a.tags.len());
    let mut other = 5;
    let mut chosen = &mut a.x;
    *chosen = 1;
    chosen = &mut other;
    *chosen += 1;
    println!("{} {other}", a.x);
    let late;
    late = &mut other;
    *late *= 2;
    println!("{other}");
}

impl Point {
    fn x(&mut self) -> &mut i32 {
        &mut self.x
    }

    fn tag(&mut self, index: usize) -> &mut u8 {
        &mut self.tags[index]
    }

    fn tags(&mut self) -> &mut Vec<u8> {
        &mut self.tags
    }

    fn chosen(&mut self, is_first: bool) -> &mut i32 {
        if is_first {
            return &mut self.x;
        }
        &mut self.y
    }

    fn step(&mut self, by: &mut i32) -> &mut Self {
        *by += 1;
        self.x += *by;
        self
    }

    fn reset(&mut self) {
        let other = self;
        other.x = 0;
        other.tags().clear();
    }

    fn sum(&self) -> i32 {
        self.x + self.y
    }
}

fn largest<'a>(a: &'a mut i32, b: &'a mut i32) -> &'a mut i32 {
    if *a > *b { a } else { b }
}

pub fn returned() {
    let mut a = origin();
    *a.x() += 5;
    *a.tag(1) = 9;
    a.tags().push(4);
    a.tags()[0] = 8;
    *a.chosen(false) -= 3;
    *a.chosen(true) *= 2;
    println!("{} {} {}", a.x, a.y, a.sum());
    println!("{} {} {}", a.tags[0], a.tags[1], a.tags.len());
    a.reset();
    println!("{} {}", a.x, a.tags.len());
    let mut by = 0;
    a.step(&mut by).step(&mut by).y = 70;
    println!("{} {} {by}", a.step(&mut by).sum(), a.x);
    let mut b = 3;
    let most = largest(&mut by, &mut b);
    *most = 0;
    println!("{by} {b}");
}

#[derive(Clone)]
struct Pair<T> {
    first: T,
    second: T,
}

impl<T: Clone> Pair<T> {
    fn first(&mut self) -> &mut T {
        &mut self.first
    }

    fn turned(&mut self) {
        let first = self.first.clone();
        self.first = self.second.clone();
        self.second = first;
    }
}

fn replaced<T: Clone>(a: &mut T, b: &T) -> T {
    let old = a.clone();
    *a = b.clone();
    old
}

fn listed(value: u8) -> Pair<(HashMap<u8, Vec<String>>, u8)> {
    let mut names = HashMap::new();
    names.insert(value, vec!["name".to_string()]);
    Pair {
        first: (names.clone(), value),
        second: (names, 0),
    }
}

trait Named {
    fn name(&self) -> String;

    fn greeting(&self) -> String {
        format!("I am {}", self.name())
    }
}

trait Counting {
    fn count(&mut self) -> i32;

    fn counted(&self) -> i32;
}

impl Counting for Point {
    fn count(&mut self) -> i32 {
        self.x += 1;
        self.x
    }

    fn counted(&self) -> i32 {
        self.x
    }
}

fn counted_twice(value: &mut Box<dyn Counting>) -> i32 {
    value.count();
    value.count() + value.counted()
}

impl Named for Point {
    fn name(&self) -> String {
        format!("point {}", self.x)
    }
}

struct Nobody;

impl Named for Nobody {
    fn name(&self) -> String {
        "nobody".to_string()
    }
}

fn greeted<T: Named>(value: &mut T) -> String {
    format!("{}, {}", value.greeting(), value.name())
}

fn exchanged(value: &mut Box<dyn Named>) -> String {
    let old = value.name();
    *value = Box::new(origin());
    old
}

pub fn generics() {
    let mut pair = Pair {
        first: "a".to_string(),
        second: "b".to_string(),
    };
    pair.first().push('c');
    *pair.first() += "d";
    pair.turned();
    println!("{} {}", pair.first, pair.second);
    println!("{}", replaced(&mut pair.second, &"e".to_string()));
    println!("{} {}", pair.second, replaced(&mut 1, &2));
    println!("{} {}", greeted(&mut Nobody), greeted(&mut origin()));
    let mut names = listed(1);
    let old = replaced(&mut names, &listed(2));
    names.first.0.clear();
    println!("{} {}", old.first.0[&1][0], names.second.0[&2][0]);
    let mut counting: Box<dyn Counting> = Box::new(origin());
    println!("{} {}", counted_twice(&mut counting), counting.counted());
    let mut named: Box<dyn Named> = Box::new(Nobody);
    println!("{} {}", exchanged(&mut named), named.name());
}

fn applied(mut change: impl FnMut(&mut i32), to: &mut i32) {
    change(to);
    change(to);
}

pub fn closures() {
    let mut a = 1;
    applied(|b| *b += 2, &mut a);
    applied(|b| twice(b), &mut a);
    let mut count = 0;
    applied(
        |b| {
            count += 1;
            *b *= count;
        },
        &mut a,
    );
    println!("{a} {count}");
    let behind = &mut a;
    let mut add = |by: i32| {
        *behind += by;
        *behind
    };
    println!("{} {}", add(1), add(2));
    *behind += 1;
    println!("{a}");
    let mut b = 5;
    let mut taken = &mut a;
    let mut own = move || {
        *taken += 1;
        *taken
    };
    taken = &mut b;
    *taken += 10;
    println!("{} {}", own(), own());
    println!("{a} {b}");
}

fn compared(a: &mut i32, b: &mut i32) -> (bool, bool) {
    (a == b, a < b)
}

fn is_same(a: &mut Vec<u8>, b: &mut Vec<u8>) -> bool {
    a == b
}

fn is_known(names: &HashMap<String, u8>, name: &mut String) -> bool {
    name.push('a');
    names.contains_key(name)
}

pub fn comparisons() {
    let (is_equal, is_less) = compared(&mut 1, &mut 1);
    println!("{is_equal} {is_less}");
    let (is_equal, is_less) = compared(&mut 1, &mut 2);
    println!("{is_equal} {is_less}");
    let mut one = Vec::new();
    one.push(1);
    let mut other = one.clone();
    println!("{}", is_same(&mut one, &mut other));
    other.push(3);
    println!("{}", is_same(&mut one, &mut other));
    let mut names = HashMap::new();
    names.insert("ba".to_string(), 1);
    println!("{}", is_known(&names, &mut "b".to_string()));
    println!("{}", is_known(&names, &mut "a".to_string()));
}
