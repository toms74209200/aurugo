struct Entry {
    line: String,
    boxed: Box<String>,
}

const SEPARATOR: char = ',';
const DASH: &str = "-";
const NOTHING: &str = "";

fn texts(letters: &[&str], longest: usize) -> Vec<String> {
    let mut texts = vec![String::new()];
    let mut start = 0;
    for _ in 0..longest {
        let end = texts.len();
        for index in start..end {
            for letter in letters {
                texts.push(format!("{}{letter}", texts[index]));
            }
        }
        start = end;
    }
    texts
}

fn is_comma(character: char) -> bool {
    print!("{character} ");
    character == ','
}

fn made(text: &str) -> String {
    println!("made {text}");
    text.to_owned()
}

fn place(index: usize) -> usize {
    println!("place {index}");
    index
}

fn first_word(line: &str) -> &str {
    line.split(' ').next().unwrap_or("none")
}

fn words<'a>(line: &'a str, separators: &[char]) -> Vec<&'a str> {
    line.split(separators)
        .filter(|word| !word.is_empty())
        .collect()
}

pub fn split_by_each_pattern() {
    let mut sets: Vec<Vec<char>> = vec![Vec::new(), vec!['a'], vec!['é', 'a'], vec!['b', 'b', 'x']];
    for text in &texts(&vec!["a", "b", "é"], 4) {
        for sought in &texts(&vec!["a", "b", "é"], 2) {
            let parts: Vec<&str> = text.split(sought).collect();
            print!("{text:?} {sought:?} {parts:?}");
            for part in text.split(sought.as_str()) {
                print!(" {part}|");
            }
            println!();
        }
        for sought in vec!['a', 'é', 'x'] {
            let parts: Vec<&str> = text.split(sought).collect();
            let others = text.split(|other| other != sought).collect::<Vec<_>>();
            println!("{text:?} {sought:?} {parts:?} {others:?}");
        }
        for set in &sets {
            let parts: Vec<&str> = text.split(&set[..]).collect();
            println!("{text:?} {set:?} {parts:?}");
        }
    }
    sets.clear();
}

pub fn split_by_literals_and_constants() {
    for text in vec!["", ",", "a,b", ",a--b,", "a, b", "--", "é"] {
        println!("{:?}", text.split(',').collect::<Vec<_>>());
        println!("{:?}", text.split(", ").collect::<Vec<_>>());
        println!("{:?}", text.split("").collect::<Vec<_>>());
        println!("{:?}", text.split(SEPARATOR).collect::<Vec<_>>());
        println!("{:?}", text.split(DASH).collect::<Vec<_>>());
        println!("{:?}", text.split(NOTHING).collect::<Vec<_>>());
        println!("{:?}", text.split(char::is_alphabetic).collect::<Vec<_>>());
    }
}

pub fn lines_and_words() {
    for text in &texts(&vec!["a", "\n", "\r", " "], 5) {
        let lines: Vec<&str> = text.lines().collect();
        let words: Vec<&str> = text.split_whitespace().collect();
        println!("{text:?} {lines:?} {words:?}");
    }
    for line in "first\r\nsecond\rstill\r\r\n\nlast\r".lines() {
        println!("{line:?}");
    }
    for word in " \t one\u{a0}two\n\nthree é ".split_whitespace() {
        println!("{word:?}");
    }
}

pub fn every_character_as_whitespace() {
    let mut text = String::new();
    for character in '\0'..=char::MAX {
        text.clear();
        text.push('a');
        text.push(character);
        text.push('b');
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut decoded = text.char_indices();
        decoded.next();
        if words.len() != 1 || decoded.next() != Some((1, character)) {
            println!("{} {}", character as u32, words.len());
        }
    }
}

pub fn characters_and_bytes() {
    for text in vec!["", "a", "aé値😀\u{fffd}\0b", "é"] {
        for character in text.chars() {
            print!("{character:?} ");
        }
        for byte in text.bytes() {
            print!("{byte} ");
        }
        for (index, character) in text.char_indices() {
            print!("{index}{character:?} ");
        }
        println!();
        println!("{:?}", text.chars().collect::<Vec<_>>());
        println!("{:?}", text.bytes().collect::<Vec<_>>());
        println!("{:?}", text.char_indices().collect::<Vec<_>>());
    }
}

