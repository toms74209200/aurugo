use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;
use std::num::IntErrorKind;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    Red,
    Green,
    Blue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Level {
    Low = 7,
    High = 200,
    Middle = 100,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Marker;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Shape {
    Nothing,
    Dot(u8),
    Dash(u8),
    Line { from: i8, to: i8 },
    Colored(Color, Marker),
    Around(&'static Shape),
}

const DOT: Shape = Shape::Dot(1);
const DASH: Shape = Shape::Dash(1);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Place {
    pub floor: u8,
    pub inside: Option<&'static Place>,
}

const HOUSE: Place = Place {
    floor: 1,
    inside: None,
};
const ROOM: Place = Place {
    floor: 1,
    inside: Some(&HOUSE),
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Either<T, U> {
    Left(T),
    Right(U),
    Neither,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Pair<T, U>(T, U);

#[derive(Debug)]
struct Shown<K> {
    entries: Option<HashMap<K, Vec<usize>>>,
}

#[derive(Debug)]
enum Held<K> {
    Maps(Vec<HashMap<K, Vec<usize>>>),
}

pub struct Fragile(u8);

impl Clone for Fragile {
    fn clone(&self) -> Fragile {
        if self.0 % 10 == 1 {
            panic!("clone of {}", self.0);
        }
        Fragile(self.0)
    }
}

impl PartialEq for Fragile {
    fn eq(&self, other: &Fragile) -> bool {
        if self.0 % 10 == 1 {
            panic!("equality of {}", self.0);
        }
        self.0 == other.0
    }
}

const ROUNDS: usize = 40;

fn numbered<K: Hash + Eq + Clone>(keys: &Vec<K>) -> HashMap<K, usize> {
    let mut m = HashMap::new();
    for key in keys {
        let number = m.len();
        m.insert(key.clone(), number);
    }
    m
}

fn listed<K: Hash + Eq + Clone>(m: &HashMap<K, usize>) -> HashMap<K, Vec<usize>> {
    let mut lists = HashMap::new();
    for (key, number) in m {
        lists.insert(key.clone(), vec![*number]);
    }
    lists
}

fn numbers<K>(m: &HashMap<K, usize>) -> Vec<usize> {
    let mut numbers = Vec::new();
    for (_, number) in m {
        numbers.push(*number);
    }
    numbers
}

fn numbers_of_lists<K>(m: HashMap<K, Vec<usize>>) -> Vec<usize> {
    let mut numbers = Vec::new();
    for (_, list) in m {
        numbers.push(list[0]);
    }
    numbers
}

fn as_shown<K: Debug>(lists: &HashMap<K, Vec<usize>>) -> String {
    let mut shown = String::from("{");
    for (key, list) in lists {
        if shown.len() > 1 {
            shown.push_str(", ");
        }
        shown.push_str(&format!("{key:?}: {list:?}"));
    }
    shown + "}"
}

fn differences<K: Debug + Hash + Eq + Clone>(keys: Vec<K>) -> Vec<usize> {
    let mut entries = 0;
    let mut pairs = 0;
    let mut clones = 0;
    let mut clones_by_part = 0;
    let mut moves = 0;
    let mut removals = 0;
    let mut texts = 0;
    let mut texts_twice = 0;
    let mut texts_inside = 0;
    for round in 0..ROUNDS {
        let mut m = numbered(&keys);
        let lists = listed(&m);
        let mut order = Vec::new();
        for (key, _) in &m {
            order.push(m[key]);
            entries += 1;
        }
        if numbers(&m) != order {
            pairs += 1;
        }
        if numbers(&m.clone()) != order {
            clones += 1;
        }

        let mut order_of_lists = Vec::new();
        for (_, list) in &lists {
            order_of_lists.push(list[0]);
        }
        let text = as_shown(&lists);
        if format!("{lists:?}") != text {
            texts += 1;
        }
        if format!("{lists:#?}") != format!("{lists:#?}") {
            texts_twice += 1;
        }
        if numbers_of_lists(lists.clone()) != order_of_lists {
            clones_by_part += 1;
        }
        let inside = Shown {
            entries: Some(lists.clone()),
        };
        if format!("{inside:?}") != format!("Shown {{ entries: Some({text}) }}") {
            texts_inside += 1;
        }
        let inside = Held::Maps(vec![lists.clone()]);
        if format!("{inside:?}") != format!("Maps([{text}])") {
            texts_inside += 1;
        }
        if numbers_of_lists(lists) != order_of_lists {
            moves += 1;
        }

        let removed = round % keys.len();
        m.remove(&keys[removed]);
        order.retain(|number| *number != removed);
        if numbers(&m) != order {
            removals += 1;
        }
    }
    vec![
        entries,
        pairs,
        clones,
        clones_by_part,
        moves,
        removals,
        texts,
        texts_twice,
        texts_inside,
    ]
}

pub fn of_every_key() {
    println!("u8 {:?}", differences(vec![200u8, 3, 100, 0, 255, 7]));
    println!("i8 {:?}", differences(vec![-128i8, 3, 100, 0, 127, -1]));
    println!("i64 {:?}", differences(vec![i64::MIN, -1, 0, 1, i64::MAX]));
    println!("u64 {:?}", differences(vec![u64::MAX, u64::MAX - 1, 0, 1 << 63]));
    println!("usize {:?}", differences(vec![4usize, 3, 2, 1, 0]));
    println!("char {:?}", differences(vec!['a', '\0', '値', '\u{10ffff}', 'é']));
    println!("bool {:?}", differences(vec![true, false]));
    println!("() {:?}", differences(vec![()]));
    println!("&str {:?}", differences(vec!["b", "", "a", "ab", "値", "é"]));
    println!("String {:?}", differences(vec!["b".to_string(), String::new(), "ab".to_string()]));
    let numbers = vec![70_000u32, 3, 1, 2, 70_001];
    let mut borrowed = Vec::new();
    for number in &numbers {
        borrowed.push(number);
    }
    println!("&u32 {:?}", differences(borrowed));
    println!("tuple {:?}", differences(vec![(1u8, "a", ()), (1, "b", ()), (0, "b", ()), (0, "a", ())]));
    println!("Color {:?}", differences(vec![Color::Green, Color::Red, Color::Blue]));
    println!("Level {:?}", differences(vec![Level::Low, Level::High, Level::Middle]));
    println!("Marker {:?}", differences(vec![Marker]));
    println!(
        "Shape {:?}",
        differences(vec![
            Shape::Dot(1),
            Shape::Dash(1),
            Shape::Dot(0),
            Shape::Nothing,
            Shape::Line { from: 1, to: -1 },
            Shape::Line { from: 1, to: 1 },
            Shape::Colored(Color::Red, Marker),
            Shape::Colored(Color::Blue, Marker),
            Shape::Around(&DOT),
            Shape::Around(&DASH),
        ])
    );
    println!("&Shape {:?}", differences(vec![&DOT, &DASH, &Shape::Nothing]));
    println!(
        "Place {:?}",
        differences(vec![
            HOUSE,
            ROOM,
            Place {
                floor: 1,
                inside: Some(&ROOM),
            },
            Place {
                floor: 2,
                inside: None,
            },
        ])
    );
    println!("Option {:?}", differences(vec![Some(0u8), None, Some(1)]));
    println!("Option<Option> {:?}", differences(vec![Some(Some(0u8)), Some(None), None]));
    println!(
        "Option<Shape> {:?}",
        differences(vec![Some(Shape::Nothing), None, Some(Shape::Dot(0)), Some(Shape::Dash(0))])
    );
    println!("Result {:?}", differences(vec![Ok(0u8), Err(0u8), Ok(1), Err(1)]));
    println!(
        "Either {:?}",
        differences(vec![Either::Left(1u8), Either::Right(1u8), Either::Neither, Either::Left(0)])
    );
    println!(
        "Pair {:?}",
        differences(vec![Pair(None, 'a'), Pair(Some(DOT), 'a'), Pair(None, 'b'), Pair(Some(DASH), 'b')])
    );
    println!("Range {:?}", differences(vec![0..2u8, 0..1, 1..2, 1..1]));
    println!(
        "IntErrorKind {:?}",
        differences(vec![IntErrorKind::Empty, IntErrorKind::Zero, IntErrorKind::PosOverflow])
    );
}

fn squares(count: u32) -> HashMap<u32, u32> {
    let mut m = HashMap::new();
    for n in 0..count {
        m.insert(n, n * n);
    }
    m
}

pub fn of_large_maps() {
    let mut wrong = 0;
    for count in 60..80 {
        let m = squares(count);
        let mut keys = Vec::new();
        for (key, _) in &m {
            keys.push(*key);
        }
        let mut values = Vec::new();
        for (_, value) in &m {
            values.push(*value);
        }
        for i in 0..keys.len() {
            if keys[i] * keys[i] != values[i] {
                wrong += 1;
            }
        }
    }
    println!("{wrong}");
}

struct Index {
    lines: HashMap<String, Vec<usize>>,
}

fn first_with(index: &Index, line: usize) -> Option<&String> {
    'words: for (word, lines) in &index.lines {
        for found in lines {
            if *found > line {
                continue 'words;
            }
            if *found == line {
                return Some(word);
            }
        }
    }
    None
}

fn first_number(m: &HashMap<&'static str, Result<u8, String>>) -> Result<u8, String> {
    for (_, number) in m {
        let number = number.clone()?;
        if number > 1 {
            return Ok(number);
        }
    }
    Ok(0)
}

pub fn of_jumps() {
    let mut wrong = 0;
    for _ in 0..ROUNDS {
        let mut index = Index { lines: HashMap::new() };
        for (number, word) in vec!["one", "two", "three", "four", "five", "six"].iter().enumerate() {
            index.lines.insert(word.to_string(), vec![number % 2, 2]);
        }
        let mut words = Vec::new();
        for (word, lines) in &index.lines {
            if lines[0] == 1 {
                words.push(word.clone());
            }
        }
        if first_with(&index, 1) != Some(&words[0]) || first_with(&index, 3).is_some() {
            wrong += 1;
        }

        let mut before = 0;
        'lines: for (_, lines) in &index.lines {
            for line in lines {
                if *line == 1 {
                    break 'lines;
                }
            }
            before += 1;
        }
        let mut before_too = 0;
        for (word, _) in &index.lines {
            if *word == words[0] {
                break;
            }
            before_too += 1;
        }
        if before != before_too {
            wrong += 1;
        }

        let mut m: HashMap<&'static str, Result<u8, String>> = HashMap::new();
        for (number, word) in vec!["a", "b", "c", "d", "e", "f"].into_iter().enumerate() {
            let is_even = number % 2 == 0;
            m.insert(word, if is_even { Ok(number as u8) } else { Err(word.to_string()) });
        }
        m.insert("g", Ok(1));
        let mut expected = Vec::new();
        for (_, number) in &m {
            match number {
                Ok(0 | 1) => {}
                Ok(number) => expected.push(Ok(*number)),
                Err(word) => expected.push(Err(word.clone())),
            }
        }
        if first_number(&m) != expected[0] {
            wrong += 1;
        }
    }
    println!("{wrong}");
}

pub fn of_names() {
    let mut iter = squares(9);
    iter.remove(&4);
    let mut cmp = Vec::new();
    for (reflect, _) in &iter {
        cmp.push(*reflect);
    }
    let maps = iter.clone();
    let mut slices = 0;
    let mut inOrder = 0;
    for (keysOf, compareKeys) in maps {
        if cmp[inOrder] != keysOf || iter[&keysOf] != compareKeys {
            slices += 1;
        }
        inOrder += 1;
    }
    println!("{slices} {inOrder}");
}

pub fn fragile_values(start: u8) -> HashMap<u8, Fragile> {
    let mut m = HashMap::new();
    for n in 0..60 {
        m.insert(n ^ start, Fragile(n));
    }
    m
}

pub fn first_fragile(m: &HashMap<u8, Fragile>) -> u8 {
    for (_, Fragile(n)) in m {
        if n % 10 == 1 {
            return *n;
        }
    }
    0
}

pub fn copied(m: &HashMap<u8, Fragile>) -> usize {
    m.clone().len()
}

pub fn compared(m: &HashMap<u8, Fragile>, other: &HashMap<u8, Fragile>) -> bool {
    m == other
}
