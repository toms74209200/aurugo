use std::ops::{Range, RangeFrom, RangeInclusive};

#[derive(Debug, Clone, PartialEq)]
pub struct Spans {
    pub whole: Range<usize>,
    pub letters: RangeInclusive<char>,
    pub rest: RangeFrom<u8>,
    pub parts: Vec<Range<usize>>,
}

fn seen<T: std::fmt::Debug>(name: &str, value: T) -> T {
    println!("  {name} {value:?}");
    value
}

fn made(start: usize, end: usize) -> Spans {
    Spans {
        whole: seen("start", start)..seen("end", end),
        letters: 'a'..='c',
        rest: 253..,
        parts: vec![start..end, end..start, 0..start],
    }
}

pub fn shown(start: usize, end: usize) {
    let mut spans = made(start, end);
    println!("{spans:?}");
    println!("{spans:#?}");
    println!("{:3?} {:.1?} {:<4?}|", spans.whole, 0.25..1.5, 1..=end);
    let before = spans.clone();
    spans.whole.end += 2;
    spans.parts[1].start = 0;
    println!("{:?} {}", spans.whole, spans == before);
    println!("{:?} {}", spans.parts[1], before.parts[1] == (end..start));
    println!("{}", (f64::NAN..1.0) == (f64::NAN..1.0));
}

pub fn asked(range: &Range<usize>, value: usize) {
    println!("{} {}", range.start, range.end);
    println!(
        "{} {}",
        range.contains(&seen("value", value)),
        range.is_empty()
    );
    println!("{}", range.len());
    let through = seen("start", range.start)..=range.end;
    println!("{} {}", through.contains(&value), through.is_empty());
    println!("{} {}", through.start(), through.end());
    println!("{}", (range.start..).contains(&value));
}

pub fn lengths(a: u8, b: i8) {
    println!("{} {}", (a..9).len(), (a..=u8::MAX).len());
    println!("{} {}", (b..3).len(), (b..=i8::MAX).len());
    println!("{} {}", (i32::MIN..i32::MAX).len(), (0u8..=255).len());
}

pub fn of_floats(start: f64, end: f64, value: f64) {
    let range = start..end;
    println!(
        "{:?} {} {}",
        range,
        range.contains(&value),
        range.is_empty()
    );
    let through = start..=end;
    println!("{} {}", through.contains(&value), through.is_empty());
}

fn from(start: usize, count: usize) -> Range<usize> {
    println!("  from {start}");
    start..start + count
}

pub fn chains(range: Range<usize>, values: &[u8]) {
    for number in range.clone() {
        println!("{number}");
    }
    println!("{:?}", range.clone().rev().map(|x| seen("map", x)).nth(1));
    println!("{:?}", values.iter().zip(range.clone()).last());
    println!("{:?}", range.clone().zip(values).rev().next());
    println!("{:?}", from(1, 3).filter(|x| range.contains(x)).max());
    let through = range.start..=range.end;
    println!("{:?}", through.clone().rev().skip(1).collect::<Vec<_>>());
    let mut more = vec![9];
    more.extend(through);
    more.extend(range);
    println!("{more:?}");
}

pub fn places(start: usize, end: usize) {
    let spans = made(start, end);
    println!("{}", spans.whole.clone().sum::<usize>());
    println!("{:?}", spans.letters.clone().rev().collect::<Vec<_>>());
    println!("{:?}", spans.rest.clone().take(3).last());
    for part in &spans.parts {
        println!("{:?}", part.clone().last());
    }
    let sizes = spans.parts.iter().map(|part| part.len());
    println!("{:?}", sizes.collect::<Vec<_>>());
    let (numbers, letters) = (start..end, '\u{d7fe}'..='\u{e001}');
    println!("{:?}", numbers.zip(letters.clone()).last());
    println!("{}", letters.count());
    println!(
        "{:?}",
        spans.parts.into_iter().flatten().collect::<Vec<_>>()
    );
}

pub fn in_turn(end: u8) {
    let below = (0..end).flat_map(|x| 0..x);
    println!("{:?}", below.collect::<Vec<_>>());
    let up_to = (0..end).flat_map(|x| seen("start", x)..=2);
    println!("{:?}", up_to.rev().take(4).collect::<Vec<_>>());
    println!("{}", (0..end).map(|x| x..end).flatten().count());
}

pub fn copies(range: Range<u8>) -> Range<u8> {
    let mut range = range;
    let mut other = range.clone();
    for number in range.clone() {
        range.end = 1;
        range.start += number / 2;
    }
    let doubled = other.clone().map(|x| seen("map", x) * 2);
    other = 0..1;
    println!("{} {}", doubled.count(), other.count());
    let kept = range.clone();
    let size = move || kept.len();
    range.start = 0;
    println!("{} {}", size(), range.len());
    range
}

pub fn to_the_largest(start: u8) {
    let range = start..=u8::MAX;
    println!("{}", range.clone().count());
    println!("{:?}", range.clone().last());
    for number in range {
        println!("{number}");
    }
}

pub fn sliced(values: &[u8], range: Range<usize>) {
    println!("{:?}", &values[range.clone()]);
    println!("{}", values[range].len());
}

pub fn sliced_through(values: &[u8], range: RangeInclusive<usize>) {
    println!("{:?}", &values[range]);
}

pub fn sliced_from(values: &[u8], range: RangeFrom<usize>) {
    println!("{:?}", &values[range]);
}

pub fn sliced_by_calls(values: Vec<u8>, start: usize) {
    println!("{:?}", &values[from(start, 1)]);
    println!("{:?}", &seen("values", &values)[from(start, 2)]);
}

pub fn reversed(mut values: Vec<u8>, range: Range<usize>) -> Vec<u8> {
    values[range.clone()].reverse();
    values[range.start..][0] = 9;
    values
}

pub fn text_of(text: &str, range: Range<usize>) -> &str {
    &text[range]
}