pub fn patterns_of_indices() {
    let text = "aéb値";
    for (index, _) in text.char_indices() {
        print!("{index} ");
    }
    for (_, character) in text.char_indices() {
        print!("{character} ");
    }
    for (_, _) in text.char_indices() {
        print!(". ");
    }
    for _ in text.char_indices() {
        print!(". ");
    }
    for (.., character) in text.char_indices() {
        print!("{character} ");
    }
    println!();
    for pair in text.char_indices() {
        print!("{pair:?} ");
    }
    for mut pair in text.char_indices() {
        pair.0 += 10;
        print!("{} {} ", pair.0, pair.1);
    }
    for whole @ (index, _) in text.char_indices() {
        print!("{index} {whole:?} ");
    }
    println!();
    let index = 100;
    for (mut position, mut character) in text.char_indices() {
        position += index;
        if character == 'é' {
            character = 'e';
        }
        print!("{position}{character} ");
    }
    for (mut unread, _) in text.char_indices() {
        unread = index;
    }
    for (index, character) in text.char_indices() {
        let later = || {
            print!("{index}{character} ");
            index * 2
        };
        print!("{} ", later() + later());
    }
    println!("{index}");
}

pub fn jumps() {
    for part in "a,b,c,d".split(',') {
        if part == "b" {
            continue;
        }
        if part == "d" {
            break;
        }
        println!("{part}");
    }
    for part in "a,b,c,d".split(is_comma) {
        if part == "b" {
            continue;
        }
        if part == "c" {
            break;
        }
        println!("{part}");
    }
    println!();
    'lines: for line in "ab cd\nxy ef\ngh".lines() {
        for word in line.split_whitespace() {
            for (index, character) in word.char_indices() {
                match character {
                    'b' => break,
                    'x' => continue 'lines,
                    'h' => break 'lines,
                    _ => println!("{index} {character}"),
                }
            }
        }
        for byte in line.bytes() {
            if byte == 32 {
                break;
            }
            println!("{byte}");
        }
    }
}

pub fn chains() {
    let text = "one, two,,three é";
    let lengths: Vec<usize> = text.split(',').map(|part| part.len()).collect();
    println!("{lengths:?}");
    let owned: Vec<String> = text
        .split(|character: char| character == ',' || character == ' ')
        .filter(|part| !part.is_empty())
        .map(|part| part.to_string() + "!")
        .collect();
    println!("{owned:?}");
    let table: Vec<Vec<&str>> = "a b\nc\n\nd e f"
        .lines()
        .map(|line| line.split(' ').collect())
        .collect();
    println!("{table:?}");
    let sum: u32 = text.bytes().map(|byte| byte as u32).sum();
    let small = text.bytes().filter(|byte| *byte < 50).sum::<u8>();
    println!("{sum} {small}");
    let spaces = text
        .char_indices()
        .filter(|(_, character)| *character == ' ');
    println!("{:?}", spaces.map(|(index, _)| index).collect::<Vec<_>>());
    println!(
        "{:?}",
        text.split_whitespace()
            .map(first_letter)
            .collect::<Vec<_>>()
    );
    for character in text.chars().filter(|character| character.is_alphabetic()) {
        print!("{character}");
    }
    println!();
    println!(
        "{} {:?}",
        first_word("a b"),
        words("a;b,;c", &vec![';', ','])
    );
    let mut letters = vec!['x'];
    letters.extend("yz".chars());
    let mut bytes = vec![1];
    bytes.extend("yz".bytes());
    let mut parts = vec!["x"];
    parts.extend("y z".split(' '));
    parts.extend("v w".split(|character| character == ' '));
    println!("{letters:?} {bytes:?} {parts:?}");
}

fn first_letter(word: &str) -> char {
    word.chars().next().unwrap()
}

pub fn in_variables() {
    let text = "k=v=w";
    let mut parts = text.split('=');
    let key = parts.next().unwrap();
    println!("{key} {:?}", parts.next());
    for part in parts {
        println!("left {part}");
    }
    let mut by_function = text.split(|character| character == '=');
    println!("{:?}", by_function.next());
    for part in &mut by_function {
        println!("left {part}");
        break;
    }
    println!(
        "{:?} {:?} {:?}",
        by_function.next(),
        by_function.next(),
        by_function.next()
    );
    let mut lines = "a\nb\nc".lines();
    lines.next();
    println!("{:?}", lines.collect::<Vec<_>>());
    let mut words = "a b c".split_whitespace();
    words.next();
    while let Some(word) = words.next() {
        println!("{word}");
    }
    println!("{:?}", words.next());
    let mut characters = "aéb".chars();
    println!("{:?}", characters.next());
    for character in characters {
        println!("{character}");
    }
    let mut bytes = "aé".bytes();
    println!("{:?}", bytes.next());
    for byte in bytes {
        println!("{byte}");
    }
    let mut indices = "aéb".char_indices();
    println!("{:?}", indices.next());
    for (index, character) in &mut indices {
        println!("{index} {character}");
    }
    println!("{:?} {:?}", indices.next(), "".char_indices().next());
}

