struct Entry {
    line: String,
    boxed: Box<String>,
}

const SEPARATOR: char = ':';
const DASH: &str = "-";

fn texts(longest: usize) -> Vec<String> {
    let mut texts = vec![String::new()];
    let mut start = 0;
    for _ in 0..longest {
        let end = texts.len();
        for index in start..end {
            for letter in vec!["a", "b", "é"] {
                texts.push(format!("{}{letter}", texts[index]));
            }
        }
        start = end;
    }
    texts
}

fn sets() -> Vec<Vec<char>> {
    vec![
        Vec::new(),
        vec!['a'],
        vec!['é'],
        vec!['b', 'a'],
        vec!['é', 'é', 'x'],
        vec!['a', 'b', 'é'],
    ]
}

fn is_letter_a(character: char) -> bool {
    character == 'a'
}

fn asked(character: char, sought: char) -> bool {
    print!("{character}");
    character == sought
}

fn drawn(character: char) -> char {
    println!("drawn {character}");
    character
}

fn made(text: &str) -> String {
    println!("made {text}");
    text.to_owned()
}

pub fn by_text() {
    for text in &texts(4) {
        for sought in &texts(2) {
            let sought = sought.as_str();
            println!(
                "{text:?} {sought:?} {} {:?} {:?} {} {}",
                text.contains(sought),
                text.find(sought),
                text.rfind(sought),
                text.starts_with(sought),
                text.ends_with(sought)
            );
            println!(
                "{:?} {:?} {:?} {:?}",
                text.strip_prefix(sought),
                text.strip_suffix(sought),
                text.split_once(sought),
                text.rsplit_once(sought)
            );
            println!(
                "{:?} {:?} {:?} {:?}",
                text.replace(sought, "-é"),
                text.replace(sought, ""),
                text.trim_start_matches(sought),
                text.trim_end_matches(sought)
            );
        }
    }
}

pub fn by_character() {
    for text in &texts(4) {
        for sought in vec!['a', 'é', 'x'] {
            println!(
                "{text:?} {sought:?} {} {:?} {:?} {} {}",
                text.contains(sought),
                text.find(sought),
                text.rfind(sought),
                text.starts_with(sought),
                text.ends_with(sought)
            );
            println!(
                "{:?} {:?} {:?} {:?}",
                text.strip_prefix(sought),
                text.strip_suffix(sought),
                text.split_once(sought),
                text.rsplit_once(sought)
            );
            println!(
                "{:?} {:?} {:?} {:?}",
                text.replace(sought, "aa"),
                text.trim_matches(sought),
                text.trim_start_matches(sought),
                text.trim_end_matches(sought)
            );
        }
    }
}

pub fn by_set() {
    for text in &texts(4) {
        for sought in &sets() {
            let sought = &sought[..];
            println!(
                "{text:?} {sought:?} {} {:?} {:?} {} {}",
                text.contains(sought),
                text.find(sought),
                text.rfind(sought),
                text.starts_with(sought),
                text.ends_with(sought)
            );
            println!(
                "{:?} {:?} {:?} {:?}",
                text.strip_prefix(sought),
                text.strip_suffix(sought),
                text.split_once(sought),
                text.rsplit_once(sought)
            );
            println!(
                "{:?} {:?} {:?} {:?}",
                text.replace(sought, "aé"),
                text.trim_matches(sought),
                text.trim_start_matches(sought),
                text.trim_end_matches(sought)
            );
        }
    }
}

fn traced(text: &str, sought: char) {
    println!(" of {text:?}");
    println!(" {}", text.contains(|c| asked(c, sought)));
    println!(" {:?}", text.find(|c| asked(c, sought)));
    println!(" {:?}", text.rfind(|c| asked(c, sought)));
    println!(" {}", text.starts_with(|c| asked(c, sought)));
    println!(" {}", text.ends_with(|c| asked(c, sought)));
    println!(" {:?}", text.strip_prefix(|c| asked(c, sought)));
    println!(" {:?}", text.strip_suffix(|c| asked(c, sought)));
    println!(" {:?}", text.split_once(|c| asked(c, sought)));
    println!(" {:?}", text.rsplit_once(|c| asked(c, sought)));
    println!(" {:?}", text.replace(|c| asked(c, sought), "-"));
    println!(" {:?}", text.trim_matches(|c| asked(c, sought)));
    println!(" {:?}", text.trim_start_matches(|c| asked(c, sought)));
    println!(" {:?}", text.trim_end_matches(|c| asked(c, sought)));
}

