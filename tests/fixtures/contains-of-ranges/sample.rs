const LOWEST: i32 = -3;
const HIGHEST: i32 = 9;

fn shown(name: &str, value: i32) -> i32 {
    println!("  {name} {value}");
    value
}

fn next(count: &mut i32) -> i32 {
    *count += 1;
    shown("next", *count)
}

pub fn integers(value: i32, byte: u8, count: u64) {
    println!(
        "{value}: {} {} {} {} {} {}",
        (1..=9).contains(&value),
        (1..9).contains(&value),
        (LOWEST..HIGHEST).contains(&value),
        (i32::MIN..=i32::MAX).contains(&value),
        (i32::MIN..i32::MAX).contains(&value),
        !(-1..=1).contains(&value),
    );
    println!(
        "{byte}: {} {} {} {}",
        (b'a'..=b'z').contains(&byte),
        (0..=255).contains(&byte),
        (0..u8::MAX).contains(&byte),
        (255..=0).contains(&byte),
    );
    println!(
        "{count}: {} {}",
        (0..=18446744073709551615).contains(&count),
        (18446744073709551614..u64::MAX).contains(&count),
    );
}

pub fn characters(value: char, start: char, end: char) {
    println!(
        "{}: {} {} {} {}",
        value as u32,
        ('a'..='z').contains(&value),
        ('\u{d7ff}'..'\u{e001}').contains(&value),
        (start..end).contains(&value),
        (start..=end).contains(&value),
    );
}

pub fn floats(value: f64, start: f64, end: f64) {
    println!(
        "{} {} {} {} {} {}",
        (start..end).contains(&value),
        (start..=end).contains(&value),
        !(start..end).contains(&value),
        (f64::NEG_INFINITY..f64::INFINITY).contains(&value),
        (-0.0..=0.0).contains(&value),
        (value - 0.5..=value + 0.5).contains(&value),
    );
}

pub fn singles(value: f32) {
    println!(
        "{} {} {} {} {} {}",
        (0.1..0.10000000001f32).contains(&0.1),
        (0.1..=0.1f32).contains(&0.10000000001),
        (0.1..=0.3).contains(&value),
        (1e-46..=f32::MAX).contains(&value),
        (f32::MIN..f32::INFINITY).contains(&value),
        !(..0.1).contains(&value),
    );
}

pub struct Span {
    pub start: usize,
    pub end: usize,
    pub bytes: Vec<u8>,
}

impl Span {
    fn moved(&mut self) -> usize {
        self.start += 1;
        self.end += 1;
        self.bytes.push(0);
        self.start
    }

    pub fn holds(&self, at: &usize) -> bool {
        (self.start..self.end).contains(at) && (0..self.bytes.len()).contains(at)
    }

    pub fn holds_after_a_move(&mut self) -> bool {
        (self.start..self.end).contains(&self.moved())
    }

    pub fn fits_after_a_move(&mut self) -> bool {
        (2..self.bytes.len()).contains(&self.moved())
    }
}

pub fn in_order(value: i32, asked: bool) {
    let found = (shown("start", 1)..shown("end", 5)).contains(&shown("value", value));
    let through = (1..=shown("end", 5)).contains(&value) == asked;
    println!("{found} {through}");
    if asked && (shown("start", 1)..=5).contains(&value) {
        println!("within");
    } else if !asked || (1..5).contains(&shown("other", value - 5)) {
        println!("beside");
    }
    let found = asked || (1..5).contains(&next(&mut value.clone()));
    println!("{found}");
}

pub fn without_an_end(mut value: i32, byte: u8, character: char, float: f64) {
    println!(
        "{} {} {} {} {} {}",
        (5..).contains(&value),
        !(i32::MIN..).contains(&value),
        (b'a'..).contains(&byte),
        ('\u{e000}'..).contains(&character),
        !(0.5..).contains(&float),
        (float..).contains(&-0.0),
    );
    println!(
        "{}",
        (shown("start", 1)..).contains(&shown("value", value))
    );
    println!("{}", (value..).contains(&next(&mut value)));
    println!(
        "{} {value}",
        byte < 99 || (value..).contains(&next(&mut value))
    );
    if value > 5 && (next(&mut value)..).contains(&value) {
        println!("from {value}");
    }
}

pub fn without_a_start(mut value: i32, byte: u8, character: char) {
    println!(
        "{} {} {} {} {} {} {}",
        (..5).contains(&value),
        (..=5).contains(&value),
        !(..LOWEST).contains(&-value),
        (..value).contains(&value),
        (..=value).contains(&value),
        (..b'a').contains(&byte),
        (..='\u{d7ff}').contains(&character),
    );
    println!("{}", (..=shown("end", 5)).contains(&shown("value", value)));
    println!("{}", (..value).contains(&next(&mut value)));
    println!("{}", (..=next(&mut value)).contains(&value));
    println!(
        "{} {value}",
        byte < 97 || (..next(&mut value)).contains(&next(&mut value))
    );
    if value > 5 && !(..next(&mut value)).contains(&value) {
        println!("up to {value}");
    }
    while (..9).contains(&next(&mut value)) {}
    println!("{value}");
}

pub fn without_a_start_of_floats(value: f64, end: f64) {
    println!(
        "{} {} {} {} {}",
        (..end).contains(&value),
        (..=end).contains(&value),
        !(..end).contains(&value),
        !(..=end).contains(&value),
        (..=-0.0).contains(&value),
    );
}

pub fn filled(bytes: &[u8], at: usize) -> u8 {
    match (..bytes.len()).contains(&at) {
        true => bytes[at],
        false => 0,
    }
}

pub fn changed(mut value: i32) {
    println!("{}", (value..value + 2).contains(&next(&mut value)));
    println!("{}", (value..=value).contains(&next(&mut value)));
    let end_first = ({
        value += 1;
        value
    }..{
        value += 1;
        value
    })
        .contains(&value);
    println!("{end_first} {value}");
    let mut turns = 0;
    while (1..=3).contains(&next(&mut turns)) {
        if turns == 2 {
            continue;
        }
        println!("turn {turns}");
    }
    while turns < 9 && (turns - 1..turns + 1).contains(&next(&mut value)) || value < 0 {
        turns += 1;
    }
    println!("{turns} {value}");
}

pub fn closures(values: &[i32], start: i32) {
    let near = |value: i32| (start - 1..=start + 1).contains(&value);
    let between = |first, last, value| (first..last).contains(&value);
    let inside = values.iter().filter(|&value| (1..5).contains(value));
    println!("{}", inside.count());
    let counted = values
        .iter()
        .copied()
        .filter(|value| (start..shown("end", 5)).contains(value));
    println!("{}", counted.count());
    let below = values.iter().filter(|value| (..start).contains(*value));
    let through = |last, value| (..=last).contains(&value);
    println!("{} {}", below.count(), through(4u64, 3));
    println!(
        "{} {} {}",
        near(3),
        between(2u8, 4, 3),
        values.iter().any(|value| !(0..=start).contains(value)),
    );
}

pub fn first_within(value: Option<i32>, end: Option<i32>) -> Option<i32> {
    if let Some(found) = value
        && (1..5).contains(&found)
    {
        return Some(found);
    }
    let is_below = (..end?).contains(&shown("value", value?));
    println!("{is_below}");
    let is_early = (shown("start", 5)..end?).contains(&shown("value", value?));
    match value {
        Some(found) if (..=1).contains(&(found - 4)) => Some(found - 4),
        Some(found) if (10..20).contains(&found) => Some(-found),
        Some(found) if (20..30).contains(&(found + 1)) => Some(-found - 1),
        _ => Some(is_early as i32),
    }
}
