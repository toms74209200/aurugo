use std::num::{ParseFloatError, ParseIntError};

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub name: String,
    pub count: u8,
}

#[derive(Debug)]
pub enum Error {
    Empty,
    Count(String, ParseIntError),
}

impl Error {
    pub fn text(&self) -> String {
        match self {
            Error::Empty => "empty line".to_string(),
            Error::Count(text, error) => format!("{text}: {error}"),
        }
    }
}

impl From<ParseIntError> for Error {
    fn from(error: ParseIntError) -> Self {
        Error::Count("list".to_string(), error)
    }
}

fn parse_line(line: &String) -> Result<Item, Error> {
    println!("line {line}");
    if line.is_empty() {
        return Err(Error::Empty);
    }
    let (name, count) = line.split_once('=').unwrap_or((line, "1"));
    let count = count
        .parse::<u8>()
        .map_err(|error| Error::Count(count.to_string(), error))?;
    let name = name.to_string();
    Ok(Item { name, count })
}

pub fn items(lines: &[String]) -> Result<Vec<Item>, Error> {
    lines.iter().map(parse_line).collect()
}

pub fn largest(text: &str) -> Result<i32, Error> {
    let numbers = text
        .split(',')
        .map(|part| part.trim().parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?;
    println!("{numbers:?}");
    Ok(numbers.iter().copied().max().unwrap_or(0))
}

pub fn bytes(text: &str) {
    let bytes: Result<Vec<u8>, ParseIntError> =
        text.split_whitespace().map(|part| part.parse()).collect();
    match &bytes {
        Ok(bytes) => println!("{} bytes {bytes:?}", bytes.len()),
        Err(error) => println!("{error}"),
    }
    let named = text
        .split_whitespace()
        .map(|part| part.parse::<u8>().map_err(|_| part.to_string()))
        .collect::<Result<Vec<_>, _>>();
    println!("{named:?}");
    let counted = text
        .split_whitespace()
        .map(|part| part.parse::<u8>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())
        .map(|bytes| bytes.len());
    println!("{counted:?}");
}

pub fn grid(text: &str) -> Result<Vec<Vec<u8>>, ParseIntError> {
    text.lines()
        .map(|line| line.split(' ').map(|cell| cell.parse::<u8>()).collect())
        .collect()
}

pub fn options(values: &[u32], limit: u32) -> Option<Vec<u32>> {
    let below = |x: &u32| {
        println!("asked for {x}");
        if *x < limit { Some(x * 2) } else { None }
    };
    let doubled = values.iter().map(below).collect::<Option<Vec<_>>>()?;
    println!("doubled {doubled:?}");
    let later = values.iter().map(below).collect();
    longest(&later);
    later
}

fn longest(values: &Option<Vec<u32>>) {
    println!(
        "{}",
        values.as_ref().map(|values| values.len()).unwrap_or(0)
    );
}

pub fn owned(values: Vec<Result<String, u8>>) -> Result<Vec<String>, u8> {
    values.into_iter().collect::<Result<Vec<_>, _>>()
}

pub fn left(values: Vec<Option<u8>>) {
    let mut held = values.into_iter().inspect(|x| println!("held {x:?}"));
    while let Some(value) = held.next() {
        let group = held.by_ref().collect::<Option<Vec<_>>>();
        println!("{value:?} {group:?}");
    }
    let mut pairs = vec![1, 2, 3, 4].into_iter().zip("abcd".chars());
    let first = pairs
        .by_ref()
        .map(|(n, c)| if n < 3 { Ok(c) } else { Err(n) })
        .collect::<Result<Vec<_>, _>>();
    println!("{first:?} {:?}", pairs.next());
}

pub fn endless(limit: u64) {
    let below: Option<Vec<u64>> = (0..)
        .map(|x| if x < limit { Some(x) } else { None })
        .collect();
    println!("{below:?}");
    let found = (1u8..)
        .zip("abcdef".chars())
        .map(|(n, c)| if n as u64 > limit { Err(c) } else { Ok(n) })
        .sum::<Result<u8, _>>();
    println!("{found:?}");
}

fn check(item: &Item) -> Result<(), Error> {
    println!("check {}", item.name);
    if item.name.is_empty() {
        Err(Error::Empty)
    } else {
        Ok(())
    }
}

pub fn check_all(items: &[Item]) -> Result<usize, Error> {
    items.iter().map(check).collect::<Result<(), _>>()?;
    let some: Option<()> = items
        .iter()
        .map(|item| if item.count > 0 { Some(()) } else { None })
        .collect();
    println!("{some:?}");
    Ok(items.len())
}

pub fn nested(values: Vec<Result<Option<u8>, String>>) {
    let copies = values.clone();
    let collected: Result<Option<Vec<u8>>, String> = values
        .into_iter()
        .inspect(|x| println!("nested {x:?}"))
        .collect();
    println!("{collected:?}");
    let sum = copies.into_iter().sum::<Result<Option<u8>, _>>();
    println!("{sum:?}");
}

pub fn totals(values: &[Option<u32>], texts: &[&str]) -> Result<f64, ParseFloatError> {
    let sum: Option<u32> = values.iter().copied().sum();
    let product = values
        .iter()
        .map(|x| x.ok_or("missing"))
        .product::<Result<u32, _>>();
    println!("{sum:?} {product:?}");
    let numbers = texts.iter().map(|text| {
        println!("number {text}");
        text.parse::<f64>()
    });
    let sum = numbers.sum::<Result<f64, _>>()?;
    println!("{sum:?}");
    texts.iter().map(|text| text.parse::<f64>()).product()
}

pub fn chained(values: &[u32]) {
    let kept = values
        .iter()
        .map(|x| {
            println!("first {x}");
            *x
        })
        .skip(1)
        .step_by(2)
        .chain(values.iter().copied().filter(|x| x % 2 == 1))
        .enumerate()
        .map(|(i, x)| if i < 4 { Some(x) } else { None })
        .collect::<Option<Vec<_>>>();
    println!("{kept:?}");
    let groups: Vec<Option<Vec<u32>>> = (1..4)
        .map(|n| {
            values
                .iter()
                .map(|x| if x % n > 0 { None } else { Some(x / n) })
                .collect()
        })
        .collect();
    println!("{groups:?}");
}
