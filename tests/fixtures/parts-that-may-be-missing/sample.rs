use std::ops::{Range, RangeFrom, RangeInclusive};

const TEXT: &str = "aé€😀";

#[derive(Debug, Clone, PartialEq)]
struct Token {
    name: String,
    span: Range<usize>,
}

struct Reader<'a> {
    text: &'a str,
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn rest(&self) -> Option<&'a str> {
        self.text.get(self.at..)
    }

    fn starts_with(&self, sought: &str) -> bool {
        self.text.get(self.at..self.at + sought.len()) == Some(sought)
    }

    fn next(&mut self, length: usize) -> Range<usize> {
        self.at += length;
        println!("next {}", self.at);
        self.at - length..self.at
    }

    fn cut(&mut self, length: usize) -> usize {
        self.text = self.text.get(length..).unwrap_or("");
        self.bytes = self.bytes.get(length..).unwrap_or(&self.bytes[..0]);
        println!("cut {}", self.text);
        0
    }

    fn token(&mut self, length: usize) -> Option<&'a str> {
        let found = self.text.get(self.next(length))?;
        Some(found)
    }
}

struct Shelf;

impl Shelf {
    fn get(&self, range: Range<usize>) -> usize {
        if range.is_empty() {
            range.end
        } else {
            range.start
        }
    }
}

trait Measured {
    fn get(&self, range: RangeInclusive<usize>) -> usize;
}

impl Measured for Token {
    fn get(&self, range: RangeInclusive<usize>) -> usize {
        if range.is_empty() {
            self.name.len()
        } else {
            *range.end()
        }
    }
}

fn seen(value: usize) -> usize {
    println!("seen {value}");
    value
}

fn between(start: usize, end: usize) -> Range<usize> {
    println!("between {start} {end}");
    start..end
}

fn read(value: &str) -> &str {
    println!("read");
    value
}

pub fn of_slices(values: &[u8], start: usize, end: usize) {
    println!("{:?} {:?}", values.get(start..end), values.get(start..=end));
    println!("{:?} {:?}", values.get(..end), values.get(..=end));
    println!("{:?} {:?}", values.get(start..), values.get(..));
}

pub fn of_texts(value: &str, start: usize, end: usize) {
    println!("{:?} {:?}", value.get(start..end), value.get(start..=end));
    println!("{:?} {:?}", value.get(..end), value.get(..=end));
    println!("{:?} {:?}", value.get(start..), value.get(..));
}

pub fn of_other_receivers(start: usize, end: usize) {
    let mut owned = vec![1, 2, 3];
    let mut rows = vec![owned.clone(), vec![], vec![4, 5]];
    println!("{:?} {:?}", owned.get(start..end), rows.get(start..end));
    let nested = rows.get(start..).and_then(|rows| rows.first()?.get(..end));
    println!("{nested:?} {:?}", rows[0].get(start..=end));
    let boxed = Box::new(owned.clone());
    println!("{:?}", boxed.get(start..end));
    let behind = &mut owned;
    println!("{:?}", behind.get(start..end));
    behind.push(4);
    let row = &mut rows[2];
    row.push(owned.get(start..).map(|part| part.len()).unwrap_or(9));
    println!("{:?}", rows.last().map(|row| row.get(start..end)));
    let name = String::from(TEXT);
    println!("{:?} {:?}", name.get(start..end), (*name).get(..end));
    println!("{:?}", name.as_bytes().get(start..=end));
    let names = vec!["né", "m", ""];
    let parts = names.iter().filter_map(|name| name.get(start..end));
    println!("{:?}", parts.collect::<Vec<&str>>());
}

