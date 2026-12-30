use std::collections::{HashMap, HashSet};
use std::hash::Hash;

pub struct Page {
    title: String,
    text: Box<String>,
    marks: HashSet<u8>,
    seen: Box<HashSet<u8>>,
}

impl Page {
    fn title(&mut self) -> &mut String {
        println!("title");
        self.title.push('~');
        &mut self.title
    }

    fn append(&mut self, more: &mut String) -> String {
        self.title += more;
        *self.text += more;
        self.title.clone() + &self.text + &mut self.title
    }
}

pub enum Part {
    Text(String),
    Boxed(Box<String>),
    Marks(HashSet<u8>),
}

fn made_page() -> Page {
    Page {
        title: "title".to_string(),
        text: Box::new("text".to_string()),
        marks: set(vec![1, 2]),
        seen: Box::new(set(vec![2, 3])),
    }
}

fn set(members: Vec<u8>) -> HashSet<u8> {
    members.into_iter().collect()
}

fn listed(set: &HashSet<u8>) -> String {
    let mut text = String::new();
    for member in 0..10 {
        if set.contains(&member) {
            text += &member.to_string();
        }
    }
    text
}

fn traced(text: &str) -> String {
    println!("{text}");
    text.to_string()
}

fn at(index: usize) -> usize {
    println!("at {index}");
    index
}

fn grown(text: &mut String) -> &mut String {
    println!("grown {text}");
    text.push('+');
    text
}

fn grown_set(set: &mut HashSet<u8>) -> &mut HashSet<u8> {
    println!("grown {}", set.len());
    set.insert(9);
    set
}

pub fn texts() {
    let mut a = "a".to_string();
    let mut b = Box::new("b".to_string());
    let s = "s".to_string();
    let m = &mut a;
    let all = s + m + &b;
    m.push('.');
    println!("{all} {m}");
    let boxed = &mut b;
    let mut all = all + boxed;
    boxed.push('!');
    all += boxed;
    all += m;
    m.push('?');
    all += &mut *m;
    all += &**m;
    println!("{all} {a} {b}");
    let deep = Box::new(Box::new("deep".to_string()));
    all += &deep;
    all += &mut b;
    all += &mut a;
    println!("{all}");
    let place = &mut all;
    *place += &mut a;
    *place = place.clone() + place;
    println!("{place} {}", "<".to_string() + place + ">");
}

pub fn elements() {
    let mut names = vec!["one".to_string(), "two".to_string()];
    let boxes = vec![Box::new("x".to_string()), Box::new("y".to_string())];
    let mut total = String::new();
    for name in &mut names {
        total += name;
        name.push('!');
        total = total + name + ",";
    }
    for (index, name) in names.iter_mut().enumerate() {
        total = total + &index.to_string() + name;
    }
    for text in &boxes {
        total += text;
    }
    total += &mut names[at(1)];
    names[at(0)] += &boxes[at(1)];
    names[1] += &mut total;
    println!("{total} {names:?}");
    let references: Vec<&String> = names.iter().collect();
    for name in &references {
        total += name;
    }
    let boxed: Vec<&Box<String>> = boxes.iter().collect();
    for text in &boxed {
        total += text;
    }
    println!("{total}");
}

pub fn sets() {
    let a = set(vec![1, 2, 3]);
    let mut b = set(vec![3, 4]);
    let boxed = Box::new(set(vec![2, 5]));
    let r = &a;
    let m = &mut b;
    println!("{}", listed(&(r | m)));
    println!("{}", listed(&(r & m)));
    m.insert(1);
    println!("{}", listed(&(r - m)));
    println!("{}", listed(&(r ^ m)));
    let lent = &boxed;
    println!("{} {}", listed(&(r - lent)), listed(&(r | lent)));
    println!("{}", listed(&(&(r | m) - &boxed)));
    println!("{}", listed(&(&*m & m)));
    let mut all = HashSet::new();
    let mut each = vec![set(vec![6]), set(vec![7, 8])];
    for part in &mut each {
        all = &all | part;
        part.insert(0);
        all = &all ^ part;
    }
    println!("{} {}", listed(&all), listed(&each[1]));
}

fn without<T: Hash + Eq + Clone>(a: &HashSet<T>, b: &Box<HashSet<T>>) -> usize {
    (a - b).len()
}

pub fn fields() {
    let mut a = made_page();
    let mut more = "more".to_string();
    println!("{}", a.append(&mut more));
    let marks = &a.marks | &mut a.seen;
    println!("{} {}", listed(&marks), without(&marks, &a.seen));
    let Page {
        title, text, marks, ..
    } = &mut a;
    let all = "all ".to_string() + title + text;
    title.push('t');
    println!("{all} {}", listed(&(&set(vec![2, 7]) - marks)));
    let parts = vec![
        Part::Text(a.title),
        Part::Boxed(a.text),
        Part::Marks(a.marks),
    ];
    for mut part in parts {
        let shown = match &mut part {
            Part::Text(text) => "text ".to_string() + text,
            Part::Boxed(text) => "boxed ".to_string() + text,
            Part::Marks(marks) => listed(&(&set(vec![4]) | marks)),
        };
        println!("{shown}");
    }
}

