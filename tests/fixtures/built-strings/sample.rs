use std::collections::HashMap;

pub fn from_each_kind(borrowed: &str, reference: &String, owned: String) -> Vec<String> {
    vec![
        String::new(),
        String::from("literal"),
        String::from(borrowed),
        String::from(reference),
        String::from(owned),
        String::from(if reference.is_empty() { "none" } else { borrowed }),
    ]
}

struct Named {
    name: String,
    parts: Vec<String>,
}

fn name_of(named: &Named) -> &str {
    &named.name
}

fn twice(text: &str) -> String {
    text.to_string() + text
}

pub fn joined_with_each_kind(a: String, b: &str, c: &String) -> Vec<String> {
    let named = Named { name: "n".to_string(), parts: vec![b.to_string()] };
    vec![
        a.clone() + "x",
        a.clone() + b,
        a.clone() + c,
        a.clone() + &a,
        a.clone() + &named.name,
        a.clone() + &named.parts[0],
        named.parts[0].clone() + &twice(b),
        a.clone() + name_of(&named),
        a.clone() + "x" + &a + b + &twice(c),
        a.clone() + &(c.clone() + b),
        a.clone() + if b.is_empty() { "empty" } else { c },
        twice(b) + &{ let d = twice(c); d + "!" },
        named.name + b,
        String::new() + b,
        String::from("値") + "\n" + &a,
        a + "end",
    ]
}

pub fn conditions(a: &str, b: &str) -> u8 {
    let joined = a.to_string() + b;
    let same = if a.to_string() + b == b.to_string() + a { 1 } else { 0 };
    let before = if joined < a.to_string() + "b" && (a.to_string() + b).len() > 1 { 2 } else { 0 };
    let known = if joined == "ab" || (a.to_string() + "b").is_empty() { 4 } else { 0 };
    let mut count = 0;
    let mut text = String::new();
    while text.clone() + a != "aaa" && count < 8 {
        text += a;
        count += 1;
    }
    same + before + known + count * 8
}

pub fn set_later(a: &str, which: bool) -> Vec<String> {
    let mut left = None;
    let mut right = None;
    let mut all = Vec::new();
    for turn in 0..2 {
        match left {
            Some(before) => {
                let mut text = before + a;
                text += "+";
                all.push(text);
            }
            None => {}
        }
        match right {
            Some(after) => {
                all.push(a.to_string() + after);
                all.push(after.to_string() + ".");
            }
            None => {}
        }
        left = if which { Some(twice(a)) } else { None };
        right = if turn == 0 { Some(a) } else { None };
    }
    all
}

struct Log {
    text: String,
    lines: Vec<String>,
}

impl Log {
    fn step(&mut self, name: &str) -> String {
        self.text.push_str(name);
        self.text.clone()
    }

    fn index(&mut self, index: usize) -> usize {
        self.text += "i";
        index
    }

    fn end_line(&mut self) {
        self.lines.push(self.text.clone());
        self.text.clear();
    }

    fn mark(&mut self, index: usize) {
        self.lines[index] += &self.text;
        self.lines[index].push_str(" ");
        self.lines[index].push_str("marked");
    }
}

pub fn order_of_changes(a: &str) -> Vec<String> {
    let mut log = Log { text: a.to_string(), lines: Vec::new() };
    let first = log.step("1") + &log.step("2") + "|" + &log.step("3");
    let second = log.text.clone() + &log.step("4") + &log.text;
    log.end_line();
    log.end_line();
    log.text += "5";
    log.mark(1);
    let mut lines = vec![String::from("x"), String::from("y")];
    lines[log.index(1)] += &log.step("6");
    lines[log.index(0)].push_str(&log.step("7"));
    lines[log.index(0)].clear();
    let text = log.text.clone();
    let joined = text + &{ log.text.clear(); log.text.push_str("8"); log.step("9") };
    log.lines.push(joined);
    log.lines.push(first);
    log.lines.push(second);
    log.lines.push(log.text);
    for line in lines {
        log.lines.push(line);
    }
    log.lines
}

fn checked(text: &str, limit: usize) -> &str {
    if text.len() - limit < 2 { text } else { "long" }
}

pub fn order_of_stops(form: u8, index: usize, limit: usize) -> String {
    let mut lines = vec!["ab".to_string()];
    match form {
        0 => lines[index] += checked("abc", limit),
        1 => lines[index].push_str(checked("abc", limit)),
        _ => return lines[index].clone() + checked("abc", limit),
    }
    lines[0].clone()
}

