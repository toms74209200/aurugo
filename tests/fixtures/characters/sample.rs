use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Token {
    End,
    Letter(char),
    Between { first: char, last: char },
}

#[derive(Clone, PartialEq)]
struct Cursor {
    current: char,
    seen: Vec<char>,
    before: Option<char>,
}

trait Label {
    fn label(&self) -> String;
}

impl Label for Token {
    fn label(&self) -> String {
        match self {
            Token::End => "end".to_string(),
            Token::Letter(c) => c.to_string(),
            Token::Between { first, last } => format!("{first}-{last}"),
        }
    }
}

fn escapes() -> Vec<char> {
    vec![
        'a', '"', '\'', '\\', '\n', '\r', '\t', '\0', '\x41', '\x7f', '\u{e9}', '値', '😀',
        '\u{1F600}', '\u{200d}', '\u{10FFFF}', ' ',
    ]
}

fn class(c: char) -> u8 {
    match c {
        'a'..='z' | 'A'..='Z' | '_' => 1,
        '0'..='9' => 2,
        ' ' | '\n' | '\t' => 3,
        '\'' | '"' | '\\' => 4,
        ..'\u{80}' => 5,
        '\u{4e00}'..='\u{9fff}' => 6,
        '😀'.. => 7,
        _ => 8,
    }
}

fn is_vowel(c: &char) -> bool {
    match c {
        'a' | 'e' | 'i' | 'o' | 'u' => true,
        _ => false,
    }
}

fn weight(token: &Token) -> u8 {
    match token {
        Token::End => 0,
        Token::Letter('a') => 1,
        Token::Letter('b'..='d') => 2,
        Token::Letter(_) => 3,
        Token::Between { first: 'a', last: 'x'.. } => 4,
        Token::Between { first, last } if first == last => 5,
        Token::Between { .. } => 6,
    }
}

fn guarded(c: char, is_open: bool) -> u8 {
    match c {
        'a' | 'c'..='e' if is_open => 1,
        ..='c' => 2,
        c if c > 'x' => 3,
        _ => 4,
    }
}

fn largest<T: PartialOrd + Copy>(values: &[T], first: T) -> T {
    let mut largest = first;
    for value in values {
        if *value > largest {
            largest = *value;
        }
    }
    largest
}

fn first<'a>(all: &'a Vec<char>, otherwise: &'a char) -> &'a char {
    'search: loop {
        for c in all {
            if *c != 'x' {
                break 'search c;
            }
        }
        break 'search otherwise;
    }
}

pub fn matches() {
    for c in escapes() {
        println!("{} {}", class(c), is_vowel(&c));
    }
    println!("{}", class(match 'b' { 'b' => '7', other => other }));
    for c in vec!['a', 'b', 'c', 'd', 'e', 'f', 'x', 'y'] {
        println!("{} {}", guarded(c, true), guarded(c, false));
    }
    let tokens = vec![
        Token::End,
        Token::Letter('a'),
        Token::Letter('c'),
        Token::Letter('é'),
        Token::Between { first: 'a', last: 'z' },
        Token::Between { first: 'a', last: 'a' },
        Token::Between { first: 'b', last: 'c' },
    ];
    for token in &tokens {
        println!("{}", weight(token));
    }
}

pub fn comparisons() {
    let letter = 'b';
    println!("{} {}", letter == 'b', letter != 'b');
    println!("{} {}", letter < 'c', letter >= '値');
    println!("{} {}", 'a' < 'b', '\'' == '"');
    let all = escapes();
    println!("{}", largest(&all, 'a') == '\u{10FFFF}');
    println!("{}", first(&all, &letter) == &'a');
    println!("{}", first(&vec!['x'], &letter) == &letter);
    println!("{}", all == escapes());
    println!("{}", Some(letter) == Some('b'));
}

pub fn collections() {
    let cursor = Cursor {
        current: 'c',
        seen: vec!['a', 'b'],
        before: None,
    };
    let mut next = cursor.clone();
    next.seen.push(next.current);
    next.before = Some(next.current);
    next.current = 'd';
    println!("{} {}", cursor == next, cursor.seen.len());
    println!("{}", next.before == Some('c') && next.seen[2] == 'c');

    let mut counts: HashMap<char, u8> = HashMap::new();
    for c in vec!['a', 'b', 'a'] {
        let before = match counts.get(&c) {
            Some(count) => *count,
            None => 0,
        };
        counts.insert(c, before + 1);
    }
    println!("{} {}", counts[&'a'], counts[&'b']);
    println!("{}", counts.contains_key(&'c'));

    let mut weights = HashMap::new();
    weights.insert(Token::Letter('a'), 'z');
    println!("{}", weights[&Token::Letter('a')] == 'z');
}

fn next(c: char) -> char {
    (c as u8 + 1) as char
}

fn digit(c: char) -> u32 {
    c as u32 - '0' as u32
}

pub fn casts() {
    for c in escapes() {
        println!("{} {} {}", c as u8, c as i8, c as u16);
        println!("{} {} {}", c as i16, c as u32, c as i32);
        println!("{} {} {}", c as u64, c as i64, c as usize);
        println!("{}", c as u8 as char as u32);
    }
    println!("{} {}", next('a') == 'b', digit('7'));
    println!("{} {}", 97 as char == 'a', 233u8 as char == 'é');
    println!("{} {} {}", 'é' as u8, 'é' as i8, '値' as u8);
    println!("{} {}", '😀' as u16, '\u{10FFFF}' as isize);
    println!("{}", !0u8 as char == '\u{ff}');
    println!("{}", 'x' as char == 'x');
    let mut all = Vec::new();
    for code in 0..=255u8 {
        all.push(code as char);
    }
    println!("{} {}", all[65] == 'A', all[255] as u32);
}

fn joined(all: &[char]) -> String {
    let mut text = String::new();
    for c in all {
        text.push(*c);
        text.push(',');
    }
    text
}

fn alphabet() -> String {
    let mut text = String::new();
    for code in b_a()..=b_a() + 25 {
        text.push(code as char);
    }
    text
}

fn b_a() -> u8 {
    'a' as u8
}

pub fn texts() {
    let c = '値';
    let e = &'é';
    println!("{c}");
    println!("{}", '\n');
    println!("{} {}{e}", c, 'x');
    print!("{c}");
    println!("[{c:4}] [{c:<4}] [{c:>4}] [{c:^4}] [{c:*^4}] [{c:04}]");
    let width = 3;
    println!("[{:width$}] [{:>1$}] [{:->width$}]", 'a', 5, 'b');
    println!("{} {}", c.to_string() + "!", 'x'.to_string());
    println!("{}", format!("{}{}", e, 98 as char) + &e.to_string());
    println!("{} {}", joined(&escapes()), alphabet());
    println!("{} {}", 65 as char, 65u8);
    for token in vec![
        Token::End,
        Token::Letter('%'),
        Token::Between { first: '"', last: '\\' },
    ] {
        println!("{}", token.label());
    }
    let mut words = vec![String::new(), "b".to_string()];
    words[0].push(c);
    words[1].push('!');
    println!("{} {}", words[0], words[1]);
    eprintln!("{c}");
}