pub fn by_values(values: &[u8], start: usize, end: usize) {
    let range = start..end;
    let through: RangeInclusive<usize> = start..=end;
    let from: RangeFrom<usize> = start..;
    println!("{:?} {:?}", values.get(range.clone()), TEXT.get(range));
    println!("{:?}", values.get(through.clone()));
    println!("{:?} {:?}", TEXT.get(through), values.get(from.clone()));
    println!("{:?}", TEXT.get(from));
    let token = Token {
        name: "né".to_string(),
        span: start..end,
    };
    println!("{:?}", values.get(token.span.clone()));
    println!("{:?} {:?}", token.name.get(token.span.clone()), token);
    println!("{} {}", Shelf.get(start..end), token.get(start..=end));
    let is_short = values.len() < 2;
    let chosen = values.get(if is_short { 0..end } else { start..2 });
    println!("{chosen:?}");
    let pick = |range: Range<usize>| values.get(range).is_some();
    println!("{} {}", pick(start..end), pick(end..start));
    let spans = vec![0..1, start..end, end..start];
    let parts = spans.into_iter().map(|span| TEXT.get(span));
    println!("{:?}", parts.collect::<Vec<_>>());
}

pub fn in_order(values: &[u8], start: usize, end: usize) {
    println!("{:?}", read(TEXT).get(seen(start)..seen(end)));
    println!("{:?}", read(TEXT).get(..=seen(end)));
    println!("{:?}", read(TEXT).get(between(start, end)));
    println!("{:?}", values.get(between(start, end)));
    println!(
        "{}",
        start < end && values.get(between(start, end)).is_some()
    );
    let mut reader = Reader {
        text: "abcdefgh",
        bytes: values,
        at: 0,
    };
    println!("{:?}", reader.token(start));
    println!("{:?} {}", reader.rest(), reader.starts_with("cd"));
    println!("{:?}", reader.text.get(reader.cut(start)..end));
    println!("{:?}", reader.bytes.get(reader.cut(start)..=end));
    println!("{:?}", reader.bytes.get(reader.next(end)));
    let mut replaced = TEXT;
    let found = replaced.get({
        replaced = "other";
        between(start, end)
    });
    println!("{found:?} {replaced}");
}

pub fn leading(values: &[u8], end: usize) -> &[u8] {
    values.get(..end).unwrap_or(values)
}

fn first_of(values: &[u8], start: usize, end: usize) -> Option<u8> {
    let part = values.get(start..end)?;
    part.first().copied()
}

fn length_of(values: &[u8], start: usize) -> usize {
    let Some(part) = values.get(start..) else {
        return 100;
    };
    part.len()
}

fn cloned<T: Clone>(values: &[T], end: usize) -> Vec<T> {
    match values.get(..end) {
        Some(part) => part.to_vec(),
        None => Vec::new(),
    }
}

fn found(value: &str, start: usize) -> Result<&str, String> {
    let found = value.get(start..).ok_or("inside or past".to_string())?;
    Ok(found)
}

pub fn what_comes_after(values: &[u8], start: usize, end: usize) {
    println!("{:?}", first_of(values, start, end));
    println!("{} {:?}", length_of(values, start), cloned(values, end));
    println!("{:?} {:?}", found(TEXT, start), found("", end));
    println!("{:?}", TEXT.get(start..end).unwrap_or("none"));
    println!("{:?}", values.get(start..end).unwrap_or(&values[..0]));
    println!("{}", TEXT.get(start..end) == Some("é"));
    println!("{}", values.get(..end) == Some(values));
    println!("{}", matches!(TEXT.get(..end), Some("a" | "aé")));
    if let Some(part) = TEXT.get(..end)
        && let Some(rest) = TEXT.get(end..)
    {
        println!("{part} {rest}");
    }
    match TEXT.get(start..end) {
        Some("") => println!("empty"),
        Some(part) if part.len() > 2 => println!("long {part}"),
        Some(part) => println!("short {part}"),
        None => println!("none"),
    }
    let mut at = start;
    while let Some(pair) = values.get(at..at + 2) {
        println!("{pair:?}");
        at += 2;
    }
    let sums = (0..end).filter_map(|at| values.get(at..at + 2));
    println!("{}", sums.map(|pair| pair[0] + pair[1]).sum::<u8>());
}

pub fn beside_changes(start: usize, end: usize) {
    let mut values = vec![1, 2, 3];
    let length = |part: &[u8]| part.len();
    let before = values.get(start..).map(length);
    let kept = values.get(..end).map(|part| part.to_vec());
    let parts = (values.get(start..end).is_some(), {
        values.push(4);
        values[0] = 9;
        values.get(start..end).is_some()
    });
    println!("{before:?} {kept:?} {parts:?} {values:?}");
}
