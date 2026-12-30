use std::collections::{HashMap, HashSet};

struct Page {
    title: String,
    lines: Vec<i32>,
}

impl Page {
    fn new(title: &str) -> Page {
        println!("page {title}");
        Page {
            title: title.to_string(),
            lines: vec![1, 2, 3],
        }
    }

    fn named(&self, title: &str) -> bool {
        println!("{} named {title}", self.title);
        self.title == title
    }

    fn added(&mut self, line: i32) -> usize {
        self.lines.push(line);
        println!("{} added {line}", self.title);
        self.lines.len()
    }
}

fn made(name: &str) -> String {
    println!("made {name}");
    name.to_string()
}

fn number(of: i32) -> i32 {
    println!("number {of}");
    of
}

fn index(of: usize) -> usize {
    println!("index {of}");
    of
}

fn list(name: &str) -> Vec<i32> {
    println!("list {name}");
    vec![4, 5, 6]
}

fn set(members: Vec<i32>) -> HashSet<i32> {
    println!("set {members:?}");
    members.into_iter().collect()
}

fn listed(set: &HashSet<i32>) -> String {
    let mut text = String::new();
    for member in 0..10 {
        if set.contains(&member) {
            text += &member.to_string();
        }
    }
    text
}

fn holds(answer: bool) -> bool {
    println!("holds {answer}");
    answer
}

fn two(a: String, b: &str) -> String {
    println!("two {a} {b}");
    a + b
}

fn between(a: String, b: &str, c: String) {
    println!("between {a} {b} {c}");
}

fn numbers(a: String, b: &[i32]) -> usize {
    println!("numbers {a} {b:?}");
    b.len()
}

fn one(a: String, b: i32) -> i32 {
    println!("one {a} {b}");
    b
}

fn extended(a: String, b: &mut String) -> usize {
    b.push_str(&a);
    println!("extended {b}");
    b.len()
}

fn raised(a: i32, b: &mut i32) {
    *b += a;
    println!("raised {b}");
}

fn filled(a: i32, b: &mut [i32]) {
    b[0] = a;
    println!("filled {b:?}");
}

fn nonempty(name: String, value: &str) -> Option<String> {
    println!("nonempty {name}");
    if value.is_empty() {
        None
    } else {
        Some(name + value)
    }
}

pub fn arguments() {
    two(made("a"), &mut made("b"));
    two(made("a"), &mut *Box::new(made("b")));
    two(made("a"), &mut Box::new(made("b")));
    two(made("a"), &mut made("b").clone());
    two(made("a"), &mut two(made("b"), &mut made("c")));
    between(made("a"), &mut made("b"), made("c"));
    numbers(made("a"), &mut list("b"));
    numbers(made("a"), &mut vec![number(1), number(2)]);
    numbers(made("a"), &mut list("b")[index(1)..]);
    one(made("a"), *&mut number(1));
    one(made("a"), Page::new("b").lines[index(1)]);
    extended(made("a"), &mut made("b"));
    let mut text = "t".to_string();
    between(made("a"), &mut text.clone(), {
        text.push('u');
        made(&text)
    });
}

pub fn operands() {
    let mut text = made("a") + &mut made("b");
    println!("{text}");
    text = made("c") + &mut made("d") + &mut Box::new(made("e"));
    println!("{text}");
    text += &mut made("f");
    println!("{text}");
    text = text + &mut two(made("g"), &mut made("h"));
    println!("{text}");
    println!("{}", number(1) + *&mut number(2));
    println!("{}", *&mut number(3) - number(4));
    println!("{}", made("a") == *&mut made("b"));
    println!("{}", number(1) < *&mut number(2));
    println!("{}", (number(1), 2) < (*&mut number(1), 3));
    let mut members = &set(vec![1, 2]) | &mut set(vec![2, 3]);
    println!("{}", listed(&members));
    members = &set(vec![1, 2]) & &mut set(vec![2, 3]);
    println!("{}", listed(&members));
    members = &set(vec![1, 2]) - &mut set(vec![2, 3]);
    println!("{}", listed(&members));
    members = &set(vec![1, 2]) ^ &mut set(vec![2, 3]);
    println!("{}", listed(&members));
}

pub fn conditions() {
    println!("{}", holds(false) && *&mut made("a") == "a");
    println!("{}", holds(true) && *&mut made("a") == "a");
    println!("{}", holds(true) || two(made("a"), &mut made("b")) == "ab");
    println!("{}", holds(false) || two(made("a"), &mut made("b")) == "ab");
    if number(1) == *&mut number(1) {
        println!("equal");
    }
    match (number(1), *&mut number(2)) {
        (1, 2) => println!("one, two"),
        _ => println!("other"),
    }
}

pub fn messages() {
    println!("{} {} {}", made("a"), &mut made("b"), made("c"));
    println!("{}", format!("{:>3}{}", &mut made("a"), number(1)));
}

pub fn receivers() {
    println!("{}", Page::new("a").named(&mut made("b")));
    println!("{}", (&mut Page::new("a")).added(number(4)));
    println!(
        "{}",
        number(1) as usize + (&mut Page::new("a")).added(number(4))
    );
    println!("{}", made("a").starts_with((&mut made("b")).as_str()));
}

pub fn collections() {
    let pair = (made("a"), *&mut number(1));
    println!("{} {}", pair.0, pair.1);
    println!("{:?}", vec![number(1), *&mut number(2), number(3)]);
    let page = Page {
        title: made("a"),
        lines: vec![*&mut number(1); index(2)],
    };
    println!("{} {:?}", page.title, page.lines);
    let mut counts = HashMap::new();
    counts.insert(made("a"), *&mut number(1));
    println!("{}", number(2) + counts[(&mut made("a")).as_str()]);
    println!("{}", page.lines[index(1)] + page.lines[*&mut index(0)]);
}

fn asked(value: &str) -> Option<String> {
    let first = nonempty(made("a"), &mut made(value))?;
    Some(two(first, &mut made("b")))
}

pub fn questions() {
    println!("{:?}", asked("a"));
    println!("{:?}", asked(""));
}

pub fn places() {
    let mut rows = vec![vec![1, 2, 3], vec![4, 5, 6]];
    let row = 1;
    raised(number(1), &mut rows[row][row]);
    raised(number(1), &mut rows[row][index(0)]);
    raised(number(1), &mut rows[index(0)][index(1)]);
    filled(number(7), &mut rows[row][index(1)..]);
    filled(number(8), &mut rows[0][index(1)..index(3)]);
    filled(number(9), &mut rows[0][..index(1)]);
    println!("{rows:?}");
    if holds(false) && one(made("a"), rows[rows.len()][index(0)]) == 1 {
        println!("beyond the end");
    }
}

pub fn maps() {
    let mut counts = HashMap::new();
    counts.insert("a".to_string(), 1);
    let mut both = vec![counts];
    let far = both.len();
    one(made("b"), *both[index(0)].get_mut(&made("a")).unwrap());
    one(made("b"), *both[0].get_mut(&made("a")).expect(&made("c")));
    println!("{}", number(1) + *both[0].get_mut(&made("a")).unwrap());
    println!(
        "{}",
        holds(false) && *both[far].get_mut(&made("a")).unwrap() == 1
    );
    println!(
        "{}",
        holds(true) || *both[far].get_mut(&made("a")).unwrap() == 1
    );
}