pub fn by_closure() {
    for text in &texts(4) {
        traced(text, 'a');
        traced(text, 'é');
    }
    for text in vec!["  a  ", "   ", "", " ab ", "\u{fffd}😀\0"] {
        traced(text, ' ');
        traced(text, '\u{fffd}');
    }
}

fn held(text: &str, holds: impl Fn(char) -> bool) {
    println!("{:?} {:?}", text.find(&holds), text.rfind(&holds));
    println!("{:?}", text.trim_matches(holds));
}

pub fn by_function() {
    let is_e = |c: char| c == 'é';
    for text in vec!["aéa", "1é2", "é", "bab"] {
        println!(
            "{:?} {:?}",
            text.split_once(is_letter_a),
            text.rfind(is_letter_a)
        );
        println!(
            "{:?} {:?}",
            text.trim_matches(char::is_alphabetic),
            text.find(char::is_numeric)
        );
        println!("{} {}", text.contains(&is_letter_a), text.contains(is_e));
        println!("{:?}", text.replace(|c| "é1".contains(c), "_"));
        held(text, is_letter_a);
        held(text, |c| c != 'a');
    }
}

pub fn of_other_places() {
    let mut entry = Entry {
        line: "a:b-c:é".to_string(),
        boxed: Box::new("--é--".to_string()),
    };
    let owned = "-".to_string();
    println!(
        "{:?} {:?}",
        entry.line.find(SEPARATOR),
        entry.line.find(DASH)
    );
    println!(
        "{:?} {:?}",
        entry.line.rfind(&owned),
        entry.boxed.rfind(&owned)
    );
    println!("{:?}", entry.line[2..].split_once(SEPARATOR));
    println!("{:?}", entry.boxed.trim_matches('-'));
    let changed = &mut entry.line;
    println!("{:?}", changed.rsplit_once(':'));
    *changed = changed.replace(SEPARATOR, &owned);
    println!("{:?} {}", entry.line, "a\"b\\".replace('"', "\\"));
    let words = vec!["b", "zz", ""];
    for word in &words {
        println!("{:?}", entry.line.find(*word));
    }
    let found: Vec<_> = words
        .iter()
        .filter(|word| entry.line.contains(**word))
        .collect();
    println!("{found:?}");
    let first = words.first();
    if let Some(word) = first {
        println!("{:?}", "abc".split_once(word));
    }
    let byte = 45u8;
    println!("{:?}", entry.line.find(byte as char));
    let is_dash = entry.line.contains('-');
    println!(
        "{:?}",
        entry.line.find(if is_dash { SEPARATOR } else { 'x' })
    );
    println!(
        "{:?}",
        entry.line.find(if is_dash {
            is_letter_a
        } else {
            char::is_numeric
        })
    );
}

fn copied<T: Clone>(value: &T) -> T {
    value.clone()
}

fn same<T>(value: T) -> T {
    value
}

fn chosen_from(text: &str, is_first: bool, character: char, sought: &str, set: &[char]) {
    println!(
        "{:?} {:?}",
        text.find(if is_first {
            copied(&character)
        } else {
            SEPARATOR
        }),
        text.rfind(match is_first {
            true => character,
            false => copied(&SEPARATOR),
        })
    );
    println!(
        "{:?} {:?}",
        text.split_once(if is_first { same(sought) } else { DASH }),
        text.replace(if is_first { set } else { same(&set[1..]) }, "+")
    );
    let owned = sought.to_string();
    let boxed = Box::new(sought.to_string());
    println!(
        "{:?} {:?}",
        text.find(&*owned),
        text.replace(if is_first { &**boxed } else { "é" }, "_")
    );
    let borrowed = &boxed;
    println!(
        "{:?} {:?}",
        text.rfind(if is_first { &*borrowed } else { sought }),
        text.split_once(match character {
            'b' => DASH,
            _ => &*borrowed,
        })
    );
    println!(
        "{:?} {:?}",
        text.rfind(&*set),
        text.strip_suffix(&*set.to_vec())
    );
    println!(
        "{:?} {:?}",
        text.trim_matches({
            let is_letter_a = 'é';
            if is_first {
                copied(&is_letter_a)
            } else {
                is_letter_a
            }
        }),
        text.strip_prefix(loop {
            if is_first {
                break copied(&character);
            }
            break 'a';
        })
    );
    println!(
        "{:?} {:?}",
        text.find(loop {
            break is_letter_a;
        }),
        text.trim_end_matches(loop {
            break |c| asked(c, character);
        })
    );
}

