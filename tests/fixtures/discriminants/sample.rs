#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Low = 1,
    High = 10,
    Top,
}

#[derive(Clone, Copy)]
pub enum Status {
    Unknown,
    Below = -300,
    Lower = -2isize,
    Lowest,
    Ok = 0xC8,
    Largest = 9_223_372_036_854_775_807,
}

#[derive(Clone, Copy)]
pub enum Color {
    Red,
    DarkGreen,
    Blue,
}

pub enum FromZero {
    A = 0,
    B,
}

pub enum Alone {
    Größe = 5,
}

pub enum Brackets {
    Round(),
    Curly {},
    Missing,
}

pub struct Report {
    pub level: Level,
    pub status: Option<Status>,
}

pub fn level_of(index: u8) -> Level {
    match index {
        0 => Level::Low,
        1 => Level::High,
        _ => Level::Top,
    }
}

pub fn status_of(index: i32) -> Status {
    match index {
        0 => Status::Unknown,
        1 => Status::Below,
        2 => Status::Lower,
        3 => Status::Lowest,
        4 => Status::Ok,
        _ => Status::Largest,
    }
}

pub fn color_of(index: u8) -> Color {
    match index % 3 {
        0 => Color::Red,
        1 => Color::DarkGreen,
        _ => Color::Blue,
    }
}

pub fn numbers(status: Status) -> String {
    let small = format!("{} {} {}", status as u8, status as i8, status as i16);
    let large = format!("{} {} {}", status as u32, status as i64, status as usize);
    small + " " + &large
}

pub fn known_numbers() -> String {
    let fitting = format!("{} {} {}", Level::High as u8, Status::Below as i16, Color::Blue as i8);
    let cut = format!("{} {} {}", Status::Below as u8, Status::Ok as i8, Status::Largest as i32);
    let from_zero = format!("{} {} {}", FromZero::A as u8, FromZero::B as usize, Alone::Größe as u8);
    fitting + " " + &cut + " " + &from_zero
}

pub fn of_colors(first: Color, second: Color) -> i32 {
    first as i32 - second as i32 * 10 + (color_of(first as u8 + 1) as i32) << second as u8
}

pub fn name(status: Status) -> &'static str {
    match status {
        Status::Unknown | Status::Lowest => "nothing",
        Status::Below => "below",
        other if other as i64 > 200 => "large",
        Status::Ok => "ok",
        _ => "other",
    }
}

pub fn describe(level: Level) -> u8 {
    match level {
        Level::Low => 1,
        Level::High => 2,
        Level::Top => 3,
    }
}

pub fn is_above(first: &Level, second: Level) -> bool {
    *first as u8 > second as u8 && *first != Level::Top
}

pub fn flags(levels: &[Level]) -> u16 {
    let mut flags = 0;
    for level in levels {
        flags |= 1 << *level as u8;
    }
    flags
}

pub fn of_fields(report: &Report) -> i64 {
    let status = match report.status {
        Some(status) => status as _,
        None => 7,
    };
    report.level as i64 + if status > 1000 { 1000 } else { status }
}

pub fn of_an_index(levels: &[Level], values: &[u8]) -> u8 {
    values[levels[0] as usize - 1] + values[Level::Low as usize]
}

pub fn of_brackets(brackets: Brackets) -> usize {
    match brackets {
        Brackets::Curly {} => Brackets::Curly {} as usize,
        other => other as usize + 5,
    }
}