pub fn replaced_while_used() {
    let mut text = String::from("aé");
    for character in text.clone().chars() {
        text.push(character);
        text.push('!');
    }
    println!("{text}");
    let mut rest = text.as_str();
    for (index, character) in rest.char_indices() {
        rest = &rest[character.len_utf8()..];
        println!("{index} {character} {rest}");
    }
    let mut line = "a,b";
    for part in line.split(',') {
        line = "x,y,z";
        println!("{part} {line}");
    }
    for part in line.split(|character| character == ',') {
        line = "longer";
        println!("{part} {line}");
    }
    let mut source = "xyz";
    let mut letters = source.chars();
    let mut numbers = source.bytes();
    let mut places = source.char_indices();
    let mut pieces = source.split(|character| character == 'y');
    source = "changed";
    while let Some(letter) = letters.next() {
        source = "again";
        println!(
            "{letter} {:?} {:?} {:?}",
            numbers.next(),
            places.next(),
            pieces.next()
        );
    }
    println!("{source}");
    let (comma, dash) = (',', '-');
    let mut separator = &comma;
    let mut parts = "a,b-c,d".split(|character| character == *separator);
    let first = parts.next();
    separator = &dash;
    println!("{first:?} {:?} {separator}", parts.next());
}

pub fn of_other_places() {
    let mut entry = Entry {
        line: "a b".to_string(),
        boxed: Box::new("é,x".to_string()),
    };
    let mut rows = vec!["x y".to_string(), "z\nw".to_string()];
    for part in entry.line.split(' ') {
        println!("{part}");
    }
    for part in entry.boxed.split(SEPARATOR) {
        println!("{part}");
    }
    for (index, character) in entry.boxed.char_indices() {
        println!("{index} {character}");
    }
    for line in rows[1].lines() {
        println!("{line}");
    }
    let changed = &mut entry.line;
    for character in changed.chars() {
        print!("{character}");
    }
    for byte in changed.bytes() {
        print!("{byte}");
    }
    changed.push('c');
    println!("{changed}");
    for index in 0..rows.len() {
        let count = rows[index].split_whitespace().collect::<Vec<_>>().len();
        rows[index].push_str(&count.to_string());
    }
    println!("{rows:?}");
    for character in made("ab").chars() {
        println!("{character}");
    }
    if let Some(row) = rows.first() {
        for (index, _) in row[1..].char_indices() {
            println!("{index}");
        }
    }
}

pub fn calls_between_the_turns() {
    for text in vec!["a,b,", ",", "", "a", ",,é"] {
        for part in text.split(is_comma) {
            print!("[{part}] ");
        }
        println!("end");
    }
    let mut parts = "a,b,c".split(is_comma);
    println!("made");
    println!("{:?}", parts.next());
    println!("{:?}", parts.next());
    println!("{:?}", parts.next());
    println!("{:?}", parts.next());
    let lengths = "a,bc".split(is_comma).map(|part| {
        print!("({part}) ");
        part.len()
    });
    println!("{}", lengths.sum::<usize>());
}

pub fn counted() {
    let mut asked = 0;
    for part in "a,b,c".split(|character| {
        asked += 1;
        character == ','
    }) {
        println!("{part}");
        if part == "b" {
            break;
        }
    }
    println!("{asked}");
    let mut turns = 0;
    let found = (
        turns,
        "ab,c"
            .split(|character| {
                turns += 1;
                character == ','
            })
            .next(),
        turns,
    );
    println!("{found:?}");
}

pub fn in_order() {
    let rows = vec!["a,b".to_string()];
    for part in rows[place(0)].split(made(",").as_str()) {
        println!("{part}");
    }
    for part in rows[place(0)].split({
        println!("pattern");
        |character| is_comma(character)
    }) {
        println!("{part}");
    }
    let mut row = "a-b";
    let taken = (row.split('-').collect::<Vec<_>>(), {
        row = "c-d";
        row.chars().collect::<Vec<_>>()
    });
    println!("{taken:?}");
}

pub fn panicking() {
    let mut parts = "a,b!c".split(|character| {
        if character == '!' {
            panic!("asked about {character}");
        }
        character == ','
    });
    println!("{:?}", parts.next());
    println!("{:?}", parts.next());
}

pub fn panicking_before_the_loop() {
    let text = "a,b";
    for part in text[place(9)..].split(made(",").as_str()) {
        println!("{part}");
    }
}
