use std::f64::consts::PI;

pub const MAX_SIZE: usize = 10;
pub const NAME: &str = "aurugo";
const LOWEST: i32 = -HIGHEST;
const HIGHEST: i32 = 40 + 2;
const OVERFLOWN: u8 = HIGHEST as u8 * 6;
const CUT: u8 = (HIGHEST * 1000) as u8;
const MASK: u32 = !0 << 4;
const LETTER: char = 'x';
const LETTER_CODE: u32 = LETTER as u32;
const IS_LARGE: bool = MAX_SIZE > 3 && LETTER != 'y';
const HALF_A_TURN: f64 = PI;
const QUARTER: f64 = PI / 2.0;
const ZERO: f64 = 0.0;
const TENTH: f64 = 0.1;
const DOUBLED: i32 = double(HIGHEST);
const BITS: u32 = u8::MAX.count_ones();
const CHOSEN: i32 = if HIGHEST > 40 { 1 } else { 2 };
const SUMMED: i32 = {
    let first = 3;
    let second = first * 2;
    first + second
};
const MAYBE: Option<i32> = Some(HIGHEST);
const PAIR: (i32, Option<Point>) = (1, Some(ORIGIN));
const NOTHING: Vec<i32> = Vec::new();
pub static ORIGIN: Point = Point { x: 0, y: Some(1) };
static COUNTED: Counter = Counter::EMPTY;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: Option<i32>,
}

impl Point {
    pub const LARGEST: i32 = Self::STEP * 3;
    const STEP: i32 = 2;
    const START: Self = Point { x: Self::STEP, y: None };

    pub fn is_largest(&self) -> bool {
        self.x == Self::LARGEST
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle { radius: i32 },
    Square(i32, i32),
    Nothing,
}

const ROUND: Shape = Shape::Circle { radius: 1 };

#[derive(Debug, Clone)]
pub struct Counter {
    pub count: i32,
    pub seen: Vec<i32>,
}

impl Counter {
    const EMPTY: Counter = Counter { count: 0, seen: Vec::new() };

    fn increase(&mut self) {
        self.count += 1;
        self.seen.push(self.count);
    }
}

pub struct Wrapper<T> {
    pub value: T,
}

impl<T> Wrapper<T> {
    const SIZE: usize = 4;
    const DOUBLE: usize = Self::SIZE * 2;

    pub fn size(&self) -> usize {
        Self::DOUBLE + Self::SIZE
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Read = 1 << 1,
    Write,
    Both = (2 + 3),
    Offset = OFFSET,
    AfterOffset,
}

const OFFSET: isize = 100;
const WRITING: Mode = Mode::Write;

#[repr(u8)]
#[derive(Clone, Copy)]
enum Byte {
    First = b'a',
    Second,
    Mode = Mode::Both as u8,
    Last = u8::MAX,
}

#[derive(Clone, Copy)]
enum Extreme {
    Low = isize::MIN,
    High = isize::MAX,
}

mod inner {
    pub const DEEP: i32 = super::HIGHEST + 1;

