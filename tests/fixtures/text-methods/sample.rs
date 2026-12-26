#[derive(Debug, Clone)]
struct Note {
    title: String,
    lines: Vec<String>,
    boxed: Box<String>,
    next: Option<String>,
}

enum Label {
    Named(String),
    Blank,
}

struct Tag {
    name: String,
}

impl Tag {
    fn trim(&self) -> usize {
        self.name.len()
    }

    fn to_owned(&self) -> u8 {
        7
    }
}

const RISING: &str = "aé値😀";
const FALLING: &str = "😀値éa";
const SPACED: &str = " \té\u{a0}";
const TWICE: usize = 2;

fn texts() -> Vec<&'static str> {
    vec!["", "a", RISING, FALLING, SPACED]
}

fn noted() -> Note {
    Note {
        title: "ttü".to_string(),
        lines: vec!["12é".to_string(), "34値".to_string()],
        boxed: Box::new("bbé".to_string()),
        next: Some("nn😀".to_string()),
    }
}

fn seen(value: usize) -> usize {
    println!("seen {value}");
    value
}

fn drawn(character: char) -> char {
    println!("drawn {character}");
    character
}

fn made(text: &str) -> String {
    println!("made {text}");
    text.to_owned()
}

fn sum(bytes: &[u8]) -> usize {
    let mut total = 0;
    for byte in bytes {
        total += *byte as usize;
    }
    total
}

pub fn boundaries(at: usize) {
    for text in texts() {
        let owned = text.to_owned();
        println!(
            "{} {}",
            text.is_char_boundary(at),
            owned.is_char_boundary(at)
        );
    }
    println!("{}", RISING.is_char_boundary(usize::MAX));
}

pub fn removed_from_the_first(at: usize) {
    let mut text = RISING.to_owned();
    println!("{} {text}", text.clone().len());
    let removed = text.remove(at);
    println!("{removed} {text}");
}

pub fn removed_from_the_second(at: usize) {
    let mut text = FALLING.to_owned();
    println!("{:?}", (text.len(), text.remove(at), text.len()));
    println!("{text}");
}

pub fn removed_from_nothing(at: usize) {
    let mut text = String::new();
    println!("{}", text.remove(at));
}

pub fn inserted(at: usize) {
    let mut text = RISING.to_owned();
    text.insert(at, 'ß');
    println!("{text}");
    text.insert(at, 'x');
    println!("{text}");
}

pub fn inserted_into_nothing(at: usize) {
    let mut text = String::new();
    text.insert(at, '値');
    println!("{text}");
}

pub fn inserted_texts(at: usize) {
    let mut text = FALLING.to_owned();
    text.insert_str(at, "");
    println!("{text}");
    text.insert_str(at, &text.clone());
    println!("{text}");
    text.insert_str(text.len(), "<é>");
    println!("{text}");
}

pub fn truncated(at: usize) {
    let mut text = RISING.to_owned();
    text.truncate(at);
    println!("{text}");
    text.truncate(usize::MAX);
    println!("{text}");
    text.truncate(0);
    println!("{text:?}");
}

pub fn truncated_by_one(at: usize) {
    let mut text = SPACED.to_owned();
    for _ in 0..at {
        text.truncate(text.len() - 1);
        println!("{text:?}");
    }
}

pub fn popped(at: usize) {
    for text in texts() {
        let mut text = text.to_owned();
        for _ in 0..at % 6 {
            println!("{:?}", (text.len(), text.pop(), text.len()));
        }
        while let Some(character) = text.pop() {
            print!("{character}|");
        }
        println!("{text:?}");
    }
}

pub fn repeated(at: usize) {
    println!("{:?} {:?}", "".repeat(at), "".repeat(usize::MAX));
    println!("{} {}", "-".repeat(3), "é".repeat(TWICE));
    println!("{}", "é".repeat(at % 7));
    let text = RISING;
    println!("{}", text.repeat(seen(at % 3)));
    println!(
        "{}",
        made("m").repeat({
            let count = seen(at % 4);
            count + 1
        })
    );
    println!("{}", text.repeat(at).len());
}

pub fn repeated_too_often(at: usize) {
    println!("{}", RISING.repeat(at / 3));
}

pub fn trimmed(at: usize) {
    for text in texts() {
        let owned = text.repeat(at % 3);
        println!(
            "{:?} {:?} {:?}",
            text.trim(),
            text.trim_start(),
            text.trim_end()
        );
        println!(
            "{:?} {:?} {:?}",
            owned.trim(),
            owned.trim_start(),
            owned.trim_end()
        );
    }
    println!("{}", made(" of a temporary ").trim());
    let mut line = " key ".to_owned();
    let key = line.trim().to_owned();
    line.clear();
    println!("{key}{line}");
    let words = vec![" a", "b "];
    if let Some(word) = words.first() {
        println!("{:?} {:?}", word.trim(), word.to_owned());
    }
}