pub fn in_maps() {
    let mut texts = HashMap::new();
    texts.insert(1, "one".to_string());
    let mut sets = HashMap::new();
    sets.insert(1, set(vec![1]));
    let mut boxes = HashMap::new();
    boxes.insert(1, Box::new("box".to_string()));
    let mut all = "all".to_string();
    all += texts.get_mut(&1).unwrap();
    all += texts.entry(2).or_insert(traced("two"));
    all = all + texts.entry(3).or_default() + &boxes[&1];
    *texts.entry(1).or_default() += &mut all;
    println!("{all} {} {}", texts[&1], texts.len());
    let marks = &set(vec![2]) | sets.get_mut(&1).unwrap();
    let marks = &marks ^ sets.entry(4).or_insert(set(vec![2, 3]));
    println!("{} {}", listed(&marks), sets.len());
}

pub fn calls() {
    let mut a = "a".to_string();
    let mut b = "b".to_string();
    let m = &mut a;
    println!("{}", traced("x") + grown(m) + &traced("y") + grown(m));
    println!("{}", traced("x") + m + grown(m) + m);
    let mut all = traced("z");
    all += grown(grown(m));
    all += {
        m.push('/');
        m
    };
    let mut place = made_page();
    all = all + place.title() + place.title();
    println!("{all} {a} {}", place.title);
    for is_first in vec![true, false] {
        let some = if is_first { &mut a } else { &mut b };
        let text = "if ".to_string() + if is_first { some } else { "none" };
        let more = match is_first {
            true => &mut a,
            false => &mut b,
        };
        println!("{} {}", text + more, listed(&set(vec![5])));
    }
    let mut c = set(vec![1]);
    let n = &mut c;
    println!("{}", listed(&(&*grown_set(&mut set(vec![2])) | grown_set(n))));
    println!("{}", listed(&(&set(vec![9]) ^ n)));
}

fn first<T>(values: &[T]) -> &T {
    &values[0]
}

fn last<T>(values: &mut Vec<T>) -> &mut T {
    let index = values.len() - 1;
    &mut values[index]
}

fn longest<'a, T>(values: &'a [Vec<T>], other: &'a Vec<T>) -> &'a [T] {
    let mut found = other;
    for value in values {
        if value.len() > found.len() {
            found = value;
        }
    }
    found
}

fn first_or<'a, T>(values: &'a [T], other: &'a T) -> &'a T {
    if values.len() == 0 { other } else { first(values) }
}

fn show(text: &str, bytes: &[u8]) {
    println!("{text} {bytes:?}");
}

fn first_text(texts: &[String]) -> &str {
    first(texts)
}

pub fn generic_calls() {
    let mut texts = vec!["a".to_string(), "b".to_string()];
    let boxes = vec![Box::new("box".to_string())];
    let mut bytes = vec![vec![1, 2], vec![3]];
    let mut all = "s".to_string() + first(&texts);
    all += first(&texts);
    all += first(&boxes);
    all = all + last(&mut texts) + first_or(&Vec::new(), &texts[1]);
    last(&mut texts).push('!');
    all += if all.len() > 3 { first(&texts) } else { "none" };
    show(first(&texts), first(&bytes));
    show(last(&mut texts), last(&mut bytes));
    show(first(&boxes), longest(&bytes, &vec![4]));
    let text: &str = first_or(&texts, &all);
    println!("{all} {text} {}", first_text(&texts));
    let sets = vec![set(vec![1, 2])];
    let marks = &set(vec![2, 3]) | first(&sets);
    println!("{} {}", listed(&marks), listed(&(&marks - first(&sets))));
}

fn run(mut change: impl FnMut(String) -> String) -> String {
    change("run".to_string())
}

pub fn in_closures() {
    let mut a = "a".to_string();
    let boxed = Box::new("b".to_string());
    let mut all = String::new();
    let mut add = |text: &mut String| {
        all += text;
        text.push('c');
    };
    add(&mut a);
    add(&mut a);
    println!("{all} {a}");
    let m = &mut a;
    let mut grow = || {
        m.push('d');
        "<".to_string() + m
    };
    println!("{} {}", grow(), grow());
    println!("{}", run(|text| text + &boxed));
    println!("{}", run(|text| text + &mut a));
    let mut names = vec!["one".to_string(), "two".to_string()];
    let joined = names.iter_mut().fold(String::new(), |all, name| {
        name.push('.');
        all + name
    });
    names.iter_mut().for_each(|name| all += name);
    let marked: Vec<String> = names.iter_mut().map(|name| "-".to_string() + name).collect();
    println!("{joined} {all} {marked:?}");
    let mut sets = vec![set(vec![1, 2]), set(vec![2, 3])];
    let all = sets.iter_mut().fold(HashSet::new(), |all, part| &all ^ part);
    println!("{}", listed(&all));
}

pub fn known_later() {
    let mut a = "a".to_string();
    let boxed = Box::new("b".to_string());
    let after = |text| "x".to_string() + text;
    println!("{}", after(&mut a));
    let after = |text| "x".to_string() + text;
    println!("{}", after(&boxed));
    let before = |all, text| all + text;
    println!("{}", before("x".to_string(), &a));
    let text;
    text = &mut a;
    let all = "x".to_string() + text;
    text.push('e');
    let held;
    held = &boxed;
    println!("{}", all + held + text);
    let mut b = set(vec![1, 2]);
    let marks = set(vec![2, 3]);
    let beside = |part| listed(&(&marks | part));
    println!("{}", beside(&mut b));
    let mut found = None;
    for _ in 0..2 {
        match found {
            Some(part) => println!("{}", listed(&(&marks - part))),
            None => println!("none"),
        }
        found = Some(&b);
    }
    let mut empty = HashSet::new();
    let part = &mut empty;
    println!("{}", listed(&(&marks ^ part)));
    part.insert(4);
}