pub fn chosen() {
    let set = vec!['b', 'a'];
    for text in vec!["a:b-c:é", "éb:aé", ""] {
        chosen_from(text, true, 'b', ":", &set);
        chosen_from(text, false, 'é', "b", &set);
    }
}

pub fn taken_apart() {
    for line in vec!["key=value", "=", "key", "a=b=c", "é: 1"] {
        if let Some((key, value)) = line.split_once('=') {
            println!("{key:?} {value:?}");
        }
        if let Some((key, value)) = line.rsplit_once("=") {
            println!("{key:?} {value:?}");
        }
        if let Some(index) = line.find(':') {
            println!("{index} {:?} {:?}", &line[..index], &line[index..]);
        }
        let Some(rest) = line.strip_prefix("key") else {
            println!("no key");
            continue;
        };
        println!("{rest:?} {}", rest.strip_suffix('c').unwrap_or("none"));
    }
}

pub fn without_a_value() {
    let none: Option<usize> = None;
    let no_text: Option<&str> = None;
    let no_pair: Option<(&str, &str)> = None;
    println!("{} {}", "ab".find('x') == none, "ab".rfind("x") == none);
    println!(
        "{} {}",
        "ab".strip_prefix("b") == no_text,
        "ab".strip_suffix("a") == no_text
    );
    println!("{}", "ab".strip_prefix(is_letter_a) == Some("b"));
    println!("{}", "b".strip_prefix(is_letter_a) == no_text);
    println!("{}", "b".strip_suffix(is_letter_a) == no_text);
    println!(
        "{} {}",
        "ab".split_once("x") == no_pair,
        "ab".rsplit_once("x") == no_pair
    );
    println!("{}", "b".split_once(is_letter_a) == no_pair);
    println!("{}", "b".rsplit_once(is_letter_a) == no_pair);
}

pub fn in_order() {
    let words = vec!["a-b".to_string(), "c".to_string()];
    println!("{:?}", words[made("").len()].find(drawn('b')));
    println!("{:?}", made("a-b").replace(&made("-"), &made("+")));
    println!(
        "{:?}",
        made("ab").replace(
            {
                println!("pattern");
                |c| asked(c, 'a')
            },
            &made("x")
        )
    );
    let mut text = "a-b";
    let found = text.find({
        text = "-";
        '-'
    });
    println!("{found:?} {text}");
    let mut letters = vec!['a', 'b'];
    let before = ("cb".contains(&letters[..]), {
        letters[1] = 'x';
        letters.len()
    });
    println!("{before:?} {letters:?}");
}

pub fn counted() {
    let mut calls = 0;
    let found = (
        calls,
        "abc".find(|c| {
            calls += 1;
            c == 'b'
        }),
        calls,
    );
    println!("{found:?}");
    let contained = (
        calls,
        "abc".contains(|c| {
            calls += 1;
            c == 'x'
        }),
        calls,
    );
    println!("{contained:?}");
    let trimmed = (
        calls,
        "abca".trim_start_matches(|c| {
            calls += 1;
            c == 'a'
        }),
        calls,
        "abca".trim_end_matches(|c| {
            calls += 1;
            c == 'a'
        }),
        calls,
    );
    println!("{trimmed:?}");
    let mut limit = 'b';
    let below = (
        "abc".contains(|c| c > limit),
        {
            limit = 'z';
            limit
        },
        "abc".contains(|c| c > limit),
    );
    println!("{below:?}");
    let mut seen = String::new();
    let replaced = "aéa".replace(
        |c| {
            seen.push(c);
            seen.len() > 1
        },
        "_",
    );
    println!("{replaced} {seen}");
}

pub fn panicking() {
    let mut left = 3;
    let replaced = "abcdef".replace(
        |c| {
            print!("{c}");
            if left == 0 {
                panic!("no more than three");
            }
            left -= 1;
            true
        },
        "-",
    );
    println!("{replaced}");
}

pub fn panicking_from_the_end() {
    let trimmed = "aéb".trim_end_matches(|c| match c {
        'b' => true,
        _ => panic!("stopped at {c}"),
    });
    println!("{trimmed}");
}