pub fn changed_alone(a: &str) -> Vec<String> {
    let text = a.to_string();
    let mut copy = text.clone();
    copy += "1";
    let mut named = Named { name: copy.clone(), parts: vec![copy.clone(), copy] };
    let name = named.name.clone();
    named.name.push_str("2");
    let mut parts = named.parts.clone();
    parts[0] += "3";
    parts[1].clear();
    let mut by_name = HashMap::new();
    by_name.insert(name.clone(), parts[0].clone());
    by_name.insert(parts[0].clone(), name.clone());
    parts[0] += "4";
    let mut moved = name;
    moved.push_str("5");
    let mut found = by_name[&(a.to_string() + "1")].clone();
    found += "6";
    let again = by_name[&(a.to_string() + "1")].clone();
    let kept = by_name.contains_key(&moved);
    if kept {
        moved.clear();
    }
    let mut all = vec![text, named.name, moved, found, again];
    for part in &named.parts {
        all.push(part.clone());
    }
    for part in parts {
        all.push(part);
    }
    all
}

pub fn read_while_changed(a: &str) -> String {
    let mut text = a.to_string();
    text += &text.clone();
    text.push_str(&text.clone());
    text = text.clone() + "-" + &text;
    text = text + "|";
    text += if text.is_empty() { "empty" } else { a };
    text.push_str(match a { "" => "none", other => other });
    text
}

pub fn in_loops(parts: &[String], separator: &str) -> String {
    let mut text = String::new();
    for part in parts {
        if !text.is_empty() {
            text += separator;
        }
        text += part;
    }
    for turn in 0..3 {
        if turn == 1 {
            text.clear();
            text += "again";
        }
        text = text + separator + "x";
    }
    text
}

pub fn names_of_go(string: &str) -> String {
    let mut len = String::from(string);
    len += string;
    len.clone() + string + &len
}

pub fn of_signed(a: i8, b: i16, c: i32, d: i64, e: isize) -> String {
    a.to_string() + " " + &b.to_string() + " " + &c.to_string() + " " + &d.to_string() + " " + &e.to_string()
}

pub fn of_unsigned(a: u8, b: u16, c: u32, d: u64, e: usize) -> String {
    a.to_string() + " " + &b.to_string() + " " + &c.to_string() + " " + &d.to_string() + " " + &e.to_string()
}

pub fn of_references(a: &i64, b: &bool, all: &[u8]) -> String {
    let mut text = a.to_string() + "," + &(*b).to_string() + "," + &(&all.len()).to_string();
    for number in all {
        text += ",";
        text += &number.to_string();
    }
    text
}

pub fn of_literals() -> Vec<String> {
    vec![
        1.to_string(),
        (-1).to_string(),
        (-0).to_string(),
        (-2147483648).to_string(),
        (-128i8).to_string(),
        (-9223372036854775808i64).to_string(),
        9223372036854775807i64.to_string(),
        18446744073709551615u64.to_string(),
        7usize.to_string(),
        (3 / 2).to_string(),
        true.to_string(),
        (&false).to_string(),
        (1 < 2).to_string(),
    ]
}

pub fn of_calculations(a: i32, b: i32) -> Vec<String> {
    let mut count = 250;
    let text = count.to_string();
    count += 5u8;
    let sum = (a + b).to_string();
    let half = (a / 2).to_string() + &(a % 2 == 0).to_string();
    vec![text, count.to_string(), sum, half, (-a).to_string(), (if a < b { a } else { b }).to_string()]
}

pub fn numbered(fmt: &str, count: u32) -> String {
    let mut text = String::from(fmt);
    let mut turn = 0;
    while turn < count && text != fmt.to_string() + &10.to_string() {
        text += &turn.to_string();
        turn += 1;
    }
    text + "/" + &turn.to_string()
}

mod own {
    pub struct String {
        pub length: usize,
    }

    impl String {
        pub fn from(text: &str) -> String {
            String { length: text.len() }
        }
    }

    pub fn length(text: &str) -> usize {
        String::from(text).length
    }
}

pub fn own_type(text: &str) -> usize {
    own::length(text) + own::String::from("ab").length + String::from(text).len() * 10
}