    pub mod deeper {
        pub(crate) static DEEPER: i32 = super::DEEP * super::super::LOWEST;
    }
}

use inner::deeper::DEEPER as RENAMED;

const fn double(a: i32) -> i32 {
    a * 2
}

pub fn numbers() -> String {
    format!(
        "{MAX_SIZE} {LOWEST} {HIGHEST} {OVERFLOWN} {CUT} {MASK} {LETTER_CODE} {DOUBLED} {BITS} {CHOSEN} {SUMMED} {} {}",
        inner::DEEP,
        RENAMED
    )
}

pub fn values() -> String {
    format!("{NAME} {LETTER} {IS_LARGE} {HALF_A_TURN} {QUARTER} {:?} {:?} {:?}", MAYBE, PAIR, NOTHING)
}

pub fn casts() -> String {
    format!("{} {} {} {}", HIGHEST as u8, MASK as u8, LETTER as u8, TENTH as i32)
}

pub fn floats() -> String {
    format!("{} {} {}", 1.0 / ZERO, 1.0 / -ZERO, TENTH + 0.2)
}

pub fn extremes() -> String {
    format!("{} {}", Extreme::Low as isize, Extreme::High as isize)
}

pub fn bytes() -> String {
    let all = vec![Byte::First, Byte::Second, Byte::Mode, Byte::Last];
    let all: Vec<u8> = all.iter().map(|byte| *byte as u8).collect();
    format!("{:?}", all)
}

pub fn mode_number(mode: Mode) -> isize {
    mode as isize
}

pub fn mode_of(index: usize) -> Mode {
    match index {
        0 => Mode::Read,
        1 => WRITING,
        2 => Mode::Both,
        3 => Mode::Offset,
        _ => Mode::AfterOffset,
    }
}

pub fn of_mode(mode: Mode) -> i32 {
    match mode {
        WRITING => 1,
        Mode::Read | Mode::Both => 2,
        Mode::Write | Mode::Offset | Mode::AfterOffset => 3,
    }
}

pub fn of_number(number: i32) -> &'static str {
    const LOWER: i32 = LOWEST - 1;
    match number {
        LOWEST => "lowest",
        LOWER => "just below",
        i32::MIN..LOWEST => "below",
        LOWEST..=-1 => "negative",
        0..=Point::LARGEST => "small",
        inner::DEEP.. => "above",
        HIGHEST => "highest",
        _ => "middle",
    }
}

pub fn of_text(text: &str) -> i32 {
    match text {
        NAME => 1,
        "" => 2,
        _ => 3,
    }
}

pub fn of_letter(letter: char) -> i32 {
    match letter {
        'a'..LETTER => 1,
        found @ LETTER..='z' if found != LETTER => 2,
        LETTER => 3,
        char::MAX => 4,
        _ => 5,
    }
}

pub fn of_float(number: f64) -> i32 {
    match number {
        ZERO => 1,
        PI => 2,
        ZERO..=TENTH => 3,
        _ => 4,
    }
}

pub fn of_option(option: Option<i32>) -> i32 {
    match option {
        Some(HIGHEST) => 1,
        Some(found @ Point::LARGEST..) => found,
        Some(_) => 2,
        None => 3,
    }
}

pub fn changed_copies() -> String {
    let mut point = ORIGIN;
    point.x = 3;
    if let Some(y) = &mut point.y {
        *y = 9;
    }
    let mut pair = PAIR;
    if let Some(point) = &mut pair.1 {
        point.x = 4;
    }
    let mut shape = ROUND;
    if let Shape::Circle { radius } = &mut shape {
        *radius += 1;
    }
    let mut list = NOTHING;
    list.push(1);
    let mut counters = vec![Counter::EMPTY, Counter::EMPTY];
    counters[0].increase();
    let borrowed = &mut HIGHEST;
    *borrowed += 1;
    let changed = format!("{:?} {:?} {:?} {:?} {:?} {borrowed}", point, pair, shape, list, counters);
    format!("{changed} {:?} {:?} {:?} {:?} {:?} {HIGHEST}", ORIGIN, PAIR, ROUND, NOTHING, COUNTED)
}

pub fn borrowed_origin() -> &'static Point {
    &ORIGIN
}

pub fn start() -> Point {
    Point { y: Some(HIGHEST), ..Point::START }
}

pub fn shadowed() -> i32 {
    const HIGHEST: i32 = 1;
    let inside = {
        const LOWEST: i32 = HIGHEST + 1;
        LOWEST
    };
    HIGHEST * 1000 + inside * 100 - LOWEST
}

pub fn counted_to(limit: usize) -> usize {
    let mut total = 0;
    for index in 0..MAX_SIZE {
        total += index % (limit + 1);
    }
    let add = |number: usize| number + MAX_SIZE;
    add(total)
}
