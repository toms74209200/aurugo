#[derive(Debug)]
pub struct Line {
    pub title: String,
    pub initials: String,
}

pub fn line_of(text: &str) -> Line {
    let words: Vec<&str> = text.split(' ').collect();
    Line {
        title: words
            .iter()
            .map(|w| capitalized(w))
            .collect::<Vec<_>>()
            .join(" "),
        initials: words.iter().flat_map(|w| w.chars().take(1)).collect(),
    }
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + &chars.collect::<String>(),
        None => String::new(),
    }
}

fn shown(text: String) {
    println!("{} {text:?}", text.len());
}

pub fn of_chars(text: &str) {
    let reversed = text.chars().rev().collect::<String>();
    let kept: String = text.chars().filter(|c| c.is_alphanumeric()).collect();
    println!("{reversed:?} {kept:?}");
    let slug = text
        .chars()
        .map(|c| if c == ' ' { '_' } else { c })
        .collect();
    shown(slug);
    shown(text.chars().take(3).collect::<String>() + "...");
    let list: Vec<char> = text.chars().collect();
    let lent: String = list.iter().collect();
    let copied: String = list.iter().copied().collect();
    let half: String = list[list.len() / 2..].iter().rev().collect();
    println!("{} {lent:?} {copied:?} {half:?}", list.len());
    let same: String = text.chars().collect();
    let owned: String = list.into_iter().collect();
    println!("{}", same == owned && owned == text);
    let later;
    later = text
        .char_indices()
        .map(|(i, _)| (i % 10).to_string())
        .collect();
    shown(later);
}

pub fn of_parts(texts: &[&str], owned: Vec<String>) -> String {
    let all: String = texts.iter().copied().collect();
    let lengths = texts
        .iter()
        .map(|t| t.len().to_string())
        .collect::<String>();
    let parts = owned.iter().map(|t| t.as_str()).skip(1).collect::<String>();
    println!("{all:?} {lengths:?} {parts:?}");
    let lines: String = all.lines().collect();
    let words: String = all.split_whitespace().collect();
    println!("{lines:?} {words:?}");
    owned.into_iter().collect()
}

pub fn repeated(count: usize) -> String {
    (0..count).map(|_| '-').collect()
}

pub fn edges() {
    let edges = vec![
        '\0',
        '\u{7f}',
        '\u{80}',
        '\u{7ff}',
        '\u{800}',
        '\u{d7ff}',
        '\u{e000}',
        '\u{fffd}',
        '\u{ffff}',
        '\u{10000}',
        '\u{10ffff}',
    ];
    let text: String = edges.iter().map(|c| *c).collect();
    println!("{:?}", text.as_bytes());
    let joined: String = edges.into_iter().collect();
    println!("{}", joined == text);
    let every: String = ('\0'..=char::MAX).collect();
    let sum = every
        .bytes()
        .fold(7u32, |sum, byte| (sum * 31 + byte as u32) % 1_000_003);
    println!("{} {sum}", every.len());
}

pub fn asked(short: &[char], long: &[char]) {
    let left = |c: &char| {
        println!("left {c}");
        *c
    };
    let right = |c: &char| {
        println!("right {c}");
        *c
    };
    let chars: String = short
        .iter()
        .map(left)
        .zip(long.iter().map(right))
        .map(|(a, _)| a)
        .collect();
    println!("{chars:?}");
    let texts: String = long
        .iter()
        .map(left)
        .skip(1)
        .zip(short.iter().map(right))
        .map(|(a, b)| format!("{a}{b}"))
        .collect();
    println!("{texts:?}");
    let mut rest = long.iter().map(left);
    let parts: String = rest
        .by_ref()
        .zip("ab".chars())
        .map(|(_, b)| if b == 'a' { "one" } else { "two" })
        .collect();
    println!("{parts:?} {:?}", rest.next());
    let owned: String = rest
        .by_ref()
        .take_while(|c| *c != 'z')
        .map(|c| c.to_string())
        .collect();
    println!("{owned:?} {:?}", rest.next());
}

pub fn decoded(codes: &[u8]) -> Result<String, String> {
    let char_of = |code: &u8| {
        println!("code {code}");
        if *code < 128 {
            Ok(*code as char)
        } else {
            Err(format!("bad {code}"))
        }
    };
    let owned = codes
        .iter()
        .map(|code| char_of(code).map(|c| c.to_string()))
        .collect::<Result<String, _>>();
    println!("{owned:?}");
    let some: Option<String> = codes
        .iter()
        .map(|code| if *code > 64 { Some("+") } else { None })
        .collect();
    println!("{some:?}");
    let mut left = codes.iter().map(char_of);
    let nested: Vec<Result<String, String>> = (0..2).map(|_| left.by_ref().collect()).collect();
    println!("{nested:?}");
    codes.iter().map(char_of).collect()
}

pub fn extended(mut text: String, chars: Vec<char>, owned: Vec<String>) -> String {
    text.extend(&chars);
    text.extend(chars.iter().rev());
    text.extend(chars);
    println!("{text:?}");
    text.extend(owned.iter().map(|t| t.as_str()));
    text.extend(owned.iter().enumerate().map(|(i, t)| format!("{i}{t}")));
    text.extend(owned);
    println!("{text:?}");
    let mut later = Vec::new();
    text.extend(later.iter().copied());
    later.push("later");
    text.extend(later);
    let mut held = Line {
        title: text.clone(),
        initials: String::new(),
    };
    held.initials.extend(text.split(char::is_numeric));
    let mut rest = text.chars();
    held.title.extend(rest.by_ref().take(2));
    held.title.extend(rest.skip(3).step_by(2));
    println!("{held:?}");
    text.extend(text.clone().chars().filter(|c| c.is_ascii_digit()));
    text
}