pub fn trimmed_of_every_character(at: usize) {
    if at > 0 {
        return;
    }
    let mut spaces = 0;
    let mut kept = 0;
    for code in 0..0x110000 {
        if let Some(character) = char::from_u32(code) {
            let mut text = "a".to_owned();
            text.insert(0, character);
            text.push(character);
            let (both, start, end) = (
                text.trim().len(),
                text.trim_start().len(),
                text.trim_end().len(),
            );
            if both == 1 {
                spaces += code;
            }
            kept = (kept * 31 + both * 7 + start * 3 + end) % 1_000_007;
        }
    }
    println!("{spaces} {kept}");
}

pub fn copied(at: usize) {
    let list = vec!["a", "é"];
    let words: &[&str] = &list;
    let copies: Vec<&str> = words.iter().map(|word| word.to_owned()).collect();
    println!("{copies:?}");
    let numbers = vec![1, 2, 3];
    let bytes: &[u8] = &numbers;
    let mut owned = bytes.to_owned();
    owned.push(4);
    println!("{bytes:?} {owned:?}");
    let first = noted();
    let borrowed = &first;
    let mut second = borrowed.to_owned();
    second.title.push('!');
    second.lines[0].clear();
    second.boxed.clear();
    println!("{first:?} {second:?}");
    let tag = Tag { name: made(" t ") };
    println!("{} {}", tag.trim(), tag.to_owned());
    println!("{}", at.to_owned());
}

pub fn as_bytes(at: usize) {
    let text = RISING;
    let owned = text.to_owned();
    for byte in owned.as_bytes() {
        print!("{byte} ");
    }
    println!("{} {}", sum(text.as_bytes()), text.as_bytes().len());
    println!("{}", owned.as_bytes() == text.as_bytes());
    println!("{}", owned.as_bytes() == FALLING.as_bytes());
    let mut bytes = owned.clone().into_bytes();
    bytes[0] += 1;
    bytes.push(0);
    println!("{bytes:?} {owned} {}", owned.as_str().len());
    println!("{}", text.as_bytes()[at]);
}

pub fn of_ascii(at: usize) {
    let texts = vec![
        "", "k", "K", "\u{212a}", "s", "S", "ſ", "@AZ[`az{", "@az[`AZ{", "é", "É", "\u{7f}",
        "\u{80}", "Straße", "STRAßE",
    ];
    for text in &texts {
        println!(
            "{text} {} {} {}",
            text.is_ascii(),
            text.to_ascii_uppercase(),
            text.to_ascii_lowercase()
        );
        for other in &texts {
            print!("{} ", text.eq_ignore_ascii_case(other));
        }
        let mut owned = text.repeat(at % 2 + 1);
        owned.make_ascii_uppercase();
        print!("{owned} ");
        owned.make_ascii_lowercase();
        println!("{owned}");
    }
}

fn changed_behind(note: &mut Note, at: usize) {
    note.title.insert(seen(at), drawn('ü'));
    println!("{note:?}");
    note.lines[seen(1)].insert_str(seen(at), &made("+"));
    println!("{note:?}");
    note.lines[seen(0)].make_ascii_uppercase();
    println!("{:?} {:?}", note.boxed.pop(), note.title.remove(at));
    note.boxed.insert(at, 'o');
    if let Some(ref mut text) = note.next {
        println!("{:?}", text.pop());
        text.insert(at, 'N');
    }
    if let Some(text) = &mut note.next {
        text.truncate(at);
    }
}

pub fn in_other_places(at: usize) {
    let mut note = noted();
    changed_behind(&mut note, at);
    println!("{note:?}");
    let mut label = Label::Named("llé".to_owned());
    if let Label::Named(text) = &mut label {
        text.insert(at, 'L');
        text.pop();
    }
    match label {
        Label::Named(text) => println!("{text}"),
        Label::Blank => println!("blank"),
    }
    let _blank = Label::Blank;
    let mut captured = "ccé".to_owned();
    let mut change = |character: char| {
        captured.insert(at, character);
        captured.pop()
    };
    println!("{:?} {:?}", change('1'), change('2'));
    println!("{captured}");
}

pub fn in_order(at: usize) {
    let mut n = at;
    let mut text = "abé".to_owned();
    text.insert(n, {
        n += 1;
        'x'
    });
    text.insert(text.len(), 'c');
    text.truncate(text.len() - 1);
    println!("{text} {n}");
    let before = text.clone();
    let shown: &str = &before;
    let last = text.pop();
    println!("{shown} {text} {last:?}");
    println!("{}", text.len() + text.remove(at).len_utf8() + text.len());
    let changed = &mut text;
    changed.insert_str(changed.len(), "é值");
    println!("{} {changed}", changed.remove(at));
}

pub fn in_order_of_element(at: usize) {
    let mut words = vec!["w".to_owned(), "xy".to_owned()];
    words[seen(at)].insert(seen(at), drawn('m'));
    println!("{words:?}");
    let character = words[seen(1)].remove(seen(at));
    println!("{character} {words:?}");
}
