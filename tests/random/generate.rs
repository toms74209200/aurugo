use std::io::Error;
use std::path::Path;

const BYTES_OF_PROGRAM: usize = 550_000;
const FUNCTIONS_OF_FEATURE: usize = 100;
const LONGEST: usize = 15_000;
const MODULES: usize = 4;
const DEEPEST: u32 = 5;
const UNNAMED: usize = 1;
const OF_BOXES: usize = 2;
const POSITIONS: [&str; 4] = ["0", "1", "2", "3"];
const STRUCTS: usize = 6;
const HELD: [Type; 7] = [
    Type::U8,
    Type::String,
    Type::Collection(BYTES),
    Type::Struct(0),
    Type::F64,
    Type::Tuple(PAIR),
    Type::Box(OF_ITSELF),
];
const OF_ITSELF: usize = 0;
const OF_BYTE: usize = 1;
const OF_TEXT: usize = 2;
const BOXES: [Type; 8] = [
    Type::Enum(WITH_STRUCTS),
    Type::U8,
    Type::String,
    Type::Struct(0),
    Type::Collection(BYTES),
    Type::Tuple(WITH_STRING),
    Type::Box(OF_BYTE),
    Type::F64,
];
const FIELDS: [&str; 9] = [
    "a",
    "value",
    "r#type",
    "x_y",
    "len",
    "d",
    "string",
    "é",
    "大きさ",
];
const NAMES: [&str; 14] = [
    "a",
    "b",
    "c",
    "d",
    "x",
    "value",
    "value2",
    "len",
    "string",
    "variant",
    "panic",
    "isE2V1",
    "é",
    "大きさ",
];
const LABELS: [&str; 3] = ["'a", "'go", "'value"];
const NAME_OF_GO_METHOD: &str = "string";
const UNITS: usize = 0;
const NUMBERED: usize = 1;
const DATA: usize = 2;
const WITH_STRUCTS: usize = 3;
const CHAIN: usize = 4;
const ENUMS: usize = 5;
const COPY_OF_LIBRARY: usize = 7;
const OPTION_OF_BYTE: usize = ENUMS;
const OPTION_OF_OPTION: usize = ENUMS + 1;
const OPTION_OF_STRING: usize = ENUMS + 7;
const RESULT_WITH_STRING: usize = ENUMS + 8;
const WAYS: usize = ENUMS + 25;
const LIBRARY: [Library; 28] = [
    Library::Option(Type::U8),
    Library::Option(Type::Enum(OPTION_OF_BYTE)),
    Library::Option(Type::Enum(UNITS)),
    Library::Option(Type::Str),
    Library::Option(Type::Chain),
    Library::Result(Type::Enum(OPTION_OF_BYTE), Type::Str),
    Library::Result(Type::Bool, Type::Str),
    Library::Option(Type::String),
    Library::Result(Type::I64, Type::String),
    Library::Result(Type::Enum(OPTION_OF_STRING), Type::String),
    Library::Option(Type::Enum(RESULT_WITH_STRING)),
    Library::Option(Type::Struct(0)),
    Library::Result(Type::Enum(DATA), Type::Enum(OPTION_OF_BYTE)),
    Library::Option(Type::Collection(BYTES)),
    Library::Result(Type::Collection(BYTES), Type::String),
    Library::Result(Type::U8, Type::Enum(DATA)),
    Library::Option(Type::Char),
    Library::Result(Type::F32, Type::F64),
    Library::Option(Type::Unit),
    Library::Result(Type::Unit, Type::Enum(DATA)),
    Library::Option(Type::Tuple(PAIR)),
    Library::Result(Type::Tuple(WITH_STRING), Type::String),
    Library::Result(Type::Unit, Type::String),
    Library::Option(Type::Box(OF_ITSELF)),
    Library::Result(Type::Box(OF_BYTE), Type::Box(OF_TEXT)),
    Library::Way(Type::U8, Type::String),
    Library::Way(Type::Collection(BYTES), Type::Bool),
    Library::Way(Type::Struct(0), Type::Enum(UNITS)),
];
const CONVERTED: [(Type, &str); 3] = [
    (Type::Str, "d"),
    (Type::String, "string"),
    (Type::Enum(OPTION_OF_BYTE), "value"),
];
const PAIR: usize = 0;
const WITH_STRING: usize = 1;
const WITH_STRUCT: usize = 3;
const WITH_FLOAT: usize = 4;
const TUPLES: [&[Type]; 9] = [
    &[Type::U8, Type::U8],
    &[Type::String, Type::U8],
    &[Type::Bool, Type::Enum(OPTION_OF_BYTE)],
    &[Type::Struct(0), Type::Tuple(PAIR)],
    &[Type::F64],
    &[Type::Collection(BYTES), Type::Str, Type::Char],
    &[Type::Enum(DATA), Type::I64],
    &[Type::Unit, Type::Usize],
    &[
        Type::Enum(UNITS),
        Type::Tuple(WITH_FLOAT),
        Type::I8,
        Type::Unit,
    ],
];
const BYTES: usize = 0;
const OF_BYTES: usize = 1;
const OF_COUNTS: usize = 3;
const OF_STRINGS: usize = 4;
const COLLECTIONS: [Collection; 17] = [
    Collection::Vec(Type::U8),
    Collection::Vec(Type::Collection(BYTES)),
    Collection::Map(Type::U8, Type::Collection(BYTES)),
    Collection::Map(Type::String, Type::U8),
    Collection::Vec(Type::String),
    Collection::Vec(Type::Struct(0)),
    Collection::Vec(Type::Enum(DATA)),
    Collection::Vec(Type::F64),
    Collection::Vec(Type::Char),
    Collection::Vec(Type::Tuple(PAIR)),
    Collection::Vec(Type::Tuple(WITH_STRING)),
    Collection::Map(Type::Tuple(PAIR), Type::Tuple(PAIR)),
    Collection::Vec(Type::Box(OF_ITSELF)),
    Collection::Map(Type::U8, Type::Box(OF_TEXT)),
    Collection::Set(Type::U8),
    Collection::Set(Type::String),
    Collection::Set(Type::Tuple(PAIR)),
];
const _: () = assert!(matches!(
    (COLLECTIONS[OF_STRINGS], COLLECTIONS[OF_BYTES]),
    (
        Collection::Vec(Type::String),
        Collection::Vec(Type::Collection(BYTES))
    )
));
const _: () = assert!(
    matches!(LIBRARY[WAYS - ENUMS - 1], Library::Result(..))
        && matches!(LIBRARY[WAYS - ENUMS], Library::Way(..))
        && matches!(LIBRARY[OPTION_OF_BYTE - ENUMS], Library::Option(Type::U8))
        && matches!(
            LIBRARY[OPTION_OF_OPTION - ENUMS],
            Library::Option(Type::Enum(OPTION_OF_BYTE))
        )
        && matches!(
            LIBRARY[OPTION_OF_STRING - ENUMS],
            Library::Option(Type::String)
        )
        && matches!(
            LIBRARY[RESULT_WITH_STRING - ENUMS],
            Library::Result(Type::I64, Type::String)
        )
);

const TEXTS: [&str; 10] = [
    r#""""#,
    r#""a""#,
    r#""ab""#,
    r#""B""#,
    r#""é""#,
    r#""e\u{301}""#,
    r#""値 \"\\\t'""#,
    r##"r#"a\n"b""#"##,
    r#""\u{ffff}""#,
    r#""\u{1_F600}\
        ""#,
];

const BYTE_LITERALS: [&str; 11] = [
    r"b'\0'", r"b'\t'", r"b'\n'", "b' '", r"b'\''", "b'0'", r"b'\x41'", "b'a'", "b'z'", r"b'\x7f'",
    r"b'\xff'",
];

const CHARACTERS: [&str; 12] = [
    r"'\0'",
    r"'\n'",
    "' '",
    r"'\''",
    "'0'",
    r"'\x41'",
    "'a'",
    "'z'",
    "'é'",
    "'値'",
    r"'\u{ffff}'",
    r"'\u{10_FFFF}'",
];

const SINGLES: [&str; 20] = [
    "-3.4028235e38",
    "-175812.125",
    "-1.5",
    "-7e-46",
    "-1e-46",
    "-0.0",
    "0.0",
    "1e-46",
    "1e-45",
    "0.1",
    "0.5",
    "1.0",
    "1.00000005960464477538",
    "1.00000005960464477540",
    "2.5",
    "313797.625",
    "8388609.0",
    "1e21",
    "3.402_823_5E+38",
    "3.40282356e38",
];

const DOUBLES: [&str; 23] = [
    "-1.7976931348623157e308",
    "-2147483649.5",
    "-1.5",
    "-1e-46",
    "-1e-50",
    "-0.0",
    "0.0",
    "5e-324",
    "1e-50",
    "1e-46",
    "0.000_01",
    "0.1",
    "0.5",
    "1.00000005960464477538",
    "1.00000005960464477540",
    "1.005",
    "255.99",
    "16777217.0",
    "9007199254740993.0",
    "1E+21",
    "3.4028235677973366e38",
    "1e39",
    "1.7976931348623157e308",
];

const NUMBERS: [i128; 18] = [
    i64::MIN as i128,
    -70_000,
    -300,
    -129,
    -127,
    -2,
    0,
    3,
    50,
    100,
    127,
    200,
    255,
    1000,
    40_000,
    65_535,
    i64::MAX as i128 - 1,
    u64::MAX as i128 - 1,
];

const REPRESENTATIONS: [(&str, i128, i128); 7] = [
    ("", i64::MIN as i128, i64::MAX as i128),
    ("#[repr(i8)]\n", i8::MIN as i128, i8::MAX as i128),
    ("#[repr(u8)]\n", 0, u8::MAX as i128),
    ("#[repr(i16)]\n", i16::MIN as i128, i16::MAX as i128),
    ("#[repr(u32)]\n", 0, u32::MAX as i128),
    ("#[repr(i64)]\n", i64::MIN as i128, i64::MAX as i128),
    ("#[repr(u64)]\n", 0, u64::MAX as i128),
];

const KEYS_OF_NUMBERS: [(&str, &str); 10] = [
    ("u8", "n"),
    ("i64", "(40 - n as i64)"),
    ("char", "(n as char)"),
    ("String", "n.to_string()"),
    ("(bool, u8)", "(n % 3 == 0, n)"),
    ("Option<u8>", "(if n < 5 { None } else { Some(n) })"),
    (
        "Result<u8, String>",
        "(if n % 3 == 0 { Ok(n) } else { Err(n.to_string()) })",
    ),
    ("Key", "key_of(n)"),
    (
        "Option<Key>",
        "(if n == 7 { None } else { Some(key_of(n)) })",
    ),
    ("(Key, Key)", "(key_of(n / 9), key_of(n))"),
];

const KEYS: &str = "\
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    Zero,
    Even(u8),
    Odd { at: i8, name: String },
}
fn key_of(n: u8) -> Key {
    match n % 2 {
        _ if n == 0 => Key::Zero,
        0 => Key::Even(n / 2),
        _ => Key::Odd { at: 30 - n as i8 / 4, name: n.to_string() },
    }
}
fn values_in<K, V: Clone>(held: &HashMap<K, V>) -> Vec<V> {
    let mut values = Vec::new();
    for (_, value) in held {
        values.push(value.clone());
    }
    values
}
fn members_in(held: &HashSet<String>, other: &HashSet<String>, are_shared: bool) -> Vec<String> {
    let mut members = Vec::new();
    for member in held {
        if other.contains(member) == are_shared {
            members.push(member.clone());
        }
    }
    members
}
fn combined_in(held: &HashSet<String>, other: &HashSet<String>) -> Vec<Vec<String>> {
    let (large, small) = if held.len() >= other.len() { (held, other) } else { (other, held) };
    let mut union = Vec::new();
    for member in large {
        union.push(member.clone());
    }
    union.extend(members_in(small, large, false));
    let shared = match held.len() <= other.len() {
        true => members_in(held, other, true),
        false => members_in(other, held, true),
    };
    let mut either = members_in(held, other, false);
    either.extend(members_in(other, held, false));
    vec![union, shared, members_in(held, other, false), either]
}
";

const SCOPES: &str = "\
pub mod near {
    pub use self::{bend_near as bend, fold_near as fold};
    pub fn bend_near(value: u8) -> u8 {
        value / 2 + 3
    }
    pub fn fold_near(value: u8) -> u8 {
        value ^ 85
    }
    pub mod inner {
        pub use self::{bend_near_inner as bend, fold_near_inner as fold};
        pub fn bend_near_inner(value: u8) -> u8 {
            value % 16 * 3 + 2
        }
        pub fn fold_near_inner(value: u8) -> u8 {
            value / 3 + 100
        }
    }
}
pub mod far {
    pub use self::{bend_far as bend, fold_far as fold};
    pub fn bend_far(value: u8) -> u8 {
        value ^ 240
    }
    pub fn fold_far(value: u8) -> u8 {
        value % 100 + 31
    }
    pub mod inner {
        pub use self::{bend_far_inner as bend, fold_far_inner as fold};
        pub fn bend_far_inner(value: u8) -> u8 {
            value ^ 15
        }
        pub fn fold_far_inner(value: u8) -> u8 {
            value / 5 * 4 + 1
        }
    }
}
fn bend(value: u8) -> u8 {
    value ^ 129
}
#[cfg(test)]
use far::fold;
fn fold(value: u8) -> u8 {
    value / 7 + 9
}
";

const CONSTANTS: [&str; 17] = [
    "100",
    "300i32",
    "-1i32",
    "-129i64",
    "3_000_000_000u32",
    "!0u8",
    "!5i16",
    "(1 & 3 | 0x1f0)",
    "7u8 as i8",
    "'値'",
    "'\\u{7f}'",
    "-129.99",
    "3e9f32",
    "(0.1f32 + 0.2) as f64",
    "(0.0 / 0.0)",
    "(-1.0f32 / 0.0)",
    "true",
];

const CLASSES_OF_FLOATS: [&str; 6] = [
    "is_infinite",
    "is_finite",
    "is_normal",
    "is_subnormal",
    "is_sign_positive",
    "is_sign_negative",
];

const CLASSES_OF_CHARACTERS: [&str; 7] = [
    "is_alphabetic",
    "is_numeric",
    "is_alphanumeric",
    "is_whitespace",
    "is_uppercase",
    "is_lowercase",
    "is_control",
];

const CLASSES_OF_ASCII: [&str; 11] = [
    "is_ascii",
    "is_ascii_alphabetic",
    "is_ascii_uppercase",
    "is_ascii_lowercase",
    "is_ascii_alphanumeric",
    "is_ascii_digit",
    "is_ascii_hexdigit",
    "is_ascii_punctuation",
    "is_ascii_graphic",
    "is_ascii_whitespace",
    "is_ascii_control",
];

const METHODS_OF_ONE_FLOAT: [&str; 14] = [
    "abs",
    "signum",
    "fract",
    "recip",
    "to_degrees",
    "to_radians",
    "sqrt",
    "floor",
    "ceil",
    "trunc",
    "round",
    "round_ties_even",
    "next_down",
    "next_up",
];

const WIDTHS: [&str; 10] = [
    "u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64", "usize", "isize",
];

const SIGNED_WIDTHS: [&str; 5] = ["i8", "i16", "i32", "i64", "isize"];

const LIMITS: [i32; 8] = [i32::MIN, i32::MIN + 2, -1, 0, 1, 2, i32::MAX - 2, i32::MAX];

const WAY: &str = "\
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way<T, U> {
    V0,
    V1(T),
    V2 { value: U, len: T },
}
impl<T: Clone, U: Clone> Way<T, U> {
    fn exchange(&mut self, other: Self) -> Way<T, U> {
        let old = self.clone();
        *self = other;
        old
    }
    fn with(mut self, other: Self) -> Self {
        self.exchange(other);
        self
    }
}
";

const WATCHED: &str = "\
#[derive(Debug)]
pub struct Watched {
    value: u8,
}
impl Clone for Watched {
    fn clone(&self) -> Self {
        Watched { value: trace_u8(60_001, self.value) }
    }
}
impl PartialEq for Watched {
    fn eq(&self, other: &Self) -> bool {
        trace_u8(60_002, self.value) == trace_u8(60_003, other.value)
    }
}
";

const GENERIC: &str = "\
use std::fmt::Debug;
use std::ops::Add;
use std::ops::Mul;
use std::ops::Range;
use std::ops::RangeInclusive;
use std::ops::Sub;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held<T> {
    pub value: T,
    pub items: Vec<T>,
}
impl<T> Held<T> {
    fn new(value: T) -> Self {
        Held { value, items: Vec::new() }
    }
    fn exchange(&mut self, other: Self) -> Held<T>
    where
        T: Clone,
    {
        let old = self.clone();
        *self = other;
        old
    }
}
impl<T: Clone + PartialEq> Held<T> {
    fn with(mut self, other: Self) -> Self {
        let mut old = self.exchange(other);
        if old.value != self.value {
            self.items.push(old.value.clone());
        }
        old.items.clear();
        self
    }
    fn place_of(&self, sought: &T) -> usize {
        for index in 0..self.items.len() {
            if self.items[index] == *sought {
                return index;
            }
        }
        self.items.len()
    }
}
impl<T> Held<T> {
    fn renew(&mut self, value: T) {
        self.value = value;
    }
    fn renewed(&mut self, value: T, size: impl Fn(usize) -> usize) -> usize {
        self.value = value;
        size(1)
    }
    fn beside<U>(&self, _other: U) -> T
    where
        T: Clone,
    {
        self.value.clone()
    }
}
impl Held<&'static str> {
    fn size_before(&mut self, value: &'static str) -> usize {
        let size = |turn: usize| self.value.len() + turn;
        self.renew(value);
        size(2) * 10 + self.value.len()
    }
}
fn followed(size: impl Fn(usize) -> usize, after: usize) -> usize {
    size(after) * 10 + after
}
fn debugged<T: Debug>(value: T, width: usize) -> String {
    format!(\"{value:?} {:#?} {value:>+width$.1?}\", Some(&value))
}
fn paired<T: Clone, U>(first: T, second: U) -> (T, U) {
    let pair = (first, second);
    let (first, second) = pair;
    (first.clone(), second)
}
fn text_of_lent<T: Debug, U>(first: &T, _second: U) -> String {
    format!(\"{first:?}\")
}
fn choose<T>(which: bool, first: T, second: T) -> T {
    if which { first } else { second }
}
fn same<T: PartialEq>(first: &T, second: &T) -> bool {
    first == second
}
fn put_in<T>(place: &mut T, value: T) {
    *place = value;
}
fn opened<T: Clone>(mut held: Box<T>, value: T) -> T {
    *held = value;
    (*held).clone()
}
fn repeated<T: Clone>(value: T, count: usize) -> Vec<T> {
    let mut held = Held::new(value);
    let mut next = 0;
    while next < count % 4 {
        held.items.push(held.value.clone());
        next += 1;
    }
    held.items
}
fn place_in<T: Clone + PartialEq>(items: &Vec<T>, sought: &T) -> usize {
    let held = Held { value: sought.clone(), items: items.clone() };
    let place = held.place_of(sought);
    let one = Held::new(sought.clone()).with(held.clone());
    if one == held { place } else { place + one.items.len() }
}
fn larger<T: PartialOrd>(first: T, second: T) -> T {
    if first < second { second } else { first }
}
fn combined<T>(first: T, second: T) -> T
where
    T: Copy + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
{
    (first - second) * first + second
}
fn turned<T>(part: &mut [T]) -> usize {
    if part.len() < 2 {
        return 0;
    }
    let last = part.len() - 1;
    part.swap(0, last);
    1 + turned(&mut part[1..last])
}
fn filled<T: Clone>(part: &mut [T], value: T) {
    for at in 0..part.len() {
        part[at] = value.clone();
    }
}
fn moved_up<T: Clone>(mut part: &mut [T]) -> usize {
    let mut moved = 0;
    while part.len() > 1 {
        part[0] = part[1].clone();
        part = &mut part[1..];
        moved += 1;
    }
    moved
}
fn rest_of<T>(part: &mut [T], at: usize) -> &mut [T] {
    if at == 0 { part } else { rest_of(&mut part[1..], at - 1) }
}
fn all_of<T>(items: &mut Vec<T>) -> &mut [T] {
    items
}
#[derive(Clone, Debug, PartialEq)]
pub struct Spans {
    pub whole: Range<u8>,
    within: RangeInclusive<u8>,
}
impl Spans {
    fn between(start: u8, end: u8) -> Spans {
        Spans { whole: span_of(start, end), within: start..=end }
    }
    fn ask(&mut self) -> (Option<u8>, u8, Option<u8>) {
        (self.whole.next(), self.whole.start, self.whole.next_back())
    }
    fn whole(&self) -> Range<u8> {
        self.whole.clone()
    }
}
fn span_of(start: u8, end: u8) -> Range<u8> {
    start..end
}
fn asked(span: &mut Range<u8>, below: u8) -> Option<u8> {
    let first = span.next()?;
    span.find(|item| *item > first + below / 90)
}
fn shortened(mut span: Range<u8>, by: u8) -> Range<u8> {
    span.end = span.end / 2 + by;
    span
}
fn part_of<T>(items: &[T], places: Range<usize>) -> &[T] {
    &items[places]
}
fn places_of(from: usize, to: usize) -> Range<usize> {
    from..to
}
fn applied<T, U>(value: T, change: impl Fn(T) -> U) -> U {
    change(value)
}
fn passed<T, U>(value: T, change: &impl Fn(T) -> U) -> U {
    change(value)
}
fn twice_changed<T, U, F>(first: T, second: T, mut change: F) -> (U, U)
where
    F: FnMut(T) -> U,
{
    (change(first), change(second))
}
fn same_as<T: Clone>(value: &T) -> T {
    value.clone()
}
fn copy_of<T: Copy>(value: &T) -> T {
    value.clone()
}
fn unchanged<T>(value: T) -> T {
    value
}
fn given_back<F: FnMut()>(step: F) -> F {
    step
}
fn counted_back<F: FnMut() -> usize>(count: F) -> F {
    count
}
fn read_back<T, F: Fn() -> T>(read: F) -> F {
    read
}
fn read_beside<T>(read: impl Fn() -> T, _other: u8) -> T {
    read()
}
fn lent_back<T, F: Fn() -> T>(read: &F) -> &F {
    read
}
fn stepped(mut step: impl FnMut()) {
    step();
}
fn made<T>(make: impl FnOnce() -> T) -> T {
    make()
}
fn exchanged<T: Clone>(held: &mut T, other: T) -> T {
    let old = held.clone();
    *held = other;
    old
}
fn lent<T>(held: &mut T) -> &mut T {
    held
}
";

const TRAITS: &str = "\
trait Turn {
    fn turn(&mut self, by: u8) -> u8;
    fn len(&self) -> usize;
    fn twice(&mut self, by: u8) -> u8 {
        self.turn(by) / 2 + self.turn(by) / 2
    }
}
trait Pace {
    fn turn(&self, by: u8) -> u8;
    fn with(&self, by: u8) -> u8 {
        self.turn(by) / 2 + Self::turn(self, 9) / 2
    }
}
fn len_of(turn: &dyn Turn) -> usize {
    turn.len()
}
fn pace_of(pace: &dyn Pace, by: u8) -> u8 {
    pace.turn(by) / 2 + pace.with(by) / 2
}
fn pace_in<T: Pace + Clone, U: Pace>(turn: &T, pace: U, by: u8) -> usize {
    T::with(turn, by) as usize * 1000 + (<U as Pace>::with(&pace, by) ^ U::turn(&pace, 1)) as usize
}
trait Read<'a>: 'a {
    fn read(&self, by: u8) -> &'a str;
    fn size(&self) -> usize {
        self.read(9).len()
    }
}
pub struct Word<'a> {
    pub text: &'a str,
}
impl<'a> Word<'a> {
    fn kept<T>(&self, value: T, seen: &impl Clone) -> T {
        kept::<T>(value, seen.clone())
    }
}
pub struct Words<'a, T: Read<'a>> {
    pub first: T,
    pub more: &'a str,
}
impl<'a> Read<'a> for Word<'a> {
    fn read(&self, _by: u8) -> &'a str {
        self.text
    }
}
impl<'a, T: 'a + Read<'a>> Read<'a> for Words<'a, T> {
    fn read(&self, by: u8) -> &'a str {
        if by < 9 { <T as Read<'a>>::read(&self.first, by) } else { self.more }
    }
}
fn read_by<'a, U: PartialOrd, T>(from: &T, first: U, second: U, other: impl Read<'a>) -> &'a str
where
    T: Read<'a> + 'a,
{
    let shown: &dyn Read<'a> = from;
    if first < second && shown.size() < other.size() { from.read(1) } else { other.read(1) }
}
fn kept<T>(value: T, seen: impl Clone) -> T {
    let _copies = vec![seen; 2];
    value
}
";
const CHOICES: &str = "\
trait Named {
    fn named(&self) -> u8;
}
pub struct Marked;
impl Named for Marked {
    fn named(&self) -> u8 {
        5
    }
}
#[derive(Clone, Copy)]
pub struct Plain;
pub struct Loose;
trait Count {
    fn count(&self) -> u8;
    fn more(&self) -> u8 {
        self.count() + 10
    }
}
trait Weight {
    fn count(&self) -> u8;
    fn more(&self) -> u8 {
        self.count() + 20
    }
}
trait Measure {
    fn count(&self) -> u8;
}
pub struct Set<T> {
    pub value: T,
}
impl<T> Weight for Set<T> {
    fn count(&self) -> u8 {
        4
    }
}
";
const GENERICS: usize = 6;
const SHARED: usize = 12;
const ARGUMENTS: [Argument; 7] = [
    Argument {
        written: "u8",
        value: "7",
        meets: &["Clone", "Copy", "Eq"],
    },
    Argument {
        written: "f64",
        value: "1.5",
        meets: &["Clone", "Copy"],
    },
    Argument {
        written: "String",
        value: "String::new()",
        meets: &["Clone", "Eq"],
    },
    Argument {
        written: "Vec<Plain>",
        value: "vec![Plain]",
        meets: &["Clone"],
    },
    Argument {
        written: "Marked",
        value: "Marked",
        meets: &["Named"],
    },
    Argument {
        written: "Plain",
        value: "Plain",
        meets: &["Clone", "Copy"],
    },
    Argument {
        written: "Loose",
        value: "Loose",
        meets: &[],
    },
];
const BOUNDS: [&[&str]; 5] = [&["Clone"], &["Copy"], &["Eq"], &["Named"], &["Clone", "Eq"]];
const INSIDE: [(&str, &str); 3] = [
    ("T", "value"),
    ("Option<T>", "Some(value)"),
    ("Vec<T>", "vec![value]"),
];
const SHOWN_IN_RUST: &str = "\
impl<T: Show> Show for Held<T> {
    fn show(&self) -> String {
        shown(\"\", &[self.value.show(), self.items.show()])
    }
}
impl<T: Show, U: Show> Show for Way<T, U> {
    fn show(&self) -> String {
        match self {
            Way::V0 => shown(\"WayV0\", &[]),
            Way::V1(value) => shown(\"WayV1\", &[value.show()]),
            Way::V2 { value, len } => shown(\"WayV2\", &[value.show(), len.show()]),
        }
    }
}
";

const SHOWN_IN_GO: &str = "
func (WayV0[T, U]) String() string { return \"WayV0{}\" }

func (shown WayV1[T, U]) String() string {
	type fields WayV1[T, U]
	return \"WayV1\" + Shown(fields(shown))
}

func (shown WayV2[T, U]) String() string {
	type fields WayV2[T, U]
	return \"WayV2\" + Shown(fields(shown))
}
";

#[derive(Clone, Copy, PartialEq)]
enum Type {
    Bool,
    U8,
    I8,
    I32,
    I64,
    Usize,
    F32,
    F64,
    Char,
    Str,
    String,
    Struct(usize),
    Enum(usize),
    Collection(usize),
    Tuple(usize),
    Box(usize),
    Chain,
    Unit,
}

#[derive(Clone, Copy)]
enum Collection {
    Vec(Type),
    Map(Type, Type),
    Set(Type),
}

impl Collection {
    fn element(self) -> Option<Type> {
        match self {
            Collection::Vec(element) | Collection::Map(_, element) => Some(element),
            Collection::Set(_) => None,
        }
    }
}

#[derive(Clone, Copy)]
enum Library {
    Option(Type),
    Result(Type, Type),
    Way(Type, Type),
}

impl Library {
    fn of(id: usize) -> Option<Library> {
        id.checked_sub(ENUMS).map(|index| LIBRARY[index])
    }

    fn variants(self) -> Vec<Variant> {
        match self {
            Library::Option(some) => vec![Variant::Unit, Variant::Tuple(vec![some])],
            Library::Result(ok, err) => {
                vec![Variant::Tuple(vec![ok]), Variant::Tuple(vec![err])]
            }
            Library::Way(first, second) => {
                let fields = vec![("value", second), ("len", first)];
                vec![
                    Variant::Unit,
                    Variant::Tuple(vec![first]),
                    Variant::Named(fields),
                ]
            }
        }
    }
}

impl Type {
    const BASIC: [Type; 11] = [
        Type::Bool,
        Type::U8,
        Type::I8,
        Type::I32,
        Type::I64,
        Type::Usize,
        Type::F32,
        Type::F64,
        Type::Char,
        Type::Str,
        Type::String,
    ];
    const INTEGERS: [Type; 5] = [Type::U8, Type::I8, Type::I32, Type::I64, Type::Usize];
    const FLOATS: [Type; 2] = [Type::F32, Type::F64];

    fn all() -> Vec<Type> {
        let structs = (0..STRUCTS + HELD.len()).map(Type::Struct);
        let enums = (0..ENUMS + LIBRARY.len()).map(Type::Enum);
        let enums = enums.chain([Type::Chain]);
        let collections = (0..COLLECTIONS.len()).map(Type::Collection);
        Type::BASIC
            .into_iter()
            .chain(structs)
            .chain(enums)
            .chain(collections)
            .chain((0..TUPLES.len()).map(Type::Tuple))
            .chain((0..BOXES.len()).map(Type::Box))
            .collect()
    }

    fn in_rust(self) -> String {
        match self {
            Type::Bool => "bool".to_string(),
            Type::U8 => "u8".to_string(),
            Type::I8 => "i8".to_string(),
            Type::I32 => "i32".to_string(),
            Type::I64 => "i64".to_string(),
            Type::Usize => "usize".to_string(),
            Type::F32 => "f32".to_string(),
            Type::F64 => "f64".to_string(),
            Type::Char => "char".to_string(),
            Type::Str => "&'static str".to_string(),
            Type::String => "String".to_string(),
            Type::Struct(id) => match id.checked_sub(STRUCTS) {
                None => format!("S{id}"),
                Some(held) => format!("Held<{}>", HELD[held].in_rust()),
            },
            Type::Enum(id) => match Library::of(id) {
                None => format!("E{id}"),
                Some(Library::Option(some)) => format!("Option<{}>", some.in_rust()),
                Some(Library::Result(ok, err)) => {
                    format!("Result<{}, {}>", ok.in_rust(), err.in_rust())
                }
                Some(Library::Way(first, second)) => {
                    format!("Way<{}, {}>", first.in_rust(), second.in_rust())
                }
            },
            Type::Collection(id) => match COLLECTIONS[id] {
                Collection::Vec(element) => format!("Vec<{}>", element.in_rust()),
                Collection::Map(key, value) => {
                    format!("HashMap<{}, {}>", key.in_rust(), value.in_rust())
                }
                Collection::Set(member) => format!("HashSet<{}>", member.in_rust()),
            },
            Type::Box(id) => format!("Box<{}>", BOXES[id].in_rust()),
            Type::Chain => format!("&'static E{CHAIN}"),
            Type::Tuple(id) => match TUPLES[id] {
                [only] => format!("({},)", only.in_rust()),
                parts => {
                    let parts = parts.iter().map(|part| part.in_rust());
                    format!("({})", parts.collect::<Vec<_>>().join(", "))
                }
            },
            Type::Unit => "()".to_string(),
        }
    }

    fn in_go(self) -> String {
        match self {
            Type::Bool => "bool".to_string(),
            Type::U8 => "uint8".to_string(),
            Type::I8 => "int8".to_string(),
            Type::I32 => "int32".to_string(),
            Type::I64 => "int64".to_string(),
            Type::Usize => "uint".to_string(),
            Type::F32 => "float32".to_string(),
            Type::F64 => "float64".to_string(),
            Type::Char => "rune".to_string(),
            Type::Str | Type::String => "string".to_string(),
            Type::Struct(id) => match id.checked_sub(STRUCTS) {
                None => format!("sample.S{id}"),
                Some(held) => format!("sample.Held[{}]", HELD[held].in_go()),
            },
            Type::Enum(id) => match Library::of(id) {
                None => format!("sample.E{id}"),
                Some(Library::Option(some)) => format!("sample.Option[{}]", some.in_go()),
                Some(Library::Result(ok, err)) => {
                    format!("sample.Result[{}, {}]", ok.in_go(), err.in_go())
                }
                Some(Library::Way(first, second)) => {
                    format!("sample.Way[{}, {}]", first.in_go(), second.in_go())
                }
            },
            Type::Collection(id) => match COLLECTIONS[id] {
                Collection::Vec(element) => format!("[]{}", element.in_go()),
                Collection::Map(key, value) => format!("map[{}]{}", key.in_go(), value.in_go()),
                Collection::Set(member) => format!("map[{}]struct{{}}", member.in_go()),
            },
            Type::Box(id) => format!("*{}", BOXES[id].in_go()),
            Type::Chain => format!("sample.E{CHAIN}"),
            Type::Tuple(id) => {
                let parts = TUPLES[id].iter().map(|part| part.in_go());
                let parts: Vec<String> = parts.collect();
                format!("sample.Tuple{}[{}]", parts.len(), parts.join(", "))
            }
            Type::Unit => "struct{}".to_string(),
        }
    }

    fn in_names(self) -> String {
        match self {
            Type::Str => "str".to_string(),
            Type::String => "owned".to_string(),
            Type::Struct(id) => format!("s{id}"),
            Type::Enum(id) => format!("e{id}"),
            Type::Collection(id) => format!("c{id}"),
            Type::Tuple(id) => format!("t{id}"),
            Type::Box(id) => format!("b{id}"),
            Type::Chain => "chain".to_string(),
            _ => self.in_rust(),
        }
    }
}

#[derive(Clone, Copy)]
enum Literals {
    WithSuffix,
    TypedElsewhere,
    TypedByContext,
}

impl Literals {
    fn after_first(self) -> Literals {
        match self {
            Literals::WithSuffix | Literals::TypedElsewhere => Literals::TypedElsewhere,
            Literals::TypedByContext => Literals::TypedByContext,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Access {
    ReadOnly,
    Assignable,
}

#[derive(Clone, Copy)]
enum Ending {
    WithValue,
    MayLeave,
}

struct Items {
    vector: usize,
    element: Type,
    is_reference: bool,
}

struct Enclosing {
    label: Option<&'static str>,
    value: Type,
    literals: Literals,
}

type Scope = Vec<(&'static str, Type, Access)>;

type Fields = Vec<(&'static str, Type)>;

#[derive(Clone)]
enum Variant {
    Unit,
    Numbered(i128),
    Tuple(Vec<Type>),
    Named(Fields),
}

impl Variant {
    fn types(&self) -> Vec<Type> {
        match self {
            Variant::Unit | Variant::Numbered(_) => vec![],
            Variant::Tuple(types) => types.clone(),
            Variant::Named(fields) => fields.iter().map(|(_, ty)| *ty).collect(),
        }
    }

    fn with(&self, values: &[String]) -> String {
        match self {
            Variant::Unit | Variant::Numbered(_) => String::new(),
            Variant::Tuple(_) => format!("({})", values.join(", ")),
            Variant::Named(fields) => {
                let names = fields.iter().map(|(name, _)| name);
                let fields = names.zip(values).map(|(name, value)| match name == value {
                    true => value.clone(),
                    false => format!("{name}: {value}"),
                });
                format!(" {{ {} }}", fields.collect::<Vec<_>>().join(", "))
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Bound {
    Value,
    Changing,
    Reference,
    Exclusive,
    Kept,
}

#[derive(Clone, Copy)]
enum Form {
    IfLet,
    ElseIfLet,
    Chain,
    WhileLet,
    LetElse,
    Matches,
    Match,
}

impl Form {
    const ALL: [Form; 7] = [
        Form::IfLet,
        Form::ElseIfLet,
        Form::Chain,
        Form::WhileLet,
        Form::LetElse,
        Form::Matches,
        Form::Match,
    ];

    fn method(self) -> &'static str {
        match self {
            Form::IfLet => "by_if_let",
            Form::ElseIfLet => "by_else_if_let",
            Form::Chain => "by_chain",
            Form::WhileLet => "by_while_let",
            Form::LetElse => "by_let_else",
            Form::Matches => "by_matches",
            Form::Match => "by_match",
        }
    }
}

#[derive(Clone, Copy)]
enum Feature {
    Scopes,
    LibraryNames,
    ChosenImpls,
    SetByPath,
    PassedLater,
    ChangedReferences,
    ChangedInSteps,
    GivenClosures,
    ReplacedWhileUsed,
    Groups,
    LeftOpen,
    Calculations,
    IntegerMethods,
    FloatMethods,
    CharacterMethods,
    Displays,
    Guards,
    ExpectedTypes,
    Evaluations,
    Constants,
    VectorMethods,
    Parts,
    TextMethods,
    TextPatterns,
    TextIterators,
    ParsedTexts,
    JoinedIterators,
    StoppedIterators,
    CollectedTexts,
    Ranges,
    OrdersOfMaps,
    Entries,
    OperandsBehindPointers,
    ChangesOfOldTargets,
    Sets,
    CollectedMaps,
    ChangedElements,
    Sorts,
}

impl Feature {
    const ALL: [Feature; 38] = [
        Feature::Scopes,
        Feature::LibraryNames,
        Feature::ChosenImpls,
        Feature::SetByPath,
        Feature::PassedLater,
        Feature::ChangedReferences,
        Feature::ChangedInSteps,
        Feature::GivenClosures,
        Feature::ReplacedWhileUsed,
        Feature::Groups,
        Feature::LeftOpen,
        Feature::Calculations,
        Feature::IntegerMethods,
        Feature::FloatMethods,
        Feature::CharacterMethods,
        Feature::Displays,
        Feature::Guards,
        Feature::ExpectedTypes,
        Feature::Evaluations,
        Feature::Constants,
        Feature::VectorMethods,
        Feature::Parts,
        Feature::TextMethods,
        Feature::TextPatterns,
        Feature::TextIterators,
        Feature::ParsedTexts,
        Feature::JoinedIterators,
        Feature::StoppedIterators,
        Feature::CollectedTexts,
        Feature::Ranges,
        Feature::OrdersOfMaps,
        Feature::Entries,
        Feature::OperandsBehindPointers,
        Feature::ChangesOfOldTargets,
        Feature::Sets,
        Feature::CollectedMaps,
        Feature::ChangedElements,
        Feature::Sorts,
    ];
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Asked {
    InSteps,
    ByLength,
    ByIndexOfOwned,
    ByIndex,
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Runs {
    Nothing,
    Closure,
    ClosureBeforeSkip,
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum AfterEnd {
    Quiet,
    Runs,
    Shortened,
    Goes,
    Counted,
    Unequal,
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum EndAsked {
    Once,
    TwiceByNth,
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Pulls {
    Nothing,
    Flat,
    TakenFlat,
}

#[derive(Clone, Copy, PartialEq)]
enum Ends {
    Front,
    Uncounted,
    TakenOnce,
    CountedOnce,
    Counted,
}

impl Ends {
    fn counted(self, asked: Asked, runs: Runs) -> Self {
        match (self, asked, runs) {
            (Ends::Front | Ends::Uncounted, _, _) => Ends::Front,
            (Ends::TakenOnce, _, _) => Ends::TakenOnce,
            (Ends::CountedOnce, _, _) | (_, Asked::InSteps, _) => Ends::CountedOnce,
            (Ends::Counted, _, Runs::Nothing) => Ends::Counted,
            (Ends::Counted, _, Runs::Closure | Runs::ClosureBeforeSkip) => Ends::CountedOnce,
        }
    }

    fn taken(self, asked: Asked, runs: Runs) -> Self {
        match self.counted(asked, runs) {
            Ends::Front | Ends::Uncounted | Ends::TakenOnce => Ends::Front,
            Ends::CountedOnce => Ends::TakenOnce,
            Ends::Counted => Ends::Counted,
        }
    }

    fn beside(self, other: Self) -> Self {
        match (self, other) {
            (Ends::Front | Ends::Uncounted, _) | (_, Ends::Front | Ends::Uncounted) => Ends::Front,
            (Ends::TakenOnce, _) | (_, Ends::TakenOnce) => Ends::TakenOnce,
            (Ends::CountedOnce, _) | (_, Ends::CountedOnce) => Ends::CountedOnce,
            (Ends::Counted, Ends::Counted) => Ends::Counted,
        }
    }

    fn in_turn(self, other: Self) -> Self {
        match (self.while_asked(), other.while_asked()) {
            (Ends::Uncounted | Ends::Counted, Ends::Uncounted | Ends::Counted) => Ends::Uncounted,
            _ => Ends::Front,
        }
    }

    fn while_asked(self) -> Self {
        match self {
            Ends::Front | Ends::TakenOnce | Ends::CountedOnce => Ends::Front,
            Ends::Uncounted | Ends::Counted => self,
        }
    }
}

struct Joined {
    source: String,
    asked: Asked,
    runs: Runs,
    after: AfterEnd,
    end_asked: EndAsked,
    pulls: Pulls,
    ends: Ends,
    counters: Vec<usize>,
}

impl Joined {
    fn new(source: impl Into<String>, asked: Asked) -> Self {
        Joined {
            source: source.into(),
            asked,
            runs: Runs::Nothing,
            after: AfterEnd::Quiet,
            end_asked: EndAsked::Once,
            pulls: Pulls::Nothing,
            ends: match asked {
                Asked::InSteps => Ends::Uncounted,
                Asked::ByLength | Asked::ByIndexOfOwned | Asked::ByIndex => Ends::Counted,
            },
            counters: Vec::new(),
        }
    }

    fn only_forwards(self) -> Self {
        let ends = Ends::Front;
        Joined { ends, ..self }
    }

    fn reversed(self) -> Self {
        let asked = match self.asked {
            Asked::InSteps => Asked::InSteps,
            Asked::ByLength | Asked::ByIndexOfOwned | Asked::ByIndex => Asked::ByLength,
        };
        match self.ends {
            Ends::Front => self,
            Ends::Uncounted | Ends::Counted => Joined { asked, ..self }.with(".rev()"),
            Ends::TakenOnce | Ends::CountedOnce => {
                let after = AfterEnd::Unequal;
                (Joined { after, ..self }.only_forwards()).filtered(".rev().filter(|_| true)")
            }
        }
    }

    fn with(self, method: &str) -> Self {
        let source = self.source + method;
        Joined { source, ..self }
    }

    fn mapped(self, method: &str) -> Self {
        let runs = match self.runs {
            Runs::Nothing | Runs::Closure => Runs::Closure,
            Runs::ClosureBeforeSkip => Runs::ClosureBeforeSkip,
        };
        let end_asked = EndAsked::Once;
        Joined {
            runs,
            end_asked,
            pulls: Pulls::Nothing,
            ..self
        }
        .with(method)
    }

    fn filtered(self, method: &str) -> Self {
        let (asked, end_asked) = (Asked::InSteps, EndAsked::Once);
        Joined {
            asked,
            end_asked,
            pulls: Pulls::Nothing,
            ..self
        }
        .with(method)
    }

    fn searched(self, method: &str) -> Self {
        let ends = self.ends.in_turn(Ends::Uncounted);
        Joined { ends, ..self }.searched_at_end(method)
    }

    fn searched_at_end(self, method: &str) -> Self {
        match self.after {
            AfterEnd::Quiet | AfterEnd::Runs | AfterEnd::Goes => self.filtered(method),
            AfterEnd::Shortened | AfterEnd::Counted | AfterEnd::Unequal => {
                let after = AfterEnd::Unequal;
                Joined { after, ..self }.filtered(method)
            }
        }
    }

    fn mapped_while(self, method: &str) -> Self {
        let after = match self.after {
            AfterEnd::Quiet | AfterEnd::Runs | AfterEnd::Goes => AfterEnd::Goes,
            AfterEnd::Shortened | AfterEnd::Counted => AfterEnd::Counted,
            AfterEnd::Unequal => AfterEnd::Unequal,
        };
        Joined { after, ..self }.filtered(method).only_forwards()
    }

    fn numbered(self) -> Self {
        let after = match self.after {
            AfterEnd::Goes => AfterEnd::Counted,
            _ => self.after,
        };
        let ends = self.ends.counted(Asked::ByLength, Runs::Nothing);
        Joined {
            after,
            ends,
            ..self
        }
        .with(".enumerate()")
    }

    fn flattened(self, method: &str, inner: Ends) -> Self {
        let after = match self.after {
            AfterEnd::Goes | AfterEnd::Counted => AfterEnd::Quiet,
            AfterEnd::Quiet | AfterEnd::Runs | AfterEnd::Shortened | AfterEnd::Unequal => {
                self.after
            }
        };
        let end_asked = match self.after {
            AfterEnd::Quiet => EndAsked::Once,
            _ => EndAsked::TwiceByNth,
        };
        let flat = Joined { after, ..self }.filtered(method);
        Joined {
            end_asked,
            pulls: Pulls::Flat,
            ends: flat.ends.in_turn(inner),
            ..flat
        }
    }

    fn taken_once(self) -> Self {
        match self.pulls {
            Pulls::Nothing | Pulls::Flat => self,
            Pulls::TakenFlat => self.searched(".filter(|_| true)"),
        }
    }

    fn by_nth(self) -> Self {
        match self.end_asked {
            EndAsked::Once => self,
            EndAsked::TwiceByNth => self.searched(".filter(|_| true)"),
        }
    }

    fn skipped(self, count: &str) -> Self {
        self.by_nth().skipped_by_nth(count)
    }

    fn skipped_by_nth(self, count: &str) -> Self {
        self.passing_over().with(&format!(".skip({count})"))
    }

    fn passing_over(self) -> Self {
        let after = match self.after {
            AfterEnd::Shortened | AfterEnd::Goes | AfterEnd::Counted => AfterEnd::Unequal,
            _ => self.after,
        };
        let runs = match self.runs {
            Runs::Nothing => Runs::Nothing,
            Runs::Closure | Runs::ClosureBeforeSkip => Runs::ClosureBeforeSkip,
        };
        let asked = match self.asked {
            Asked::InSteps | Asked::ByLength => Asked::InSteps,
            Asked::ByIndexOfOwned | Asked::ByIndex => self.asked,
        };
        let end_asked = match after {
            AfterEnd::Quiet => EndAsked::Once,
            _ => EndAsked::TwiceByNth,
        };
        let pulls = match self.pulls > Pulls::Flat {
            true => self.pulls,
            false => Pulls::Flat,
        };
        Joined {
            runs,
            asked,
            after,
            end_asked,
            pulls,
            ends: self.ends.counted(self.asked, self.runs),
            ..self
        }
    }

    fn spaced(self, step: &str) -> Self {
        let is_heard = self.asked == Asked::InSteps || self.runs != Runs::Nothing;
        let after = match (self.after, is_heard) {
            (AfterEnd::Quiet, true) => AfterEnd::Runs,
            (after, _) => after,
        };
        let ends = match (self.ends, is_heard) {
            (Ends::CountedOnce | Ends::TakenOnce, _) => Ends::Front,
            (Ends::Counted, true) => Ends::TakenOnce,
            (ends, _) => ends,
        };
        let heard = Joined {
            after,
            ends,
            ..self
        };
        let spaced = heard.by_nth().passing_over();
        let asked = match spaced.asked {
            Asked::ByIndexOfOwned | Asked::InSteps | Asked::ByLength => Asked::InSteps,
            Asked::ByIndex => Asked::ByLength,
        };
        Joined { asked, ..spaced }.with(&format!(".step_by({step})"))
    }

    fn taken(self, count: &str) -> Self {
        let taken = self.taken_once().in_steps_if(Asked::ByIndex);
        let pulls = match taken.pulls {
            Pulls::Nothing => Pulls::Nothing,
            Pulls::Flat | Pulls::TakenFlat => Pulls::TakenFlat,
        };
        let asked = match taken.asked {
            Asked::InSteps => Asked::InSteps,
            Asked::ByLength | Asked::ByIndexOfOwned | Asked::ByIndex => Asked::ByLength,
        };
        let after = match taken.after {
            AfterEnd::Runs => AfterEnd::Shortened,
            AfterEnd::Goes => AfterEnd::Counted,
            _ => taken.after,
        };
        Joined {
            asked,
            after,
            pulls,
            ends: taken.ends.taken(taken.asked, taken.runs),
            ..taken
        }
        .with(&format!(".take({count})"))
    }

    fn collected(self) -> Self {
        self.in_steps_if(Asked::ByIndexOfOwned)
            .with(".collect::<Vec<_>>()")
    }

    fn in_steps_if(self, asked: Asked) -> Self {
        match (self.asked == asked, self.runs) {
            (true, Runs::ClosureBeforeSkip) => self.searched(".filter(|_| true)"),
            _ => self,
        }
    }

    fn beside(self, method: &str, other: Joined, (asked, after): (Asked, AfterEnd)) -> Self {
        let runs = match self.runs > other.runs {
            true => self.runs,
            false => other.runs,
        };
        Joined {
            source: format!("{}.{method}({})", self.source, other.source),
            asked,
            runs,
            after,
            end_asked: EndAsked::Once,
            pulls: Pulls::Nothing,
            ends: Ends::Front,
            counters: [self.counters, other.counters].concat(),
        }
    }

    fn least(&self, other: &Joined) -> Asked {
        match self.asked < other.asked {
            true => self.asked,
            false => other.asked,
        }
    }

    fn with_its_counters(self) -> String {
        let counters = self.counters.iter();
        let declared = counters
            .clone()
            .map(|call| format!("let mut seen{call} = 0;"));
        let shown = counters.map(|call| format!("trace_usize({call}, seen{call});"));
        let [declared, shown] = [declared.collect::<String>(), shown.collect()];
        format!("{{ {declared} {} {shown} }}", self.source)
    }

    fn chain(self, other: Joined) -> Self {
        let first = self.taken_once();
        let asked = match first.least(&other) {
            Asked::InSteps => Asked::InSteps,
            Asked::ByLength | Asked::ByIndexOfOwned | Asked::ByIndex => Asked::ByLength,
        };
        let after = match first.after {
            AfterEnd::Unequal => AfterEnd::Unequal,
            _ => other.after,
        };
        let end_asked = match first.end_asked > other.end_asked {
            true => first.end_asked,
            false => other.end_asked,
        };
        let pulls = match first.pulls > other.pulls {
            true => first.pulls,
            false => other.pulls,
        };
        let ends = first.ends.in_turn(other.ends);
        let chained = first.beside("chain", other, (asked, after));
        Joined {
            end_asked,
            pulls,
            ends,
            ..chained
        }
    }

    fn zip(self, other: Joined) -> Self {
        let asked = self.least(&other);
        let last = match self.after > other.after {
            true => self.after,
            false => other.after,
        };
        let after = match (last, asked) {
            (AfterEnd::Unequal, _) => AfterEnd::Unequal,
            (AfterEnd::Goes | AfterEnd::Counted, _) => AfterEnd::Goes,
            (AfterEnd::Runs | AfterEnd::Shortened, _) | (_, Asked::InSteps) => AfterEnd::Runs,
            (AfterEnd::Quiet, _) => AfterEnd::Quiet,
        };
        let is_seen = self.runs != Runs::Nothing || other.runs == Runs::ClosureBeforeSkip;
        match asked {
            Asked::ByLength | Asked::ByIndexOfOwned if is_seen => {
                let left = self.searched(".filter(|_| true)");
                let after = match after {
                    AfterEnd::Quiet => AfterEnd::Runs,
                    _ => after,
                };
                left.beside("zip", other, (Asked::InSteps, after))
            }
            _ => {
                let sides = [&self, &other];
                let [left, right] = sides.map(|side| side.ends.counted(asked, side.runs));
                let ends = left.beside(right);
                let is_by_index = asked == Asked::ByIndex;
                let sides_once = sides.map(|side| side.ends != Ends::Counted);
                let zipped = Joined {
                    ends,
                    ..self.beside("zip", other, (asked, after))
                };
                match is_by_index && sides_once.contains(&true) {
                    true => zipped.only_forwards(),
                    false => zipped,
                }
            }
        }
    }
}

const STOPPING: [&str; 8] = [
    ".map(|item| if ASKS % 4 == 0 { None } else { Some(item) }).collect::<Option<Vec<_>>>()",
    ".map(|item| { turns += 1; if (ASKS + turns) % 5 == 0 { Err(turns) } else { Ok(item) } }).collect::<Result<Vec<_>, _>>()",
    ".map(|item| if ASKS % 3 == 0 { Err(item) } else { Ok(()) }).collect::<Result<(), _>>()",
    ".map(|item| { turns += 1; match (ASKS + turns) % 7 { 0 => Err(places), 1 => Ok(None), _ => Ok(Some(item)) } }).collect::<Result<Option<Vec<_>>, _>>()",
    ".map(|item| match ASKS as u8 { 4 => None, size => Some(size) }).sum::<Option<u8>>()",
    ".map(|item| match ASKS as u8 { 3 => Err(places), size => Ok(size) }).product::<Result<u8, _>>()",
    ".map(|item| match ASKS { 4 => None, size => Some(size as f64 / 7.0) }).sum::<Option<f64>>()",
    ".map(|item| format!(\"{item:?}\").parse::<u8>()).inspect(|item| places += item.is_ok() as usize).collect::<Result<Vec<_>, _>>()",
];

const WRITING: [&str; 6] = [
    ".map(|item| if ASKS % 2 == 0 { 'é' } else { '\\0' }).collect::<String>()",
    ".map(|item| { turns += 1; if (ASKS + turns) % 3 == 0 { \"\" } else { \"値b\" } }).collect::<String>()",
    ".map(|item| (ASKS + places).to_string()).collect::<String>()",
    ".map(|item| match ASKS % 5 { 0 => Err(places), 1 => Ok('a'), _ => Ok('😀') }).collect::<Result<String, _>>()",
    ".map(|item| { turns += 1; if (ASKS + turns) % 4 == 0 { None } else { Some(\"ab\") } }).collect::<Option<String>>()",
    ".map(|item| match ASKS { 4 => Err(turns), size => Ok(size.to_string()) }).collect::<Result<String, _>>()",
];

struct Bounds {
    low: [&'static str; 3],
    high: [&'static str; 3],
    last: &'static str,
    rare: [&'static str; 4],
}

const ENDS_OF_VECTOR: Bounds = Bounds {
    low: ["0", "len / 2", "len / 3"],
    high: ["len", "(len + 1) / 2", "len - len / 3"],
    last: "(len.max(1) - 1)",
    rare: ["len + 1", "start as usize", "usize::MAX", "len"],
};

const ENDS_OF_TEXT: Bounds = Bounds {
    low: ["0", "1", "size - 1"],
    high: ["size", "size - 1", "size"],
    last: "(size - 1)",
    rare: ["size + 1", "start as usize", "usize::MAX", "size / 2"],
};

#[derive(Clone, Copy)]
enum Element {
    Byte,
    Float,
    Text,
    String,
    Bytes,
    Struct,
    Enum,
    Tuple,
    Option,
    Watched,
}

impl Element {
    const ALL: [Element; 10] = [
        Element::Byte,
        Element::Float,
        Element::Text,
        Element::String,
        Element::Bytes,
        Element::Struct,
        Element::Enum,
        Element::Tuple,
        Element::Option,
        Element::Watched,
    ];

    fn in_rust(self) -> &'static str {
        match self {
            Element::Byte => "u8",
            Element::Float => "f64",
            Element::Text => "&'static str",
            Element::String => "String",
            Element::Bytes => "Vec<u8>",
            Element::Struct => "Held<u8>",
            Element::Enum => "Way<Vec<u8>, u8>",
            Element::Tuple => "(u8, String)",
            Element::Option => "Option<Vec<u8>>",
            Element::Watched => "Watched",
        }
    }
}

#[derive(Clone, Copy)]
enum Order {
    Total,
    Partial,
    Missing,
}

#[derive(Clone, Copy)]
struct Repeated {
    written: &'static str,
    made: &'static str,
    order: Order,
}

impl Repeated {
    const ALL: [Repeated; 17] = [
        Repeated::new("u8", "n", Order::Total),
        Repeated::new("i8", "(n * 50) as i8", Order::Total),
        Repeated::new("i64", "2 - n as i64", Order::Total),
        Repeated::new("usize", "n as usize", Order::Total),
        Repeated::new("char", "(n * 40 + 40) as char", Order::Total),
        Repeated::new("String", "\"é\".repeat(n as usize)", Order::Total),
        Repeated::new(
            "&'static str",
            "match n { 0 => \"b\", 1 => \"\", 2 => \"é\", 3 => \"ab\", _ => \"B\" }",
            Order::Total,
        ),
        Repeated::new(
            "f64",
            "match n { 0 => -0.0, 1 => 0.0, 2 => f64::NAN, _ => n as f64 }",
            Order::Partial,
        ),
        Repeated::new("f32", "n as f32 / 2.0", Order::Partial),
        Repeated::new("bool", "n > 1", Order::Missing),
        Repeated::new("Vec<u8>", "vec![n / 2]", Order::Missing),
        Repeated::new("Box<u8>", "Box::new(n / 2)", Order::Missing),
        Repeated::new(
            "Held<u8>",
            "Held { value: n / 2, items: vec![n / 3] }",
            Order::Missing,
        ),
        Repeated::new(
            "Way<Vec<u8>, u8>",
            "if n < 2 { Way::V0 } else { Way::V1(vec![n / 2]) }",
            Order::Missing,
        ),
        Repeated::new("(u8, String)", "(n / 2, String::new())", Order::Missing),
        Repeated::new("Watched", "Watched { value: n / 2 }", Order::Missing),
        Repeated::new(
            "Option<Watched>",
            "Some(Watched { value: n / 2 })",
            Order::Missing,
        ),
    ];

    const fn new(written: &'static str, made: &'static str, order: Order) -> Self {
        Repeated {
            written,
            made,
            order,
        }
    }
}

#[derive(Clone, Copy)]
enum Content {
    Only(Feature),
    Mixed,
}

struct Share(Vec<Feature>);

impl Share {
    fn dealt(part: usize, parts: usize) -> Option<Share> {
        let features = Feature::ALL.into_iter().enumerate();
        let features = features.filter(|(index, _)| index.checked_rem(parts) == Some(part));
        let features: Vec<Feature> = features.map(|(_, feature)| feature).collect();
        (!features.is_empty()).then_some(Share(features))
    }
}

struct Alternatives {
    pattern: String,
    bindings: Vec<Binding>,
}

#[derive(Clone, Copy)]
struct Place(u64);

impl Place {
    fn part(self, index: usize) -> Self {
        let mixed = self.0.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        Place(mixed.wrapping_add(index as u64 + 1))
    }

    fn with_its_zero(self, ty: Type, number: &str) -> String {
        let digits = number.trim_start_matches('-');
        match (nearest(ty, number) == Some(0.0), self.0.count_ones() % 2) {
            (false, _) => number.to_string(),
            (true, 0) => digits.to_string(),
            (true, _) => format!("-{digits}"),
        }
    }
}

struct Binding {
    name: &'static str,
    ty: Type,
    bound: Bound,
}

struct Conditions {
    written: Vec<String>,
    references: Vec<Binding>,
    scope: Scope,
}

enum FieldPattern {
    Binding(String),
    Other(String),
}

#[derive(PartialEq)]
struct Argument {
    written: &'static str,
    value: &'static str,
    meets: &'static [&'static str],
}

impl Argument {
    fn meets(&self, bound: &[&str]) -> bool {
        bound.iter().all(|bound| self.meets.contains(bound))
    }
}

#[derive(Clone, Copy)]
struct Implemented {
    of_trait: &'static str,
    bound: &'static [&'static str],
    inside: (&'static str, &'static str),
    weighed: &'static Argument,
    measured: &'static Argument,
}

#[derive(Clone, Copy, PartialEq)]
enum Cloned {
    Not,
    Derived,
    ByHand,
}

#[derive(Clone, Copy)]
struct Shared {
    cloned: Cloned,
    clone: &'static str,
    clone_of: &'static str,
    into: &'static str,
    into_of: &'static str,
}

struct Generator {
    share: Share,
    shared: Vec<Shared>,
    by_hand: Vec<(Type, &'static str)>,
    implemented: Vec<Implemented>,
    structs: Vec<Fields>,
    enums: Vec<Vec<Variant>>,
    state: u64,
    calls: usize,
    result: Type,
    loops: Vec<Enclosing>,
    can_move: bool,
    binding: Naming,
    representation: &'static str,
}

#[derive(Clone, Copy)]
enum Naming {
    ByMode,
    ByKeyword,
}

fn nearest(ty: Type, number: &str) -> Option<f64> {
    let digits = number.replace('_', "");
    match ty {
        Type::F32 => digits.parse::<f32>().ok().map(f64::from),
        _ => digits.parse::<f64>().ok(),
    }
}

fn path(id: usize, index: usize) -> String {
    match (Library::of(id), index) {
        (None, _) => format!("E{id}::V{index}"),
        (Some(Library::Option(_)), 0) => "None".to_string(),
        (Some(Library::Option(_)), _) => "Some".to_string(),
        (Some(Library::Result(..)), 0) => "Ok".to_string(),
        (Some(Library::Result(..)), _) => "Err".to_string(),
        (Some(Library::Way(..)), _) => format!("Way::V{index}"),
    }
}

impl Generator {
    const WITHOUT_FIELDS: [Variant; 2] = [Variant::Tuple(vec![]), Variant::Named(vec![])];

    fn below(&mut self, limit: usize) -> usize {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.state ^ (self.state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % limit as u64) as usize
    }

    fn place(&mut self) -> Place {
        Place(self.below(usize::MAX) as u64)
    }

    fn one_of<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[self.below(choices.len())]
    }

    fn shuffled<T: Copy>(&mut self, items: &[T]) -> Vec<T> {
        let start = (Vec::new(), items.to_vec());
        let (shuffled, _) = items.iter().fold(start, |(mut shuffled, mut left), _| {
            shuffled.push(left.swap_remove(self.below(left.len())));
            (shuffled, left)
        });
        shuffled
    }

    fn structure(&mut self, id: usize) -> Fields {
        let inner = (0..id / 2).map(Type::Struct);
        let inner = inner.chain([UNITS, NUMBERED, DATA].map(Type::Enum));
        let library = (ENUMS..=RESULT_WITH_STRING).map(Type::Enum);
        let collections = (0..COLLECTIONS.len()).map(Type::Collection);
        let boxes = (0..BOXES.len()).filter(|of| id > 0 || BOXES[*of] != Type::Struct(0));
        let boxes = boxes.map(Type::Box);
        let types: Vec<Type> = Type::BASIC
            .into_iter()
            .chain(inner.clone())
            .chain(inner)
            .chain(library)
            .chain(collections)
            .chain(boxes)
            .chain(
                (0..TUPLES.len())
                    .filter(|of| id > 1 || *of != WITH_STRUCT)
                    .map(Type::Tuple),
            )
            .collect();
        let types = match id {
            OF_BOXES => vec![Type::U8, Type::Box(OF_BYTE), Type::Box(OF_TEXT)],
            _ => types,
        };
        let names = match id {
            UNNAMED => POSITIONS.to_vec(),
            _ => self.shuffled(&FIELDS),
        };
        let count = 2 + self.below(3);
        let fields = names.into_iter().take(count);
        fields.map(|name| (name, self.one_of(&types))).collect()
    }

    fn enumeration(&mut self, id: usize) -> Vec<Variant> {
        let constant = Type::BASIC.into_iter().filter(|ty| *ty != Type::String);
        let types: Vec<Type> = match id {
            UNITS => {
                let [tuple, named] = Self::WITHOUT_FIELDS;
                return vec![Variant::Unit, tuple, named, Variant::Unit];
            }
            NUMBERED => {
                let (representation, least, most) = self.one_of(&REPRESENTATIONS);
                self.representation = representation;
                let numbers = self.shuffled(&NUMBERS).into_iter();
                let numbers = numbers
                    .filter(|number| (least..most).contains(number))
                    .take(4);
                let numbered = numbers.map(Variant::Numbered);
                return numbered
                    .flat_map(|number| [number, Variant::Unit])
                    .collect();
            }
            DATA => {
                let inner = [UNITS, NUMBERED, OPTION_OF_OPTION, RESULT_WITH_STRING].map(Type::Enum);
                let collections = [BYTES, BYTES + 1].map(Type::Collection);
                let tuples = [PAIR, WITH_STRING].map(Type::Tuple);
                let collections = collections.into_iter().chain(tuples);
                let types = Type::BASIC.into_iter().chain(inner);
                types.chain(collections).collect()
            }
            WITH_STRUCTS => {
                let inner = [Type::Enum(UNITS), Type::Enum(DATA), Type::Chain];
                let structs = (0..2).map(Type::Struct);
                let library = (ENUMS..ENUMS + LIBRARY.len()).map(Type::Enum);
                let tuples = (0..TUPLES.len()).map(Type::Tuple);
                let boxes = (0..BOXES.len()).map(Type::Box);
                let types = structs.chain(inner).chain(tuples).chain(Type::BASIC);
                types.chain(library).chain(boxes).collect()
            }
            _ => {
                let inner = [Type::Enum(UNITS), Type::Chain, Type::Chain];
                let library = (ENUMS..ENUMS + COPY_OF_LIBRARY).map(Type::Enum);
                let library = library.chain([Type::Tuple(PAIR), Type::Tuple(PAIR + 2)]);
                constant.chain(inner).chain(library).collect()
            }
        };
        let filled = (0..4).map(|index| {
            let types = (0..=index % 3).map(|_| self.one_of(&types));
            let itself = (id == WITH_STRUCTS && index % 2 == 0).then_some(Type::Box(OF_ITSELF));
            let types: Vec<Type> = itself.into_iter().chain(types).collect();
            match index % 2 {
                0 => Variant::Tuple(types),
                _ => {
                    let names = self.shuffled(&FIELDS).into_iter();
                    let names = names.filter(|name| *name != NAME_OF_GO_METHOD);
                    Variant::Named(names.zip(types).collect())
                }
            }
        });
        let filled: Vec<Variant> = filled.collect();
        let [tuple, named] = Self::WITHOUT_FIELDS;
        let without_fields = match id {
            CHAIN => named,
            _ => tuple,
        };
        let filled = filled.into_iter().chain([without_fields]);
        [Variant::Unit].into_iter().chain(filled).collect()
    }

    fn is_copy(&self, ty: Type) -> bool {
        match ty {
            Type::String | Type::Collection(_) | Type::Box(_) => false,
            Type::Tuple(id) => TUPLES[id].iter().all(|ty| self.is_copy(*ty)),
            Type::Struct(id) => self.structs[id].iter().all(|(_, ty)| self.is_copy(*ty)),
            Type::Enum(id) => {
                let types = self.enums[id].iter().flat_map(Variant::types);
                types.into_iter().all(|ty| self.is_copy(ty))
            }
            _ => true,
        }
    }

    fn has_default(&self, ty: Type) -> bool {
        match ty {
            Type::Chain | Type::Unit => false,
            Type::Enum(id) => match Library::of(id) {
                None | Some(Library::Option(_)) => true,
                Some(Library::Result(..) | Library::Way(..)) => false,
            },
            _ => true,
        }
    }

    fn choose_impls(&mut self) {
        for ty in implementing() {
            for of_trait in ["Clone", "PartialEq", "Default"] {
                let must = match (ty, of_trait) {
                    (Type::Struct(0), _) | (Type::Enum(_), "Default") => true,
                    (Type::Enum(UNITS), "Clone") => true,
                    (Type::Struct(id), "Default") => {
                        let mut fields = self.structs[id].iter();
                        !fields.all(|(_, ty)| self.has_default(*ty))
                    }
                    _ => false,
                };
                if must || self.below(2) == 0 {
                    self.by_hand.push((ty, of_trait));
                }
            }
        }
    }

    fn derives(&self, ty: Type) -> String {
        let derived = ["Clone", "PartialEq", "Default"].into_iter();
        let derived = derived.filter(|of_trait| !self.by_hand.contains(&(ty, of_trait)));
        let copy = self.is_copy(ty).then_some("Copy");
        let derived: Vec<&str> = ["Debug"].into_iter().chain(copy).chain(derived).collect();
        format!("#[derive({})]\n", derived.join(", "))
    }

    fn impls_by_hand(&self, ty: Type) -> String {
        let impls = self.by_hand.iter().filter(|(of, _)| *of == ty);
        let impls = impls.map(|(_, of_trait)| match *of_trait {
            "Clone" => self.clone_by_hand(ty),
            "Default" => self.default_by_hand(ty),
            _ => self.equality_by_hand(ty),
        });
        impls.collect()
    }

    fn forms(&self, ty: Type) -> Vec<(String, Variant)> {
        match ty {
            Type::Enum(id) => {
                let variants = self.enums[id].iter().enumerate();
                let variants = variants.map(|(index, variant)| (path(id, index), variant.clone()));
                variants.collect()
            }
            _ => vec![(ty.in_rust(), Variant::Named(self.fields(ty)))],
        }
    }

    fn clone_by_hand(&self, ty: Type) -> String {
        let name = ty.in_rust();
        let arms = self.forms(ty).into_iter().map(|(path, variant)| {
            let count = variant.types().len();
            let names: Vec<String> = (0..count).map(|index| format!("v{index}")).collect();
            let copies: Vec<String> = names.iter().map(|name| format!("{name}.clone()")).collect();
            let (pattern, copy) = (variant.with(&names), variant.with(&copies));
            format!("            {path}{pattern} => {path}{copy},\n")
        });
        let arms: String = arms.collect();
        format!(
            "impl Clone for {name} {{\n    fn clone(&self) -> Self {{\n        \
             println!(\"  clone of {name}\");\n        match self {{\n{arms}        }}\n    }}\n}}\n"
        )
    }

    fn equality_by_hand(&self, ty: Type) -> String {
        let name = ty.in_rust();
        let forms = self.forms(ty);
        let is_only = forms.len() == 1;
        let arms = forms.into_iter().map(|(path, variant)| {
            let types = variant.types();
            let named = |letter: &str| {
                let names = (0..types.len()).map(|index| format!("{letter}{index}"));
                names.collect::<Vec<String>>()
            };
            let (left, right) = (named("a"), named("b"));
            let is_shown = |ty: &Type| Type::INTEGERS.contains(ty) || *ty == Type::String;
            let shown = types
                .iter()
                .position(is_shown)
                .map(|index| format!("println!(\"  {{}} beside {{}}\", a{index}, b{index}); "));
            let pairs = left.iter().zip(&right);
            let equal: Vec<String> = pairs.map(|(a, b)| format!("{a} == {b}")).collect();
            let equal = match equal.is_empty() {
                true => "true".to_string(),
                false => equal.join(" && "),
            };
            let other = match is_only {
                true => "",
                false => ", _ => false",
            };
            format!(
                "            {path}{} => match other {{ {path}{} => {{ {}{equal} }}{other} }},\n",
                variant.with(&left),
                variant.with(&right),
                shown.unwrap_or_default()
            )
        });
        let arms: String = arms.collect();
        format!(
            "impl PartialEq for {name} {{\n    fn eq(&self, other: &{name}) -> bool {{\n        \
             println!(\"  equality of {name}\");\n        match self {{\n{arms}        }}\n    }}\n}}\n"
        )
    }

    fn default_by_hand(&self, ty: Type) -> String {
        let name = ty.in_rust();
        let (path, variant) = self.forms(ty).swap_remove(0);
        let values = variant
            .types()
            .into_iter()
            .map(|ty| match self.has_default(ty) {
                true => "Default::default()".to_string(),
                false => "Ok(Default::default())".to_string(),
            });
        let values: Vec<String> = values.collect();
        let value = variant.with(&values);
        format!(
            "impl Default for {name} {{\n    fn default() -> Self {{\n        \
             println!(\"  default of {name}\");\n        {path}{value}\n    }}\n}}\n"
        )
    }

    fn fields(&self, ty: Type) -> Fields {
        match ty {
            Type::Struct(id) => self.structs[id].clone(),
            Type::Tuple(id) => POSITIONS.into_iter().zip(TUPLES[id].to_vec()).collect(),
            _ => vec![],
        }
    }

    fn payload(&mut self, ty: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        if ty != Type::Unit {
            return self.expr(ty, literals, scope, depth);
        }
        let variables = variables(scope, ty);
        match self.below(4) {
            0 if !variables.is_empty() => self.one_of(&variables).to_string(),
            1 if depth > 0 => format!("{{ {} }}", self.expr(ty, literals, scope, depth.min(2))),
            _ => "()".to_string(),
        }
    }

    fn tuple(&mut self, id: usize, literals: Literals, scope: &Scope, depth: u32) -> String {
        let form = self.below(6);
        if form == 0 {
            let whole = self.expr(Type::Tuple(id), Literals::TypedByContext, scope, depth);
            return format!("rebuilt_t{id}({whole})");
        }
        let parts = TUPLES[id].iter();
        let parts = parts.map(|ty| self.payload(*ty, literals, scope, depth));
        let parts: Vec<String> = parts.collect();
        match &parts[..] {
            [only] => format!("({only},)"),
            [first, second] if form == 1 => format!("paired({first}, {second})"),
            _ => format!("({})", parts.join(", ")),
        }
    }

    fn copied(&self, ty: Type, place: &str) -> String {
        match self.is_copy(ty) {
            true => place.to_string(),
            false => format!("{place}.clone()"),
        }
    }

    fn copied_from_reference(&self, ty: Type, name: &str) -> String {
        match self.is_copy(ty) {
            true => format!("*{name}"),
            false => format!("{name}.clone()"),
        }
    }

    fn typed_variant(&mut self, id: usize, scope: &Scope, depth: u32) -> String {
        let value = self.variant(id, Literals::TypedByContext, scope, depth);
        let ty = Type::Enum(id).in_rust();
        match Library::of(id) {
            None => value,
            Some(_) => format!("{{ let value: {ty} = {value}; value }}"),
        }
    }

    fn variant(&mut self, id: usize, literals: Literals, scope: &Scope, depth: u32) -> String {
        let literals = match Library::of(id) {
            None => Literals::TypedByContext,
            Some(_) => literals,
        };
        let index = self.below(self.enums[id].len());
        let variant = self.enums[id][index].clone();
        let types = variant.types();
        let values = types
            .into_iter()
            .map(|ty| self.payload(ty, literals, scope, depth));
        let values: Vec<String> = values.collect();
        format!("{}{}", path(id, index), variant.with(&values))
    }

    fn early_return(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<String> {
        let Type::Enum(result) = self.result else {
            return None;
        };
        let result = Library::of(result)?;
        let sources =
            (ENUMS..ENUMS + LIBRARY.len()).filter(|id| match (Library::of(*id), result) {
                (Some(Library::Option(some)), Library::Option(_)) => some == ty,
                (Some(Library::Result(ok, err)), Library::Result(_, other)) => {
                    let is_converted =
                        other == Type::Enum(DATA) && CONVERTED.iter().any(|(from, _)| *from == err);
                    ok == ty && (err == other || is_converted)
                }
                _ => false,
            });
        let sources: Vec<usize> = sources.collect();
        if sources.is_empty() {
            return None;
        }
        let source = Type::Enum(self.one_of(&sources));
        let operand = self.expr(source, Literals::WithSuffix, scope, depth);
        Some(match NAMES.contains(&operand.as_str()) {
            true => format!("{operand}?"),
            false => format!("({operand})?"),
        })
    }

    fn chain(&mut self, depth: u32) -> String {
        let index = match depth {
            0 => 0,
            _ => self.below(self.enums[CHAIN].len()),
        };
        let variant = self.enums[CHAIN][index].clone();
        let types = variant.types().into_iter();
        let values = types.map(|ty| match ty {
            Type::Chain => self.chain(depth - 1),
            Type::Enum(id) => self.variant(id, Literals::TypedByContext, &vec![], 0),
            _ => self.leaf(ty, Literals::TypedByContext, &vec![]),
        });
        let values: Vec<String> = values.collect();
        format!("&E{CHAIN}::V{index}{}", variant.with(&values))
    }

    fn matching(&mut self, ty: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        let matched = match self.below(3) {
            0 => self.one_of(&Type::all()),
            1 if self.below(2) == 0 => Type::Tuple(self.below(TUPLES.len())),
            _ => {
                let id = self.below(self.enums.len());
                self.one_of(&[Type::Enum(id), Type::Enum(id), Type::Chain])
            }
        };
        let (subject, bound) = self.subject(matched, scope, depth);
        let place = self.place();
        let first = (0..self.below(4)).map(|_| {
            let names = self.shuffled(&NAMES);
            self.patterns((matched, place), bound, names, 3)
        });
        let first: Vec<Alternatives> = first.collect();
        let first = first.into_iter().map(|alternatives| {
            let Alternatives { pattern, bindings } = alternatives;
            let guard = match self.below(4) == 0 {
                true => format!(" if {}", self.guard(&bindings, scope)),
                false => String::new(),
            };
            (format!("{pattern}{guard}"), bindings)
        });
        let first: Vec<(String, Vec<Binding>)> = first.collect();
        let last = match matched {
            Type::Bool if self.below(2) == 0 => {
                let values = self.shuffled(&["true", "false"]).into_iter();
                values.map(|value| (value.to_string(), vec![])).collect()
            }
            Type::Enum(id) if self.below(3) > 0 => self.every_variant(id, bound),
            Type::Chain if self.below(3) > 0 => self.every_variant(CHAIN, Bound::Reference),
            _ => vec![self.irrefutable(matched, bound)],
        };
        let never = (0..self.below(8) / 7).map(|_| {
            let names = self.shuffled(&NAMES);
            self.patterns((matched, place), bound, names, 1)
        });
        let never: Vec<Alternatives> = never.collect();
        let never = never.into_iter().map(|alternatives| {
            let Alternatives { pattern, bindings } = alternatives;
            (pattern, bindings)
        });
        let arms: Vec<_> = first.into_iter().chain(last).chain(never).collect();
        let count = arms.len();
        let arms = arms.into_iter().enumerate();
        let arms = arms.map(|(index, (pattern, bindings))| {
            let mut references = bindings.iter().filter(|binding| {
                let is_static = matches!(ty, Type::Str | Type::Chain) && binding.ty == ty;
                is_static && binding.bound == Bound::Reference
            });
            let is_last = index + 1 == count;
            let literals = match index {
                0 => literals,
                _ => literals.after_first(),
            };
            if (index > 0 || matches!(literals, Literals::TypedByContext))
                && let Some(Binding { name, .. }) = references.next()
                && !is_last
                && self.below(2) == 0
            {
                return format!("{pattern} => {name}, ");
            }
            let lets = self.copies(&bindings);
            let depth = depth.saturating_sub(1 + self.below(3) as u32);
            let scope = with(scope, &bindings);
            match lets.is_empty() && self.below(2) == 0 {
                true => format!("{pattern} => {}, ", self.expr(ty, literals, &scope, depth)),
                false => {
                    let ending = match index {
                        0 => Ending::WithValue,
                        _ => Ending::MayLeave,
                    };
                    let body = self.body(ty, literals, &scope, depth, ending);
                    format!("{pattern} => {{ {lets}{body} }} ")
                }
            }
        });
        format!("match {subject} {{ {}}}", arms.collect::<String>())
    }

    fn subject(&mut self, ty: Type, scope: &Scope, depth: u32) -> (String, Bound) {
        let (borrow, bound) = match ty {
            Type::String
            | Type::Struct(_)
            | Type::Enum(_)
            | Type::Collection(_)
            | Type::Tuple(_)
            | Type::Box(_)
                if self.below(2) == 0 =>
            {
                ("&", Bound::Reference)
            }
            _ => ("", Bound::Value),
        };
        let places = variables(scope, ty);
        if bound == Bound::Reference && !places.is_empty() && self.below(2) == 0 {
            return (format!("&{}", self.one_of(&places)), bound);
        }
        let subject = self.expr(ty, Literals::WithSuffix, scope, depth);
        let subject = match NAMES.contains(&subject.as_str()) {
            true => format!("{borrow}{subject}"),
            false => format!("{borrow}({subject})"),
        };
        (subject, bound)
    }

    fn matched(&mut self, scope: &Scope, taken: &[Binding], depth: u32) -> (String, Alternatives) {
        let id = self.below(self.enums.len());
        let any = self.one_of(&Type::all());
        let ty = self.one_of(&[Type::Enum(id), Type::Enum(id), Type::Enum(id), any]);
        let place = self.place();
        let is_taken = |name: &str| taken.iter().any(|binding| binding.name == name);
        let names = self.shuffled(&NAMES).into_iter();
        let names: Vec<&str> = names.filter(|name| !is_taken(name)).collect();
        let enums = taken.iter();
        let enums = enums.filter(|binding| matches!(binding.ty, Type::Enum(_)));
        let enums: Vec<&Binding> = enums.collect();
        if !enums.is_empty() && self.below(2) == 0 {
            let Binding { name, ty, bound } = self.one_of(&enums);
            return (
                name.to_string(),
                self.patterns((*ty, place), *bound, names, 2),
            );
        }
        let scope = scope.iter().filter(|(name, _, _)| !is_taken(name));
        let (subject, bound) = self.subject(ty, &scope.copied().collect(), depth);
        (subject, self.patterns((ty, place), bound, names, 2))
    }

    fn matches(&mut self, scope: &Scope, depth: u32) -> String {
        let (subject, alternatives) = self.matched(scope, &[], depth);
        let Alternatives { pattern, bindings } = alternatives;
        let guard = match !bindings.is_empty() || self.below(3) == 0 {
            true => format!(" if {}", self.guard(&bindings, scope)),
            false => String::new(),
        };
        let pattern = match pattern.starts_with("..") {
            true => format!("({pattern})"),
            false => pattern,
        };
        let end = self.one_of(&["", ","]);
        format!("matches!({subject}, {pattern}{guard}{end})")
    }

    fn conditions(&mut self, scope: &Scope, depth: u32) -> (String, String, Scope) {
        if self.below(2) == 0 {
            let condition = self.expr(Type::Bool, Literals::TypedByContext, scope, depth);
            return (condition, String::new(), scope.clone());
        }
        let start = Conditions {
            written: vec![],
            references: vec![],
            scope: scope.clone(),
        };
        let depth = depth.min(2);
        let conditions = (0..1 + self.below(3)).fold(start, |mut conditions, _| {
            let scope = match conditions.references.is_empty() {
                true => conditions.scope.clone(),
                false => read_only(&conditions.scope),
            };
            if self.below(3) == 0 {
                let copies = self.copies(&conditions.references);
                let condition = self.expr(Type::Bool, Literals::TypedByContext, &scope, depth);
                conditions.written.push(match copies.is_empty() {
                    true => format!("({condition})"),
                    false => format!("{{ {copies}{condition} }}"),
                });
                return conditions;
            }
            let (subject, found) = self.matched(&scope, &conditions.references, depth);
            conditions
                .written
                .push(format!("let {} = {subject}", found.pattern));
            conditions.scope = with(&conditions.scope, &found.bindings);
            let references = found.bindings.into_iter();
            let references = references.filter(|binding| binding.bound == Bound::Reference);
            conditions.references.extend(references);
            conditions
        });
        let copies = self.copies(&conditions.references);
        (conditions.written.join(" && "), copies, conditions.scope)
    }

    fn irrefutable(&mut self, ty: Type, bound: Bound) -> (String, Vec<Binding>) {
        let name = self.one_of(&NAMES);
        if let Type::Struct(_) | Type::Tuple(_) = ty
            && self.below(2) == 0
        {
            return self.taken_apart(ty, bound);
        }
        match self.below(2) {
            0 => ("_".to_string(), vec![]),
            _ => (name.to_string(), vec![Binding { name, ty, bound }]),
        }
    }

    fn taken_apart(&mut self, ty: Type, bound: Bound) -> (String, Vec<Binding>) {
        let names = self.shuffled(&NAMES).into_iter();
        let fields = self.fields(ty).into_iter().zip(names);
        let parts = fields.map(|((_, ty), name)| {
            let (keyword, bound) = match bound {
                Bound::Reference | Bound::Exclusive | Bound::Kept => ("", bound),
                Bound::Value | Bound::Changing => self.one_of(&[
                    ("", Bound::Value),
                    ("mut ", Bound::Changing),
                    ("ref ", Bound::Reference),
                ]),
            };
            match self.below(3) {
                0 => ("_".to_string(), None),
                _ => {
                    let binding = Binding { name, ty, bound };
                    (format!("{keyword}{name}"), Some(binding))
                }
            }
        });
        let (patterns, bindings): (Vec<String>, Vec<Option<Binding>>) = parts.unzip();
        let pattern = self.parts(ty, &patterns);
        (pattern, bindings.into_iter().flatten().collect())
    }

    fn every_variant(&mut self, id: usize, bound: Bound) -> Vec<(String, Vec<Binding>)> {
        let indices: Vec<usize> = (0..self.enums[id].len()).collect();
        let indices = self.shuffled(&indices).into_iter();
        let arms = indices.map(|index| {
            let variant = self.enums[id][index].clone();
            let types = variant.types();
            let names = self.shuffled(&NAMES).into_iter();
            let bindings = types.iter().zip(names);
            let bindings = bindings.map(|(ty, name)| match self.below(3) {
                0 => (FieldPattern::Other("_".to_string()), None),
                _ => {
                    let ty = *ty;
                    let binding = Binding { name, ty, bound };
                    (FieldPattern::Binding(name.to_string()), Some(binding))
                }
            });
            let (patterns, bindings): (Vec<FieldPattern>, Vec<Option<Binding>>) = bindings.unzip();
            let pattern = self.pattern_of_variant(id, index, &patterns);
            (pattern, bindings.into_iter().flatten().collect())
        });
        arms.collect()
    }

    fn patterns(
        &mut self,
        (ty, place): (Type, Place),
        bound: Bound,
        names: Vec<&'static str>,
        depth: u32,
    ) -> Alternatives {
        let (pattern, bindings, _) = self.pattern((ty, place), bound, names, depth);
        let start = self.one_of(&["", "", "", "| "]);
        let pattern = format!("{start}{pattern}");
        let pattern = match self.below(3) > 0 || !bindings.is_empty() {
            true => pattern,
            false => {
                let (other, _, _) = self.pattern((ty, place), bound, vec![], depth);
                format!("{pattern} | {other}")
            }
        };
        Alternatives { pattern, bindings }
    }

    fn copies(&mut self, bindings: &[Binding]) -> String {
        let references = bindings
            .iter()
            .filter(|binding| !matches!(binding.bound, Bound::Value | Bound::Changing));
        let lets = references.map(|Binding { name, ty, bound }| {
            let value = match (ty, self.below(3)) {
                _ if *bound != Bound::Reference => self.copied_from_reference(*ty, name),
                (Type::Bool, 0) => format!("!!{name}"),
                (Type::U8 | Type::I8 | Type::I32 | Type::I64 | Type::Usize, 0) => {
                    format!("{name} - 0")
                }
                (Type::I64, 1) => format!("0 + {name}"),
                (Type::F32 | Type::F64, 0) => format!("{name} - 0.0"),
                (Type::F32 | Type::F64, 1) => format!("-0.0 + {name}"),
                _ => self.copied_from_reference(*ty, name),
            };
            format!("let {name} = {value}; ")
        });
        lets.collect()
    }

    fn guard(&mut self, bindings: &[Binding], scope: &Scope) -> String {
        let of_bindings = bindings.iter().map(|binding| {
            let access = Access::ReadOnly;
            (binding.name, binding.ty, access)
        });
        let scope = while_borrowed(scope).into_iter().chain(of_bindings);
        let scope = scope.map(|(name, ty, _)| (name, ty, Access::ReadOnly));
        let copies = self.copies(bindings);
        let depth = 1 + self.below(2) as u32;
        let typed = Literals::TypedByContext;
        let condition = self.expr(Type::Bool, typed, &scope.collect(), depth);
        match copies.is_empty() {
            true => condition,
            false => format!("{{ {copies}{condition} }}"),
        }
    }

    fn range_of_ordered(&mut self, (ty, place): (Type, Place), ordered: &[&str]) -> String {
        let start = self.below(ordered.len() - 1);
        let end = start + 1 + self.below(ordered.len() - 1 - start);
        let (start, end) = (ordered[start], ordered[end]);
        let [least, most] = [start, end].map(|number| nearest(ty, number));
        let is_one_value = least.is_some() && least == most;
        let suffix = match ty {
            Type::Char | Type::U8 => String::new(),
            _ => self.one_of(&["", &ty.in_rust()]).to_string(),
        };
        let zero = place.with_its_zero(ty, start);
        match self.below(6) {
            0 => format!("{start}{suffix}.."),
            1 => format!("..={end}{suffix}"),
            2 => format!("..{end}"),
            3 if !is_one_value => format!("{start}..{end}{suffix}"),
            4 => format!("{zero}{suffix}..={zero}"),
            _ if is_one_value => format!("{zero}{suffix}..={end}"),
            _ => format!("{start}{suffix}..={end}"),
        }
    }

    fn range(&mut self, ty: Type) -> String {
        let (least, most) = match ty {
            Type::U8 => (0, u8::MAX as i128),
            Type::I8 => (i8::MIN as i128, i8::MAX as i128),
            Type::I32 => (i32::MIN as i128, i32::MAX as i128),
            Type::I64 => (i64::MIN as i128, i64::MAX as i128),
            _ => (0, u64::MAX as i128),
        };
        let ends = [least, least + 1, -2, 0, 1, 2, 5, most - 1, most];
        let start = self.one_of(&ends).max(least);
        let end = self.one_of(&ends).max(start);
        let suffix = self.one_of(&["", &ty.in_rust()]).to_string();
        match self.below(4) {
            0 => format!("{start}{suffix}.."),
            1 => format!("..={end}{suffix}"),
            2 if start < end => format!("{start}..{end}{suffix}"),
            _ => format!("{start}{suffix}..={end}"),
        }
    }

    fn parts(&mut self, ty: Type, patterns: &[String]) -> String {
        let id = match ty {
            Type::Struct(id) => id,
            _ => return self.parts_of_tuple(patterns),
        };
        let fields = self.structs[id].clone();
        let name = Type::Struct(id).in_rust();
        let name = name.split('<').next().unwrap_or_default();
        let given = self.below(fields.len() + 1);
        let kept = patterns.iter().rposition(|pattern| pattern != "_");
        let given = given.max(kept.map_or(0, |last| last + 1));
        let rest = match given < fields.len() {
            true => "..",
            false => "",
        };
        let written = fields.iter().zip(&patterns[..given]);
        if id == UNNAMED && self.below(2) == 0 {
            let written = written.map(|(_, pattern)| format!("{pattern}, "));
            return format!("{name}({}{rest})", written.collect::<String>());
        }
        let written =
            written.map(
                |((field, _), pattern)| match pattern == field && id != UNNAMED {
                    true => format!("{field}, "),
                    false => format!("{field}: {pattern}, "),
                },
            );
        format!("{name} {{ {}{rest} }}", written.collect::<String>())
    }

    fn parts_of_tuple(&mut self, patterns: &[String]) -> String {
        let start = self.below(patterns.len() + 1);
        let others = patterns[start..].iter();
        let others = others.take_while(|pattern| *pattern == "_").count();
        let (before, after) = patterns.split_at(start);
        let rest = ["..".to_string()];
        let written = match (self.below(2), patterns) {
            (0, _) => [before, &rest, &after[others..]].concat(),
            (_, [only]) => return format!("({only},)"),
            _ => patterns.to_vec(),
        };
        format!("({})", written.join(", "))
    }

    fn pattern(
        &mut self,
        (ty, place): (Type, Place),
        bound: Bound,
        names: Vec<&'static str>,
        depth: u32,
    ) -> (String, Vec<Binding>, Vec<&'static str>) {
        let any = |names| ("_".to_string(), vec![], names);
        let of_enum = match ty {
            Type::Enum(id) => Some((id, bound)),
            Type::Chain => Some((CHAIN, Bound::Reference)),
            _ => None,
        };
        match (self.below(12), ty, names.as_slice()) {
            (0, _, _) => any(names),
            (1, _, [name, rest @ ..]) => {
                let (name, rest) = (*name, rest.to_vec());
                let written = self.named(name, bound);
                (written, vec![Binding { name, ty, bound }], rest)
            }
            (2, _, [name, rest @ ..])
                if let Some((id, bound)) = of_enum
                    && let bound = kept(bound)
                    && let Some((pattern, ty)) =
                        self.same_binding(id, &self.named(name, bound)) =>
            {
                let (name, rest) = (*name, rest.to_vec());
                (pattern, vec![Binding { name, ty, bound }], rest)
            }
            (3, _, [name, rest @ ..]) if bound == Bound::Value => {
                let (name, rest) = (*name, rest.to_vec());
                let (keyword, bound) =
                    self.one_of(&[("mut", Bound::Changing), ("ref", Bound::Reference)]);
                let binding = Binding { name, ty, bound };
                (format!("{keyword} {name}"), vec![binding], rest)
            }
            (4, _, [name, rest @ ..]) => {
                let inside = match bound {
                    Bound::Reference => rest.to_vec(),
                    Bound::Value | Bound::Changing if self.is_copy(ty) => rest.to_vec(),
                    _ => vec![],
                };
                let left = rest[..rest.len() - inside.len()].to_vec();
                let first = Binding { name, ty, bound };
                let start = format!("{} @ ", self.named(name, bound));
                let (inside, more, names) = self.pattern((ty, place), bound, inside, depth);
                let names = names.into_iter().chain(left).collect();
                let bindings = [first].into_iter().chain(more).collect();
                (format!("{start}({inside})"), bindings, names)
            }
            (5, Type::U8, _) => (
                self.range_of_ordered((ty, place), &BYTE_LITERALS),
                vec![],
                names,
            ),
            (5 | 6, Type::U8 | Type::I8 | Type::I32 | Type::I64 | Type::Usize, _) => {
                (self.range(ty), vec![], names)
            }
            (5..=7, Type::F32 | Type::F64 | Type::Char, _) => {
                let ordered: &[&str] = match ty {
                    Type::F32 => &SINGLES,
                    Type::F64 => &DOUBLES,
                    _ => &CHARACTERS,
                };
                (self.range_of_ordered((ty, place), ordered), vec![], names)
            }
            (_, Type::Unit, _) => ("()".to_string(), vec![], names),
            (_, Type::Struct(_) | Type::Tuple(_), _) if depth > 0 => {
                let types = self.fields(ty).into_iter();
                let start = (vec![], vec![], names);
                let (patterns, bindings, names) =
                    types.fold(start, |(mut patterns, mut bindings, names), (_, ty)| {
                        let part = (ty, place.part(patterns.len()));
                        let (pattern, more, names) = self.pattern(part, bound, names, depth - 1);
                        patterns.push(pattern);
                        bindings.extend(more);
                        (patterns, bindings, names)
                    });
                (self.parts(ty, &patterns), bindings, names)
            }
            (_, Type::Str, _) => (self.one_of(&TEXTS).to_string(), vec![], names),
            (_, Type::F32 | Type::F64, _) => {
                let number = match ty {
                    Type::F32 => self.one_of(&SINGLES),
                    _ => self.one_of(&DOUBLES),
                };
                let number = place.with_its_zero(ty, number);
                let suffix = self.one_of(&["", &ty.in_rust()]).to_string();
                (format!("{number}{suffix}"), vec![], names)
            }
            (_, Type::Bool | Type::Char, _)
            | (_, Type::U8 | Type::I8 | Type::I32 | Type::I64 | Type::Usize, _) => {
                let literals = self.one_of(&[Literals::WithSuffix, Literals::TypedByContext]);
                let literals = match ty {
                    Type::Bool | Type::Char => Literals::TypedByContext,
                    _ => literals,
                };
                (self.leaf(ty, literals, &vec![]), vec![], names)
            }
            _ => match (of_enum, depth.checked_sub(1)) {
                (Some((id, bound)), Some(depth)) => {
                    let index = self.below(self.enums[id].len());
                    let variant = self.enums[id][index].clone();
                    let types = variant.types().into_iter();
                    let start = (vec![], vec![], names);
                    let (patterns, bindings, names) =
                        types.fold(start, |(mut patterns, mut bindings, names), ty| {
                            let part = (ty, place.part(index).part(patterns.len()));
                            let (pattern, more, names) = self.pattern(part, bound, names, depth);
                            patterns.push(match more.is_empty() {
                                true => FieldPattern::Other(pattern),
                                false => FieldPattern::Binding(pattern),
                            });
                            bindings.extend(more);
                            (patterns, bindings, names)
                        });
                    let pattern = self.pattern_of_variant(id, index, &patterns);
                    (pattern, bindings, names)
                }
                _ => any(names),
            },
        }
    }

    fn named(&self, name: &str, bound: Bound) -> String {
        match (self.binding, bound) {
            (Naming::ByKeyword, Bound::Exclusive) => format!("ref mut {name}"),
            (Naming::ByKeyword, Bound::Kept) => format!("ref {name}"),
            _ => name.to_string(),
        }
    }

    fn pattern_of_variant(&mut self, id: usize, index: usize, fields: &[FieldPattern]) -> String {
        let texts = fields.iter().map(|field| match field {
            FieldPattern::Binding(text) | FieldPattern::Other(text) => text.clone(),
        });
        let texts: Vec<String> = texts.collect();
        let start = self.below(fields.len() + 1);
        let others = fields[start..].iter();
        let others = others.take_while(|field| matches!(field, FieldPattern::Other(_)));
        let end = start + self.below(others.count() + 1);
        let fields = match (&self.enums[id][index].clone(), self.below(3)) {
            (Variant::Unit, 0) if id < ENUMS => " {}".to_string(),
            (Variant::Tuple(types), 0) if types.is_empty() => " {}".to_string(),
            (Variant::Tuple(_), 1) => {
                let rest = "..".to_string();
                let texts = texts[..start].iter().chain([&rest]).chain(&texts[end..]);
                format!("({})", texts.cloned().collect::<Vec<_>>().join(", "))
            }
            (Variant::Named(fields), 1) => {
                let written = fields.iter().zip(&texts).enumerate();
                let written = written.filter(|(place, _)| !(start..end).contains(place));
                let written = written.map(|(_, ((name, _), text))| format!("{name}: {text}, "));
                format!(" {{ {}.. }}", written.collect::<String>())
            }
            (variant, _) => variant.with(&texts),
        };
        format!("{}{fields}", path(id, index))
    }

    fn same_binding(&mut self, id: usize, name: &str) -> Option<(String, Type)> {
        let variants = self.enums[id].clone();
        let places = variants.iter().enumerate().flat_map(|(index, variant)| {
            let types = variant.types().into_iter().enumerate();
            types.map(move |(position, ty)| (index, position, ty))
        });
        let places: Vec<(usize, usize, Type)> = places.collect();
        if places.is_empty() {
            return None;
        }
        let (_, _, ty) = self.one_of(&places);
        let places = places.iter().filter(|(_, _, other)| *other == ty);
        let places: Vec<&(usize, usize, Type)> = places.collect();
        let places = places.into_iter();
        let patterns = places.map(|(index, position, _)| {
            let variant = &variants[*index];
            let fields = (0..variant.types().len()).map(|other| match other == *position {
                true => FieldPattern::Binding(name.to_string()),
                false => FieldPattern::Other("_".to_string()),
            });
            let fields: Vec<FieldPattern> = fields.collect();
            self.pattern_of_variant(id, *index, &fields)
        });
        let patterns: Vec<String> = patterns.collect();
        Some((self.shuffled_text(&patterns).join(" | "), ty))
    }

    fn shuffled_text(&mut self, texts: &[String]) -> Vec<String> {
        let indices: Vec<usize> = (0..texts.len()).collect();
        let indices = self.shuffled(&indices).into_iter();
        indices.map(|index| texts[index].clone()).collect()
    }

    fn literal(&mut self, id: usize, scope: &Scope, depth: u32) -> String {
        let fields = self.structs[id].clone();
        let name = Type::Struct(id).in_rust().replacen('<', "::<", 1);
        let typed = Literals::TypedByContext;
        if id == UNNAMED && self.below(2) == 0 {
            let values = fields
                .iter()
                .map(|(_, ty)| self.expr(*ty, typed, scope, depth));
            return format!("{name}({})", values.collect::<Vec<_>>().join(", "));
        }
        let shuffled = self.shuffled(&fields);
        let (given, base) = match self.below(3) {
            0 => {
                let (given, kept) = shuffled.split_at(self.below(fields.len() + 1));
                let variables = variables(scope, Type::Struct(id));
                let base =
                    match variables.is_empty() || !kept.iter().all(|(_, ty)| self.is_copy(*ty)) {
                        true => self.expr(Type::Struct(id), typed, scope, depth),
                        false => self.one_of(&variables).to_string(),
                    };
                (given, format!("..{base}"))
            }
            1 if self.has_default(Type::Struct(id)) => {
                let given = &shuffled[..self.below(fields.len() + 1)];
                (given, "..Default::default()".to_string())
            }
            _ => (&shuffled[..], String::new()),
        };
        let given = given.iter().map(|(name, ty)| {
            if self.is_copy(*ty) && variables(scope, *ty).contains(name) {
                return format!("{name}, ");
            }
            let value = self.expr(*ty, typed, scope, depth);
            format!("{name}: {value}, ")
        });
        let given: String = given.collect();
        format!("{name} {{ {given}{base} }}")
    }

    fn field(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<String> {
        let structs = (0..self.structs.len()).map(Type::Struct);
        let wholes = structs.chain((0..TUPLES.len()).map(Type::Tuple));
        let places = wholes.flat_map(|of| {
            let fields = self.fields(of).into_iter();
            fields.map(move |(name, ty)| (of, name, ty))
        });
        let places: Vec<(Type, &str)> = places
            .filter(|(_, _, other)| *other == ty)
            .map(|(of, name, _)| (of, name))
            .collect();
        if places.is_empty() {
            return None;
        }
        let (of, name) = self.one_of(&places);
        let variables = variables(scope, of);
        if !variables.is_empty() && self.below(2) == 0 {
            let place = format!("{}.{name}", self.one_of(&variables));
            return Some(self.copied(ty, &place));
        }
        let literals = match of {
            Type::Struct(_) => Literals::TypedByContext,
            _ => Literals::WithSuffix,
        };
        let from = self.expr(of, literals, scope, depth);
        Some(match self.below(3) {
            0 if self.is_copy(ty) => format!("(&{from}).{name}"),
            1 => {
                let (of, name) = (of.in_names(), name.trim_start_matches("r#"));
                format!("read_{of}_{name}(&{from})")
            }
            _ => format!("({from}).{name}"),
        })
    }

    fn at_times_traced(&mut self, ty: Type, value: String) -> String {
        match self.below(3) {
            0 => {
                self.calls += 1;
                format!("trace_{}({}, {value})", ty.in_rust(), self.calls)
            }
            _ => value,
        }
    }

    fn comparison_of_tuples(&mut self, scope: &Scope, depth: u32) -> String {
        let id = self.below(TUPLES.len());
        let id = self.one_of(&[id, PAIR, WITH_STRING, WITH_FLOAT]);
        let operators: &[&str] = match id {
            PAIR | WITH_STRING | WITH_FLOAT => &["==", "<", "<=", ">", ">="],
            _ => &["==", "!="],
        };
        let operator = self.one_of(operators);
        let depth = self.below(2).min(depth as usize) as u32;
        let typed = Literals::TypedByContext;
        let [left, right] = match (id, self.below(2)) {
            (PAIR, 0) => {
                let [same, first, second] =
                    [(); 3].map(|()| self.leaf(Type::U8, Literals::WithSuffix, scope));
                [first, second].map(|second| format!("({same}, {second})"))
            }
            _ => [Literals::WithSuffix, typed]
                .map(|literals| self.expr(Type::Tuple(id), literals, scope, depth)),
        };
        let borrow = self.one_of(&["", "&"]);
        self.calls += 1;
        let call = self.calls;
        format!("trace_bool({call}, {borrow}({left}) {operator} {borrow}({right}))")
    }

    fn comparison_of_definitions(&mut self, scope: &Scope, depth: u32) -> String {
        let scope = &while_borrowed(scope);
        let ty = match self.below(8) {
            7 => Type::Box(self.below(BOXES.len())),
            0 => Type::Struct(self.below(self.structs.len())),
            5 | 6 => Type::Tuple(self.below(TUPLES.len())),
            1 | 2 => Type::Collection(self.below(COLLECTIONS.len())),
            _ => Type::Enum(self.below(self.enums.len())),
        };
        let right = match ty {
            Type::Collection(_) | Type::Box(_) => Literals::WithSuffix,
            _ => Literals::TypedByContext,
        };
        let [left, right] =
            [Literals::WithSuffix, right].map(|literals| self.expr(ty, literals, scope, depth));
        let operator = self.one_of(&["==", "!="]);
        match self.below(3) {
            0 => format!("(&{left} {operator} &{right})"),
            1 => match self.below(2) {
                0 => format!("same_{}(&{left}, &{right})", ty.in_names()),
                _ => format!("same::<{}>(&{left}, &{right})", ty.in_rust()),
            },
            _ => format!("({left} {operator} {right})"),
        }
    }

    fn functions_within(&mut self, room: usize) -> Vec<String> {
        let written = |functions: &[String]| functions.iter().map(String::len).sum::<usize>();
        let features = self.share.0.clone();
        let portion = room / 2 / features.len();
        let of_features = features.into_iter().fold(Vec::new(), |functions, feature| {
            let count = functions.len() + FUNCTIONS_OF_FEATURE;
            let end = room.min(written(&functions) + portion);
            self.filled(functions, Content::Only(feature), |functions| {
                functions.len() >= count || written(functions) >= end
            })
        });
        self.filled(of_features, Content::Mixed, |functions| {
            written(functions) >= room
        })
    }

    fn filled(
        &mut self,
        functions: Vec<String>,
        content: Content,
        is_full: impl Fn(&[String]) -> bool,
    ) -> Vec<String> {
        if is_full(&functions) {
            return functions;
        }
        let next = self.short_function(functions.len(), content);
        let functions = functions.into_iter().chain([next]).collect();
        self.filled(functions, content, is_full)
    }

    fn short_function(&mut self, number: usize, content: Content) -> String {
        let function = self.function(number, content);
        match function.len() <= LONGEST {
            true => function,
            false => self.short_function(number, content),
        }
    }

    fn function(&mut self, number: usize, content: Content) -> String {
        self.calls = 0;
        let types = Type::all();
        let result = types[number % types.len()];
        let scope = vec![
            ("a", Type::U8, Access::Assignable),
            ("b", Type::I8, Access::Assignable),
            ("c", Type::Bool, Access::Assignable),
            ("d", Type::Str, Access::Assignable),
        ];
        self.result = result;
        let ending = Ending::WithValue;
        let typed = Literals::TypedByContext;
        let body = match content {
            Content::Mixed => self.body(result, typed, &scope, DEEPEST, ending),
            Content::Only(feature) => {
                let statement = self.statement(feature, &scope);
                format!("{statement}; {}", self.leaf(result, typed, &scope))
            }
        };
        let result = result.in_rust();
        let parameters = "mut a: u8, mut b: i8, mut c: bool, mut d: &'static str";
        format!("pub fn f{number}({parameters}) -> {result} {{\n    {body}\n}}\n")
    }

    fn body(
        &mut self,
        ty: Type,
        literals: Literals,
        scope: &Scope,
        depth: u32,
        ending: Ending,
    ) -> String {
        let inside = depth.saturating_sub(1);
        let start = (String::new(), scope.clone());
        let (statements, scope) = (0..self.below(3)).fold(start, |(statements, scope), _| {
            let (statement, scope) = match self.below(2) {
                0 => {
                    let ty = self.one_of(&[Type::Unit, Type::Unit, Type::Usize, Type::Enum(5)]);
                    let statement = self.expr(ty, Literals::WithSuffix, &scope, inside.max(1));
                    let is_block = ["if ", "match ", "{ "]
                        .iter()
                        .any(|start| statement.starts_with(start));
                    match ty == Type::Unit && is_block && self.below(2) == 0 {
                        true => (format!("{statement} "), scope),
                        false => (format!("{statement}; "), scope),
                    }
                }
                _ => self.binding(scope, inside),
            };
            (statements + &statement, scope)
        });
        let value = match ending {
            Ending::MayLeave if self.below(3) == 0 => self.leaving(&scope, depth),
            _ => self.expr(ty, literals, &scope, depth),
        };
        format!("{statements}{value}")
    }

    fn binding(&mut self, mut scope: Scope, depth: u32) -> (String, Scope) {
        if self.below(8) == 0 {
            let (subject, found) = self.matched(&scope, &[], depth);
            let otherwise = self.leaving(&scope, depth);
            let copies = self.copies(&found.bindings);
            let pattern = match found.pattern.contains('|') {
                true => format!("({})", found.pattern),
                false => found.pattern,
            };
            let (before, subject) = match pattern.contains("ref ") {
                true => (format!("let held = {subject}; "), "held".to_string()),
                false => (String::new(), subject),
            };
            return (
                format!("{before}let {pattern} = {subject} else {{ {otherwise} }}; {copies}"),
                with(&scope, &found.bindings),
            );
        }
        if self.below(12) == 0 {
            let (ty, literals) = match self.below(2) {
                0 => {
                    let ty = Type::Struct(self.below(self.structs.len()));
                    (ty, Literals::TypedByContext)
                }
                _ => {
                    let ty = Type::Tuple(self.below(TUPLES.len()));
                    (ty, Literals::WithSuffix)
                }
            };
            let init = self.expr(ty, literals, &scope, depth);
            let (pattern, bindings) = self.taken_apart(ty, Bound::Value);
            let copies = self.copies(&bindings);
            let bindings = bindings.iter();
            scope.extend(bindings.map(|Binding { name, ty, .. }| (*name, *ty, Access::ReadOnly)));
            return (format!("let {pattern} = {init}; {copies}"), scope);
        }
        let name = self.one_of(&NAMES);
        let ty = self.one_of(&Type::all());
        let written = ty.in_rust();
        let text = match self.below(10) {
            8 | 9 => {
                let typed = Literals::TypedByContext;
                let init = self.expr(ty, Literals::TypedElsewhere, &scope, depth);
                if Type::INTEGERS.contains(&ty) && self.below(2) == 0 {
                    scope.push((name, ty, Access::Assignable));
                    return (format!("let mut {name} = {init}; "), scope);
                }
                scope.retain(|(other, _, _)| *other != name);
                let condition = self.expr(Type::Bool, typed, &scope, depth);
                let next = self.expr(ty, Literals::WithSuffix, &scope, depth);
                format!("let mut {name} = {init}; if {condition} {{ {name} = {next} }} ")
            }
            0 => {
                scope.retain(|(other, _, _)| *other != name);
                let condition = self.expr(Type::Bool, Literals::TypedByContext, &scope, depth);
                let [first, second] =
                    [(); 2].map(|()| self.expr(ty, Literals::TypedByContext, &scope, depth));
                format!(
                    "let mut {name}: {written}; \
                     if {condition} {{ {name} = {first} }} else {{ {name} = {second} }} "
                )
            }
            choice => {
                let (annotation, literals) = match choice % 2 {
                    0 => (String::new(), Literals::WithSuffix),
                    _ => (format!(": {written}"), Literals::TypedByContext),
                };
                let init = self.expr(ty, literals, &scope, depth);
                format!("let mut {name}{annotation} = {init}; ")
            }
        };
        scope.push((name, ty, Access::Assignable));
        (text, scope)
    }

    fn leaving(&mut self, scope: &Scope, depth: u32) -> String {
        let innermost = self.loops.len().wrapping_sub(1);
        let targets = self.loops.iter().enumerate();
        let targets = targets
            .filter(|(index, Enclosing { label, .. })| *index == innermost || label.is_some());
        let targets = targets.map(|(index, target)| {
            let label = target.label;
            let label = label.filter(|_| index != innermost || depth.is_multiple_of(2));
            (
                label.map(|label| format!(" {label}")).unwrap_or_default(),
                target.value,
                target.literals.after_first(),
            )
        });
        let targets: Vec<(String, Type, Literals)> = targets.collect();
        let depth = depth.min(2);
        let end = self.one_of(&["", ";"]);
        if self.below(20) == 0 {
            let ty = self.one_of(&Type::INTEGERS);
            return format!("panic!({}){end}", self.message(ty, scope, depth));
        }
        if targets.is_empty() || self.below(5) == 0 {
            let value = self.carried(self.result, Literals::TypedByContext, scope, depth);
            return format!("return {value}{end}");
        }
        let (label, value, literals) = targets[self.below(targets.len())].clone();
        match (self.below(2), value) {
            (0, _) => format!("continue{label}{end}"),
            (_, Type::Unit) => format!("break{label}{end}"),
            _ => {
                let value = self.carried(value, literals, scope, depth);
                format!("break{label} {value}{end}")
            }
        }
    }

    fn carried(&mut self, ty: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        match depth.checked_sub(1) {
            Some(depth) if self.below(3) == 0 => {
                let condition = self.expr(Type::Bool, Literals::TypedByContext, scope, depth);
                let inner = self.leaving(scope, depth);
                let last = self.body(ty, literals, scope, depth, Ending::MayLeave);
                format!("{{ if {condition} {{ {inner} }} {last} }}")
            }
            _ => self.expr(ty, literals, scope, depth),
        }
    }

    fn assignment(&mut self, scope: &Scope, depth: u32) -> String {
        let assignable = innermost(scope).filter(|(_, _, access)| *access == Access::Assignable);
        let whole = assignable.flat_map(|(name, ty, _)| self.places_within(name, *ty));
        let places: Vec<(String, Type)> = whole.collect();
        if places.is_empty() {
            return "{}".to_string();
        }
        let (place, ty) = places[self.below(places.len())].clone();
        if self.below(10) == 0 {
            let (other, of_other) = places[self.below(places.len())].clone();
            let typed = Literals::TypedByContext;
            let [first, second] =
                [ty, of_other].map(|ty| self.payload(ty, typed, scope, depth.min(2)));
            return match ty == of_other && self.is_copy(ty) && self.below(2) == 0 {
                true => format!("({place}, {other}) = ({other}, {place})"),
                false => format!("({place}, {other}) = ({first}, {second})"),
            };
        }
        if ty == Type::String && self.below(2) == 0 {
            return self.change_of_text(&place, scope, depth);
        }
        let operator = match Type::INTEGERS.contains(&ty) {
            true => self.one_of(&[
                "=", "=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>=",
            ]),
            false if ty == Type::Bool => self.one_of(&["=", "=", "&=", "|=", "^="]),
            false if Type::FLOATS.contains(&ty) => {
                self.one_of(&["=", "=", "+=", "-=", "*=", "/=", "%="])
            }
            false => "=",
        };
        let value = match operator {
            "<<=" | ">>=" => self.count(ty, scope, depth),
            _ => self.payload(ty, Literals::TypedByContext, scope, depth),
        };
        format!("{place} {operator} {value}")
    }

    fn change_of_text(&mut self, place: &str, scope: &Scope, depth: u32) -> String {
        let form = self.below(6);
        if form == 0 {
            return format!("{place}.clear()");
        }
        if form == 5 {
            let scope = while_borrowed(scope);
            let added = self.expr(Type::Char, Literals::TypedByContext, &scope, depth);
            return format!("{place}.push({added})");
        }
        let added = self.added_text(&while_borrowed(scope), depth);
        match form {
            1 | 2 => format!("{place}.push_str({added})"),
            _ => format!("{place} += {added}"),
        }
    }

    fn added_text(&mut self, scope: &Scope, depth: u32) -> String {
        match self.below(3) {
            0 => format!("&{}", self.displayed(scope, depth)),
            _ => {
                let text = self.expr(Type::Str, Literals::TypedByContext, scope, depth);
                format!("({text})")
            }
        }
    }

    fn is_in_order(&self, ty: Type) -> bool {
        let mut reached = vec![ty];
        let mut next = 0;
        while let Some(ty) = reached.get(next) {
            let inside = match ty {
                Type::Struct(_) | Type::Tuple(_) => {
                    let fields = self.fields(*ty).into_iter();
                    fields.map(|(_, ty)| ty).collect()
                }
                Type::Enum(id) => self.enums[*id].iter().flat_map(Variant::types).collect(),
                Type::Collection(id) => match COLLECTIONS[*id] {
                    Collection::Vec(element) => vec![element],
                    Collection::Map(..) | Collection::Set(_) => return false,
                },
                Type::Box(id) => vec![BOXES[*id]],
                Type::Chain => vec![Type::Enum(CHAIN)],
                _ => vec![],
            };
            let new = inside.into_iter().filter(|ty| !reached.contains(ty));
            let new: Vec<Type> = new.collect();
            reached.extend(new);
            next += 1;
        }
        true
    }

    fn debugged(&mut self, scope: &Scope, depth: u32) -> String {
        let types = Type::all().into_iter();
        let types: Vec<Type> = types.filter(|ty| self.is_in_order(*ty)).collect();
        let ty = match self.below(3) {
            0 => self.one_of(&Type::BASIC),
            _ => self.one_of(&types),
        };
        let written = ty.in_rust();
        let typed = Literals::TypedByContext;
        let value = self.expr(ty, typed, scope, depth.min(1));
        let [form, other] = [(); 2].map(|()| {
            self.one_of(&[
                "", "", "#", "5", "é^+#9.2", "+.1", "+08", "<#4", "*>width$", ".0",
            ])
        });
        let shown = match self.below(4) {
            0 => "debugged(value, 6)".to_string(),
            1 => {
                let key = self.key(Type::String, &vec![], 0);
                format!(
                    "{{ let mut shown = HashMap::new(); shown.insert({key}, value); \
                     format!(\"{{shown:{form}?}} {{shown:{other}?}}{{width}}\", width = 7) }}"
                )
            }
            _ => format!("format!(\"{{value:{form}?}} {{value:{other}?}}{{width}}\", width = 7)"),
        };
        format!("{{ let value: {written} = {value}; {shown} }}")
    }

    fn displayed(&mut self, scope: &Scope, depth: u32) -> String {
        if self.below(2) == 0 {
            return self.debugged(scope, depth);
        }
        let ty = match self.below(8) {
            0 | 1 => Type::Bool,
            2 => Type::Char,
            3 | 4 => self.one_of(&Type::FLOATS),
            _ => self.one_of(&Type::INTEGERS),
        };
        match self.below(3) {
            0 => {
                let value = self.expr(ty, Literals::WithSuffix, scope, depth);
                format!("({value}).to_string()")
            }
            _ => format!("format!({})", self.message(ty, scope, depth)),
        }
    }

    fn message(&mut self, ty: Type, scope: &Scope, depth: u32) -> String {
        let typed = Literals::TypedByContext;
        let depth = depth.min(1);
        let first = self.expr(ty, Literals::WithSuffix, scope, depth);
        let read_only = read_only(scope);
        let (first, scope_of_second) = match self.below(2) {
            0 => (first, &read_only),
            _ => (format!("{{ let value = {first}; value }}"), scope),
        };
        let (type_of_second, second) = match self.below(3) {
            0 => {
                let value = self.expr(Type::Bool, typed, scope_of_second, depth);
                (Type::Bool, value)
            }
            _ => (Type::Str, self.one_of(&TEXTS).to_string()),
        };
        let width = match self.below(4) {
            0 => self.expr(Type::Usize, typed, &read_only, depth),
            _ => self.one_of(&["0", "3", "12"]).to_string(),
        };
        let [before, between, after] =
            [(); 3].map(|()| self.one_of(&["", "", " ", "5% ", "{{", "}}", "é\\n"]));
        let (places, types) = match self.below(3) {
            0 => (["", ""], [ty, type_of_second]),
            1 => (["1", "0"], [type_of_second, ty]),
            _ => (["0", "1"], [ty, type_of_second]),
        };
        let [first_form, second_form] = types.map(|ty| {
            let alignment = self.one_of(&["", "", "<", "^", ">", "*<", "é^", "0>"]);
            let zeros = self.one_of(&["", "", "0"]);
            let width = self.one_of(&["1", "4", "9", "width$"]);
            let precision = match ty {
                Type::Bool | Type::Char => "",
                _ => self.one_of(&["", ".0", ".1", ".2", ".20"]),
            };
            match (self.below(2), precision) {
                (0, "") => String::new(),
                (0, _) => format!(":{precision}"),
                _ => format!(":{alignment}{zeros}{width}{precision}"),
            }
        });
        let [first_place, second_place] = places;
        format!(
            "\"{before}{{{first_place}{first_form}}}{between}{{{second_place}{second_form}}}{after}{{width}}\", \
             {first}, {second}, width = {width}"
        )
    }

    fn places_within(&self, name: &str, ty: Type) -> Vec<(String, Type)> {
        let unboxed = |(place, ty): (String, Type)| {
            let inside = match ty {
                Type::Box(id) => Some((format!("(*{place})"), BOXES[id])),
                _ => None,
            };
            [(place, ty)].into_iter().chain(inside)
        };
        let wholes: Vec<(String, Type)> = unboxed((name.to_string(), ty)).collect();
        let fields = wholes.iter().flat_map(|(place, ty)| {
            let fields = self.fields(*ty).into_iter();
            fields.map(move |(field, ty)| (format!("{place}.{field}"), ty))
        });
        let fields: Vec<(String, Type)> = fields.flat_map(unboxed).collect();
        [wholes, fields].concat()
    }

    fn unboxed(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<String> {
        let boxes = (0..BOXES.len())
            .filter(|id| BOXES[*id] == ty)
            .map(Type::Box);
        let boxes: Vec<Type> = boxes.collect();
        if boxes.is_empty() {
            return None;
        }
        let of = self.one_of(&boxes);
        let variables = variables(scope, of);
        Some(match variables.is_empty() || self.below(4) == 0 {
            true => format!("(*({}))", self.expr(of, Literals::WithSuffix, scope, depth)),
            false => {
                let variable = self.one_of(&variables);
                self.copied(ty, &format!("(*{variable})"))
            }
        })
    }

    fn places(&self, scope: &Scope, ty: Type) -> Vec<(&'static str, String)> {
        let assignable = innermost(scope).filter(|(_, _, access)| *access == Access::Assignable);
        let places = assignable.flat_map(|(name, whole, _)| {
            let places = self.places_within(name, *whole).into_iter();
            let places = places.filter(move |(_, other)| *other == ty);
            places.map(|(place, _)| (*name, place))
        });
        places.collect()
    }

    fn index(&mut self, scope: &Scope, depth: u32) -> String {
        let scope = &while_borrowed(scope);
        match self.below(4) {
            0 => self.expr(Type::Usize, Literals::TypedByContext, scope, depth),
            1 => "0".to_string(),
            _ => {
                let index = self.expr(Type::Usize, Literals::WithSuffix, scope, depth);
                format!("({index}) % 2")
            }
        }
    }

    fn change(&mut self, scope: &Scope, depth: u32) -> Option<String> {
        let options = LIBRARY.iter().enumerate();
        let options = options.filter(|(_, library)| match library {
            Library::Option(some) => COLLECTIONS.iter().any(|of| of.element() == Some(*some)),
            Library::Result(..) | Library::Way(..) => false,
        });
        let options: Vec<usize> = options.map(|(index, _)| ENUMS + index).collect();
        let option = self.one_of(&options);
        if let Some(taken) = self.taken(option, scope, depth) {
            self.calls += 1;
            let (name, call) = (Type::Enum(option).in_names(), self.calls);
            return Some(format!("{{ trace_{name}({call}, {taken}); }}"));
        }
        let ids: Vec<usize> = (0..COLLECTIONS.len()).collect();
        let places = ids.iter().flat_map(|id| {
            let places = self.places(scope, Type::Collection(*id)).into_iter();
            places.map(move |(root, place)| (*id, root, place))
        });
        let places: Vec<(usize, &str, String)> = places.collect();
        if places.is_empty() {
            return None;
        }
        let (id, root, place) = places[self.below(places.len())].clone();
        let change = self.change_of(id, root, &place, scope, depth.min(2));
        Some(format!("{{ {change}; }}"))
    }

    fn around_change(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<String> {
        let id = match ty {
            Type::U8 => BYTES,
            _ => self.below(COLLECTIONS.len()),
        };
        let places = self.places(scope, Type::Collection(id));
        if places.is_empty() {
            return None;
        }
        let (root, place) = places[self.below(places.len())].clone();
        let change = self.change_of(id, root, &place, scope, depth.min(2));
        let read = match ty {
            Type::U8 => format!("{place}[0]"),
            _ => format!("{place}.len()"),
        };
        self.calls += 1;
        let (name, call) = (ty.in_names(), self.calls);
        Some(format!(
            "trace_{name}({call}, {read} + {{ {change}; {read} / 3 }})"
        ))
    }

    fn change_of(
        &mut self,
        id: usize,
        root: &str,
        place: &str,
        scope: &Scope,
        depth: u32,
    ) -> String {
        let typed = Literals::TypedByContext;
        let borrowed = while_borrowed(scope);
        let element = match COLLECTIONS[id] {
            Collection::Vec(element) | Collection::Map(_, element) => element,
            Collection::Set(member) => {
                return match self.below(8) {
                    0 => format!("{place}.clear()"),
                    _ => self.answer_of_set(member, place, &borrowed, depth),
                };
            }
        };
        if element == Type::Collection(BYTES) && self.below(2) == 0 {
            let place = match COLLECTIONS[id] {
                Collection::Vec(_) => {
                    format!("{place}[{}]", self.index(&without(scope, root), depth))
                }
                Collection::Map(..) | Collection::Set(_) => {
                    return self.change_of_map_or_entry(id, root, place, &borrowed, depth);
                }
            };
            let without = without(&borrowed, root);
            return self.change_of(BYTES, root, &place, &without, depth);
        }
        match (COLLECTIONS[id], self.below(8)) {
            (_, 0) => format!("{place}.clear()"),
            (Collection::Vec(_), 1 | 2) => format!("{place}.pop()"),
            (Collection::Vec(_), 3 | 4) => {
                let operator = match element {
                    Type::U8 => self.one_of(&["=", "=", "+=", "-=", "&=", "^=", "|="]),
                    _ => "=",
                };
                let index = self.index(&without(scope, root), depth);
                let value = self.expr(element, typed, scope, depth);
                format!("{place}[{index}] {operator} {value}")
            }
            (Collection::Vec(_), _) => {
                let value = self.expr(element, typed, &borrowed, depth);
                format!("{place}.push({value})")
            }
            (Collection::Map(..) | Collection::Set(_), _) => {
                self.change_of_map_or_entry(id, root, place, &borrowed, depth)
            }
        }
    }

    fn change_of_map_or_entry(
        &mut self,
        id: usize,
        root: &str,
        place: &str,
        scope: &Scope,
        depth: u32,
    ) -> String {
        match (COLLECTIONS[id], self.below(2)) {
            (Collection::Map(key, value), 0) => {
                self.change_of_entry((key, value), place, &without(scope, root), depth)
            }
            _ => self.change_of_map(id, place, scope, depth),
        }
    }

    fn change_of_entry(
        &mut self,
        (key, value): (Type, Type),
        place: &str,
        scope: &Scope,
        depth: u32,
    ) -> String {
        let typed = Literals::TypedByContext;
        if self.below(3) == 0 {
            return self.change_of_found_value((key, value), place, scope, depth);
        }
        let of = key.in_rust();
        let key = self.key(key, scope, depth);
        let modified = (0..self.below(3)).map(|_| self.modifying(value, ""));
        let modified: String = modified.collect();
        let entry = match self.below(4) {
            0 | 1 => format!("{place}.entry({key}){modified}.or_default()"),
            2 => {
                let made = self.leaf(value, typed, scope);
                format!("{place}.entry({key}){modified}.or_insert_with(|| {made})")
            }
            _ => {
                let made = self.expr(value, typed, scope, depth);
                format!("{place}.entry({key}){modified}.or_insert({made})")
            }
        };
        match self.below(10) {
            0 => entry,
            1 => {
                let new = self.expr(value, typed, scope, depth);
                format!("put_in({entry}, {new})")
            }
            2 => {
                let change = self.change_of_value(value, "named", &Scope::new(), 0);
                format!(
                    "{{ let named = {entry}; let mut change = || {{ {change}; }}; change(); change(); }}"
                )
            }
            3 | 4 => {
                let [first, second] =
                    [(); 2].map(|()| self.change_of_value(value, "named", scope, depth));
                format!("{{ let named = {entry}; {first}; {second}; }}")
            }
            5 => {
                self.calls += 1;
                let (name, call) = (value.in_names(), self.calls);
                format!("trace_{name}({call}, {entry}.clone())")
            }
            6 => {
                let made = self.leaf(value, typed, scope);
                let taken = self.one_of(&["unwrap()", "expect(\"no value\")"]);
                let lent = format!("{place}.get_mut(&key).{taken}");
                let change = self.change_of_value(value, &lent, scope, depth);
                format!(
                    "{{ let key: {of} = {key}; {place}.entry(key.clone()).or_insert({made}); {change}; }}"
                )
            }
            7 => {
                let modifying = self.modifying(value, "");
                format!("{place}.entry({key}){modified}{modifying}")
            }
            _ => self.change_of_value(value, &entry, scope, depth),
        }
    }

    fn modifying(&mut self, value: Type, before: &str) -> String {
        self.calls += 1;
        let (name, call) = (value.in_names(), self.calls);
        let change = self.change_of_value(value, "held", &Scope::new(), 0);
        format!(".and_modify(|held| {{ {before}trace_{name}({call}, held.clone()); {change}; }})")
    }

    fn change_of_found_value(
        &mut self,
        (key, value): (Type, Type),
        place: &str,
        scope: &Scope,
        depth: u32,
    ) -> String {
        let typed = Literals::TypedByContext;
        let of = key.in_rust();
        let sought = self.key(key, scope, depth);
        let next = self.key(key, scope, 0);
        let made = self.leaf(value, typed, scope);
        let [first, second] = [(); 2].map(|()| self.change_of_value(value, "named", scope, depth));
        let (looked_up, read, held) = match self.below(4) {
            0 => (format!("let mut key: {of} = {sought}; "), "key", "key"),
            1 => (
                format!("let mut held: Vec<{of}> = vec![{sought}]; let read = &held[..]; "),
                "read[0]",
                "held[0]",
            ),
            2 => (
                format!("let mut held: Box<{of}> = Box::new({sought}); let read = &held; "),
                "(**read)",
                "(*held)",
            ),
            _ => (
                format!(
                    "let mut held: (u8, Box<{of}>) = (0, Box::new({sought})); let read = &held; "
                ),
                "(*read.1)",
                "(*held.1)",
            ),
        };
        let change = match self.below(4) {
            0 => format!(
                "if let Some(named) = {place}.get_mut(&{read}) {{ {held} = {next}; {first}; {second}; }} \
                 else {{ {place}.insert({read}.clone(), {made}); }}"
            ),
            1 => {
                let guard = self.leaf(Type::Bool, typed, scope);
                format!(
                    "match {place}.get_mut(&{read}) {{ Some(named) if {guard} => {{ {first}; }} \
                     Some(named) => {{ {held} = {next}; {second}; }} \
                     None => {{ {place}.insert({read}.clone(), {made}); }} }}"
                )
            }
            2 => {
                let loops = std::mem::take(&mut self.loops);
                let change = self.change_of_value(value, "named", scope, depth);
                self.loops = loops;
                format!(
                    "let mut turns = 0; while let Some(named) = {place}.get_mut(&{read}) {{ turns += 1; {change}; \
                     if turns > 2 {{ {place}.remove(&{read}); }} }}"
                )
            }
            _ => format!(
                "let named = {place}.entry({read}.clone()).or_insert({made}); {held} = {next}; {first}; {second};"
            ),
        };
        self.calls += 1;
        let (name, call) = (key.in_names(), self.calls);
        format!("{{ {looked_up}{change} trace_{name}({call}, {held}.clone()); }}")
    }

    fn change_of_value(&mut self, ty: Type, lent: &str, scope: &Scope, depth: u32) -> String {
        let typed = Literals::TypedByContext;
        match ty {
            Type::Collection(id) if self.below(4) > 0 => self.change_of(id, "", lent, scope, depth),
            Type::Tuple(PAIR) if self.below(4) > 0 => {
                let field = self.one_of(&["0", "1"]);
                let value = self.expr(Type::U8, typed, scope, depth);
                format!("{lent}.{field} = {value}")
            }
            _ => {
                let operator = match ty {
                    Type::U8 => self.one_of(&["=", "+=", "-=", "&=", "^=", "|="]),
                    _ => "=",
                };
                let value = self.expr(ty, typed, scope, depth);
                format!("*{lent} {operator} {value}")
            }
        }
    }

    fn change_of_map(&mut self, id: usize, place: &str, scope: &Scope, depth: u32) -> String {
        let typed = Literals::TypedByContext;
        let Collection::Map(key, value) = COLLECTIONS[id] else {
            return format!("{place}.clear()");
        };
        let key = self.key(key, scope, depth);
        match self.below(3) {
            0 => format!("{place}.remove(&{{ {key} }})"),
            _ => {
                let value = self.expr(value, typed, scope, depth);
                format!("{place}.insert({key}, {value})")
            }
        }
    }

    fn answer_of_set(&mut self, member: Type, place: &str, scope: &Scope, depth: u32) -> String {
        let member = self.key(member, scope, depth);
        match self.below(3) {
            0 => format!("{place}.remove(&{{ {member} }})"),
            _ => format!("{place}.insert({member})"),
        }
    }

    fn key(&mut self, ty: Type, scope: &Scope, depth: u32) -> String {
        match self.below(3) {
            0 => format!(
                "({})",
                self.expr(ty, Literals::TypedByContext, scope, depth)
            ),
            _ => match ty {
                Type::String => format!("{}.to_string()", self.one_of(&TEXTS[..3])),
                Type::Tuple(_) => self.one_of(&["(0, 1)", "(1, 0)", "(1, 1)"]).to_string(),
                _ => self.one_of(&["0", "1", "2"]).to_string(),
            },
        }
    }

    fn parted(&mut self, scope: &Scope, depth: u32) -> Option<String> {
        let ids: Vec<usize> = (0..COLLECTIONS.len()).collect();
        let whole = innermost(scope).filter(|(_, _, access)| *access == Access::Assignable);
        let whole = whole.flat_map(|(name, ty, _)| {
            let fields = self.fields(*ty);
            ids.iter().flat_map(move |id| match ty {
                Type::Struct(_) | Type::Tuple(_) => {
                    let fields = fields.iter();
                    let fields = fields.filter(|(_, ty)| *ty == Type::Collection(*id));
                    let fields = fields.map(|(field, _)| (*id, *name, *ty, format!(".{field}")));
                    fields.collect::<Vec<_>>()
                }
                _ if *ty == Type::Collection(*id) => vec![(*id, *name, *ty, String::new())],
                _ => vec![],
            })
        });
        let whole: Vec<(usize, &str, Type, String)> = whole.collect();
        if whole.is_empty() {
            return None;
        }
        let (id, name, ty, field) = whole[self.below(whole.len())].clone();
        let start = match self.below(3) {
            0 if self.can_move => {
                let next = self.leaf(ty, Literals::TypedByContext, &without(scope, name));
                format!("let mut other = {name}; {name} = {next}; ")
            }
            _ => format!("let mut other = {name}.clone(); "),
        };
        let changes = (0..2 + self.below(3)).map(|_| {
            let (root, scope) = match self.below(2) {
                0 => (name, scope.clone()),
                _ => ("other", without(scope, "other")),
            };
            let change = self.change_of(id, root, &format!("{root}{field}"), &scope, depth.min(1));
            format!("{change}; ")
        });
        let changes: String = changes.collect();
        self.calls += 2;
        let (last, trace) = (self.calls, ty.in_names());
        Some(format!(
            "{{ {start}{changes}trace_{trace}({}, {name}.clone()); trace_{trace}({last}, other); }}",
            last - 1
        ))
    }

    fn parted_in_generic_code(&mut self, scope: &Scope) -> String {
        let of_bytes = |ty: &Type| *ty == Type::Collection(BYTES);
        let held = STRUCTS + HELD.iter().position(of_bytes).unwrap_or_default();
        let typed = Literals::TypedByContext;
        let [first, second, third, change] = [(); 4].map(|()| self.leaf(Type::U8, typed, scope));
        let bytes = format!("vec![{first}, {second}]");
        let (start, copy, place, ty) = match self.below(5) {
            0 => (
                bytes,
                "repeated(other, 3)",
                "[1][0]",
                Type::Collection(BYTES + 1),
            ),
            1 => (
                format!("Held::<Vec<u8>> {{ value: {bytes}, items: vec![vec![{third}]] }}"),
                "other.clone()",
                self.one_of(&[".value[0]", ".items[0][0]"]),
                Type::Struct(held),
            ),
            2 => (
                format!("Held::<Vec<u8>> {{ value: {bytes}, items: vec![] }}"),
                "other.clone().with(other.clone())",
                ".value[1]",
                Type::Struct(held),
            ),
            3 => (
                format!("Held::<Vec<u8>> {{ value: {bytes}, items: vec![vec![{third}]] }}"),
                "Held::<Vec<u8>>::new(vec![1]).with(other.clone())",
                ".items[0][0]",
                Type::Struct(held),
            ),
            _ => {
                self.calls += 2;
                let (last, name) = (self.calls, Type::Enum(WAYS + 1).in_names());
                return format!(
                    "{{ let other: Way<Vec<u8>, bool> = Way::V1({bytes}); \
                     match other.clone() {{ \
                     Way::V1(found) => {{ let mut found = found; found[0] = {change}; trace_c{BYTES}({}, found); }} \
                     _ => {{}} }} trace_{name}({last}, other); }}",
                    last - 1
                );
            }
        };
        self.calls += 2;
        let (last, name) = (self.calls, ty.in_names());
        let changed = format!(
            "copied{place} = {change}; trace_{name}({}, copied); ",
            last - 1
        );
        let kept = match ty {
            Type::Struct(_) => format!("trace_{name}({last}, other); "),
            _ => String::new(),
        };
        format!("{{ let other = {start}; let mut copied = {copy}; {changed}{kept}}}")
    }

    fn element(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<String> {
        let sources = COLLECTIONS.iter().enumerate();
        let sources = sources.filter(|(_, collection)| collection.element() == Some(ty));
        let sources: Vec<usize> = sources.map(|(id, _)| id).collect();
        if sources.is_empty() {
            return None;
        }
        let id = self.one_of(&sources);
        let from = self.whole(id, scope, depth);
        let scope = &while_borrowed(scope);
        let (place, argument) = match COLLECTIONS[id] {
            Collection::Vec(_) => {
                let index = self.index(scope, depth);
                (format!("{from}[{index}]"), index)
            }
            Collection::Map(key, _) => {
                let key = self.key(key, scope, depth);
                (format!("{from}[&{key}]"), format!("&{key}"))
            }
            Collection::Set(_) => return None,
        };
        Some(match self.below(2) {
            0 => self.copied(ty, &place),
            _ => {
                let found = self.copied_from_reference(ty, "found");
                let other = self.leaf(ty, Literals::TypedByContext, scope);
                format!(
                    "(match {from}.get({argument}) {{ Some(found) => {found}, None => {other} }})"
                )
            }
        })
    }

    fn whole(&mut self, id: usize, scope: &Scope, depth: u32) -> String {
        let ty = Type::Collection(id);
        let variables = variables(scope, ty);
        match variables.is_empty() || self.below(4) == 0 {
            true => format!("({})", self.expr(ty, Literals::WithSuffix, scope, depth)),
            false => self.one_of(&variables).to_string(),
        }
    }

    fn taken(&mut self, id: usize, scope: &Scope, depth: u32) -> Option<String> {
        let Some(Library::Option(some)) = Library::of(id) else {
            return None;
        };
        let places = COLLECTIONS.iter().enumerate();
        let places = places.filter(|(_, collection)| collection.element() == Some(some));
        let places = places.flat_map(|(id, _)| {
            let places = self.places(scope, Type::Collection(id)).into_iter();
            places.map(move |(_, place)| (id, place))
        });
        let places: Vec<(usize, String)> = places.collect();
        if places.is_empty() {
            return None;
        }
        let (id, place) = places[self.below(places.len())].clone();
        Some(match COLLECTIONS[id] {
            Collection::Vec(_) => format!("{place}.pop()"),
            Collection::Map(..) | Collection::Set(_) => {
                self.change_of_map(id, &place, &while_borrowed(scope), depth.min(2))
            }
        })
    }

    fn collection(&mut self, id: usize, scope: &Scope, depth: u32) -> String {
        let typed = Literals::TypedByContext;
        let depth = depth.min(2);
        let annotation = match self.below(2) {
            0 => String::new(),
            _ => format!(": {}", Type::Collection(id).in_rust()),
        };
        match (COLLECTIONS[id], self.below(6)) {
            (Collection::Vec(_), 0) => "Vec::new()".to_string(),
            (Collection::Map(..), 0) => "HashMap::new()".to_string(),
            (Collection::Set(_), 0) => "HashSet::new()".to_string(),
            (Collection::Vec(element), 1) => {
                let value = self.expr(element, typed, scope, depth);
                let count = self.expr(Type::Usize, Literals::WithSuffix, scope, depth);
                format!("vec![{value}; ({count}) % 4]")
            }
            (Collection::Vec(element), 2) => {
                let scope = without(scope, "other");
                let from = self.whole(id, &scope, depth);
                let item = self.copied_from_reference(element, "item");
                let (from, item) = match self.below(2) {
                    0 => (format!("&{from}"), item),
                    _ => (format!("{from}.clone()"), "item".to_string()),
                };
                format!(
                    "{{ let mut other{annotation} = Vec::new(); \
                     for item in {from} {{ other.push({item}); }} other }}"
                )
            }
            (Collection::Vec(element), _) => {
                let count = 1 + self.below(3);
                let values = (0..count).map(|_| self.expr(element, typed, scope, depth));
                format!("vec![{}]", values.collect::<Vec<_>>().join(", "))
            }
            (Collection::Map(..), 1) => {
                let from = self.whole(id, scope, depth);
                format!(
                    "{{ let mut other{annotation} = HashMap::new(); \
                     for (key, value) in {from}.clone() {{ other.insert(key, value); }} other }}"
                )
            }
            (Collection::Map(key, value), _) => {
                let scope = &without(scope, "other");
                let entries = (0..1 + self.below(3)).map(|_| {
                    let key = self.key(key, scope, depth);
                    let value = self.expr(value, typed, scope, depth);
                    format!("other.insert({key}, {value}); ")
                });
                let entries: String = entries.collect();
                format!("{{ let mut other{annotation} = HashMap::new(); {entries}other }}")
            }
            (Collection::Set(_), 1) => {
                let from = self.whole(id, scope, depth);
                let (from, member) = match self.below(2) {
                    0 => (format!("&{from}"), "member.clone()"),
                    _ => (format!("{from}.clone()"), "member"),
                };
                format!(
                    "{{ let mut other{annotation} = HashSet::new(); \
                     for member in {from} {{ other.insert({member}); }} other }}"
                )
            }
            (Collection::Set(member), _) => {
                let scope = &without(scope, "other");
                let members = (0..1 + self.below(3)).map(|_| {
                    let member = self.key(member, scope, depth);
                    format!("other.insert({member}); ")
                });
                let members: String = members.collect();
                format!("{{ let mut other{annotation} = HashSet::new(); {members}other }}")
            }
        }
    }

    fn typed_collection(&mut self, id: usize, scope: &Scope, depth: u32) -> String {
        let value = self.collection(id, scope, depth);
        let ty = Type::Collection(id).in_rust();
        format!("{{ let value: {ty} = {value}; value }}")
    }

    fn counted(&mut self, scope: &Scope, depth: u32) -> String {
        let id = self.below(COLLECTIONS.len());
        let from = self.whole(id, scope, depth);
        let Collection::Map(_, value) = COLLECTIONS[id] else {
            return format!("{from}.len()");
        };
        let scope = &without(scope, "item");
        let other = self.leaf(value, Literals::TypedByContext, scope);
        let operator = self.one_of(&["==", "!="]);
        let pattern = self.one_of(&["(_, item)", "(key, item)", "(.., item)"]);
        format!(
            "{{ let mut count = 0usize; for {pattern} in &{from} {{ \
             if *item {operator} {other} {{ count += 1; }} }} count }}"
        )
    }

    fn implemented(&mut self) -> Implemented {
        let of_trait = self.one_of(&["", "Count for "]);
        let bound = self.one_of(&BOUNDS);
        let inside = self.one_of(&INSIDE);
        let others = ARGUMENTS.iter();
        let others = others.filter(|other| of_trait.is_empty() || !other.meets(bound));
        let others: Vec<&'static Argument> = others.collect();
        let others = self.shuffled(&others);
        Implemented {
            of_trait,
            bound,
            inside,
            weighed: others[0],
            measured: others[1],
        }
    }

    fn impls(&mut self, id: usize) -> String {
        let Implemented {
            of_trait,
            bound,
            inside: (inside, value),
            weighed,
            measured,
        } = self.implemented[id];
        let bound = bound.join(" + ");
        let (bounded, conditions) = match self.below(2) {
            0 => (format!("T: {bound}"), String::new()),
            _ => ("T".to_string(), format!(" where T: {bound}")),
        };
        let [weighed, measured] =
            [weighed, measured].map(|argument| inside.replace('T', argument.written));
        format!(
            "pub struct K{id}<T> {{\n    pub value: T,\n}}\n\
             impl<{bounded}> {of_trait}K{id}<{inside}>{conditions} {{\n    \
             fn count(&self) -> u8 {{\n        1\n    }}\n}}\n\
             impl Weight for K{id}<{weighed}> {{\n    \
             fn count(&self) -> u8 {{\n        2\n    }}\n}}\n\
             impl Measure for K{id}<{measured}> {{\n    \
             fn count(&self) -> u8 {{\n        3\n    }}\n}}\n\
             fn count_k{id}<T: {bound}>(value: T) -> u8 {{\n    \
             K{id} {{ value: {value} }}.count()\n}}\n"
        )
    }

    fn chosen(&mut self) -> String {
        let id = self.below(GENERICS);
        let Implemented {
            of_trait,
            bound,
            inside: (inside, value),
            weighed,
            measured,
        } = self.implemented[id];
        let is_counted = |argument: &Argument| argument.meets(bound);
        let has_impl = |argument: &&'static Argument| {
            is_counted(argument) || [weighed, measured].contains(argument)
        };
        let arguments: Vec<&'static Argument> = ARGUMENTS.iter().filter(has_impl).collect();
        let argument = self.one_of(&arguments);
        let written = inside.replace('T', argument.written);
        let value = value.replace("value", argument.value);
        let kept = format!("K{id} {{ value: {value} }}");
        let through = match (is_counted(argument), of_trait) {
            (true, "") => format!("K{id}::<{written}>::count(&{kept})"),
            (true, _) => format!("<K{id}<{written}> as Count>::more(&{kept})"),
            (false, _) if argument == weighed => {
                format!("<K{id}<{written}> as Weight>::more(&{kept})")
            }
            (false, _) => format!("<K{id}<{written}> as Measure>::count(&{kept})"),
        };
        match self.below(5) {
            0 => through,
            1 => format!("K{id}::<{written}>::count(&{kept})"),
            2 if is_counted(argument) => format!("count_k{id}({})", argument.value),
            _ => format!("{{ let kept: K{id}<{written}> = {kept}; kept.count() }}"),
        }
    }

    fn shared(&mut self) -> Shared {
        let cloned = self.one_of(&[Cloned::Not, Cloned::Derived, Cloned::ByHand]);
        let clone = match cloned {
            Cloned::ByHand => self.one_of(&["self", "&mut self"]),
            Cloned::Not | Cloned::Derived => self.one_of(&["self", "&self", "&mut self"]),
        };
        let into = self.one_of(&["self", "&self", "&mut self"]);
        let owners = ["", "Named for "];
        Shared {
            cloned,
            clone,
            clone_of: match (cloned, clone) {
                (Cloned::ByHand, _) => "Named for ",
                (Cloned::Derived, "&self") => "",
                _ => self.one_of(&owners),
            },
            into,
            into_of: match into {
                "self" => "",
                _ => self.one_of(&owners),
            },
        }
    }

    fn sharing(&self, id: usize) -> String {
        let Shared {
            cloned,
            clone,
            clone_of,
            into,
            into_of,
        } = self.shared[id];
        let derives = match cloned {
            Cloned::Derived => "#[derive(Clone, Copy)]\n",
            Cloned::Not | Cloned::ByHand => "",
        };
        let by_hand = match cloned {
            Cloned::ByHand => format!(
                "impl Clone for N{id} {{\n    fn clone(&self) -> N{id} {{\n        \
                 N{id} {{ value: self.value ^ 1 }}\n    }}\n}}\n"
            ),
            Cloned::Not | Cloned::Derived => String::new(),
        };
        let method = |name: &str, receiver: &str, of: &str, result: String, mark: u8| {
            let change = match receiver {
                "&mut self" => "        self.value ^= 16;\n",
                _ => "",
            };
            let signature = format!("fn {name}({receiver}) -> {result}");
            let (declared, of) = match of {
                "" => (String::new(), String::new()),
                of => {
                    let of = of.replace(" for", &format!("{id}{name} for"));
                    let declared = format!("trait Named{id}{name} {{\n    {signature};\n}}\n");
                    (declared, of)
                }
            };
            format!(
                "{declared}impl {of}N{id} {{\n    {signature} {{\n{change}        \
                 {result} {{ value: self.value ^ {mark} }}\n    }}\n}}\n"
            )
        };
        format!(
            "{derives}pub struct N{id} {{\n    pub value: u8,\n}}\n\
             pub struct M{id} {{\n    pub value: u8,\n}}\n\
             impl From<N{id}> for M{id} {{\n    fn from(from: N{id}) -> M{id} {{\n        \
             M{id} {{ value: from.value ^ 8 }}\n    }}\n}}\n{by_hand}{}{}",
            method("clone", clone, clone_of, format!("N{id}"), 2),
            method("into", into, into_of, format!("M{id}"), 4),
        )
    }

    fn named_as_in_the_library(&mut self) -> String {
        let id = self.below(SHARED);
        let Shared {
            cloned,
            clone,
            into,
            into_of,
            ..
        } = self.shared[id];
        let value = self.below(256);
        let kept = format!("let mut kept = N{id} {{ value: {value} }};");
        if self.below(3) == 0 {
            let receiver = match (into, into_of) {
                ("&self", "") => self.one_of(&["kept", "(&kept)"]),
                ("&mut self", "") => self.one_of(&["kept", "(&mut kept)"]),
                _ => "kept",
            };
            return format!("{{ {kept} let seen: M{id} = {receiver}.into(); seen.value }}");
        }
        let is_kept = clone != "self" || cloned == Cloned::Derived;
        let of_value = "kept.clone().value";
        let of_reference = "(&kept).clone().value";
        let of_changing = "(&mut kept).clone().value";
        let twice = "match Some(&kept).as_ref() { Some(twice) => twice.clone().value, None => 0 }";
        let seen: &[&str] = match (cloned, clone) {
            (Cloned::Not, "self") => &[of_value],
            (Cloned::Not, "&self") => &[of_value, of_reference, of_changing],
            (Cloned::Not, _) => &[of_value, of_changing],
            (Cloned::ByHand, "self") => &[of_value, of_reference, twice],
            _ => &[of_value, of_reference, of_changing, twice],
        };
        let seen = self.one_of(seen);
        match is_kept {
            true => format!("{{ {kept} let seen = {seen}; seen ^ kept.value }}"),
            false => format!("{{ {kept} {seen} }}"),
        }
    }

    fn set_by_a_path(&mut self, call: usize) -> String {
        let ty = self.one_of(&[Type::U8, Type::I8, Type::I32, Type::I64, Type::Usize]);
        let written = ty.in_rust();
        let seen = match self.below(4) {
            0 => format!("<Set<{written}> as Weight>::count(&set)"),
            1 => format!("<Set<{written}> as Weight>::more(&set)"),
            2 => format!("Set::<{written}>::count(&set)"),
            _ => format!(
                "{{ let boxed: Box<dyn Weight> = Box::<Set<{written}>>::new(Set {{ value: set.value }}); \
                 boxed.more() }}"
            ),
        };
        format!(
            "{{ let mut set = Set {{ value: 100 }}; let seen = {seen}; for _ in 0..4 {{ \
             set.value = set.value ^ (set.value << 1); }} \
             trace_i64({call}, set.value as i64 * 100 + seen as i64); }}"
        )
    }

    fn names_in_a_scope(&mut self, depth: usize) -> String {
        let modules = ["near", "far", "near::inner", "far::inner"];
        let names = ["bend", "fold"];
        let mut parts = vec![];
        if self.below(4) == 0 {
            parts.push(
                self.one_of(&["use far as near;", "use near as far;"])
                    .to_string(),
            );
        }
        if self.below(4) == 0 {
            parts.push(format!("use {}::*;", self.one_of(&modules)));
        }
        for name in names {
            let (module, other) = (self.one_of(&modules), self.one_of(&names));
            match self.below(6) {
                0 => parts.push(format!("use {module}::{name};")),
                1 => parts.push(format!("use {module}::{{{other} as {name}}};")),
                2 => parts.push(format!("#[cfg(test)] use {module}::{{self, {name}}};")),
                _ => {}
            }
        }
        for _ in 0..2 + self.below(3) {
            let (name, number) = (self.one_of(&names), self.below(256));
            parts.push(match self.below(8) {
                0 | 1 => format!("let {name} = |value: u8| value ^ {number};"),
                2 | 3 if depth > 0 => format!("{{ {} }}", self.names_in_a_scope(depth - 1)),
                4 => format!("#[cfg(test)] let {name} = {number};"),
                5 => format!("#[warn(unused)] if seen > {number} {{ seen = {name}(seen); }}"),
                _ => format!("seen = {name}(seen ^ {number});"),
            });
        }
        let order: Vec<usize> = (0..parts.len()).collect();
        let order = self.shuffled(&order).into_iter();
        let parts = order.map(|index| parts[index].as_str());
        parts.collect::<Vec<_>>().join(" ")
    }

    fn unit(&mut self, scope: &Scope, depth: u32) -> String {
        let typed = Literals::TypedByContext;
        match self.below(56) {
            31.. => {
                let index = self.below(self.share.0.len());
                self.statement(self.share.0[index], scope)
            }
            27..=30 => self.chained(scope, depth),
            24..=26 => {
                let ty = self.one_of(&implementing());
                let (name, value) = (ty.in_names(), self.expr(ty, typed, scope, depth.min(1)));
                let by = self.leaf(Type::U8, typed, scope);
                let method = self.one_of(&["turn", "twice"]);
                let [first, second] =
                    [(); 2].map(|()| self.through_a_trait(ty, ("seen", method), &by));
                self.calls += 2;
                let (call, last) = (self.calls - 1, self.calls);
                format!(
                    "{{ let mut seen = {value}; trace_u8({call}, {first} / 3 + {second} / 3); \
                     trace_{name}({last}, seen); }}"
                )
            }
            choice @ 20..=23 => {
                let ty = self.one_of(&implementing());
                let (name, value) = (ty.in_names(), self.expr(ty, typed, scope, depth.min(1)));
                let called = match choice {
                    20 | 21 => format!("seen_by({})", self.one_of(&["true", "false"])),
                    _ => format!("{}({})", self.one_of(&Form::ALL).method(), self.below(4)),
                };
                self.calls += 1;
                let call = self.calls;
                self.calls += 1;
                let last = self.calls;
                format!(
                    "{{ let mut seen = {value}; trace_usize({call}, seen.{called}); \
                     trace_{name}({last}, seen); }}"
                )
            }
            18 | 19 => {
                let ty = self.one_of(&Type::BASIC[1..9]);
                self.calls += 1;
                let (name, call) = (ty.in_names(), self.calls);
                let value = self.cast(ty, scope, depth.min(2));
                format!("{{ trace_{name}({call}, {value}); }}")
            }
            16 | 17 => {
                let added = self.expr(Type::Char, typed, scope, depth.min(2));
                let shown = self.displayed(scope, depth.min(2));
                self.calls += 1;
                format!(
                    "{{ let mut shown = {shown}; shown.push({added}); trace_owned({}, shown); }}",
                    self.calls
                )
            }
            15 => {
                let ty = self.one_of(&Type::BASIC[1..9]);
                let message = self.message(ty, scope, depth);
                format!("{}!({message})", self.one_of(&["print", "println"]))
            }
            0..=3 => self.assignment(scope, depth),
            14 => self.set_later(scope, depth.min(2)),
            9..=11 => {
                let change = self.change(scope, depth);
                change.unwrap_or_else(|| self.assignment(scope, depth))
            }
            12 | 13 => {
                let parted = match self.below(3) {
                    0 => Some(self.parted_in_generic_code(scope)),
                    _ => self.parted(scope, depth),
                };
                parted.unwrap_or_else(|| self.assignment(scope, depth))
            }
            4 => {
                let body = self.body(Type::Unit, typed, scope, depth, Ending::WithValue);
                format!("{{ {body} }}")
            }
            5 => {
                let (condition, copies, inside) = self.conditions(scope, depth);
                let then = self.body(Type::Unit, typed, &inside, depth, Ending::MayLeave);
                let more = self.else_ifs(Type::Unit, typed, scope, depth);
                match self.below(2) {
                    0 => format!("if {condition} {{ {copies}{then} }}{more}"),
                    _ => {
                        let ending = Ending::WithValue;
                        let otherwise = self.body(Type::Unit, typed, scope, depth, ending);
                        format!("if {condition} {{ {copies}{then} }}{more} else {{ {otherwise} }}")
                    }
                }
            }
            6 => self.matching(Type::Unit, typed, scope, depth),
            _ => self.looping(Type::Unit, typed, scope, depth),
        }
    }

    fn statement(&mut self, feature: Feature, scope: &Scope) -> String {
        match feature {
            Feature::Scopes => {
                self.calls += 1;
                let (call, value) = (self.calls, self.below(256));
                let scope = self.names_in_a_scope(2);
                format!("{{ let mut seen: u8 = {value}; {scope} trace_u8({call}, seen); }}")
            }
            Feature::LibraryNames => {
                self.calls += 1;
                let (call, seen) = (self.calls, self.named_as_in_the_library());
                format!("{{ trace_u8({call}, {seen}); }}")
            }
            Feature::ChosenImpls => {
                self.calls += 1;
                let (call, chosen) = (self.calls, self.chosen());
                format!("{{ trace_u8({call}, {chosen}); }}")
            }
            Feature::SetByPath => {
                self.calls += 1;
                self.set_by_a_path(self.calls)
            }
            Feature::PassedLater => {
                self.calls += 1;
                let typed = Literals::TypedByContext;
                let (call, first) = (self.calls, self.leaf(Type::U8, typed, scope));
                format!("{{ trace_u8({call}, {}); }}", self.passed_later(&first))
            }
            Feature::ChangedReferences => self.changed_through_a_reference(scope),
            Feature::ChangedInSteps => self.changed_in_steps(),
            Feature::GivenClosures => {
                self.calls += 1;
                let call = self.calls;
                let shown = format!("{{ trace_usize({call}, turn); }}");
                let given = self.one_of(&["step", "&step", "{ step }"]);
                match self.below(4) {
                    0 => format!("{{ trace_owned({call}, {}); }}", self.read_after_a_count()),
                    1 => format!("{{ trace_usize({call}, {}); }}", self.copied_once()),
                    2 => format!("{{ let step = |turn: usize| {shown}; applied(2, {given}); }}"),
                    _ => format!("{{ let turn = 3; let step = || {shown}; made({given}); }}"),
                }
            }
            Feature::ReplacedWhileUsed => self.replaced_while_used(),
            Feature::Groups => {
                let ty = self.one_of(&Type::BASIC[..6]);
                self.calls += 1;
                let (name, call) = (ty.in_names(), self.calls);
                format!(
                    "{{ trace_{name}({call}, {}); }}",
                    self.grouped(ty, scope, 4)
                )
            }
            Feature::LeftOpen => self.left_open(),
            Feature::Calculations => {
                let set = self.set_by_calculations();
                format!("{{ {set} {} }}", self.lowest_by_minus_one(scope))
            }
            Feature::IntegerMethods => {
                let ty = self.one_of(&Type::INTEGERS);
                let known = [
                    ("a", Type::U8),
                    ("b", Type::I8),
                    ("x", Type::I32),
                    ("value", Type::I64),
                    ("len", Type::Usize),
                ];
                let known = known.map(|(name, ty)| (name, ty, Access::ReadOnly));
                self.calls += 1;
                let (name, call) = (ty.in_names(), self.calls);
                let typed = Literals::TypedByContext;
                let method = self.method_of_integer(ty, typed, &known.to_vec(), 0);
                format!(
                    "{{ for b in -4..5i8 {{ let a = b as u8; let x = b as i32; \
                     let value = b as i64; let len = b as usize; \
                     trace_{name}({call}, {method}); }} }}"
                )
            }
            Feature::FloatMethods => {
                let traced = [(); 6].map(|()| {
                    let ty = self.one_of(&Type::FLOATS);
                    self.calls += 1;
                    let (name, call) = (ty.in_names(), self.calls);
                    let method = self.method_of_float(ty, scope, 2);
                    format!("trace_{name}({call}, {method});")
                });
                let [from, to] =
                    [&Type::FLOATS[..], &Type::INTEGERS].map(|types| self.one_of(types));
                self.calls += 1;
                let (name, call) = (to.in_names(), self.calls);
                let method = self.method_of_float(from, scope, 2);
                let cast = format!("trace_{name}({call}, {method} as {});", to.in_rust());
                format!("{{ {} {cast} }}", traced.join(" "))
            }
            Feature::CharacterMethods => {
                let types = [Type::Bool, Type::Bool, Type::Char, Type::U8, Type::I64];
                let traced = types.map(|ty| {
                    self.calls += 1;
                    let (name, call) = (ty.in_names(), self.calls);
                    let method = self.method_of_character(ty, scope, 2);
                    format!("trace_{name}({call}, {method});")
                });
                format!("{{ {} {} }}", traced.join(" "), self.loop_over_characters())
            }
            Feature::Displays => {
                let ty = self.one_of(&Type::BASIC);
                let typed = Literals::TypedByContext;
                let values = [(); 12].map(|()| self.leaf(ty, typed, &vec![])).join(", ");
                let form = self.one_of(&["", "#", "5", "é^+#9.2", "+.1", "+08", "<#4", ".0"]);
                self.calls += 1;
                let (written, call) = (ty.in_rust(), self.calls);
                format!(
                    "{{ let shown: Vec<{written}> = vec![{values}]; for value in shown {{ \
                     trace_owned({call}, format!(\"{{value}} {{value:9}} {{value:{form}?}}\")); }} }}"
                )
            }
            Feature::Guards => {
                let of_tuples = self.guards_that_run_again();
                format!("{{ {of_tuples} {} }}", self.guards_after_tiny_numbers())
            }
            Feature::ExpectedTypes => self.with_an_expected_type(),
            Feature::Evaluations => self.evaluated_beside_changes(scope),
            Feature::Constants => self.matched_with_constants(),
            Feature::VectorMethods => self.changed_vectors(scope),
            Feature::Parts => self.cut_values(scope),
            Feature::TextMethods => self.changed_texts(scope),
            Feature::TextPatterns => self.searched_texts(scope),
            Feature::TextIterators => self.iterated_texts(scope),
            Feature::ParsedTexts => {
                let parsed = [(); 12].map(|()| self.parsed_text());
                format!("{{ {} }}", parsed.join(" "))
            }
            Feature::JoinedIterators => self.joined_iterators(scope),
            Feature::StoppedIterators => self.stopped_iterators(scope),
            Feature::CollectedTexts => self.collected_texts(scope),
            Feature::Ranges => {
                let loops = [(); 8].map(|()| self.loop_over_numbers());
                let sought = [(); 8].map(|()| self.sought_in_a_range());
                format!("{{ {} {} }}", loops.join(" "), sought.join(" "))
            }
            Feature::OrdersOfMaps => self.orders_of_maps(),
            Feature::Entries => self.changed_entries(scope),
            Feature::OperandsBehindPointers => self.read_before_a_change(scope),
            Feature::ChangesOfOldTargets => match self.below(4) {
                0 => self.changed_while_open(scope),
                1 => self.read_after_a_new_target(scope),
                _ => self.changed_after_a_new_target(scope),
            },
            Feature::Sets => self.changed_sets(),
            Feature::CollectedMaps => self.collected_maps(scope),
            Feature::ChangedElements => self.changed_elements(scope),
            Feature::Sorts => self.sorted_vectors(),
        }
    }

    fn sorted_vectors(&mut self) -> String {
        let Repeated {
            written,
            made,
            order,
        } = self.one_of(&Repeated::ALL);
        let [length, seed] = [71, 65_537].map(|limit| self.below(limit));
        let kinds = 1 + self.below(6);
        let steps = (0..2 + self.below(4)).map(|_| {
            let step = self.step_of_sorts(order);
            self.calls += 1;
            let call = self.calls;
            format!("{{ {step} }} trace_owned({call}, format!(\"{{first:?}} {{rows:?}}\"));")
        });
        let steps: Vec<String> = steps.collect();
        format!(
            "{{ let mut last = {seed}usize; let mut first: Vec<{written}> = Vec::new(); \
             while first.len() < {length} {{ last = (last * 75 + 74) % 65_537; \
             let n = (last / 7 % {kinds}) as u8; first.push({made}); }} \
             let mut rows = vec![first[{length} / 2..].to_vec(), first.clone()]; {} }}",
            steps.join(" ")
        )
    }

    fn step_of_sorts(&mut self, order: Order) -> String {
        self.calls += 1;
        let call = self.calls;
        let row = self.below(2);
        let traced = format!("rows[trace_usize({call}, {row})]");
        let place = self.one_of(&["first", &traced, "row", "lent"]);
        let part = match self.below(3) {
            0 => "",
            1 => "[len / 3..]",
            _ => "[len / 4..len / 2]",
        };
        let equal = format!("{place}.dedup();");
        let rising = format!("trace_bool({call}, {place}{part}.is_sorted());");
        let sorted = format!("{place}{part}.sort();");
        let step = match (order, self.below(4)) {
            (Order::Total, 0) => sorted,
            (Order::Total, 1) => format!("{place}{part}.sort_unstable(); {rising}"),
            (Order::Total, 2) => format!("{sorted} {equal}"),
            (Order::Total | Order::Partial, _) => format!("{rising} {equal}"),
            (Order::Missing, _) => equal,
        };
        match place {
            "row" => format!("for row in &mut rows {{ let len = row.len(); {step} }}"),
            "lent" => format!(
                "let len = first.len(); let mut lent: Vec<_> = first.iter().collect(); {step} \
                 trace_owned({call}, format!(\"{{lent:?}}\"));"
            ),
            _ => format!("let len = {place}.len(); {step}"),
        }
    }

    fn changed_elements(&mut self, scope: &Scope) -> String {
        let start = variables(scope, Type::U8).pop().unwrap_or("3u8");
        let element = self.one_of(&Element::ALL);
        let values = [(); 9].map(|()| self.element_of_vector(element));
        let [
            first,
            second,
            third,
            fourth,
            fifth,
            sixth,
            seventh,
            spare,
            last,
        ] = values;
        let steps = (0..3 + self.below(6)).map(|_| {
            let step = match self.below(6) {
                0 => self.chain_over_places(element),
                1 => self.closure_over_places(element),
                2 | 3 => self.found_place(element),
                _ => self.loop_over_places(element),
            };
            self.calls += 1;
            let call = self.calls;
            format!(
                "{{ {step} }} trace_owned({call}, format!(\"{{first:?}} {{second:?}} {{rows:?}} {{spare:?}}\"));"
            )
        });
        let steps: Vec<String> = steps.collect();
        let written = element.in_rust();
        format!(
            "{{ let start = {start}; let mut turns = 0usize; let mut spare: {written} = {spare}; \
             let mut first: Vec<{written}> = vec![{first}, {second}, {third}]; \
             let mut second: Vec<{written}> = vec![{fourth}, {last}]; \
             let mut rows: Vec<Vec<{written}>> = vec![vec![{fifth}, {sixth}], vec![{seventh}], vec![]]; \
             {} trace_owned(60_005, format!(\"{{spare:?}}\")); trace_usize(60_006, turns); }}",
            steps.join(" ")
        )
    }

    fn places_given_in_turn(&mut self) -> (&'static str, &'static str) {
        let [skipped, taken, step] = [self.below(3), self.below(4), 1 + self.below(3)];
        self.one_of(&[
            ("", "x"),
            (".rev()", "x"),
            (".enumerate()", "(at, x)"),
            (".enumerate().rev()", "(at, x)"),
            (".rev().enumerate()", "(at, x)"),
            (".enumerate().skip(1)", "(at, x)"),
            ([".skip(0)", ".skip(1)", ".skip(2)"][skipped], "x"),
            ([".take(0)", ".take(1)", ".take(2)", ".take(3)"][taken], "x"),
            ([".step_by(1)", ".step_by(2)", ".step_by(3)"][step - 1], "x"),
            (".skip(1).take(2).rev()", "x"),
            (".rev().step_by(2).enumerate()", "(at, x)"),
            (".chain(&mut *other)", "x"),
            (".chain(other.iter_mut().rev()).skip(1)", "x"),
            (".zip(&mut *other)", "(x, y)"),
            (".zip(other.iter_mut().rev())", "(x, y)"),
            (".zip(other.iter_mut()).rev()", "(x, y)"),
            (".zip(other.iter_mut()).enumerate()", "(at, (x, y))"),
        ])
    }

    fn closure_over_shown_places(&mut self, element: Element, pattern: &str) -> String {
        if self.below(2) == 0 {
            return String::new();
        }
        let value = self.element_of_vector(element);
        let read = match element {
            Element::Byte => self.one_of(&[
                "**x % 2 == 0",
                "*x > &mut { VALUE }",
                "match x { 0 => true, n => **n > 4 }",
            ]),
            Element::Float => self.one_of(&["**x > 1.0", "x.abs() < 2.0", "*x <= &mut { VALUE }"]),
            Element::Text => self.one_of(&["x.len() > 1", "**x < VALUE"]),
            Element::String => self.one_of(&["x.len() > 1", "*x == &VALUE", "x.is_empty()"]),
            Element::Bytes => {
                self.one_of(&["x.len() > 1", "*x != &VALUE", "x.iter().any(|n| *n > 3)"])
            }
            Element::Struct => self.one_of(&[
                "x.value > 3 || x.items.len() > 1",
                "{ let Held { value, items } = x; *value > 2 && !items.is_empty() }",
            ]),
            Element::Enum => self.one_of(&[
                "matches!(x, Way::V0)",
                "match x { Way::V0 => true, Way::V1(all) => all.len() > 1, \
                 Way::V2 { value, .. } => *value > 2 }",
            ]),
            Element::Tuple => {
                self.one_of(&["x.0 > 2", "{ let (n, text) = x; *n > 2 || text.len() > 1 }"])
            }
            Element::Option => self.one_of(&[
                "x.is_some()",
                "if let Some(all) = x { all.len() > 1 } else { true }",
            ]),
            Element::Watched => self.one_of(&["x.value > 3", "*x == &VALUE"]),
        };
        let read = self.one_of(&[read, "**x != VALUE", "{ let known = VALUE; known == **x }"]);
        let read = read.replace("VALUE", &value);
        let pattern = match pattern {
            "(at, x)" => self.one_of(&["(at, x)", "&(at, ref x)"]),
            "(x, y)" => self.one_of(&["(x, y)", "&(ref x, ref y)"]),
            other => other,
        };
        let read = match pattern.contains('y') {
            true => self
                .one_of(&["x == y", &format!("x != y && {read}")])
                .to_string(),
            false => read,
        };
        let shown = match pattern {
            "x" => "{x:?}",
            "(at, x)" | "&(at, ref x)" => "{at} {x:?}",
            "(x, y)" | "&(ref x, ref y)" => "{x:?} {y:?}",
            _ => "{at} {x:?} {y:?}",
        };
        self.calls += 1;
        let trace = format!("trace_owned({}, format!(\"{shown}\"));", self.calls);
        match self.below(4) {
            0 => format!(".inspect(|{pattern}| {{ {trace} }})"),
            1 => format!(".skip_while(|{pattern}| {{ {trace} {read} }})"),
            2 => format!(".take_while(|{pattern}| {{ {trace} {read} }})"),
            _ => format!(".filter(|{pattern}| {{ {trace} {read} }})"),
        }
    }

    fn change_of_place(&mut self, element: Element) -> String {
        let [value, second] = [(); 2].map(|()| self.element_of_vector(element));
        self.calls += 1;
        let call = self.calls;
        let inside = match element {
            Element::Byte => "*x /= 2; *x += 1;".to_string(),
            Element::Float => "*x *= -0.5;".to_string(),
            Element::Text => format!("if *x == {second} {{ *x = \"changed\"; }}"),
            Element::String => {
                "x.push('z'); let long = x.len(); *x += &long.to_string();".to_string()
            }
            Element::Bytes => "for b in x.iter_mut() { *b /= 2; } x.push(9); \
                               for (n, b) in x.iter_mut().enumerate().rev() { *b += n as u8; }"
                .to_string(),
            Element::Struct => "x.value /= 2; x.items.push(x.value); \
                                x.items.iter_mut().for_each(|item| *item += 1);"
                .to_string(),
            Element::Enum => format!(
                "match x {{ Way::V0 => *x = {second}, Way::V1(all) if all.len() > 1 => all.clear(), \
                 Way::V1(all) => all.push(1), Way::V2 {{ value, len }} => {{ *value /= 2; \
                 for n in len {{ *n += 1; }} if *value == 0 {{ *x = {value}; }} }} }}"
            ),
            Element::Tuple => "let (n, text) = x; *n /= 2; text.push('y');".to_string(),
            Element::Option => format!(
                "if let Some(all) = x {{ all.push(2); for n in all.iter_mut() {{ *n /= 2; }} }} \
                 else {{ *x = {second}; }}"
            ),
            Element::Watched => "x.value /= 2;".to_string(),
        };
        match self.below(6) {
            0 => format!("*x = {value};"),
            1 => format!(
                "let old = x.clone(); *x = {value}; trace_owned({call}, format!(\"{{old:?}} {{x:?}}\"));"
            ),
            2 => format!("put_in(x, {value});"),
            3 => format!(
                "let mut change = || {{ let old = x.clone(); *x = {value}; turns += 1; \
                 trace_owned({call}, format!(\"{{old:?}} {{turns}}\")); }}; change(); change();"
            ),
            _ => inside,
        }
    }

    fn body_over_places(&mut self, element: Element, pattern: &str) -> String {
        self.calls += 1;
        let call = self.calls;
        let shown = match pattern {
            "x" => "trace_owned(CALL, format!(\"{x:?} {turns}\"));",
            "(at, x)" => "trace_owned(CALL, format!(\"{at} {x:?} {turns}\"));",
            "(x, y)" => "trace_owned(CALL, format!(\"{x:?} {y:?} {turns}\"));",
            _ => "trace_owned(CALL, format!(\"{at} {x:?} {y:?} {turns}\"));",
        };
        let shown = shown.replace("CALL", &call.to_string());
        let exchange = match pattern.contains('y') && self.below(2) == 0 {
            true => "let old = x.clone(); *x = y.clone(); *y = old;",
            false => "",
        };
        let changes = [(); 2].map(|()| self.change_of_place(element));
        let changes = &changes[..1 + self.below(2)];
        let changes: Vec<String> = changes
            .iter()
            .map(|change| format!("{{ {change} }}"))
            .collect();
        format!("turns += 1; {shown} {exchange} {}", changes.join(" "))
    }

    fn loop_over_places(&mut self, element: Element) -> String {
        let row = format!("rows[{}]", self.below(3));
        let places = self.shuffled(&["first", "second", row.as_str()]);
        let [place, other] = [places[0], places[1]];
        let limit = 1 + self.below(3);
        let turn = self.below(4);
        if self.below(6) == 0 {
            let body = self.body_over_places(element, "x");
            let source =
                self.one_of(&["rows[at].iter_mut()", "&mut rows[at][..]", "&mut rows[at]"]);
            return format!(
                "let mut at = {}; for x in {source} {{ at += 1; {body} }} trace_usize(60_007, at);",
                self.below(3)
            );
        }
        if self.below(6) == 0 {
            let body = self.body_over_places(element, "x");
            let row = self.one_of(&[
                "row",
                "row.iter_mut()",
                "&mut row[..]",
                "row.iter_mut().rev()",
            ]);
            let value = self.element_of_vector(element);
            let after = match row {
                "row" => "",
                _ => "row.push(VALUE);",
            };
            let after = after.replace("VALUE", &value);
            return format!(
                "'rows: for (at, row) in rows.iter_mut().enumerate() {{ for x in {row} {{ {body} \
                 if turns % 5 == {turn} {{ continue 'rows; }} if at == {limit} {{ break; }} }} {after} }}"
            );
        }
        let (adapters, pattern) = self.places_given_in_turn();
        let shown = self.closure_over_shown_places(element, pattern);
        let source = match (adapters, shown.as_str()) {
            ("", "") => self.one_of(&[
                "r",
                "&mut *r",
                "r.iter_mut()",
                "&mut r[..]",
                "all_of(r)",
                "lent(r)",
            ]),
            _ => self.one_of(&["r.iter_mut()", "r[..].iter_mut()", "all_of(r).iter_mut()"]),
        };
        let body = self.body_over_places(element, pattern);
        let value = self.element_of_vector(element);
        let (before, leaving, after) = match self.below(5) {
            0 => (
                "",
                format!("if turns % 4 == {turn} {{ break; }}"),
                String::new(),
            ),
            1 => (
                "",
                format!("if turns % 3 == {turn} {{ continue; }} *x = {value};"),
                String::new(),
            ),
            2 if source != "r" => (
                "let mut kept = &mut spare;",
                "kept = x;".to_string(),
                format!("*kept = {value};"),
            ),
            3 if !adapters.contains("other") => (
                "",
                format!("if turns % 2 == {} {{ r = other; break; }}", turn % 2),
                match source {
                    "r" | "all_of(r)" | "lent(r)" => String::new(),
                    _ => format!("r.push({value});"),
                },
            ),
            _ => ("", String::new(), String::new()),
        };
        format!(
            "let mut r = &mut {place}; let other = &mut {other}; {before} \
             for {pattern} in {source}{adapters}{shown} {{ {body} {leaving} }} {after}"
        )
    }

    fn chain_over_places(&mut self, element: Element) -> String {
        let row = format!("rows[{}]", self.below(2));
        let places = self.shuffled(&["first", "second", row.as_str()]);
        let [place, other] = [places[0], places[1]];
        let (adapters, pattern) = self.places_given_in_turn();
        let shown = self.closure_over_shown_places(element, pattern);
        let body = self.body_over_places(element, pattern);
        let limit = self.below(4);
        self.calls += 1;
        let call = self.calls;
        let chain = match self.below(7) {
            0 => format!("{{ SOURCE.for_each(|{pattern}| {{ {body} }}); 7 }}"),
            1 => format!("SOURCE.map(|{pattern}| {{ {body} turns }}).sum::<usize>()"),
            2 => format!("SOURCE.fold(1, |sum, {pattern}| {{ {body} sum * 2 + turns }})"),
            3 => format!(
                "{{ let found = SOURCE.any(|{pattern}| {{ {body} turns % 4 == {limit} }}); if found {{ 1 }} else {{ 2 }} }}"
            ),
            4 => format!(
                "{{ let found = SOURCE.all(|{pattern}| {{ {body} turns % 4 != {limit} }}); if found {{ 1 }} else {{ 2 }} }}"
            ),
            5 => format!(
                "SOURCE.position(|{pattern}| {{ {body} turns % 4 == {limit} }}).unwrap_or(9)"
            ),
            _ => format!(
                "SOURCE.map(|{pattern}| {{ {body} turns }}).filter(|n| n % 3 != {limit}).count()"
            ),
        };
        let source = self.one_of(&[
            "PLACE.iter_mut()",
            "PLACE[..].iter_mut()",
            "all_of(&mut PLACE).iter_mut()",
        ]);
        let source = source.replace("PLACE", place);
        let chain = chain.replace("SOURCE", &format!("{source}{adapters}{shown}"));
        let chain = chain.replace("&mut *other", &format!("&mut {other}"));
        let chain = chain.replace("other.", &format!("{other}."));
        match self.below(4) {
            0 => format!("let number = {chain}; trace_usize({call}, number);"),
            1 => format!(
                "let all = vec![{place}[0].clone(), {{ let number = {chain}; trace_usize({call}, number); \
                 {place}[0].clone() }}, {place}[0].clone()]; trace_owned({call}, format!(\"{{all:?}}\"));"
            ),
            2 => format!(
                "let number = {place}[0].clone(); \
                 if {place}[0] == number && {chain} > {limit} && {place}[0] == number {{ trace_usize({call}, 1); }}"
            ),
            _ => format!(
                "let mut later = || {chain}; let number = later(); trace_usize({call}, number + later());"
            ),
        }
    }

    fn found_place(&mut self, element: Element) -> String {
        let row = format!("rows[{}]", self.below(3));
        let places = self.shuffled(&["first", "second", row.as_str()]);
        let [place, other] = [places[0], places[1]];
        let (adapters, pattern) = self.places_given_in_turn();
        let shown = self.closure_over_shown_places(element, pattern);
        let places = format!("r.iter_mut(){adapters}{shown}");
        self.calls += 1;
        let call = self.calls;
        let turn = self.below(3);
        let traced = format!("trace_owned({call}, format!(\"{{x:?}}\"));");
        let key = "format!(\"{x:?}\").len()";
        let is_from_both_ends = shown.is_empty() && !adapters.contains("chain");
        let is_ordered = match element {
            Element::Byte | Element::Text | Element::String => pattern == "x",
            Element::Float
            | Element::Bytes
            | Element::Struct
            | Element::Enum
            | Element::Tuple
            | Element::Option
            | Element::Watched => false,
        };
        let one = match self.below(8) {
            0 => format!(".nth({turn})"),
            1 => ".last()".to_string(),
            2 => format!(".find(|{pattern}| {{ {traced} {key} > {turn} + 1 }})"),
            3 => format!(".max_by_key(|{pattern}| {{ {traced} {key} }})"),
            4 => format!(".min_by_key(|{pattern}| {{ {traced} {key} }})"),
            5 if is_from_both_ends => ".next_back()".to_string(),
            6 if is_ordered => self.one_of(&[".max()", ".min()"]).to_string(),
            _ => ".next()".to_string(),
        };
        let [body, second] = [(); 2].map(|()| self.body_over_places(element, pattern));
        let inside = match (element, pattern) {
            (Element::Enum, "x") => Some("Some(Way::V1(all))"),
            (Element::Option, "x") => Some("Some(Some(all))"),
            _ => None,
        };
        let none = format!("trace_usize({call}, 0);");
        let step = match (self.below(9), inside) {
            (0 | 1, Some(inside)) => {
                format!("if let {inside} = {places}{one} {{ all.push(3); }} else {{ {none} }}")
            }
            (2, Some(inside)) => format!(
                "let mut left = {places}; let mut kept = left.next(); \
                 while let {inside} = kept {{ kept = left.next(); all.push(4); }} {none}"
            ),
            (0 | 1, None) => {
                format!("if let Some({pattern}) = {places}{one} {{ {body} }} else {{ {none} }}")
            }
            (2 | 3, _) => format!(
                "let mut left = {places}; let mut kept = left.next(); \
                 while let Some({pattern}) = kept {{ kept = left.next(); {body} }}"
            ),
            (4, _) => format!(
                "let mut left = {places}; while let Some({pattern}) = left.next() {{ {body} \
                 if turns % 3 == {turn} {{ break; }} }} if let Some({pattern}) = left{one} {{ {second} }}"
            ),
            (5, _) => format!(
                "match {places}{one} {{ Some({pattern}) if {key} % 3 == {turn} => {{ {body} }} \
                 Some({pattern}) => {{ {second} }} None => {{ {none} }} }}"
            ),
            (6, _) => format!(
                "let found = {places}{one}; if found.is_some() {{ {none} }} \
                 let Some({pattern}) = found else {{ break 'found; }}; {body}"
            ),
            (7, _) => format!(
                "let number = {places}{one}.map(|{pattern}| {{ {body} turns }}); \
                 trace_usize({call}, number.unwrap_or(9));"
            ),
            _ => format!(
                "let mut change = || -> Option<usize> {{ let {pattern} = {places}{one}?; {body} Some(turns) }}; \
                 let number = change(); trace_usize({call}, number.unwrap_or(9));"
            ),
        };
        format!("'found: loop {{ let r = &mut {place}; let other = &mut {other}; {step} break; }}")
    }

    fn compared_place(&mut self, element: Element) -> String {
        let value = self.element_of_vector(element);
        let shared = self.one_of(&["x == &VALUE", "&VALUE != x"]);
        let ordered = self.one_of(&["x < &mut { VALUE }", "&mut { VALUE } <= x"]);
        let compared = match element {
            Element::Text => ordered,
            Element::Byte | Element::Float | Element::String | Element::Tuple => {
                self.one_of(&[shared, ordered])
            }
            Element::Bytes
            | Element::Struct
            | Element::Enum
            | Element::Option
            | Element::Watched => shared,
        };
        compared.replace("VALUE", &value)
    }

    fn closure_over_places(&mut self, element: Element) -> String {
        let row = format!("rows[{}]", self.below(2));
        let places = self.shuffled(&["first", "second", row.as_str()]);
        let [place, other] = [places[0], places[1]];
        self.calls += 1;
        let call = self.calls;
        let compared = self.compared_place(element);
        let changed = match self.below(3) {
            0 => String::new(),
            _ => format!("put_in(x, {});", self.element_of_vector(element)),
        };
        let one = format!(
            "let same = {compared}; trace_owned({call}, format!(\"{{x:?}} {{same}}\")); {changed}"
        );
        let two = self.one_of(&["x == y", "x != y", "y == x"]);
        let two =
            format!("let both = {two}; trace_owned({call}, format!(\"{{y:?}} {{both}}\")); {one}");
        let lent = match element {
            Element::Text => "&mut ",
            _ => self.one_of(&["&mut ", "&"]),
        };
        let places = self.one_of(&["iter_mut()", "iter()"]);
        let run = self.one_of(&[
            "ITEMS.for_each(seen);",
            "let all = ITEMS.map(seen).count(); trace_usize(60_008, all);",
        ]);
        let run = |items: String| run.replace("ITEMS", &items);
        match self.below(7) {
            0 => format!("let seen = |x| {{ {one} }}; seen(&mut {place}[0]);"),
            1 => format!("let x; x = &mut {place}[0]; {one}"),
            2 => format!(
                "let same = |x| x; let x = same(&mut {place}[0]); let mut seen = |y| {{ {two} }}; \
                 seen({lent}{other}[0]);"
            ),
            3 => format!("let seen = |x, y| {{ {two} }}; seen(&mut {place}[0], {lent}{other}[0]);"),
            4 => format!(
                "let seen = |x| {{ {one} }}; {}",
                run(format!("{place}.iter_mut()"))
            ),
            5 => format!(
                "let seen = |(at, x)| {{ trace_usize({call}, at); {one} }}; {}",
                run(format!("{place}.iter_mut().enumerate()"))
            ),
            _ => format!(
                "let seen = |(x, y)| {{ {two} }}; {}",
                run(format!("{place}.iter_mut().zip({other}.{places})"))
            ),
        }
    }

    fn changed_sets(&mut self) -> String {
        let (written, member) = self.one_of(&KEYS_OF_NUMBERS);
        let steps = (0..4 + self.below(8)).map(|_| self.step_of_sets((written, member)));
        let steps: Vec<String> = steps.collect();
        let [counted, wrong, shown] = [(); 3].map(|()| {
            self.calls += 1;
            self.calls
        });
        format!(
            "{{ let mut held: HashSet<{written}> = HashSet::new(); \
             let mut other: HashSet<{written}> = HashSet::new(); \
             let mut groups: HashMap<u8, HashSet<{written}>> = HashMap::new(); {} \
             for number in 0..40u8 {{ let n = number; if !held.insert({member}) {{ other.insert({member}); }} }} \
             trace_usize({counted}, held.len() * 100 + other.len()); \
             let mut order = Vec::new(); for member in &held {{ order.push(member.clone()); }} \
             let mut at = 0usize; let mut wrong = 0usize; \
             for member in held.clone() {{ if order[at] != member {{ wrong += 1; }} at += 1; }} \
             trace_usize({wrong}, wrong); \
             trace_bool({shown}, format!(\"{{held:?}}\") == format!(\"{{:?}}\", held.clone())); }}",
            steps.join(" ")
        )
    }

    fn step_of_sets(&mut self, (written, member): (&str, &str)) -> String {
        let places = ["held", "other", "groups.entry(1).or_default()"];
        let place = self.one_of(&places);
        let (first, second) = self.one_of(&[("held", "other"), ("other", "held")]);
        let numbers = [(); 5].map(|()| self.below(6).to_string()).join(", ");
        let made = format!("{{ let n = {}u8; {member} }}", self.below(6));
        let answer = match self.below(4) {
            0 => format!("{place}.remove(&{made})"),
            1 => format!("{place}.contains(&{made})"),
            _ => format!("{place}.insert({made})"),
        };
        self.calls += 2;
        let (last, call) = (self.calls, self.calls - 1);
        let each = format!(
            "vec![{numbers}].into_iter().map(|n| {{ let n: u8 = n; \
             trace_usize({last}, n as usize); {member} }})"
        );
        match self.below(21) {
            17..=20 => self.operation_of_sets((first, second), &made, [call, last]),
            11 => {
                let target = self.one_of(&[first, "groups.entry(1).or_default()"]);
                let added = [
                    each.clone(),
                    format!("{each}.collect::<HashSet<_>>()"),
                    format!("{second}.clone()"),
                    format!("{second}.iter().cloned()"),
                    format!("{second}.iter().filter(|member| **member != {made}).cloned()"),
                    format!("vec![{made}, {made}]"),
                    format!("{{ {second}.insert({made}); {second}.clone() }}"),
                ];
                let added = &added[self.below(added.len())];
                format!("{target}.extend({added}); trace_usize({call}, {target}.len());")
            }
            12 => format!(
                "trace_usize({call}, {second}.len() * 100 \
                 + {{ {first}.extend({each}); {second}.extend({first}.clone()); {first}.len() * 10 }} \
                 + {second}.len());"
            ),
            13 => format!(
                "{first} = {each}.chain({second}.iter().cloned()).collect(); \
                 trace_usize({call}, {first}.len());"
            ),
            14 => format!(
                "if let Some(all) = {each}.map(|member| if member == {made} {{ None }} \
                 else {{ Some(member) }}).collect::<Option<HashSet<_>>>() {{ \
                 trace_usize({call}, all.len()); {first}.extend(all); }}"
            ),
            15 => format!(
                "{{ let mut named: HashMap<{written}, usize> = HashMap::new(); \
                 named.extend({each}.enumerate().map(|(at, member)| (member, at))); \
                 named.extend(vec![({made}, 7), ({made}, 8)]); \
                 let earlier = named.clone(); named.extend({second}.iter().map(|member| (member.clone(), 9))); \
                 trace_usize({call}, named.len() * 10 + named[&{made}] + earlier[&{made}]); \
                 named.extend(earlier); trace_usize({last}, named[&{made}]); }}"
            ),
            16 => format!(
                "trace_usize({call}, {first}.iter().filter(|member| **member != {made}).count() * 100 \
                 + {first}.iter().enumerate().map(|(at, _)| at).sum::<usize>());"
            ),
            0 => format!("{answer};"),
            9 => format!(
                "{{ let mut runs = 0usize; {place}.retain(|member| {{ runs += 1; \
                 trace_usize({call}, runs); *member != {made} }}); trace_usize({last}, runs); }}"
            ),
            10 => format!(
                "groups.entry(1).and_modify(|held| {{ held.retain(|member| *member != {made}); \
                 trace_usize({call}, held.len()); }}).or_default().insert({made});"
            ),
            1 => format!("trace_bool({call}, {answer});"),
            2 => format!(
                "if {answer} {{ trace_usize({call}, {place}.len()); }} else {{ {first}.clear(); }}"
            ),
            3 => {
                let operator = self.one_of(&["&&", "||", "==", "&"]);
                format!("trace_bool({call}, {answer} {operator} {second}.insert({made}));")
            }
            4 => format!(
                "trace_usize({call}, vec![{numbers}].iter().filter(|n| {{ let n: u8 = **n; \
                 {place}.insert({member}) }}).count());"
            ),
            5 => format!(
                "for member in &{first} {{ {second}.insert(member.clone()); }} \
                 trace_usize({call}, {second}.len());"
            ),
            6 => format!(
                "{first} = {second}.clone(); {second}.insert({made}); \
                 trace_bool({call}, {first} == {second});"
            ),
            7 => format!(
                "{{ let mut add = |n: u8| {place}.insert({member}); \
                 trace_bool({call}, add(1)); trace_bool({last}, add(1)); }}"
            ),
            _ => format!(
                "for n in vec![{numbers}] {{ let n: u8 = n; while !{first}.remove(&{member}) {{ \
                 {first}.insert({member}); trace_usize({call}, {first}.len()); }} }}"
            ),
        }
    }

    fn operation_of_sets(
        &mut self,
        (first, second): (&str, &str),
        made: &str,
        [call, last]: [usize; 2],
    ) -> String {
        let (operator, method) = self.one_of(&[
            ("|", "union"),
            ("&", "intersection"),
            ("-", "difference"),
            ("^", "symmetric_difference"),
        ]);
        let other = self.one_of(&["|", "&", "-", "^"]);
        let sides = [
            format!("&{first}"),
            format!("&{second}"),
            format!("&(&{first} {other} &{second})"),
            format!(
                "&{{ let mut made = HashSet::new(); made.insert({made}); \
                 trace_usize({last}, made.len()); made }}"
            ),
        ];
        let right = &sides[self.below(sides.len())];
        let left = match self.below(5) {
            4 => "&*groups.entry(1).or_default()",
            side => &sides[side],
        };
        match self.below(7) {
            0 => format!("trace_usize({call}, ({left} {operator} {right}).len());"),
            1 => {
                format!("{first} = {left} {operator} {right}; trace_usize({call}, {first}.len());")
            }
            2 => format!(
                "trace_usize({call}, ({left}).{method}({right})\
                 .filter(|member| **member != {made}).count());"
            ),
            3 => {
                let relation = self.one_of(&["is_subset", "is_superset", "is_disjoint"]);
                format!("trace_bool({call}, ({left}).{relation}({right}));")
            }
            4 => format!(
                "{{ let mut new = 0usize; for member in {first}.{method}(&{second}) {{ \
                 if groups.entry(1).or_default().insert(member.clone()) {{ new += 1; }} }} \
                 trace_usize({call}, new); }}"
            ),
            5 => format!(
                "let gathered: Vec<_> = ({left}).{method}({right}).cloned().collect(); \
                 {first}.extend(gathered); trace_usize({call}, {first}.len());"
            ),
            _ => format!(
                "trace_bool({call}, ({left} {operator} {right}) \
                 == ({left}).{method}({right}).cloned().collect::<HashSet<_>>());"
            ),
        }
    }

    fn orders_of_maps(&mut self) -> String {
        let (of_key, key) = self.one_of(&KEYS_OF_NUMBERS);
        let (of_value, value) = self.one_of(&[
            ("u8", "n"),
            ("Vec<u8>", "vec![n, 1]"),
            ("Option<String>", "Some(n.to_string())"),
        ]);
        let size = 20 + self.below(60);
        let changes = (0..self.below(4)).map(|_| {
            let n = self.below(100);
            match self.below(6) {
                5 => "{ let other = held.clone(); held.extend(other.iter()\
                     .map(|(key, value)| (key.clone(), value.clone()))); }"
                    .to_string(),
                0 => format!("{{ let n = {n}u8; held.remove(&{key}); }}"),
                1 => format!("held.extend((0..{n}u8).map(|n| ({key}, {value})));"),
                2 => format!("held.extend(vec![{{ let n = {n}u8; ({key}, {value}) }}]);"),
                3 => "{ let other = held.clone(); held.extend(other); }".to_string(),
                _ => format!("{{ let n = {n}u8; held.insert({key}, {value}); }}"),
            }
        });
        let changes: String = changes.collect();
        let removals = (0..self.below(3)).map(|_| {
            let n = self.below(size);
            let removal = self.one_of(&[
                "held.remove(&removed);",
                "let mut at = 0usize; held.retain(|key, _| { let is_next = *key == keys[at]; \
                 at += 1; is_next && *key != removed });",
            ]);
            format!(
                "{{ let n = {n}u8; let removed = {key}; {removal} \
                 keys.retain(|key| *key != removed); }}"
            )
        });
        let removals: String = removals.collect();
        let keys = self.one_of(&[
            "let mut keys = Vec::new(); for (key, _) in &held { keys.push(key.clone()); }",
            "let mut keys = Vec::new(); for key in held.keys() { keys.push(key.clone()); }",
            "let mut keys = Vec::new(); keys.extend(held.keys().cloned());",
        ]);
        let last = 10 + self.below(5);
        let values = match self.below(8) {
            4 => "held.values().cloned().collect::<Vec<_>>()".to_string(),
            5 => "held.iter().map(|(_, value)| value.clone()).collect::<Vec<_>>()".to_string(),
            6 => "{ let mut values = Vec::new(); \
                 for value in held.values() { values.push(value.clone()); } values }"
                .to_string(),
            7 => "{ let mut values = Vec::new(); for (key, value) in held.iter() { \
                 if held[key] == *value { values.push(value.clone()); } } values }"
                .to_string(),
            0 => "values_in(&held)".to_string(),
            1 => "{ let mut values = Vec::new(); \
                 for (_, value) in held.clone() { values.push(value); } values }"
                .to_string(),
            2 => "{ let other = held.clone(); let mut values = Vec::new(); \
                 for entry in &other { values.push(entry.1.clone()); } values }"
                .to_string(),
            _ => format!(
                "{{ let mut values = Vec::new(); for (_, value) in &held {{ \
                 if values.len() == {last} {{ break; }} values.push(value.clone()); }} values }}"
            ),
        };
        let form = self.one_of(&["?", "#?"]);
        let made = [
            format!("(0..{size}u8).map(|n| ({key}, {value})).collect()"),
            format!(
                "{{ let mut made = HashMap::new(); \
                 for n in 0..{size}u8 {{ made.insert({key}, {value}); }} made }}"
            ),
        ];
        let made = &made[self.below(made.len())];
        let [length, wrong, shown] = [(); 3].map(|()| {
            self.calls += 1;
            self.calls
        });
        format!(
            "{{ let mut held: HashMap<{of_key}, {of_value}> = {made}; {changes} \
             {keys} {removals} let values = {values}; trace_usize({length}, values.len()); \
             let mut wrong = 0usize; for at in 0..values.len() {{ \
             if held[&keys[at]] != values[at] {{ wrong += 1; }} }} trace_usize({wrong}, wrong); \
             trace_bool({shown}, format!(\"{{held:{form}}}\") == format!(\"{{:{form}}}\", held.clone())); }}"
        )
    }

    fn parsed_text(&mut self) -> String {
        let integers = [
            "u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64", "usize", "isize",
        ];
        let others = ["f32", "f64", "f32", "f64", "bool"];
        let is_integer = self.below(2) == 0;
        let ty = match is_integer {
            true => self.one_of(&integers),
            false => self.one_of(&others),
        };
        let text = self.text_to_parse(ty);
        self.calls += 1;
        let call = self.calls;
        let shown = |value: &str| format!("trace_owned({call}, format!(\"{{:?}}\", {value}))");
        match self.below(if is_integer { 7 } else { 5 }) {
            0 => format!("{};", shown(&format!("{text}.parse::<{ty}>()"))),
            1 => format!(
                "match {text}.parse::<{ty}>() {{ Ok(n) => {}, \
                 Err(e) => trace_owned({call}, format!(\"{{e:>45}} {{e:?}}\")) }};",
                shown("n")
            ),
            2 => format!(
                "if let Ok(n) = {text}.parse() {{ let n: {ty} = n; {}; }}",
                shown("n")
            ),
            3 => {
                let more = [(); 3].map(|()| self.text_to_parse(ty));
                format!(
                    "{{ let texts = vec![{text}, {}]; \
                     let found: Vec<{ty}> = texts.iter().filter_map(|text| text.parse().ok()).collect(); {}; }}",
                    more.join(", "),
                    shown("found")
                )
            }
            4 => {
                let other = self.text_to_parse(ty);
                format!(
                    "{{ let sought = |text: &str| -> Result<({ty}, {ty}), String> {{ \
                     let first = text.parse().map_err(|e: {error}| e.to_string())?; \
                     Ok((first, {other}.parse().map_err(|e: {error}| format!(\"{{e:?}}\"))?)) }}; {}; }}",
                    shown(&format!("sought({text})")),
                    error = match ty {
                        "bool" => "std::str::ParseBoolError",
                        _ if is_integer => "std::num::ParseIntError",
                        _ => "std::num::ParseFloatError",
                    }
                )
            }
            5 => format!(
                "{};",
                shown(&format!("{text}.parse::<{ty}>().unwrap_or(7)"))
            ),
            _ => {
                let kind = self.one_of(&["Empty", "InvalidDigit", "PosOverflow", "NegOverflow"]);
                let is_kind = format!("e.kind() == &std::num::IntErrorKind::{kind}");
                format!(
                    "{};",
                    shown(&format!(
                        "match {text}.parse::<{ty}>() {{ Ok(_) => false, Err(e) => {is_kind} }}"
                    ))
                )
            }
        }
    }

    fn text_to_parse(&mut self, ty: &str) -> String {
        if ty == "bool" {
            let texts = ["\"true\"", "\"false\"", "\"\"", "\"True\"", "\" true\""];
            return self.one_of(&texts).to_string();
        }
        let sign = self.one_of(&["", "", "", "-", "-", "+", "--"]);
        let digits = match self.below(4) {
            0 => {
                let bits = self.one_of(&[7, 8, 15, 16, 31, 32, 63, 64]);
                let near = (1u128 << bits) + self.below(4) as u128 - 2;
                near.to_string()
            }
            _ => {
                let count = self.below(6);
                let digits = (0..count).map(|_| self.one_of(&["0", "1", "2", "5", "9"]));
                digits.collect()
            }
        };
        let is_float = ty.starts_with('f');
        let behind = match self.below(if is_float { 8 } else { 14 }) {
            0 => ".",
            1 => ".5",
            2 => ".0625e3",
            3 => "e-45",
            4 => "E+38",
            5 => self.one_of(&["x", "e", "_1", " ", "é", "٣"]),
            6 if is_float => self.one_of(&["nan", "inf", "Infinity", "0x1p1"]),
            _ => "",
        };
        format!("\"{sign}{digits}{behind}\"")
    }

    fn changed_entries(&mut self, scope: &Scope) -> String {
        let maps = COLLECTIONS.iter().enumerate();
        let maps = maps.filter_map(|(id, collection)| match collection {
            Collection::Map(key, value) => Some((id, *key, *value)),
            Collection::Vec(_) | Collection::Set(_) => None,
        });
        let maps: Vec<(usize, Type, Type)> = maps.collect();
        let (id, key, value) = self.one_of(&maps);
        let (ty, inside) = (Type::Collection(id), Type::Collection(OF_COUNTS));
        let steps = (0..3 + self.below(6)).map(|_| {
            let change = match self.below(11) {
                8 => self.taken_entries((key, value), "whole"),
                9 | 10 => self.values_in_turn((key, value), "whole"),
                0 => self.entry_beside_a_break(scope),
                5 | 6 => self.counted_modifications((key, value), "whole"),
                7 => self.retained_entries((key, value), "whole"),
                1 => {
                    let outer = self.key(Type::U8, scope, 1);
                    let place = format!("nested.entry({outer}).or_default()");
                    self.change_of_entry((Type::String, Type::U8), &place, scope, 1)
                }
                _ => self.change_of_entry((key, value), "whole", scope, 1),
            };
            self.calls += 2;
            let (last, name) = (self.calls, ty.in_names());
            format!(
                "{change}; trace_{name}({}, whole.clone()); trace_usize({last}, counts.len());",
                last - 1
            )
        });
        let steps: Vec<String> = steps.collect();
        self.calls += 2;
        let (last, name) = (self.calls, inside.in_names());
        format!(
            "{{ let mut whole: {} = HashMap::new(); let mut counts: {} = HashMap::new(); \
             let mut nested: HashMap<u8, {}> = HashMap::new(); {} \
             trace_{name}({}, counts); trace_{name}({last}, nested.entry(0).or_default().clone()); }}",
            ty.in_rust(),
            inside.in_rust(),
            inside.in_rust(),
            steps.join(" "),
            last - 1
        )
    }

    fn counted_modifications(&mut self, (key, value): (Type, Type), place: &str) -> String {
        let typed = Literals::TypedByContext;
        let scope = &Scope::new();
        let sought = self.key(key, scope, 0);
        let sought = match self.below(2) {
            0 => sought,
            _ => format!("{{ runs += 20; {sought} }}"),
        };
        let more = self.modifying(value, "runs *= 2; ");
        let modified = [self.modifying(value, "runs += 1; "), more];
        let modified = modified[..1 + self.below(2)].concat();
        let entry = format!("{place}.entry({sought}){modified}");
        let made = self.leaf(value, typed, scope);
        let ended = match self.below(3) {
            0 => format!("{entry}.or_default()"),
            1 => format!("{entry}.or_insert({{ runs += 3; {made} }})"),
            _ => format!("{entry}.or_insert_with(|| {{ runs += 3; {made} }})"),
        };
        self.calls += 1;
        let (call, sought) = (self.calls, self.leaf(value, typed, scope));
        let used = match self.below(5) {
            0 => format!("{entry};"),
            1 => format!("trace_usize({call}, runs + {{ {ended}; runs }} * 1000 + runs);"),
            2 => format!("trace_usize({call}, {{ {entry}; runs }} + runs);"),
            3 => format!(
                "trace_bool({call}, runs < 1 && *{ended} != {sought} && runs % 2 == 0 || runs > 20);"
            ),
            _ => format!(
                "let start = 0; match start {{ 0 if *{ended} == {sought} => {{}} 0 if runs > 2 => {{ runs += 100; }} _ => {{}} }}"
            ),
        };
        self.calls += 1;
        let last = self.calls;
        format!("{{ let mut runs = 0usize; {used} trace_usize({last}, runs); }}")
    }

    fn retained_entries(&mut self, (key, value): (Type, Type), place: &str) -> String {
        let typed = Literals::TypedByContext;
        let scope = &Scope::new();
        let sought = self.key(key, scope, 0);
        let made = self.leaf(value, typed, scope);
        let operator = self.one_of(&["==", "!="]);
        let kept = format!("*key {operator} {sought}");
        self.calls += 3;
        let (last, name, of_key) = (self.calls, value.in_names(), key.in_names());
        let (call, before) = (last - 1, last - 2);
        let retained = match self.below(3) {
            0 => format!(
                "{place}.retain(|key, held| {{ runs += 1; trace_usize({call}, runs); \
                 if {kept} {{ *held = {made}; }} {kept} }});"
            ),
            1 => format!(
                "{place}.retain(|key, _| {{ runs += 1; trace_usize({call}, runs); {kept} }});"
            ),
            _ => {
                let change = self.change_of_value(value, "held", scope, 0);
                format!(
                    "{place}.clear(); {place}.insert({sought}, {made}); \
                     {place}.retain(|key, held| {{ runs += 1; trace_{of_key}({before}, key.clone()); \
                     {change}; trace_{name}({call}, held.clone()); {kept} }});"
                )
            }
        };
        format!("{{ let mut runs = 0usize; {retained} trace_usize({last}, runs); }}")
    }

    fn taken_entries(&mut self, (key, value): (Type, Type), place: &str) -> String {
        let typed = Literals::TypedByContext;
        let scope = &Scope::new();
        let sought = self.key(key, scope, 0);
        let made = self.leaf(value, typed, scope);
        self.calls += 3;
        let (last, name, of_key) = (self.calls, value.in_names(), key.in_names());
        let (call, before) = (last - 1, last - 2);
        let entries = self.one_of(&["PLACE.drain()", "PLACE.clone().into_iter()"]);
        let entries = entries.replace("PLACE", place);
        let taken = match self.below(7) {
            0 => format!("{entries};"),
            1 => format!("trace_bool({call}, {entries}.next().is_some());"),
            2 => format!("trace_usize({call}, {entries}.take(1).count());"),
            3 => format!(
                "trace_usize({call}, {entries}.filter(|(key, held)| *key == {sought} || *held == {made}).count());"
            ),
            4 => format!(
                "for (key, mut held) in {entries} {{ if key == {sought} {{ trace_{of_key}({before}, key); \
                 let inside = &mut held; {}; trace_{name}({call}, held); break; }} }}",
                self.change_of_value(value, "inside", scope, 0)
            ),
            5 => format!(
                "trace_bool({call}, {place}.clone().into_keys().any(|key| key == {sought}));"
            ),
            _ => format!(
                "for held in {place}.clone().into_values() {{ if held == {made} {{ trace_{name}({call}, held); break; }} }}"
            ),
        };
        format!("{{ {taken} trace_usize({last}, {place}.len()); }}")
    }

    fn values_in_turn(&mut self, (key, value): (Type, Type), place: &str) -> String {
        let typed = Literals::TypedByContext;
        let scope = &Scope::new();
        let sought = self.key(key, scope, 0);
        let made = self.leaf(value, typed, scope);
        self.calls += 2;
        let (last, name) = (self.calls, value.in_names());
        let call = last - 1;
        let change = self.change_of_value(value, "held", scope, 0);
        let shown = format!("trace_{name}({call}, held.clone());");
        let entries = self.one_of(&["PLACE.iter_mut()", "&mut PLACE", "(&mut PLACE).into_iter()"]);
        let entries = entries.replace("PLACE", place);
        let alone = format!("{place}.clear(); {place}.insert({sought}, {made});");
        let changed = match self.below(6) {
            0 => format!(
                "for (key, held) in {entries} {{ if *key != {sought} {{ continue; }} {change}; {shown} break; }}"
            ),
            1 => format!(
                "for (_, held) in {entries} {{ runs += 1; if runs > 9 {{ break; }} *held = {made}; }}"
            ),
            2 => format!(
                "{alone} for held in {place}.values_mut() {{ runs += 1; {change}; {shown} }}"
            ),
            3 => format!(
                "{alone} for held in {place}.values_mut() {{ let mut change = || {{ {change}; runs += 1; }}; \
                 change(); change(); {shown} }}"
            ),
            4 => format!(
                "{alone} {place}.values_mut().for_each(|held| {{ runs += 1; {change}; {shown} }});"
            ),
            _ => format!(
                "{place}.iter_mut().for_each(|(key, held)| {{ runs += 1; if *key == {sought} {{ return; }} *held = {made}; }});"
            ),
        };
        format!("{{ let mut runs = 0usize; {changed} trace_usize({last}, runs); }}")
    }

    fn entry_beside_a_break(&mut self, scope: &Scope) -> String {
        let typed = Literals::TypedByContext;
        let key = self.leaf(Type::String, typed, scope);
        let [made, value] = [(); 2].map(|()| self.leaf(Type::U8, typed, scope));
        let condition = self.leaf(Type::Bool, typed, scope);
        let entry = format!("counts.entry({key}).or_insert({made})");
        let operator = self.one_of(&["=", "|=", "|= &"]);
        format!(
            "loop {{ *{entry} {operator} (if {condition} {{ break }} else {{ {value} }}); break; }}"
        )
    }

    fn changed_vectors(&mut self, scope: &Scope) -> String {
        let start = variables(scope, Type::U8).pop().unwrap_or("3u8");
        let element = self.one_of(&Element::ALL);
        let values = [(); 8].map(|()| self.element_of_vector(element));
        let [first, second, third, fourth, fifth, sixth, seventh, eighth] = values;
        let steps = (0..3 + self.below(6)).map(|_| {
            let step = self.step_of_vectors(element);
            self.calls += 1;
            let call = self.calls;
            format!("{step} trace_owned({call}, format!(\"{{first:?}} {{second:?}} {{rows:?}}\"));")
        });
        let steps: Vec<String> = steps.collect();
        let written = element.in_rust();
        format!(
            "{{ let start = {start}; let mut count = 0; \
             let mut first: Vec<{written}> = vec![{first}, {second}, {third}]; \
             let mut second: Vec<{written}> = Vec::with_capacity(8); second.push({fourth}); \
             let mut rows: Vec<Vec<{written}>> = vec![vec![{fifth}, {sixth}], vec![{seventh}], \
             vec![{eighth}]]; {} trace_usize(60_004, count); }}",
            steps.join(" ")
        )
    }

    fn element_of_vector(&mut self, element: Element) -> String {
        self.calls += 1;
        let call = self.calls;
        let number = self.below(4);
        let byte = match self.below(3) {
            0 => format!("trace_u8({call}, {number})"),
            1 => "start".to_string(),
            _ => number.to_string(),
        };
        let text = self.one_of(&TEXTS);
        match element {
            Element::Byte => byte,
            Element::Float => self.one_of(&["1.5", "-0.0", "0.0", "f64::NAN"]).to_string(),
            Element::Text => text.to_string(),
            Element::String => format!("{text}.to_string()"),
            Element::Bytes => format!("vec![1, {byte}]"),
            Element::Struct => format!("Held {{ value: {byte}, items: vec![{number}] }}"),
            Element::Enum => match self.below(3) {
                0 => "Way::V0".to_string(),
                1 => format!("Way::V1(vec![{byte}])"),
                _ => format!("Way::V2 {{ value: {byte}, len: vec![{number}] }}"),
            },
            Element::Tuple => format!("({byte}, {text}.to_string())"),
            Element::Option => match self.below(2) {
                0 => "None".to_string(),
                _ => format!("Some(vec![{byte}])"),
            },
            Element::Watched => format!("Watched {{ value: {byte} }}"),
        }
    }

    fn step_of_vectors(&mut self, element: Element) -> String {
        self.calls += 1;
        let call = self.calls;
        let row = self.below(2);
        let traced = format!("rows[trace_usize({call}, {row})]");
        let places = self.shuffled(&["first", "second", traced.as_str()]);
        let [place, other] = [places[0], places[1]];
        self.calls += 1;
        let call = self.calls;
        let index = match self.below(12) {
            0..=2 => "0".to_string(),
            3..=5 => "len / 2".to_string(),
            6..=8 => "(len.max(1) - 1)".to_string(),
            9 => "len".to_string(),
            10 => "start as usize % (len + 1)".to_string(),
            _ => "len + 1".to_string(),
        };
        let index = match self.below(2) {
            0 => index,
            _ => format!("trace_usize({call}, {index})"),
        };
        let name = self.one_of(&["first", "second"]);
        let value = self.element_of_vector(element);
        let more = self.element_of_vector(element);
        self.calls += 1;
        let call = self.calls;
        let step = match self.below(28) {
            0 | 1 => format!("{place}.insert({index}, {value});"),
            2 => format!("{place}.push({value});"),
            3 | 4 => format!(
                "if len > 0 {{ let taken = {place}.remove({index}); \
                 trace_owned({call}, format!(\"{{taken:?}}\")); {other}.push(taken); }}"
            ),
            5 => format!(
                "if len > 0 {{ let taken = {place}.swap_remove({index}); {other}.insert(0, taken); }}"
            ),
            6 => format!(
                "match {place}.pop() {{ Some(taken) => {{ {other}.push(taken); }} None => {{}} }}"
            ),
            7 => format!("if len > 0 {{ {place}.swap(({index}) % len, len / 2); }}"),
            8 => format!("{place}.reverse();"),
            9 | 10 => format!("{place}.truncate({index}); {place}.push({value});"),
            11 => format!(
                "{place}.clear(); {place}.append(&mut {other}); {place}.push({value}); \
                 {other}.push({more});"
            ),
            12 => format!(
                "{place}.retain(|_| {{ count += 1; trace_usize({call}, count) % 3 != {row} }});"
            ),
            13 => format!("{place}.retain(|value| *value != {value});"),
            14 => format!("{place}.extend({other}.clone());"),
            15 => format!("{place}.extend({other}.iter().cloned());"),
            16 => match element {
                Element::Byte => format!("{place}.extend(start / 100..=trace_u8({call}, 3));"),
                _ => format!("{place}.extend(vec![{value}, {more}]);"),
            },
            17 => format!("{place}.extend_from_slice(&{other}); {other}.push({value});"),
            18 | 19 => {
                format!(
                    "{place}.append(&mut {other}); {place}.push({value}); {other}.push({more});"
                )
            }
            20 => format!("rows.push({name}); {name} = vec![{value}];"),
            21 => format!("if rows.len() > 2 {{ {name} = rows.remove({row}); }}"),
            22 => format!("rows.insert({row}, {name}.to_vec()); {name}.push({value});"),
            23 => format!("{name} = rows.concat(); {name}.truncate(9);"),
            24 => format!("{name} = rows.join(&{value}); {name}.truncate(9);"),
            25 => "rows.extend_from_slice(&rows.clone()); rows.truncate(4); rows.reverse();"
                .to_string(),
            26 => format!(
                "trace_bool({call}, {place}.contains(&{value})); \
                 if len > 0 {{ trace_bool({call}, {other}.contains(&{place}[({index}) % len])); }}"
            ),
            _ => match element {
                Element::Text | Element::String => {
                    format!("trace_owned({call}, {place}.join(\", \") + &{other}.concat());")
                }
                _ => format!(
                    "trace_owned({call}, format!(\"{{:?}} {{:?}}\", {place}.first(), {other}.last()));"
                ),
            },
        };
        format!("let len = {place}.len(); {step}")
    }

    fn changed_texts(&mut self, scope: &Scope) -> String {
        let start = variables(scope, Type::U8).pop().unwrap_or("3u8");
        let texts = [(); 5].map(|()| self.text_of_pieces());
        let [first, second, third, fourth, fifth] = texts;
        let steps = (0..4 + self.below(6)).map(|_| {
            let step = self.step_of_texts();
            self.calls += 1;
            let call = self.calls;
            format!(
                "{step} trace_owned({call}, format!(\"{{first:?}} {{boxed:?}} {{words:?}} {{maybe:?}}\"));"
            )
        });
        let steps: Vec<String> = steps.collect();
        format!(
            "{{ let start = {start}; let mut count = 0; let mut first = {first}.to_owned(); \
             let mut boxed = Box::new({second}.to_owned()); \
             let mut words = vec![{third}.to_owned(), {fourth}.to_owned()]; \
             let mut maybe = Some({fifth}.to_owned()); {} trace_usize(60_005, count); }}",
            steps.join(" ")
        )
    }

    fn text_of_pieces(&mut self) -> String {
        let count = self.below(7);
        let pieces = (0..count).map(|_| {
            self.one_of(&[
                "a",
                "b",
                "K",
                "é",
                "値",
                "😀",
                "ſ",
                "\\u{212a}",
                ",",
                " ",
                "\\n",
                "\\r",
                "7",
                "Σ",
                "\\u{a0}",
            ])
        });
        format!("\"{}\"", pieces.collect::<String>())
    }

    fn step_of_texts(&mut self) -> String {
        self.calls += 1;
        let call = self.calls;
        let word = self.below(2);
        let word = format!("words[trace_usize({call}, {word})]");
        let places = self.shuffled(&["first", "boxed", word.as_str(), "found"]);
        let [place, other] = [places[0], places[1]];
        let other = match other {
            "found" => "first",
            other => other,
        };
        let target = match place {
            "found" | "first" => place.to_string(),
            _ if self.below(3) == 0 => format!("(&mut {place})"),
            _ => place.to_string(),
        };
        self.calls += 1;
        let call = self.calls;
        let index = match self.below(16) {
            0..=2 => "0",
            3..=5 => "size",
            6..=10 => "near",
            11 | 12 => "near + 1",
            13 => "size + 1",
            14 => "start as usize",
            _ => "usize::MAX",
        };
        let index = match self.below(3) {
            0 => format!("trace_usize({call}, {index})"),
            1 => format!("{{ count += 1; {index} }}"),
            _ => index.to_string(),
        };
        self.calls += 1;
        let call = self.calls;
        let piece = self.text_of_pieces();
        let character = match self.below(3) {
            0 => "taken.unwrap_or('é')".to_string(),
            1 => format!("trace_char({call}, {})", self.one_of(&CHARACTERS)),
            _ => self
                .one_of(&["'x'", "'値'", "'\\u{a0}'", "'K'"])
                .to_string(),
        };
        let method = self.one_of(&["trim", "trim_start", "trim_end", "as_str"]);
        let case = self.one_of(&["uppercase", "lowercase"]);
        let count = self.below(4);
        let compared = self.one_of(&["az", "AZ", "a["]);
        let step = match self.below(19) {
            0 | 1 => format!("{target}.insert({index}, {character});"),
            2 | 3 => format!("{target}.insert_str({index}, {piece});"),
            4 => format!("{target}.insert_str({index}, &{other}.clone());"),
            5 | 6 => format!("if size > 0 {{ trace_char({call}, {target}.remove({index})); }}"),
            7 => format!(
                "trace_owned({call}, format!(\"{{:?}}\", ({target}.len(), {target}.pop(), {target}.len())));"
            ),
            8 | 18 => format!("{target}.truncate({index});"),
            9 => format!("{target}.make_ascii_{case}();"),
            10 => format!("trace_owned({call}, {place}.{method}().to_owned() + \"|\");"),
            11 => format!(
                "trace_owned({call}, {place}[near..].{method}().repeat({count}));",
                method = self.one_of(&["trim", "trim_start", "trim_end"])
            ),
            12 => format!(
                "trace_bool({call}, {place}.eq_ignore_ascii_case(&{other}.to_ascii_{case}()) == {place}.is_ascii());"
            ),
            13 => format!(
                "trace_bool({call}, ({place}.as_str().to_owned() + \"aZ\").to_ascii_{case}() \
                 .eq_ignore_ascii_case(&({place}.as_str().to_owned() + \"{compared}\")));"
            ),
            14 => format!(
                "let mut bytes = {place}.clone().into_bytes(); bytes.push({count}); \
                 for byte in {place}.as_bytes() {{ if *byte > 127 {{ count += 1; }} }} \
                 trace_owned({call}, format!(\"{{bytes:?}}\"));"
            ),
            15 => format!("trace_bool({call}, {place}.is_char_boundary({index}));"),
            16 => format!("trace_bool({call}, {place}.as_bytes() == {other}.trim().as_bytes());"),
            _ => format!("trace_owned({call}, {piece}.repeat(size % 5));"),
        };
        let measured = format!(
            "let mut copy = {place}.clone(); let taken = copy.pop(); let size = {place}.len(); \
             let mut near = start as usize % (size + 1); \
             while !{place}.is_char_boundary(near) {{ near -= 1; }} {step}"
        );
        match place {
            "found" => format!("if let Some(ref mut found) = maybe {{ {measured} }}"),
            _ => measured,
        }
    }

    fn searched_texts(&mut self, scope: &Scope) -> String {
        let start = variables(scope, Type::U8).pop().unwrap_or("3u8");
        let texts = [(); 3].map(|()| self.text_of_letters(9));
        let [first, second, third] = texts;
        let sought = self.text_of_letters(2);
        let steps = (0..5 + self.below(6)).map(|_| self.search_of_texts());
        let steps: Vec<String> = steps.collect();
        format!(
            "{{ let start = {start}; let mut count = 0; let mut first = {first}.to_owned(); \
             let mut words = vec![{second}, {third}]; let sought = {sought}.to_owned(); \
             let mut set = vec!['é', 'b']; {} trace_usize(60_006, count); }}",
            steps.join(" ")
        )
    }

    fn text_of_letters(&mut self, longest: usize) -> String {
        let count = self.below(longest + 1);
        let letters = (0..count).map(|_| self.one_of(&["a", "a", "b", "é", ",", " "]));
        format!("\"{}\"", letters.collect::<String>())
    }

    fn search_of_texts(&mut self) -> String {
        self.calls += 2;
        let [call, other_call] = [self.calls - 1, self.calls];
        let word = self.below(2);
        let traced_word = format!("words[trace_usize({call}, {word})]");
        let text = self.one_of(&["first", "words[0]", "words[1]", &traced_word]);
        let text = match self.below(4) {
            0 => format!("{text}.trim()"),
            1 => format!("{text}.to_owned()"),
            _ => text.to_string(),
        };
        let method = self.one_of(&[
            "contains",
            "find",
            "rfind",
            "starts_with",
            "ends_with",
            "strip_prefix",
            "strip_suffix",
            "split_once",
            "rsplit_once",
            "replace",
            "trim_matches",
            "trim_start_matches",
            "trim_end_matches",
        ]);
        let letter = self.one_of(&["'a'", "'b'", "'é'", "','", "' '"]);
        let forms = match method {
            "trim_matches" => 7,
            _ => 10,
        };
        let pattern = self.sought_in_texts(letter, forms, other_call);
        let with = match method {
            "replace" => self.one_of(&[", \"\"", ", \"-a\"", ", &sought"]),
            _ => "",
        };
        let changed = match self.below(4) {
            0 => format!("words[{word}] = \"{}\";", self.one_of(&["a b", ",é,", ""])),
            1 => format!("first = first.replace({letter}, \"ab\");"),
            2 => format!("set[start as usize % 2] = {letter};"),
            _ => String::new(),
        };
        self.calls += 1;
        let call = self.calls;
        format!(
            "trace_owned({call}, format!(\"{{:?}}\", (count, {text}.{method}({pattern}{with}), count))); {changed}"
        )
    }

    fn sought_in_texts(&mut self, letter: &str, forms: usize, call: usize) -> String {
        match self.below(forms) {
            0 => letter.to_string(),
            1 => format!("{{ count += 1; {letter} }}"),
            2 => format!("&set[start as usize % {}..]", 1 + self.below(3)),
            3 => format!("|c| trace_char({call}, c) == {letter}"),
            4 => format!("|c| {{ count += 1; c != {letter} || count % 3 == 0 }}"),
            5 => format!("{{ count += 1; |c| trace_bool({call}, c < {letter}) }}"),
            6 => "char::is_alphabetic".to_string(),
            7 => self.text_of_letters(2),
            8 => "&sought".to_string(),
            _ => format!("trace_owned({call}, sought.clone()).as_str()"),
        }
    }

    fn iterated_texts(&mut self, scope: &Scope) -> String {
        let start = variables(scope, Type::U8).pop().unwrap_or("3u8");
        let texts = [(); 4].map(|()| self.text_of_words());
        let [first, second, third, other] = texts;
        let sought = self.text_of_letters(2);
        let steps = (0..5 + self.below(6)).map(|_| self.step_of_iterated_texts());
        let steps: Vec<String> = steps.collect();
        format!(
            "{{ let start = {start}; let mut count = 0; let mut turns = 0; \
             let first = {first}.to_owned(); let words = vec![{second}, {third}]; \
             let other = {other}; let mut held = first.as_str(); \
             let sought = {sought}.to_owned(); let set = vec!['é', 'b', ' ']; \
             {} trace_usize(60_007, count); trace_usize(60_008, turns); }}",
            steps.join(" ")
        )
    }

    fn joined_iterators(&mut self, scope: &Scope) -> String {
        let steps = (0..4 + self.below(5)).map(|_| self.step_of_joined_iterators());
        let steps = steps.collect();
        self.over_the_same(steps, scope)
    }

    fn stopped_iterators(&mut self, scope: &Scope) -> String {
        let steps = STOPPING.map(|consumer| self.lent_iterator(&format!("ITER{consumer}")));
        self.over_the_same(steps.to_vec(), scope)
    }

    fn collected_texts(&mut self, scope: &Scope) -> String {
        let written = WRITING.map(|consumer| self.lent_iterator(&format!("ITER{consumer}")));
        let extended = [
            "if ASKS % 2 == 0 { 'é' } else { '\\u{ffff}' }",
            "if ASKS % 3 == 0 { \"\" } else { \"b値\" }",
            "(ASKS + places).to_string()",
        ];
        let extended = extended.map(|part| {
            let extended = format!("written.extend(ITER.map(|item| {part}));");
            self.lent_iterator(&format!(
                "{{ let mut written = text.to_string(); {extended} written }}"
            ))
        });
        let whole = [(); 6].map(|()| self.whole_text());
        let steps = written.into_iter().chain(extended).chain(whole);
        self.over_the_same(steps.collect(), scope)
    }

    fn collected_maps(&mut self, scope: &Scope) -> String {
        let shown = "(0..4usize).map(|key| gathered.get(&key).copied()).collect::<Vec<_>>()";
        let held =
            "let mut gathered: HashMap<usize, usize> = HashMap::new(); gathered.insert(1, 90);";
        let entry = "{ let asks = ASKS; (asks % 4, asks + places) }";
        let forms = [
            format!("{{ {held} gathered.extend(ITER.map(|item| {entry})); {shown} }}"),
            format!(
                "{{ let gathered: HashMap<_, _> = ITER.map(|item| {entry}).collect(); {shown} }}"
            ),
            format!(
                "ITER.map(|item| if ASKS % 5 == 4 {{ None }} else {{ Some({entry}) }})\
                 .collect::<Option<HashMap<_, _>>>().map(|gathered| {shown})"
            ),
            "ITER.map(|item| ASKS % 7).collect::<HashSet<_>>().len()".to_string(),
            "{ let mut gathered = HashSet::new(); gathered.insert(3); \
             gathered.extend(ITER.map(|item| ASKS % 7)); gathered.iter().max().copied() }"
                .to_string(),
            "ITER.map(|item| if ASKS % 5 == 4 { Err(places) } else { Ok(ASKS % 3) })\
             .collect::<Result<HashSet<_>, _>>().map(|gathered| gathered.iter().sum::<usize>())"
                .to_string(),
        ];
        let steps = forms.map(|form| self.lent_iterator(&form));
        self.over_the_same(steps.to_vec(), scope)
    }

    fn whole_text(&mut self) -> String {
        let source = self.one_of(&[
            "text.chars()",
            "text.chars().rev()",
            "text.chars().skip(1)",
            "text.lines()",
            "text.lines().rev()",
            "text.split_whitespace()",
            "text.split(',')",
            "text.split(\"a\").map(|part| part.to_string())",
            "text.char_indices().map(|(place, _)| place.to_string())",
            "first.iter().map(|item| *item as char)",
            "vec!['a', '\\u{10ffff}', '\\0'].iter()",
            "vec!['é', 'b'].into_iter()",
            "vec![\"a\", text, \"\"].iter().copied()",
            "vec![text.to_string(), \"é\".to_string()].into_iter()",
            "('x'..='z')",
        ]);
        self.calls += 1;
        let call = self.calls;
        match self.below(4) {
            0 => format!("trace_owned({call}, {source}.collect::<String>());"),
            1 => format!("let written: String = {source}.collect(); trace_owned({call}, written);"),
            2 => format!(
                "trace_owned({call}, format!(\"{{:?}}\", \
                 {source}.map(|part| Some(part)).collect::<Option<String>>()));"
            ),
            _ => format!(
                "let mut written = text.to_string(); written.extend({source}); \
                 trace_owned({call}, written);"
            ),
        }
    }

    fn lent_iterator(&mut self, form: &str) -> String {
        self.calls += 3;
        let [asked, shown, left] = [2, 1, 0].map(|back| self.calls - back);
        let asks = format!("trace_owned({asked}, format!(\"{{item:?}}\")).len()");
        let form = form.replace("ASKS", &asks);
        let iterator = self.joined_iterator(2);
        let source = match (self.below(3), iterator.after) {
            (1 | 2, AfterEnd::Quiet | AfterEnd::Runs | AfterEnd::Goes) => format!(
                "let mut iter = {}; trace_owned({shown}, format!(\"{{:?}}\", {})); \
                 for _ in 0..2 {{ trace_owned({left}, format!(\"{{:?}}\", iter.next())); }}",
                iterator.source,
                form.replace("ITER", "iter.by_ref()")
            ),
            _ => format!(
                "trace_owned({shown}, format!(\"{{:?}}\", {}));",
                form.replace("ITER", &iterator.source)
            ),
        };
        Joined { source, ..iterator }.with_its_counters()
    }

    fn over_the_same(&mut self, steps: Vec<String>, scope: &Scope) -> String {
        let start = variables(scope, Type::U8).pop().unwrap_or("3u8");
        let numbers = [0, 1, 2].map(|more| self.below(5) + more);
        let [first, second, third] = numbers.map(|count| {
            let values = (0..count).map(|_| self.below(50).to_string());
            format!("vec![{}]", values.collect::<Vec<_>>().join(", "))
        });
        let text = self.text_of_words();
        format!(
            "{{ let start = {start}; let mut turns = 0; let mut places = 0; let text = {text}; \
             let first: Vec<u8> = {first}; let second: Vec<u8> = {second}; \
             let mut third: Vec<u8> = {third}; third.push(start); \
             let mut span = start / 60..5; let mut held = Spans::between(1, start / 50); \
             let mut spans = vec![span.clone(), 4..2, 250..u8::MAX]; \
             let mut both = (2..start / 40, start / 64..=3); \
             let mut table: HashMap<String, u8> = HashMap::new(); \
             for item in second.iter().chain(&third) {{ table.insert(item.to_string(), *item); }} \
             let mut names = Vec::new(); let mut sizes = Vec::new(); \
             for (name, size) in &table {{ names.push(name.clone()); sizes.push(*size); }} \
             let few: HashSet<String> = first.iter().chain(&second).map(|n| n.to_string()).collect(); \
             let more: HashSet<String> = second.iter().chain(&third).map(|n| n.to_string()).collect(); \
             let onwards = combined_in(&few, &more); let backwards = combined_in(&more, &few); \
             {} trace_usize(60_009, turns); trace_usize(60_010, places); }}",
            steps.join(" ")
        )
    }

    fn joined_bytes(&mut self) -> Joined {
        self.calls += 1;
        let call = self.calls;
        let vector = self.one_of(&["first", "second", "third"]);
        let source = match self.below(16) {
            12 | 13 => self.entries_in_places(call),
            14 | 15 => self.members_in_places(call),
            11 => {
                let start = self.one_of(&["0", "start", "start / 60", "252"]);
                let below = self.one_of(&["start / 40", "start / 2 + 4", "4", "255"]);
                let method = format!(".take_while(|item| trace_u8({call}, *item) < {below})");
                Joined::new(format!("({start}..)"), Asked::ByLength)
                    .filtered(&method)
                    .only_forwards()
            }
            8..=10 => self.range_of_bytes().with(".into_iter()"),
            0 => Joined::new(format!("{vector}.iter()"), Asked::ByIndex)
                .mapped(".map(|item| *item / 2)"),
            1 | 2 => Joined::new(
                format!("{vector}.clone().into_iter()"),
                Asked::ByIndexOfOwned,
            ),
            3 => {
                let source = format!("{vector}[trace_usize({call}, 0)..].iter().skip(1).copied()");
                Joined::new(source, Asked::ByIndex)
            }
            4 => Joined::new("text.bytes()", Asked::ByIndex),
            _ => Joined::new(format!("{vector}.iter().copied()"), Asked::ByIndex),
        };
        let traced = match self.below(12) {
            0 | 1 => source.mapped(&format!(".map(|item| trace_u8({call}, item))")),
            2 => source.mapped(&format!(".map(|item| 90 / trace_u8({call}, item / 3))")),
            3 => {
                let counted =
                    format!(".map(|item| {{ seen{call} += 1; trace_u8({call}, item / 2) }})");
                let source = source.mapped(&counted);
                let counters = vec![call];
                Joined { counters, ..source }
            }
            4 => {
                let method = self.one_of(&[
                    ".filter(|item| trace_bool(CALL, *item % 3 != 0))",
                    ".filter(|item| (start / 60..trace_u8(CALL, 90)).contains(item))",
                    ".filter(|&item| !(2..=start / 9).contains(&trace_u8(CALL, item / 2)))",
                ]);
                source.searched(&method.replace("CALL", &call.to_string()))
            }
            5 => source.searched(&format!(
                ".filter_map(|item| if item % 5 == 0 {{ None }} else {{ Some(90 / trace_u8({call}, item / 3)) }})"
            )),
            6 => source
                .searched(&format!(
                    ".skip_while(|&item| 90 / trace_u8({call}, item / 3) > 2)"
                ))
                .only_forwards(),
            7 => {
                let method = match self.below(2) {
                    0 => ".take_while(|item| 90 / trace_u8(CALL, *item / 3) < 45)",
                    _ => ".inspect(|item| { seenCALL += 1; trace_u8(CALL, 90 / (*item / 2)); })",
                };
                let source = source.filtered(&method.replace("CALL", &call.to_string()));
                match method.contains("seen") {
                    true => {
                        let counters = vec![call];
                        Joined { counters, ..source }
                    }
                    false => source.only_forwards(),
                }
            }
            8 => source.mapped_while(&format!(
                ".map_while(|item| if trace_u8({call}, item) % 5 == 0 {{ None }} else {{ Some(item / 2) }})"
            )),
            _ => source,
        };
        match self.below(6) {
            0 => self.limited(traced),
            1 => traced.reversed(),
            _ => traced,
        }
    }

    fn entries_in_places(&mut self, call: usize) -> Joined {
        let (entries, item) = self.one_of(&[
            ("table.keys()", "name"),
            ("table.values()", "size"),
            ("table.iter()", "(name, _)"),
            ("table.iter()", "(_, size)"),
            ("table.clone().into_keys()", "name"),
            ("table.clone().into_values()", "size"),
            ("table.clone().into_iter()", "(name, _)"),
            ("table.clone().into_iter()", "(_, size)"),
        ]);
        let is_owned = entries.contains("into_");
        let place = match (item.contains("name"), is_owned) {
            (true, false) => "names.iter().position(|other| other == name)",
            (false, false) => "sizes.iter().position(|other| other == size)",
            (true, true) => "names.iter().position(|other| *other == name)",
            (false, true) => "sizes.iter().position(|other| *other == size)",
        };
        match is_owned {
            true => Joined::new(entries, Asked::InSteps)
                .only_forwards()
                .mapped(&format!(
                    ".map(|{item}| trace_u8({call}, {place}.unwrap() as u8))"
                )),
            false => self.in_places(call, (entries, item), place),
        }
    }

    fn members_in_places(&mut self, call: usize) -> Joined {
        let methods = [
            "union",
            "intersection",
            "difference",
            "symmetric_difference",
        ];
        let at = self.below(methods.len());
        let (first, second, orders) =
            self.one_of(&[("few", "more", "onwards"), ("more", "few", "backwards")]);
        let members = format!("{first}.{}(&{second})", methods[at]);
        let place = format!("{orders}[{at}].iter().position(|other| other == name)");
        self.in_places(call, (&members, "name"), &place)
    }

    fn in_places(&mut self, call: usize, (items, item): (&str, &str), place: &str) -> Joined {
        let place = format!("trace_u8({call}, {place}.unwrap() as u8)");
        let items = Joined::new(items, Asked::InSteps).only_forwards();
        match self.below(3) {
            0 => items
                .searched(&format!(".filter(|&{item}| {place} % 3 != 1)"))
                .mapped(&format!(".map(|{item}| {place})")),
            _ => items.mapped(&format!(".map(|{item}| {place})")),
        }
    }

    fn range_of_bytes(&mut self) -> Joined {
        let [start, end] = self.one_of(&[
            ["0", "start / 50"],
            ["start / 60", "4"],
            ["start / 2", "start / 2 + 3"],
            ["start / 9 + 2", "2"],
            ["252", "u8::MAX"],
            ["start / 128", "start / 128"],
        ]);
        let ends = [start, end].map(|end| match self.below(3) {
            0 => {
                self.calls += 1;
                format!("trace_u8({}, {end})", self.calls)
            }
            _ => end.to_string(),
        });
        match self.below(12) {
            8 | 9 => {
                let held = self.one_of(&[
                    "span.clone()",
                    "held.whole.clone()",
                    "held.whole()",
                    "spans[2].clone()",
                    "spans[start as usize % 2].clone()",
                    "both.0.clone()",
                    "span_of(start / 60, 4)",
                    "shortened(span.clone(), 1)",
                ]);
                Joined::new(held, Asked::ByIndex)
            }
            10 | 11 => {
                let held = self.one_of(&["held.within.clone()", "both.1.clone()"]);
                Joined::new(held, Asked::ByLength)
            }
            0 => Joined::new("(0..3)", Asked::ByIndex),
            1..=4 => Joined::new(format!("({})", ends.join("..")), Asked::ByIndex),
            _ => Joined::new(format!("({})", ends.join("..=")), Asked::ByLength),
        }
    }

    fn numbers_without_an_end(&mut self) -> String {
        self.calls += 4;
        let [first, second, shown, asked] = [3, 2, 1, 0].map(|back| self.calls - back);
        let start = self.one_of(&["1", "start / 9", "start", "250", "252", "254", "u8::MAX"]);
        let start = self.at_times_traced(Type::U8, start.to_string());
        let other = self.one_of(&["1", "start / 3", "253", "u8::MAX"]);
        let vector = self.one_of(&["first", "second", "third"]);
        let numbers = self.one_of(&[
            "(FROM..).into_iter()",
            "(FROM..).map(|item| trace_u8(FIRST, item))",
        ]);
        let left = self.one_of(&[
            "VECTOR.iter()",
            "VECTOR.clone().into_iter()",
            "text.chars()",
            "VECTOR.iter().map(|item| trace_u8(SECOND, *item))",
            "VECTOR.iter().filter(|item| trace_u8(SECOND, **item) % 3 != 0)",
        ]);
        let count = self.below(5).to_string();
        let count = self.traced_usize(&count);
        let leaves = format!("turns += 1; if turns % {} == 0", 2 + self.below(5));
        let asker = self.one_of(&[
            "next()",
            "nth(COUNT)",
            "any(|(item, _)| item == 254)",
            "position(|(item, _)| item % 4 == 3)",
            "find(|(item, _)| trace_u8(ASKED, *item) % 4 == 3)",
            "take_while(|(item, _)| *item < 254).count()",
            "take(COUNT).collect::<Vec<_>>()",
        ]);
        let folded = self.one_of(&[
            "count()",
            "last()",
            "collect::<Vec<_>>()",
            "map(|(_, item)| trace_u8(ASKED, item) as u32).sum::<u32>()",
            "fold(0, |sum: usize, (_, item)| sum / 2 + trace_u8(ASKED, item) as usize)",
        ]);
        let shows = |value: &str| format!("trace_owned({shown}, format!(\"{{:?}}\", {value}));");
        let written = match self.below(11) {
            0 | 1 => shows(&format!("LEFT.zip(NUMBERS).{folded}")),
            2 => shows(&format!("(FROM..).zip(VECTOR.iter()).{asker}")),
            3 => shows("NUMBERS.map(|item| item / 2).take(COUNT).collect::<Vec<_>>()"),
            4 => shows("NUMBERS.find(|item| trace_u8(ASKED, *item) % 6 == 5)"),
            5 => shows("NUMBERS.skip(COUNT).nth(COUNT)"),
            6 => shows("LEFT.flat_map(|_| NUMBERS).take(COUNT).collect::<Vec<_>>()"),
            7 => shows("VECTOR.iter().copied().chain(NUMBERS).nth(COUNT)"),
            8 => {
                let (one, other) = ("(FROM..).into_iter()", format!("({other}..).into_iter()"));
                let held = format!("if start % 2 == 0 {{ {one} }} else {{ {other} }}");
                let ask = shows("held.next()");
                let rest = shows("VECTOR.iter().zip(held).last()");
                format!("let mut held = {held}; {ask} held = {one}; {ask} {rest}")
            }
            9 => format!(
                "for (number, item) in (FROM..).zip(LEFT) {{ {leaves} {{ continue; }} {} }}",
                shows("(number, item)")
            ),
            _ => format!(
                "for number in NUMBERS {{ {leaves} {{ break; }} trace_u8({shown}, number); }}"
            ),
        };
        let written = written.replace("NUMBERS", numbers).replace("LEFT", left);
        let written = written.replace("VECTOR", vector).replace("FROM", &start);
        let written = written.replace("COUNT", &count);
        let calls = [("FIRST", first), ("SECOND", second), ("ASKED", asked)];
        let written = calls.iter().fold(written, |written, (name, call)| {
            written.replace(name, &call.to_string())
        });
        format!("{{ {written} }}")
    }

    fn held_ranges(&mut self) -> String {
        self.calls += 2;
        let (first, shown) = (self.calls - 1, self.calls);
        let place = self.one_of(&["span", "held.whole", "spans[1]", "spans[0]", "both.0"]);
        let other = self.one_of(&["span", "held.whole", "spans[2]", "(4..2)", "both.0"]);
        let within = self.one_of(&["held.within", "both.1"]);
        let end = self.one_of(&[
            "0",
            "3",
            "start / 60",
            "start / 40 + 1",
            "trace_u8(FIRST, 5)",
        ]);
        let shows = |value: &str| format!("trace_owned(SHOWN, format!(\"{{:?}}\", {value}));");
        let written = match self.below(34) {
            0 => "PLACE = END..END + 4;".to_string(),
            1 => "PLACE.end = END;".to_string(),
            2 => "PLACE.start /= 2; PLACE.end = PLACE.start + END;".to_string(),
            3 => "WITHIN = END..=4;".to_string(),
            4 => "held = Spans { whole: PLACE.clone(), ..Spans::between(END, 6) };".to_string(),
            5 => "spans.insert(0, PLACE.clone()); spans.truncate(4);".to_string(),
            6 => "both = (shortened(PLACE.clone(), END), WITHIN.clone());".to_string(),
            7 => shows("(&span, &held, &spans, &both)"),
            8 => shows("(PLACE == OTHER, PLACE != OTHER, WITHIN == (END..=4))"),
            9 => shows("(PLACE.start, PLACE.end, *WITHIN.start(), *WITHIN.end())"),
            10 => shows("(PLACE.contains(&(END)), WITHIN.contains(&trace_u8(FIRST, 3)))"),
            11 => shows("(PLACE.is_empty(), WITHIN.is_empty())"),
            12 => shows("(PLACE.len(), WITHIN.len(), (END..start / 9).len())"),
            13 => shows("spans.iter().cloned().flatten().collect::<Vec<_>>()"),
            14 => shows("spans.iter().flat_map(|one| one.clone()).rev().take(4).count()"),
            15 => shows("spans.iter().map(|one| one.len()).collect::<Vec<_>>()"),
            16 => {
                "for item in PLACE.clone() { trace_u8(SHOWN, item); PLACE.end = END; }".to_string()
            }
            17 => format!(
                "let iter = PLACE.clone().map(|item| trace_u8(FIRST, item) / 2); PLACE = 0..1; {}",
                shows("iter.collect::<Vec<_>>()")
            ),
            18 => format!(
                "let places = 0..trace_usize(FIRST, third.len()); third[places.clone()].reverse(); {}",
                shows("(&third[places.clone()], part_of(&third, places))")
            ),
            19 => format!(
                "let places = 0..=third.len() - 1; {}",
                shows("(&third[places.clone()], text.is_empty(), &places)")
            ),
            20 => format!(
                "let sums = |span: std::ops::Range<u8>| span.map(|item| item as usize).sum::<usize>(); {}",
                shows("(sums(PLACE.clone()), sums(END..7))")
            ),
            21 => shows("(PLACE.start, PLACE.next(), PLACE.start, PLACE.next_back(), PLACE.end)"),
            22 => shows(
                "(PLACE.by_ref().take(2).map(|item| trace_u8(FIRST, item)).collect::<Vec<_>>(), PLACE.next(), &PLACE)",
            ),
            23 => format!(
                "for item in &mut PLACE {{ if trace_u8(FIRST, item) >= END {{ break; }} }} {}",
                shows("&PLACE")
            ),
            24 => format!(
                "while let Some(item) = PLACE.next() {{ trace_u8(FIRST, item); PLACE.end = END; }} {}",
                shows("&PLACE")
            ),
            25 => shows(
                "(PLACE.any(|item| trace_u8(FIRST, item) > 2), PLACE.position(|item| item % 3 == 1), PLACE.find(|item| *item > END), &PLACE)",
            ),
            26 => shows("(first.iter().zip(PLACE.by_ref()).count(), &PLACE)"),
            27 => format!(
                "let mut ask = || PLACE.next().map(|item| item / 2); {} {}",
                shows("(ask(), ask())"),
                shows("&PLACE")
            ),
            28 => format!(
                "let mut from = END..; {}",
                shows("(from.next(), from.by_ref().skip(1).next(), from.nth(2), &from)")
            ),
            29 => shows(
                "(PLACE.next_back() == Some(PLACE.end), Some(PLACE.start) == PLACE.next(), &PLACE)",
            ),
            30 => shows(
                "(PLACE.next() == None || PLACE.by_ref().rev().take(2).count() > 1, PLACE.by_ref().chain(END..4).last(), &PLACE)",
            ),
            31 => shows("(asked(&mut PLACE, start), &PLACE)"),
            32 => shows("(held.ask(), held.whole())"),
            _ => format!(
                "let kept = PLACE.clone(); let ask = move || kept.len(); PLACE = 1..END; {}",
                shows("(ask(), PLACE.len())")
            ),
        };
        let written = [
            ("PLACE", place),
            ("OTHER", other),
            ("WITHIN", within),
            ("END", end),
        ]
        .iter()
        .fold(written, |written, (name, value)| {
            written.replace(name, value)
        });
        let written = written.replace("FIRST", &first.to_string());
        format!("{{ {} }}", written.replace("SHOWN", &shown.to_string()))
    }

    fn limited(&mut self, joined: Joined) -> Joined {
        let count = self.below(5).to_string();
        match self.below(5) {
            0 | 1 => joined.skipped(&self.traced_usize(&count)),
            2 | 3 => joined.taken(&self.traced_usize(&count)),
            _ => {
                let step = self.one_of(&["1", "2", "2", "3", "3", "4", "300", "start as usize"]);
                joined.spaced(&self.traced_usize(step))
            }
        }
    }

    fn joined_iterator(&mut self, depth: usize) -> Joined {
        let source = match self.below(8) {
            7 => {
                let range = self.one_of(&[
                    "('a'..='d')",
                    "('b'..'e')",
                    "('\\u{d7fe}'..='\\u{e001}')",
                    "('\\u{d7ff}'..'\\u{e001}')",
                    "('\\u{10fffd}'..=char::MAX)",
                ]);
                let characters = Joined::new(range, Asked::ByLength).with(".into_iter()");
                Joined {
                    ends: Ends::Uncounted,
                    ..characters
                }
            }
            0 => Joined::new("text.char_indices()", Asked::InSteps),
            1 => Joined::new("text.chars()", Asked::InSteps),
            2 => Joined::new("second.iter()", Asked::ByIndex),
            3 => {
                let first = self.joined_bytes();
                first.chain(self.joined_bytes())
            }
            4 => {
                let vector = self.one_of(&["&second", "first.iter()", "&third[1..]"]);
                let first = Joined::new("first.iter()", Asked::ByIndex);
                let first = match self.below(2) {
                    0 => self.limited(first),
                    _ => first,
                };
                first.chain(Joined::new(vector, Asked::ByIndex))
            }
            _ => self.joined_bytes(),
        };
        (0..self.below(depth + 2)).fold(source, |source, _| {
            self.calls += 1;
            let call = self.calls;
            let asks = format!("trace_owned({call}, format!(\"{{item:?}}\")).len()");
            match self.below(18) {
                15..=17 => source.reversed(),
                0 => source.numbered(),
                1 => self.limited(source),
                2 => source.searched(&format!(
                    ".filter(|item| trace_owned({call}, format!(\"{{item:?}}\")).len() % 4 != 0)"
                )),
                3 => source.mapped(&format!(
                    ".map(|item| (trace_owned({call}, format!(\"{{item:?}}\")).len(), item))"
                )),
                4 => source
                    .numbered()
                    .mapped(".map(|(place, item)| (item, place + 1))"),
                5 => source.searched(&format!(
                    ".filter_map(|item| if {asks} % 4 == 0 {{ None }} else {{ Some(item) }})"
                )),
                6 => source
                    .searched(&format!(".skip_while(|item| {asks} % 3 != 0)"))
                    .only_forwards(),
                7 => source
                    .filtered(&format!(".take_while(|item| {asks} % 6 != 0)"))
                    .only_forwards(),
                8 => source.mapped_while(&format!(
                    ".map_while(|item| if {asks} % 5 == 0 {{ None }} else {{ Some(item) }})"
                )),
                9 => source.filtered(&format!(".inspect(|item| {{ {asks}; }})")),
                10 | 11 => {
                    let (given, ends) = self.given_in_turn();
                    let method = match self.below(2) {
                        0 => ".flat_map(MAKE)",
                        _ => ".map(MAKE).flatten()",
                    };
                    let make = format!("|item| {{ let more = {asks}; {given} }}");
                    source.flattened(&method.replace("MAKE", &make), ends)
                }
                _ => {
                    let vector = match self.below(6) {
                        5 => self.range_of_bytes(),
                        0 => Joined::new("&second", Asked::ByIndex),
                        1 => Joined::new("third.clone()", Asked::ByIndexOfOwned),
                        _ => {
                            let other = match depth {
                                0 => self.joined_bytes(),
                                _ => self.joined_iterator(depth - 1),
                            };
                            return match self.below(3) {
                                0 => other.zip(source),
                                _ => source.zip(other),
                            };
                        }
                    };
                    source.zip(vector)
                }
            }
        })
    }

    fn traced_vector(&mut self) -> Joined {
        self.calls += 1;
        if self.below(4) == 0 {
            let call = self.calls;
            let source = self.range_of_bytes();
            return match self.below(2) {
                0 => source.mapped(&format!(".map(|item| trace_u8({call}, item))")),
                _ => source.filtered(&format!(".inspect(|item| {{ trace_u8({call}, *item); }})")),
            };
        }
        let vector = self.one_of(&["first", "second", "third"]);
        let source = Joined::new(format!("{vector}.iter()"), Asked::ByIndex);
        let traced = format!(".inspect(|item| {{ trace_u8({}, **item); }})", self.calls);
        match self.below(3) {
            0 => source,
            1 => source.mapped(&format!(".map(|item| trace_u8({}, *item))", self.calls)),
            _ => source.filtered(&traced),
        }
    }

    fn counted_from_end(&mut self) -> Joined {
        let source = self.traced_vector();
        let steps = 1 + self.below(4);
        let counted = (0..steps).fold(source, |source, _| {
            self.calls += 1;
            let asks = format!("trace_owned({}, format!(\"{{item:?}}\")).len()", self.calls);
            match self.below(7) {
                0 => source.numbered(),
                1 => source.mapped(&format!(".map(|item| ({asks}, item))")),
                2..=4 => self.limited(source),
                5 => source.zip(self.traced_vector()),
                _ => self.traced_vector().zip(source),
            }
        });
        match self.below(2) {
            0 => counted,
            _ => counted.reversed(),
        }
    }

    fn iterator_that_ends_early(&mut self) -> Joined {
        self.calls += 1;
        let call = self.calls;
        let every = "first.iter().chain(&second).chain(&third)";
        let traced = format!(".map(|item| trace_u8({call}, *item))");
        let every = Joined {
            ends: Ends::Uncounted,
            ..Joined::new(every, Asked::ByLength)
        };
        let left = every.mapped(&traced);
        let right = format!("text.chars().take({})", self.below(4));
        let zipped = left.zip(Joined::new(right, Asked::InSteps).only_forwards());
        let source = match self.below(4) {
            0 => zipped,
            _ => zipped.taken(self.one_of(&["2", "4", "7"])),
        };
        (0..self.below(3)).fold(source, |source, _| match self.below(7) {
            0 => source.filtered(".take_while(|_| true)").only_forwards(),
            1 => source.filtered(".inspect(|_| {})"),
            2 => source.flattened(".flat_map(|item| Some(item))", Ends::Uncounted),
            3 => source.searched(".filter(|_| true)"),
            4 => source.searched(".filter_map(|item| Some(item))"),
            5 => source.skipped("1"),
            _ => source.numbered(),
        })
    }

    fn iterator_of_branches(&mut self) -> Joined {
        let source = match self.below(3) {
            0 => Joined::new("(RANGE).into_iter()", Asked::ByIndex),
            1 => Joined::new("(RANGE_THROUGH).into_iter()", Asked::ByLength),
            _ => Joined::new("ITEMS.iter().copied()", Asked::ByIndex),
        };
        let (alike, closures) =
            (0..2 + self.below(4)).fold((source, String::new()), |(source, closures), _| {
                self.calls += 1;
                let call = self.calls;
                let (source, closure) = match self.below(14) {
                    12 | 13 => (source.reversed(), None),
                    0 | 1 => (source.skipped("COUNT"), None),
                    2..=4 => (source.taken("COUNT"), None),
                    5 => (
                        source.mapped(&format!(".map(same{call})")),
                        Some(format!("|item: u8| trace_u8({call}, item / 2 + 1)")),
                    ),
                    6 => (
                        source.searched(&format!(".filter(same{call})")),
                        Some(format!("|item: &u8| trace_bool({call}, *item % 3 != 0)")),
                    ),
                    7 => (
                        source.mapped_while(&format!(".map_while(same{call})")),
                        Some(format!(
                            "|item: u8| if trace_u8({call}, item) % 7 == 0 {{ None }} else {{ Some(item) }}"
                        )),
                    ),
                    8 => {
                        let other = Joined::new("ITEMS.iter().copied()", Asked::ByIndex);
                        let other = match self.below(2) {
                            0 => other.skipped("COUNT"),
                            _ => other.taken("COUNT"),
                        };
                        (source.chain(other), None)
                    }
                    9 => {
                        let other = Joined::new("text.chars()", Asked::InSteps).taken("COUNT");
                        (
                            source.zip(other).mapped(&format!(".map(same{call})")),
                            Some(format!("|pair: (u8, char)| trace_u8({call}, pair.0 / 2)")),
                        )
                    }
                    _ => (
                        source.flattened(&format!(".flat_map(same{call})"), Ends::Uncounted),
                        Some(format!(
                            "|item: u8| if trace_u8({call}, item) % 5 == 0 {{ vec![] }} else {{ vec![item / 2, 1] }}"
                        )),
                    ),
                };
                let closures = match closure {
                    None => closures,
                    Some(closure) => format!("{closures} let same{call} = {closure};"),
                };
                (source, closures)
            });
        let written = alike.source.replace(".filter(|_| true)", ".filter(every)");
        let [first, second, third] = [(); 3].map(|()| {
            let mut pieces = written.split("ITEMS");
            let start = pieces.next().unwrap_or_default().to_string();
            let chosen = pieces.fold(start, |chosen, piece| {
                chosen + self.one_of(&["first", "second", "third"]) + piece
            });
            let (range, through) = self.one_of(&[
                ("0..3", "0..=3u8"),
                ("start / 50..4", "start / 50..=4"),
                ("253..u8::MAX", "253..=u8::MAX"),
                ("3..start / 90", "3..=start / 90"),
            ]);
            let chosen = chosen.replace("RANGE_THROUGH", through);
            let chosen = chosen.replace("RANGE", range);
            let mut pieces = chosen.split("COUNT");
            let start = pieces.next().unwrap_or_default().to_string();
            pieces.fold(start, |chosen, piece| {
                let count = self.below(4).to_string();
                let count = match self.below(3) {
                    0 => self.traced_usize(&count),
                    _ => count,
                };
                chosen + &count + piece
            })
        });
        self.calls += 2;
        let (call, shown) = (self.calls - 1, self.calls);
        let is_first = format!("trace_bool({call}, start % 2 == 0)");
        let held = match self.below(8) {
            0 | 1 => format!("if {is_first} {{ {first} }} else {{ {second} }}"),
            2 => format!("match start % 3 {{ 0 => {first}, 1 => {second}, _ => {third} }}"),
            3 => format!("if let Some(0..=20) = first.first() {{ {first} }} else {{ {second} }}"),
            4 => format!("loop {{ if {is_first} {{ break {first}; }} break {second}; }}"),
            5 => format!(
                "let held; if {is_first} {{ held = {first}; }} else {{ held = {second}; }} held"
            ),
            6 => format!(
                "let mut held = {first}; if {is_first} {{ let place = &mut held; *place = {second}; }} held"
            ),
            _ => {
                let asked = match (alike.after, alike.ends) {
                    (AfterEnd::Unequal, _) | (_, Ends::TakenOnce | Ends::CountedOnce) => {
                        String::new()
                    }
                    _ => format!("trace_owned({shown}, format!(\"{{:?}}\", held.next()));"),
                };
                format!(
                    "let mut held = {first}; for turn in 0..3 {{ {asked} if turn == start % 3 {{ held = {second}; }} }} held"
                )
            }
        };
        let source = format!("({{ let every = |_: &u8| true; {closures} {held} }})");
        Joined { source, ..alike }
    }

    fn given_in_turn(&mut self) -> (String, Ends) {
        self.calls += 2;
        let (first, second) = (self.calls - 1, self.calls);
        let (given, ends) = self.one_of(&[
            ("vec![more, more / 2]", Ends::Uncounted),
            ("&third[more % third.len()..]", Ends::Uncounted),
            ("text.chars().take(3)", Ends::Front),
            ("text.chars().rev()", Ends::Uncounted),
            ("if more % 3 == 0 { None } else { Some(item) }", Ends::Uncounted),
            ("third.first()", Ends::Uncounted),
            ("0..more % 4", Ends::Uncounted),
            ("more % 3..=trace_usize(FIRST, more % 5)", Ends::Uncounted),
            ("spans[more % 3].clone()", Ends::Uncounted),
            ("held.within.clone()", Ends::Uncounted),
            ("(0..more % 4).map(move |inner| trace_u8(FIRST, inner as u8) as usize + more)", Ends::Counted),
            ("(more % 3..=2).rev().zip(third.iter().map(move |inner| trace_u8(SECOND, *inner)))", Ends::Front),
            ("third.iter().take(3).map(move |inner| trace_u8(FIRST, *inner / 2) as usize + more)", Ends::Counted),
            ("third.iter().zip(&second).rev().map(move |(inner, _)| trace_u8(FIRST, *inner / 2) as usize + more)", Ends::Counted),
            ("third.iter().map(move |inner| trace_u8(FIRST, *inner)).skip(more % 2).zip(second.iter().inspect(move |inner| { trace_u8(SECOND, **inner); })).rev()", Ends::Front),
            ("third.iter().map(move |inner| 90 / trace_u8(FIRST, (*inner + 9) / 3)).skip(more % 3).chain(second.iter().copied().filter(move |inner| trace_u8(SECOND, *inner) as usize % 4 > more % 4)).take(4)", Ends::Front),
            ("first.iter().map(move |inner| (trace_u8(FIRST, *inner), more)).zip(third.iter().take_while(move |inner| trace_u8(SECOND, **inner) as usize % 3 != more % 3))", Ends::Front),
            ("third.iter().take(2).flat_map(move |inner| if trace_u8(FIRST, *inner) % 2 == 0 { None } else { Some(more) })", Ends::Uncounted),
            ("third.iter().map(move |inner| 90 / trace_u8(FIRST, (*inner + 9) / 3)).chain(second.iter().copied().filter(move |inner| trace_u8(SECOND, *inner) as usize % 4 > more % 4))", Ends::Uncounted),
            ("third.iter().flat_map(move |inner| if trace_u8(FIRST, *inner) % 2 == 0 { None } else { Some(more) })", Ends::Uncounted),
        ]);
        let given = given.replace("FIRST", &first.to_string());
        (given.replace("SECOND", &second.to_string()), ends)
    }

    fn asked_from_end(&mut self, asks: &str, ends: Ends) -> String {
        let count = self.below(4).to_string();
        let count = self.traced_usize(&count);
        let forms = match ends {
            Ends::TakenOnce => 1..8,
            Ends::Front | Ends::Uncounted => 0..4,
            Ends::CountedOnce | Ends::Counted => 0..8,
        };
        match forms.start + self.below(forms.len()) {
            0 => format!("nth_back({count})"),
            1 => "next_back()".to_string(),
            2 => format!("rfind(|item| {asks} % 3 == 0)"),
            3 => format!("rfind(|item| 90 / ({asks} % 9) < 30)"),
            4 | 5 => format!("rposition(|item| {asks} % 4 == 0)"),
            _ => format!("rposition(|item| 90 / ({asks} % 9) < 30)"),
        }
    }

    fn consumed(&mut self, joined: Joined) -> Joined {
        if joined.ends != Ends::Front && self.below(2) == 0 {
            return self.consumed_from_end(joined);
        }
        self.calls += 2;
        let (call, shown) = (self.calls - 1, self.calls);
        let asks = format!("trace_owned({call}, format!(\"{{item:?}}\")).len()");
        let count = self.below(5).to_string();
        let count = self.traced_usize(&count);
        let extreme = self.one_of(&["max", "min"]);
        let consumer = match self.below(29) {
            0 => ".count()".to_string(),
            1 => ".last()".to_string(),
            2 | 3 => {
                let joined = joined.by_nth();
                let source = format!(
                    "trace_owned({shown}, format!(\"{{:?}}\", {}.nth({count})));",
                    joined.source
                );
                return Joined { source, ..joined };
            }
            4 => format!(".fold({count}, |sum: usize, item| sum / 2 + {asks})"),
            5 => format!(
                ".fold(String::new(), |mut text, item| {{ if {asks} % 3 > 0 {{ text.push_str(&format!(\"{{item:?}}\")); }} text }})"
            ),
            6 => {
                format!(".fold((0, {count}), |(first, more), item| (more, 90 / (first + {asks})))")
            }
            7 => format!(".fold(Vec::new(), |mut sizes, item| {{ sizes.push({asks}); sizes }})"),
            8 => {
                let source = format!("{}.for_each(|item| {{ turns += {asks}; }});", joined.source);
                return Joined { source, ..joined };
            }
            9 => format!(".any(|item| {asks} % 4 == 0)"),
            10 => format!(".all(|item| 90 / ({asks} % 7) > 30)"),
            11 => format!(".find(|item| {asks} % 3 == 0)"),
            12 => format!(".find(|item| 90 / ({asks} % 9) < 30)"),
            13 => format!(
                ".find_map(|item| if {asks} % 3 > 0 {{ None }} else {{ Some((item, places)) }})"
            ),
            14 => format!(".position(|item| {asks} % 4 == 0)"),
            15 => format!(".map(|item| {asks} as u8).product::<u8>()"),
            16 => format!(".map(|item| {asks} as f64 / 7.0).sum::<f64>()"),
            17 => format!(".map(|item| {asks} as u8).{extreme}()"),
            18 => format!(".{extreme}_by_key(|item| {asks} % 4)"),
            19 => format!(".{extreme}_by_key(|item| {asks} / 9)"),
            20 => format!(".{extreme}_by_key(|item| 90 / ({asks} % 9))"),
            21 => format!(".{extreme}_by_key(|item| {{ turns += 1; ({asks} + turns) % 5 }})"),
            22 => format!(".{extreme}_by_key(|item| trace_owned({call}, format!(\"{{item:?}}\")))"),
            23 => format!(".map(|item| {asks} as f32 / 0.7).product::<f32>()"),
            24..27 => self.one_of(&STOPPING).replace("ASKS", &asks),
            _ => self.one_of(&WRITING).replace("ASKS", &asks),
        };
        let source = format!(
            "trace_owned({shown}, format!(\"{{:?}}\", {}{consumer}));",
            joined.source
        );
        Joined { source, ..joined }
    }

    fn consumed_from_end(&mut self, joined: Joined) -> Joined {
        self.calls += 2;
        let (call, shown) = (self.calls - 1, self.calls);
        let joined = joined.by_nth();
        let asks = format!("trace_owned({call}, format!(\"{{item:?}}\")).len()");
        let consumer = match self.below(4) {
            0 => format!("rfold(places, |sum: usize, item| sum / 2 + {asks})"),
            1 => format!(
                "rfold(String::new(), |mut text, item| {{ if {asks} % 3 > 0 {{ text.push_str(&format!(\"{{item:?}}\")); }} text }})"
            ),
            _ => self.asked_from_end(&asks, joined.ends),
        };
        let source = format!(
            "trace_owned({shown}, format!(\"{{:?}}\", {}.{consumer}));",
            joined.source
        );
        Joined { source, ..joined }
    }

    fn step_of_joined_iterators(&mut self) -> String {
        if self.below(12) == 0 {
            return self.numbers_without_an_end();
        }
        if self.below(6) == 0 {
            return self.held_ranges();
        }
        self.calls += 4;
        let [shown, asked, left, last] = [3, 2, 1, 0].map(|back| self.calls - back);
        let iterator = match self.below(8) {
            0 => self.iterator_that_ends_early(),
            1 | 2 => self.iterator_of_branches(),
            3 | 4 => self.counted_from_end(),
            _ => self.joined_iterator(2),
        };
        let iterator = match self.below(3) {
            0 => iterator.reversed(),
            _ => iterator,
        };
        let leaves = format!(
            "turns += 1; if turns % {} == 0 {{ {}; }}",
            2 + self.below(3),
            self.one_of(&["break", "continue"])
        );
        let show = format!("trace_owned({shown}, format!(\"{{item:?}}\"));");
        let step = match self.below(16) {
            14 => {
                let (source, pattern, body) = self.one_of(&[
                    ("third.iter()", "&(mut item)", "item /= 2;"),
                    (
                        "third.iter()",
                        "mut item",
                        "if turns % 2 == 0 { item = &1; }",
                    ),
                    ("third.clone().into_iter()", "mut item", "item /= 2;"),
                    ("third.iter().copied()", "item", "places += item as usize;"),
                    ("text.chars()", "mut item", "if item == 'a' { item = 'b'; }"),
                    ("text.chars()", "item", ""),
                    ("(start / 60..5)", "mut item", "item /= 2;"),
                    (
                        "(start / 60..=5).map(|item| item / 2)",
                        "mut item",
                        "item /= 2;",
                    ),
                    ("('b'..='e').filter(|item| *item != 'd')", "item", ""),
                    ("text.char_indices()", "(place, item)", "places += place;"),
                    ("text.lines()", "item", "places += item.len();"),
                    (
                        "third.iter().enumerate()",
                        "(mut place, item)",
                        "place += turns; places += place;",
                    ),
                    (
                        "third.iter().copied().enumerate()",
                        "(place, _)",
                        "let item = place;",
                    ),
                    ("text.bytes().enumerate()", "item", "places += item.0;"),
                    ("third.iter().zip(&second)", "(item, _)", ""),
                    ("third.iter().skip(1)", "item", "places += *item as usize;"),
                    (
                        "third.clone().into_iter().take(2)",
                        "mut item",
                        "item /= 2;",
                    ),
                    (
                        "vec![(1u8, start), (2, 3)].into_iter()",
                        "(mut item, more)",
                        "item += more / 2;",
                    ),
                    (
                        "vec![(1u8, start), (2, 3)].iter()",
                        "(item, _)",
                        "places += *item as usize;",
                    ),
                ]);
                return format!("for {pattern} in {source}.rev() {{ {leaves} {body} {show} }}");
            }
            8..=10 => self.consumed(iterator),
            11 => {
                let bytes = self.joined_bytes();
                let extreme = self.one_of(&["max", "min"]);
                let source = format!(
                    "trace_owned({left}, format!(\"{{:?}}\", {}.{extreme}()));",
                    bytes.source
                );
                Joined { source, ..bytes }
            }
            12 => {
                let flat = self.iterator_that_ends_early();
                let flat = flat.flattened(".flat_map(|item| vec![item, item])", Ends::Uncounted);
                let count = self.below(5).to_string();
                let skipped = flat.skipped_by_nth(&count);
                let extreme = self.one_of(&["max", "min"]);
                let asks = format!("trace_owned({asked}, format!(\"{{item:?}}\")).len() % 7");
                let consumer = match self.below(2) {
                    0 => format!(".map(|item| {asks}).{extreme}()"),
                    _ => format!(".{extreme}_by_key(|item| {asks})"),
                };
                let source = format!(
                    "trace_owned({left}, format!(\"{{:?}}\", {}{consumer}));",
                    skipped.source
                );
                Joined { source, ..skipped }
            }
            0 => {
                let source = self.one_of(&[
                    "third.iter()",
                    "third.iter().copied()",
                    "third.clone().into_iter()",
                    "text.bytes()",
                    "text.lines()",
                    "(start / 60..5)",
                    "(start / 60..=5)",
                    "('b'..='e')",
                ]);
                let (pattern, body) = match self.below(5) {
                    0 => ("(mut place, item)", "place += turns; places += place;"),
                    1 => (
                        "(place, item)",
                        "let add = |more: usize| place + more; places = add(places);",
                    ),
                    2 => ("(_, item)", ""),
                    3 => ("(item, _)", "places += item;"),
                    _ => ("item", "places += item.0;"),
                };
                return format!(
                    "for {pattern} in {source}.enumerate() {{ {leaves} {body} {show} }}"
                );
            }
            1 | 2 => {
                let source = format!("for item in {} {{ {leaves} {show} }}", iterator.source);
                Joined { source, ..iterator }
            }
            3 => {
                let source = format!(
                    "for (place, item) in {}.enumerate() {{ {leaves} places += place; {show} }}",
                    iterator.source
                );
                Joined { source, ..iterator }
            }
            4 | 5 => {
                let collected = iterator.collected();
                let source = format!(
                    "trace_owned({left}, format!(\"{{:?}}\", {}));",
                    collected.source
                );
                Joined {
                    source,
                    ..collected
                }
            }
            6 => {
                let first = self.joined_bytes();
                let zipped = first.zip(self.joined_bytes());
                let summed = zipped
                    .mapped(&format!(
                        ".map(|(a, b)| trace_u8({asked}, a / 16 + b / 32))"
                    ))
                    .taken("8");
                let source = format!("trace_u8({left}, {}.sum::<u8>());", summed.source);
                Joined { source, ..summed }
            }
            _ if iterator.after == AfterEnd::Unequal => {
                let source = format!("for item in {} {{ {leaves} {show} }}", iterator.source);
                Joined { source, ..iterator }
            }
            _ => {
                let written = self.one_of(&["(&mut iter)", "iter.by_ref()"]);
                let borrowed = Joined {
                    after: iterator.after,
                    end_asked: iterator.end_asked,
                    pulls: iterator.pulls,
                    ends: iterator.ends.while_asked(),
                    ..Joined::new(written, Asked::ByLength)
                };
                self.calls += 1;
                let asks = format!("trace_owned({}, format!(\"{{item:?}}\")).len()", self.calls);
                let borrowed = match self.below(2) {
                    0 => borrowed.reversed(),
                    _ => borrowed,
                };
                let borrowed = match self.below(7) {
                    0 => borrowed.zip(self.joined_bytes().searched(".filter(|_| true)")),
                    1 => borrowed,
                    2 => borrowed
                        .filtered(&format!(".take_while(|item| {asks} % 3 != 0)"))
                        .only_forwards(),
                    3 => borrowed.mapped_while(&format!(
                        ".map_while(|item| if {asks} % 3 == 0 {{ None }} else {{ Some(item) }})"
                    )),
                    4 => borrowed.flattened(
                        &format!(".flat_map(|item| vec![{asks}, 1])"),
                        Ends::Uncounted,
                    ),
                    _ => match (iterator.after, iterator.pulls) {
                        (AfterEnd::Quiet | AfterEnd::Runs | AfterEnd::Goes, _) => {
                            self.limited(borrowed)
                        }
                        (_, Pulls::Nothing | Pulls::Flat) => borrowed.taken("2"),
                        (_, Pulls::TakenFlat) => borrowed,
                    },
                };
                let from_end = match iterator.end_asked {
                    EndAsked::Once => iterator.ends.while_asked(),
                    EndAsked::TwiceByNth => Ends::Front,
                };
                let used = match (self.below(7), iterator.after) {
                    (5, _) if from_end != Ends::Front => {
                        let method = self.asked_from_end(&asks, from_end);
                        format!("trace_owned({left}, format!(\"{{:?}}\", iter.{method}));")
                    }
                    (6, _) if from_end != Ends::Front => {
                        format!("while let Some(item) = iter.next_back() {{ {leaves} {show} }}")
                    }
                    (0, AfterEnd::Quiet | AfterEnd::Runs | AfterEnd::Goes) => format!(
                        "trace_usize({left}, {}.map(|item| {asks}).sum::<usize>());",
                        borrowed.source
                    ),
                    (1, AfterEnd::Quiet | AfterEnd::Runs | AfterEnd::Goes) => {
                        let source = borrowed.source.clone();
                        self.consumed(Joined {
                            source,
                            counters: Vec::new(),
                            ..borrowed
                        })
                        .source
                    }
                    (2, AfterEnd::Quiet | AfterEnd::Runs | AfterEnd::Goes) => {
                        let method = match iterator.end_asked {
                            EndAsked::Once => self.one_of(&["nth(1)", "nth(0)", "any(|_| false)"]),
                            EndAsked::TwiceByNth => "position(|_| false)",
                        };
                        format!("trace_owned({left}, format!(\"{{:?}}\", iter.{method}));")
                    }
                    _ => format!("for item in {} {{ {leaves} {show} }}", borrowed.source),
                };
                let following = match (self.below(5), iterator.ends) {
                    (3, Ends::Uncounted | Ends::Counted) => "iter.next_back()",
                    (4, Ends::Uncounted | Ends::Counted) => {
                        "if turn % 2 == 0 { (&mut iter).next_back() } else { iter.next() }"
                    }
                    (1, Ends::Uncounted | Ends::Counted) => "iter.by_ref().rev().next()",
                    (2, Ends::Uncounted | Ends::Counted) => {
                        "if turn % 2 == 0 { iter.by_ref().rev().next() } else { iter.next() }"
                    }
                    _ => "iter.next()",
                };
                let source = format!(
                    "let mut iter = {}; trace_owned({asked}, format!(\"{{:?}}\", iter.next())); {used} \
                     for turn in 0..{} {{ trace_owned({last}, format!(\"{{:?}}\", {following})); }}",
                    iterator.source,
                    self.one_of(&["1", "4", "9"]),
                );
                let rest = Joined {
                    source: "iter".to_string(),
                    counters: Vec::new(),
                    ..iterator
                };
                let rest = match (self.below(4), rest.ends) {
                    (0, Ends::Uncounted | Ends::Counted) => {
                        format!("iter.rfold(places, |sum, item| sum / 2 + {asks})")
                    }
                    _ => rest.collected().source,
                };
                Joined {
                    source: format!("{source} trace_owned({last}, format!(\"{{:?}}\", {rest}));"),
                    counters: [iterator.counters, borrowed.counters].concat(),
                    ..borrowed
                }
            }
        };
        step.with_its_counters()
    }

    fn text_of_words(&mut self) -> String {
        let count = self.below(10);
        let letters = (0..count).map(|_| {
            self.one_of(&[
                "a", "a", "b", "é", "値", "😀", ",", ",", " ", " ", "\\n", "\\n", "\\r", "\\u{85}",
            ])
        });
        format!("\"{}\"", letters.collect::<String>())
    }

    fn step_of_iterated_texts(&mut self) -> String {
        self.calls += 5;
        let [call, asked, shown, left, last] = [4, 3, 2, 1, 0].map(|back| self.calls - back);
        let traced_word = format!("words[trace_usize({call}, {})]", self.below(2));
        let text = self.one_of(&[
            "first",
            "held",
            "held",
            "words[0]",
            "other.trim()",
            &traced_word,
        ]);
        let letter = self.one_of(&["'a'", "'b'", "'é'", "','", "' '"]);
        let usage = self.below(5);
        let front = ("", "iter.next()");
        let back = (
            ".rev()",
            self.one_of(&[
                "iter.by_ref().rev().next()",
                "iter.next_back()",
                "iter.nth_back(1)",
                "iter.rfind(|item| format!(\"{item:?}\").len() > 3)",
                "iter.by_ref().rfold(0, |sum, item| sum * 2 + format!(\"{item:?}\").len() % 5)",
            ]),
        );
        let (from_end, following) = self.one_of(&[front, front, back]);
        let (method, kind) = match self.below(9) {
            0 => ("split_whitespace()".to_string(), "text"),
            1 => ("lines()".to_string(), "text"),
            2 => ("chars()".to_string(), "char"),
            3 => ("bytes()".to_string(), "byte"),
            4 | 5 => ("char_indices()".to_string(), "pair"),
            _ => {
                let forms = match (usage, from_end) {
                    (_, ".rev()") => 7,
                    (0..=2 | 4, _) => 10,
                    _ => 9,
                };
                let pattern = self.sought_in_texts(letter, forms, asked);
                (format!("split({pattern})"), "text")
            }
        };
        let source = format!("{text}.{method}{from_end}");
        let (chain, item) = match (self.below(4), kind) {
            (0, "text") => (".map(|item| item.len())", "item"),
            (0, "char") => (".filter(|item| *item != 'a')", "item"),
            (0, "byte") => (".map(|item| item as u32 + 1)", "item"),
            (0, _) => (".filter(|(place, _)| place % 2 == 0)", "item"),
            (1, "text") => (".filter(|item| !item.is_empty())", "item"),
            (1, "pair") => (".map(|(place, letter)| (letter, place))", "item"),
            (_, "pair") => (
                "",
                self.one_of(&["(mut place, letter)", "(place, _)", "(_, letter)", "item"]),
            ),
            _ => ("", "item"),
        };
        let values = match item {
            "(mut place, letter)" => "place += turns; let item = (place, letter);",
            "(place, _)" => "let item = place;",
            "(_, letter)" => "let item = letter;",
            _ => "",
        };
        let leaves = format!(
            "turns += 1; if turns % {} == 0 {{ {}; }}",
            2 + self.below(3),
            self.one_of(&["break", "continue"])
        );
        let replaced = match text {
            "held" => self.one_of(&["", "held = other;", "held = held.trim_start_matches('a');"]),
            _ => "",
        };
        let body =
            format!("{leaves} {values} {replaced} trace_owned({shown}, format!(\"{{item:?}}\"));");
        match usage {
            0 | 1 => format!("for {item} in {source}{chain} {{ {body} }}"),
            4 => {
                let places = "let mut places = 0;";
                let iterator = Joined::new(source + chain, Asked::InSteps);
                let iterator = match from_end {
                    ".rev()" => iterator,
                    _ => iterator.only_forwards(),
                };
                let consumed = self.consumed(iterator);
                format!("{{ {places} {} }}", consumed.source)
            }
            2 => format!(
                "trace_owned({left}, format!(\"{{:?}}\", \
                 (count, {source}{chain}.collect::<Vec<_>>(), count)));"
            ),
            _ => format!(
                "{{ let mut iter = {source}{chain}; trace_owned({left}, format!(\"{{:?}}\", iter.next())); \
                 for {item} in &mut iter {{ {body} }} {replaced} \
                 trace_owned({last}, format!(\"{{:?}}\", ({following}, iter.collect::<Vec<_>>()))); }}"
            ),
        }
    }

    fn cut_values(&mut self, scope: &Scope) -> String {
        let start = variables(scope, Type::U8).pop().unwrap_or("3u8");
        let element = self.one_of(&Element::ALL);
        let values = [(); 9].map(|()| self.element_of_vector(element));
        let [
            first,
            second,
            third,
            fourth,
            fifth,
            sixth,
            seventh,
            eighth,
            ninth,
        ] = values;
        let steps = (0..4 + self.below(6)).map(|_| {
            let step = match self.below(7) {
                5 | 6 => self.step_of_missing_parts(element),
                0 => self.step_of_parts_of_texts(),
                1 | 2 => self.step_of_mutable_parts(element),
                _ => self.step_of_parts(element),
            };
            self.calls += 1;
            let call = self.calls;
            format!(
                "{step} trace_owned({call}, format!(\"{{first:?}} {{second:?}} {{rows:?}} {{text:?}}\"));"
            )
        });
        let steps: Vec<String> = steps.collect();
        let written = element.in_rust();
        let text = self.one_of(&TEXTS);
        format!(
            "{{ let start = {start}; let mut text = \"a\".to_string() + {text} + \"b\"; \
             let mut first: Vec<{written}> = vec![{first}, {second}, {third}, {fourth}]; \
             let mut second: Vec<{written}> = Vec::with_capacity(8); second.push({fifth}); \
             second.push({sixth}); second.push({seventh}); second.truncate(2); \
             let mut rows: Vec<Vec<{written}>> = vec![vec![{eighth}, {ninth}], vec![]]; {} }}",
            steps.join(" ")
        )
    }

    fn traced_usize(&mut self, value: &str) -> String {
        self.calls += 1;
        let call = self.calls;
        match self.below(3) {
            0 => format!("trace_usize({call}, {value})"),
            _ => value.to_string(),
        }
    }

    fn range_of_part(&mut self, bounds: &Bounds) -> String {
        let rare = self.one_of(&bounds.rare);
        let low = match self.below(40) {
            0 => rare,
            _ => self.one_of(&bounds.low),
        };
        let high = match self.below(40) {
            0 => rare,
            _ => self.one_of(&bounds.high),
        };
        let [low, high, last] = [low, high, bounds.last].map(|end| self.traced_usize(end));
        match self.below(6) {
            0 => "..".to_string(),
            1 => format!("{low}.."),
            2 => format!("..{high}"),
            3 => format!("..={last}"),
            4 => format!("{low}..{high}"),
            _ => format!("{low}..={last}"),
        }
    }

    fn step_of_parts(&mut self, element: Element) -> String {
        let row = self.below(2);
        let traced = format!("rows[{}]", self.traced_usize(&row.to_string()));
        let places = self.shuffled(&["first", "second", traced.as_str()]);
        let [place, other] = [places[0], places[1]];
        let name = self.one_of(&["first", "second"]);
        let [range, more] = [(); 2].map(|()| self.range_of_part(&ENDS_OF_VECTOR));
        let within = match self.below(5) {
            0 => range.clone(),
            _ => "..".to_string(),
        };
        let low = self.traced_usize("len / 2");
        let last = self.traced_usize("(len - 1)");
        let zero = self.traced_usize("0");
        let row = self.traced_usize(&row.to_string());
        let value = self.element_of_vector(element);
        self.calls += 1;
        let call = self.calls;
        let step = match self.below(20) {
            0 | 1 => format!("trace_owned({call}, format!(\"{{:?}}\", &{place}[{range}]));"),
            2 => format!(
                "trace_owned({call}, format!(\"{{:?}} {{:?}} {{:?}}\", {place}[{range}].first(), \
                 {place}[{low}..].last(), {place}[{low}..].get({zero})));"
            ),
            3 => format!(
                "let mut part = {place}[{range}].to_vec(); part.push({value}); \
                 trace_owned({call}, format!(\"{{part:?}}\"));"
            ),
            4 | 5 => format!("{place}[{range}].reverse();"),
            6 => format!(
                "if len > 0 {{ {place}[{low}..].swap({zero}, {}); {place}[..={last}].swap({zero}, {last}); }}",
                self.traced_usize("(len - 1 - len / 2)")
            ),
            7 => format!("if len > 0 {{ {place}[{low}..][{zero}] = {value}; }}"),
            8 => format!("if len > 0 {{ {place}[{within}][..={last}][{last}] = {value}; }}"),
            9 => format!("rows[{row}..][{zero}].push({value});"),
            10 => {
                format!("rows[..={row}][{row}].insert({zero}, {value}); rows[{row}..].reverse();")
            }
            11 => format!("trace_bool({call}, {place}[{range}] == {other}[..]);"),
            12 => format!(
                "for value in &{place}[{range}] {{ trace_owned({call}, format!(\"{{value:?}}\")); }}"
            ),
            13 => format!(
                "let mut rest = &{place}[{range}]; while !rest.is_empty() {{ \
                 trace_usize({call}, rest.len()); rest = &rest[1..]; }}"
            ),
            14 => format!(
                "trace_owned({call}, format!(\"{{:?}} {{}}\", &{place}[..len][{low}..][{within}], \
                 {other}[{zero}..].len()));"
            ),
            15 => format!(
                "let len = {other}.len(); {place}.extend_from_slice(&{other}[{more}]); {place}.truncate(6); {place}.push({value});"
            ),
            16 => format!("{name} = rows[{zero}][{within}].to_vec(); {name}.push({value});"),
            17 => format!(
                "let part = if len > trace_usize({call}, 1) {{ &{place}[{range}] }} else {{ &{other}[..] }}; \
                 trace_bool({call}, part.contains(&{value}));"
            ),
            18 => format!(
                "trace_owned({call}, format!(\"{{:?}}\", ({place}[{range}].len(), trace_usize({call}, 7), \
                 {place}[{low}..].is_empty())));"
            ),
            _ => format!("rows = rows[{zero}..=1].to_vec(); rows[..{zero} + 1][0].push({value});"),
        };
        format!("let len = {place}.len(); {step}")
    }

    fn step_of_mutable_parts(&mut self, element: Element) -> String {
        let row = format!("rows[{}]", self.below(2));
        let places = self.shuffled(&["first", "second", row.as_str()]);
        let [place, other] = [places[0], places[1]];
        let range = self.range_of_part(&ENDS_OF_VECTOR);
        let part = match self.below(6) {
            0 | 1 => format!("&mut {place}[{range}]"),
            2 => format!("&mut {place}[..][{range}]"),
            3 => format!("all_of(&mut {place})"),
            4 => format!("rest_of(&mut {place}, 0)"),
            _ => format!("&mut {place}"),
        };
        let low = self.traced_usize("len / 2");
        let zero = self.traced_usize("0");
        let [value, changed] = [(); 2].map(|()| self.element_of_vector(element));
        let written = element.in_rust();
        self.calls += 1;
        let call = self.calls;
        let step = match self.below(14) {
            0 => format!("trace_usize({call}, turned({part}));"),
            1 => format!("filled({part}, {value});"),
            2 => format!("trace_usize({call}, moved_up({part}));"),
            3 => format!(
                "let part: &mut [{written}] = {part}; if !part.is_empty() {{ part[{zero}] = {value}; }} \
                 part.reverse(); trace_owned({call}, format!(\"{{part:?}}\"));"
            ),
            4 => format!("filled(rest_of(&mut {place}, {low}), {value});"),
            5 => format!(
                "if len > 0 {{ let part = &mut {place}[..]; let kept = (part[{zero}].clone(), {{ part[0] = {value}; \
                 turned(part) }}); trace_owned({call}, format!(\"{{kept:?}}\")); }}"
            ),
            6 => format!(
                "let part = &mut {place}[{range}]; let again = &mut part[..]; let size = turned(again); \
                 trace_usize({call}, size + part.len()); filled(part, {value});"
            ),
            7 => format!(
                "let mut change = |part: &mut [{written}]| {{ if part.len() > 1 {{ part.swap({zero}, 1); }} \
                 part.len() }}; trace_usize({call}, change({part}) + change(&mut {other}));"
            ),
            8 => format!(
                "let part: &mut [{written}] = if len > {zero} {{ {part} }} else {{ &mut {other} }}; \
                 trace_usize({call}, turned(part));"
            ),
            9 => format!(
                "let ref mut part = {place}[{range}]; turned(part); \
                 match {other}[..] {{ ref mut part => filled(part, {value}) }}"
            ),
            10 => format!(
                "let part = &mut {place}[{range}]; let copy = part.to_vec(); filled(part, {value}); \
                 trace_bool({call}, *part == copy[..]); {place}.push({changed}); turned(&mut {place});"
            ),
            11 => format!(
                "turned(&mut rows); filled(&mut rows[{zero}..], vec![{value}]); \
                 filled(&mut rows[1], {changed}); rows[{zero}].push({value});"
            ),
            12 => format!(
                "let mut part = &mut {place}[..]; turned(part); if len > 1 {{ part = &mut {other}; }} \
                 filled(part, {value});"
            ),
            _ => format!(
                "let mut turn = || {{ let part = &mut {place}[{range}]; turned(part) }}; \
                 trace_usize({call}, turn() + turn());"
            ),
        };
        format!("let len = {place}.len(); {step}")
    }

    fn step_of_parts_of_texts(&mut self) -> String {
        let [range, more] = [(); 2].map(|()| self.range_of_part(&ENDS_OF_TEXT));
        let word = self.one_of(&TEXTS);
        self.calls += 1;
        let call = self.calls;
        let step = match self.below(7) {
            0 => format!("trace_owned({call}, text[{range}].to_string());"),
            1 => format!(
                "trace_owned({call}, format!(\"{{}} {{:?}}\", &text[{range}], &text[{more}]));"
            ),
            2 => format!("trace_bool({call}, text[{range}] == text[{more}]);"),
            3 => format!("trace_bool({call}, &text[{range}] < {word});"),
            4 => format!("text = \"a\".to_string() + &text[{range}] + {word} + \"b\";"),
            5 => format!(
                "let kept = text[{range}].to_string(); text.push_str({word}); text.push('b'); \
                 trace_owned({call}, kept);"
            ),
            _ => format!(
                "trace_usize({call}, match &text[{range}] {{ \"a\" => 1, \"b\" | \"ab\" => 2, part => part.len() }});"
            ),
        };
        format!("let size = text.len(); {step}")
    }

    fn range_that_may_miss(&mut self) -> String {
        let [low, high] = [(); 2].map(|()| {
            let end = match self.below(30) {
                0 => "usize::MAX".to_string(),
                1 => "start as usize".to_string(),
                2 | 3 => "len".to_string(),
                _ => self.below(5).to_string(),
            };
            self.traced_usize(&end)
        });
        match self.below(9) {
            0 => "..".to_string(),
            1 => format!("{low}.."),
            2 => format!("..{high}"),
            3 => format!("..={high}"),
            4 | 5 => format!("{low}..={high}"),
            6 => format!("places_of({low}, {high})"),
            _ => format!("{low}..{high}"),
        }
    }

    fn step_of_missing_parts(&mut self, element: Element) -> String {
        let row = format!("rows[{}]", self.below(2));
        let places = self.shuffled(&["first", "second", row.as_str()]);
        let [place, other] = [places[0], places[1]];
        let text = self.one_of(&["text", "wide", "\"aé\"", "wide[1..]"]);
        let [range, more, last] = [(); 3].map(|()| self.range_that_may_miss());
        let [low, high] = [(); 2].map(|()| self.below(4));
        let value = self.element_of_vector(element);
        self.calls += 1;
        let call = self.calls;
        let step = match self.below(14) {
            0 => format!("trace_owned({call}, format!(\"{{:?}}\", {place}.get({range})));"),
            1 | 2 => format!(
                "trace_owned({call}, format!(\"{{:?}} {{:?}}\", {text}.get({range}), wide.get({more})));"
            ),
            3 => format!(
                "if let Some(part) = {place}.get({range}) {{ trace_usize({call}, part.len()); }} \
                 else if let Some(part) = {text}.get({more}) {{ trace_owned({call}, part.to_string()); }}"
            ),
            4 => format!("trace_bool({call}, {place}.get({range}) == {other}.get({more}));"),
            5 => format!(
                "trace_owned({call}, format!(\"{{:?}} {{}}\", {place}.get({range}).unwrap_or(&{other}[..]), \
                 {text}.get({more}).unwrap_or(\"none\")));"
            ),
            6 => format!(
                "let kept = {place}.get({range}).map(|part| part.to_vec()); {place}.push({value}); \
                 {place}.truncate(6); trace_owned({call}, format!(\"{{kept:?}}\"));"
            ),
            7 => format!(
                "trace_usize({call}, match {text}.get({range}) {{ Some(\"\") => 7, Some(\"a\" | \"é\") => 8, \
                 Some(part) => part.len(), None => 9 }});"
            ),
            8 => format!(
                "let held = {low}..{high}; trace_owned({call}, format!(\"{{:?}} {{:?}} {{:?}}\", \
                 {text}.get(held.clone()), {place}.get(held.clone()), held));"
            ),
            9 => format!(
                "let held = {low}..={high}; trace_owned({call}, format!(\"{{:?}} {{:?}}\", \
                 {place}.get(held.clone()), {text}.get(held)));"
            ),
            10 => format!(
                "let mut at = {low}; while let Some(pair) = {place}.get(at..at + 2) {{ \
                 trace_owned({call}, format!(\"{{pair:?}}\")); at += 1; }}"
            ),
            11 => format!(
                "let found = {place}.get({range}).and_then(|part| part.get({more})).and_then(|part| part.get({last})); \
                 trace_owned({call}, format!(\"{{:?}} {{}}\", found, found.is_some()));"
            ),
            12 => format!(
                "let sizes = |part: std::ops::Range<usize>| {text}.get(part).map(|part| part.len()); \
                 trace_owned({call}, format!(\"{{:?}} {{:?}}\", sizes({low}..{high}), sizes({high}..{low})));"
            ),
            _ => format!(
                "trace_owned({call}, format!(\"{{:?}}\", rows.get({range}).map(|part| part.len())));"
            ),
        };
        format!("let len = {place}.len(); let wide = \"é€😀a\"; {step}")
    }

    fn matched_with_constants(&mut self) -> String {
        let ty = self.one_of(&Type::INTEGERS);
        let (written, name) = (ty.in_rust(), ty.in_names());
        self.calls += 1;
        let call = self.calls;
        let [first, second] = ["FIRST", "SECOND"].map(|constant| format!("{constant}_{call}"));
        let [factor, less, mask, count] = [1000, 1000, 100, 7].map(|limit| self.below(limit));
        let changed = match self.below(6) {
            0 => format!("!{first}"),
            1 => format!("{first} ^ {mask}"),
            2 => format!("{first} & {mask} | 1"),
            3 => format!("{first} / 3 - {first} % 2"),
            4 => format!("{first} >> {count}"),
            _ => format!("(({first} as i64) << {count}) as {written}"),
        };
        let changed = match (self.below(2), ty) {
            (0, Type::I8 | Type::I32 | Type::I64) => changed,
            _ => format!("{first} << {count}"),
        };
        let operator = self.one_of(&["&", "|", "^"]);
        let more = self.one_of(&["==", "!="]);
        format!(
            "{{ const {first}: {written} = (7 * {factor} - {less}i64) as {written}; \
             const {second}: {written} = {changed}; \
             trace_{name}({call}, {first} {operator} {second}); \
             for item in vec![{first}, {second}, {mask}, 0, {first} {operator} {second}] {{ \
             trace_u8({call}, match item {{ {first} => 1, \
             seen @ ..={second} if seen {more} {mask} => 2, {second} => 3, 0..=9 => 4, \
             {first}.. => 5, _ => 6 }}); }} }}"
        )
    }

    fn with_an_expected_type(&mut self) -> String {
        let ty = self.one_of(&Type::BASIC);
        let typed = Literals::TypedByContext;
        let values = [(); 3].map(|()| self.leaf(ty, typed, &vec![]));
        let [value, inside, changed] = values.map(|value| match ty {
            Type::Str => format!("{value}.to_string()"),
            _ => value,
        });
        let of = match ty {
            Type::Str => "String".to_string(),
            _ => ty.in_rust(),
        };
        let expected = match ty {
            Type::Str => "&str".to_string(),
            _ => format!("&{of}"),
        };
        let shared = [
            "one",
            "twice",
            "&inside",
            "match twice { ref more => more }",
        ];
        let first = self.one_of(&["one", "twice", "&inside", "&mut changed"]);
        let [second, third] = [(); 2].map(|()| self.one_of(&shared));
        let which = self.one_of(&["true", "false"]);
        let called = match self.below(8) {
            0 => format!("choose({which}, {first}, {second})"),
            1 => format!("choose({which}, {first}, choose({which}, {second}, {third}))"),
            2 => format!("{{ let held: Held<{expected}> = Held::new({first}); held.value }}"),
            3 => format!(
                "{{ let found: Option<{expected}> = choose({which}, Some({first}), None); \
                 found.unwrap_or({second}) }}"
            ),
            4 => format!(
                "{{ let (seen, _): ({expected}, {expected}) = paired({first}, {second}); seen }}"
            ),
            5 => format!("applied({second}, |value| value)"),
            6 => format!("match {which} {{ true => unchanged({first}), false => {second} }}"),
            _ => format!("(Word {{ text: \"\" }}).kept({first}, &{which})"),
        };
        self.calls += 1;
        let (name, call) = (ty.in_names(), self.calls);
        let traced = match ty {
            Type::Str => format!("trace_owned({call}, seen.to_string())"),
            _ => format!(
                "trace_{name}({call}, {})",
                self.copied_from_reference(ty, "seen")
            ),
        };
        format!(
            "{{ let one: &{of} = &{value}; let twice = match one {{ ref twice => twice }}; \
             let inside: Box<{of}> = Box::new({inside}); let mut changed: {of} = {changed}; \
             changed = choose({which}, changed, {value}); \
             let seen: {expected} = {called}; {traced}; }}"
        )
    }

    fn evaluated_beside_changes(&mut self, scope: &Scope) -> String {
        let start = variables(scope, Type::U8).pop().unwrap_or("3u8");
        let [first, second, third] = [(); 3].map(|()| self.byte());
        self.calls += 1;
        let call = self.calls;
        let evaluated = match self.below(14) {
            0..=2 => {
                let operator = self.one_of(&["+", "+", "-", "*", "/", "%", "^"]);
                format!("trace_u8({call}, {first} {operator} {second})")
            }
            3 => {
                let operator = self.one_of(&["==", "<", ">="]);
                format!("trace_bool({call}, {first} {operator} {second})")
            }
            4 => format!("trace_t0({call}, ({first}, {second}))"),
            5 => format!("trace_c0({call}, vec![{first}, {second}, {third}])"),
            6 => {
                let fields = [
                    format!("value: {first}"),
                    format!("items: vec![{second}, {third}]"),
                ];
                let fields = self.shuffled_text(&fields).join(", ");
                format!("trace_s{STRUCTS}({call}, Held {{ {fields} }})")
            }
            7 => format!("trace_t0({call}, paired({first}, {second}))"),
            8 => format!(
                "trace_s{STRUCTS}({call}, Held {{ value: {first}, ..Held::new({second}) }})"
            ),
            9 => {
                let [index, row, column] = [(); 3].map(|()| self.index_beside_changes());
                format!("bytes[{index}] += &rows[{row}][{column}]")
            }
            10 => {
                let (row, pushed) = (self.index_beside_changes(), self.byte_apart());
                format!("rows[{row}].push({pushed})")
            }
            11 => {
                let operator = self.one_of(&["&", "|"]);
                format!("trace_bool({call}, ({first} > 1) {operator} ({second} > 1))")
            }
            _ => {
                let place = self.place_of_byte();
                let operator = self.one_of(&["=", "=", "+=", "-=", "/="]);
                format!("{place} {operator} {first}")
            }
        };
        self.calls += 3;
        let last = self.calls;
        format!(
            "{{ let mut place = {start} as usize % 4; let mut sizes: Vec<usize> = vec![1, 0, 2]; \
             let mut bytes: Vec<u8> = vec![2, 0, 7]; let mut rows = vec![vec![1, 5, 0], vec![3, 4], bytes.clone()]; \
             {evaluated}; trace_usize({}, place + sizes.len()); trace_c0({}, bytes); trace_c1({last}, rows); }}",
            last - 2,
            last - 1
        )
    }

    fn index_beside_changes(&mut self) -> String {
        self.calls += 1;
        let call = self.calls;
        match self.below(12) {
            0 | 1 => "place".to_string(),
            2 => "1".to_string(),
            3..=5 => format!("trace_usize({call}, place)"),
            6 => format!("trace_usize({call}, 0)"),
            7 => "{ place += 1; place }".to_string(),
            8 => "sizes[place]".to_string(),
            9 => "{ sizes.push(1); sizes.len() - 3 }".to_string(),
            10 => "made(|| { place += 1; place })".to_string(),
            _ => "exchanged(&mut place, 2)".to_string(),
        }
    }

    fn place_of_byte(&mut self) -> String {
        let [row, column] = [(); 2].map(|()| self.index_beside_changes());
        match self.below(2) {
            0 => format!("bytes[{row}]"),
            _ => format!("rows[{row}][{column}]"),
        }
    }

    fn byte_apart(&mut self) -> String {
        self.calls += 1;
        let call = self.calls;
        match self.below(6) {
            0..=2 => format!("trace_u8({call}, {})", self.below(4)),
            3 => "{ place = 1; 2 }".to_string(),
            4 => "made(|| { place = 0; 3 })".to_string(),
            _ => format!("({} as u8)", self.index_beside_changes()),
        }
    }

    fn byte(&mut self) -> String {
        match self.below(6) {
            0 | 1 => self.byte_apart(),
            2 => format!(
                "exchanged(&mut {}, {})",
                self.place_of_byte(),
                self.byte_apart()
            ),
            _ => self.place_of_byte(),
        }
    }

    fn else_ifs(&mut self, ty: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        let depth = depth.min(2);
        let branches = (0..self.below(4).saturating_sub(1)).map(|_| {
            let (condition, copies, inside) = self.conditions(scope, depth);
            let then = self.body(ty, literals, &inside, depth, Ending::MayLeave);
            format!(" else if {condition} {{ {copies}{then} }}")
        });
        branches.collect()
    }

    fn set_later(&mut self, scope: &Scope, depth: u32) -> String {
        let is_reference = self.below(2) == 0;
        let of_bytes = self.below(3) > 0;
        let (id, element) = match of_bytes {
            true => (BYTES, Type::U8),
            false => (OF_STRINGS, Type::String),
        };
        let from = self.whole(id, scope, depth);
        let next = match is_reference {
            true => "item".to_string(),
            false => self.copied_from_reference(element, "item"),
        };
        let uses = (0..1 + self.below(3)).map(|_| {
            let literal = match of_bytes {
                true => self.one_of(&["1", "2", "100"]),
                false => self.one_of(&TEXTS[..4]),
            };
            let (first, second) = match (of_bytes, is_reference, self.below(5)) {
                (true, _, 0..=2) => {
                    let item = self.one_of(&["item", "*item", literal]);
                    let operator = self.one_of(&["+", "-", "*", "/", "%"]);
                    let sum = match self.below(2) {
                        0 => format!("last {operator} {item}"),
                        _ => format!("{item} {operator} last"),
                    };
                    let assigning = self.one_of(&["=", "+=", "-="]);
                    return format!("found {assigning} {sum}; ");
                }
                (true, false, 3) => {
                    let operator = self.one_of(&["+=", "-=", "*="]);
                    return format!(
                        "let mut other = last; other {operator} {literal}; found = other; "
                    );
                }
                (_, true, _) => ("last", "item"),
                (_, false, 4) => ("&last", "item"),
                (false, _, 3) => ("last", literal),
                (_, false, _) => ("last", "*item"),
            };
            let (first, second) = match self.below(2) {
                0 => (first, second),
                _ => (second, first),
            };
            let operator = match second == literal || first == literal {
                true => self.one_of(&["==", "!="]),
                false => self.one_of(&["==", "!=", "<", "<=", ">", ">="]),
            };
            format!("if {first} {operator} {second} {{ found += 1; }} ")
        });
        let uses: String = uses.collect();
        self.calls += 1;
        format!(
            "{{ let mut before = None; let mut found = 0; for item in &{from} {{ \
             match before {{ Some(last) => {{ {uses}}} None => {{}} }} before = Some({next}); }} \
             trace_u8({}, found); }}",
            self.calls
        )
    }

    fn changed_through_a_reference(&mut self, scope: &Scope) -> String {
        let id = self.below(self.enums.len());
        let any = self.one_of(&Type::all());
        let ty = self.one_of(&[
            Type::Enum(id),
            Type::Enum(DATA),
            Type::Enum(WITH_STRUCTS),
            any,
        ]);
        let name = ty.in_names();
        let starts = [(); 3].map(|()| self.leaf(ty, Literals::WithSuffix, scope));
        let starts = starts.join(", ");
        let copy = self.copied(ty, "seen");
        let borrowed = self.one_of(&["&mut seen", "&mut seen", "lent(&mut seen)"]);
        let steps = self.steps(ty, "held", scope, 3);
        let returned = self.step_through_a_result(ty, scope);
        self.calls += 2;
        let last = self.calls;
        format!(
            "for start in vec![{starts}] {{ let by = 1; let mut seen = start; let old = {copy}; \
             {{ let held = {borrowed}; {returned}{steps}}} trace_{name}({}, seen); trace_{name}({last}, old); }}",
            last - 1
        )
    }

    fn step_through_a_result(&mut self, ty: Type, scope: &Scope) -> String {
        let next = self.leaf(ty, Literals::TypedByContext, scope);
        let name = ty.in_names();
        match self.below(4) {
            0 => format!("*lent(held) = {next}; "),
            1 => {
                let read = match self.is_copy(ty) {
                    true => "*lent(held)",
                    false => "lent(held).clone()",
                };
                self.calls += 3;
                let last = self.calls;
                format!(
                    "let found = ({read}, exchanged(lent(held), {next}), {read}); \
                     trace_{name}({}, found.0); trace_{name}({}, found.1); trace_{name}({last}, found.2); ",
                    last - 2,
                    last - 1
                )
            }
            _ => String::new(),
        }
    }

    fn steps(&mut self, ty: Type, held: &str, scope: &Scope, depth: u32) -> String {
        let steps = (0..1 + self.below(2)).map(|_| self.step(ty, held, scope, depth));
        steps.collect()
    }

    fn step(&mut self, ty: Type, held: &str, scope: &Scope, depth: u32) -> String {
        let next = self.leaf(ty, Literals::TypedByContext, scope);
        let read = self.copied_from_reference(ty, held);
        let name = ty.in_names();
        let inside = depth.checked_sub(1);
        match (self.below(9), inside) {
            (0, _) => format!("*{held} = {next}; "),
            (1, _) => {
                self.calls += 1;
                let given = self.one_of(&["", "&mut *"]);
                let call = self.calls;
                format!("trace_{name}({call}, exchanged({given}{held}, {next})); ")
            }
            (2, _) => {
                self.calls += 3;
                let last = self.calls;
                format!(
                    "let found = ({read}, exchanged({held}, {next}), {read}); \
                     trace_{name}({}, found.0); trace_{name}({}, found.1); trace_{name}({last}, found.2); ",
                    last - 2,
                    last - 1
                )
            }
            (3, Some(depth)) => {
                let steps = self.steps(ty, held, scope, depth);
                format!("{{ let mut change = || {{ {steps}}}; change(); change(); }} ")
            }
            (4, Some(depth)) => {
                let steps = self.steps(ty, "again", scope, depth);
                format!("{{ let again = &mut *{held}; {steps}}} ")
            }
            (_, inside) => match (ty, inside) {
                (Type::Struct(_) | Type::Tuple(_), Some(depth)) if self.below(2) == 0 => {
                    let fields = self.fields(ty).into_iter();
                    let fields: Fields = fields.filter(|(_, ty)| *ty != Type::Unit).collect();
                    let (field, of) = self.one_of(&fields);
                    let steps = self.steps(of, "part", scope, depth);
                    format!("{{ let part = &mut {held}.{field}; {steps}}} ")
                }
                (Type::Enum(id), Some(depth)) if self.below(3) > 0 => {
                    self.step_in_every_variant(id, held, scope, depth)
                }
                (Type::Struct(_) | Type::Tuple(_) | Type::Enum(_), Some(depth)) => {
                    self.step_by_pattern(ty, held, scope, depth)
                }
                (Type::Box(id), Some(depth)) => {
                    let steps = self.steps(BOXES[id], "part", scope, depth);
                    format!("{{ let part = &mut **{held}; {steps}}} ")
                }
                (Type::Collection(id), Some(depth)) => {
                    let typed = Literals::TypedByContext;
                    match COLLECTIONS[id] {
                        Collection::Vec(element) => {
                            let added = self.leaf(element, typed, scope);
                            let steps = self.steps(element, "part", scope, depth);
                            let index = self.one_of(&["0", "held_len - 1"]);
                            format!(
                                "{held}.push({added}); {{ let held_len = {held}.len(); \
                                 let part = &mut {held}[{index}]; {steps}}} "
                            )
                        }
                        Collection::Map(key, value) => {
                            let added = self.leaf(value, typed, scope);
                            let key = self.key(key, &vec![], 0);
                            format!("{held}.insert({key}, {added}); ")
                        }
                        Collection::Set(member) => {
                            format!("{held}.insert({}); ", self.key(member, &vec![], 0))
                        }
                    }
                }
                (Type::String, _) => {
                    let text = self.one_of(&TEXTS);
                    match self.below(3) {
                        0 => format!("{held}.push('b'); "),
                        1 => format!("{held}.push_str({text}); "),
                        _ => format!("*{held} += {text}; "),
                    }
                }
                (Type::U8 | Type::I8 | Type::I32 | Type::I64 | Type::Usize | Type::Bool, _) => {
                    let operator = self.one_of(&["^=", "|=", "&="]);
                    format!("*{held} {operator} {next}; ")
                }
                _ => format!("*{held} = {next}; "),
            },
        }
    }

    fn step_in_every_variant(
        &mut self,
        id: usize,
        held: &str,
        scope: &Scope,
        depth: u32,
    ) -> String {
        let arms = self.every_variant(id, Bound::Exclusive).into_iter();
        let arms = arms.map(|(pattern, bindings)| {
            let names = bindings.iter();
            let scope = names.fold(scope.clone(), |scope, binding| {
                without(&scope, binding.name)
            });
            let known = bindings.iter().filter(|binding| binding.ty != Type::Unit);
            let steps = known.map(|binding| match (binding.ty, depth.checked_sub(1)) {
                (Type::Enum(id), Some(depth)) => {
                    self.step_in_every_variant(id, binding.name, &scope, depth)
                }
                (ty, _) => self.step(ty, binding.name, &scope, depth),
            });
            format!("{pattern} => {{ {}}} ", steps.collect::<String>())
        });
        let arms: String = arms.collect();
        let ty = Type::Enum(id);
        self.calls += 1;
        let seen = self.copied_from_reference(ty, held);
        let name = ty.in_names();
        format!(
            "match {held} {{ {arms}}} trace_{name}({}, {seen}); ",
            self.calls
        )
    }

    fn step_by_pattern(&mut self, ty: Type, held: &str, scope: &Scope, depth: u32) -> String {
        let (naming, subject) = self.one_of(&[
            (Naming::ByMode, ""),
            (Naming::ByMode, ""),
            (Naming::ByMode, "&mut *"),
            (Naming::ByKeyword, "*"),
        ]);
        let place = self.place();
        let arms = (0..1 + self.below(3)).map(|_| {
            let names = self.shuffled(&NAMES).into_iter();
            let names = names.filter(|name| *name != held).collect();
            self.binding = naming;
            let found = match subject {
                "" => self.patterns_on_receiver((ty, place), Bound::Exclusive, names),
                _ => self.patterns((ty, place), Bound::Exclusive, names, 3),
            };
            self.binding = Naming::ByMode;
            let guard = match self.below(3) == 0 {
                true => Some(self.comparison_of_bindings(&found.bindings)),
                false => None,
            };
            (
                found.pattern,
                guard,
                self.changed_bindings(&found.bindings, (ty, held), scope, depth),
            )
        });
        let arms: Vec<(String, Option<String>, String)> = arms.collect();
        let (pattern, guard, body) = &arms[0];
        let chained = guard.iter().map(|guard| format!(" && {guard}"));
        let chained: String = chained.collect();
        let subject = format!("{subject}{held}");
        match self.below(5) {
            0 => format!("if let {pattern} = {subject}{chained} {{ {body}}} "),
            1 => format!(
                "{{ let mut turns = 0; while let {pattern} = {subject}{chained} {{ \
                 turns += 1; {body}if turns > 2 {{ break; }} }} }} "
            ),
            2 => format!("loop {{ let ({pattern}) = {subject} else {{ break; }}; {body}break; }} "),
            _ => {
                let arms = arms.iter().map(|(pattern, guard, body)| {
                    let guard = guard.iter().map(|guard| format!(" if {guard}"));
                    format!("{pattern}{} => {{ {body}}} ", guard.collect::<String>())
                });
                format!(
                    "match {subject} {{ {}_ => {{}} }} ",
                    arms.collect::<String>()
                )
            }
        }
    }

    fn changed_bindings(
        &mut self,
        bindings: &[Binding],
        (ty, held): (Type, &str),
        scope: &Scope,
        depth: u32,
    ) -> String {
        let names = bindings.iter();
        let scope = names.fold(scope.clone(), |scope, binding| {
            without(&scope, binding.name)
        });
        let known = bindings.iter().filter(|binding| binding.ty != Type::Unit);
        let known: Vec<&Binding> = known.collect();
        let changes = (0..self.below(4)).map(|_| {
            if known.is_empty() {
                return String::new();
            }
            let Binding { name, ty, bound } = self.one_of(&known);
            match bound {
                Bound::Exclusive => self.step(*ty, name, &scope, depth),
                _ => {
                    self.calls += 1;
                    let read = self.copied_from_reference(*ty, name);
                    format!("trace_{}({}, {read}); ", ty.in_names(), self.calls)
                }
            }
        });
        let changes: String = changes.collect();
        match self.below(3) {
            0 => {
                let next = self.leaf(ty, Literals::TypedByContext, &scope);
                format!("{changes}*{held} = {next}; ")
            }
            _ => changes,
        }
    }

    fn replaced_while_used(&mut self) -> String {
        let [first, second, third] = [(); 3].map(|()| self.one_of(&TEXTS));
        let is_field = self.below(2) == 0;
        let (made, seen) = match is_field {
            true => (
                format!("Held::<&'static str> {{ value: {first}, items: vec![] }}"),
                "seen.value",
            ),
            false => (first.to_string(), "seen"),
        };
        let replaced = match (self.below(6), is_field) {
            (0 | 1, true) => format!("seen.renew({second});"),
            (2, true) => format!("let mut renew = || seen.renew({second}); renew();"),
            (0, false) => format!("let mut renew = || seen = {second}; renew();"),
            (3, _) => format!("({seen}, other) = (other, {seen});"),
            (4, _) => format!("if other.len() < 9 {{ {seen} = {second}; }}"),
            _ => format!("{seen} = {second};"),
        };
        let taken = format!("|turn: usize| {seen}.len() + turn");
        let used = match self.below(12) {
            0 => format!("followed({taken}, {{ {replaced} 1 }})"),
            1 => format!("followed(size, {{ {replaced} 1 }})"),
            2 => format!("followed(&size, {{ {replaced} 1 }})"),
            3 => format!("{{ {replaced} size(1) }}"),
            4 => format!("size({{ {replaced} 1 }})"),
            5 => format!(
                "{{ let mut total = 0; for turn in 0..3 {{ total += size(turn); {replaced} }} total }}"
            ),
            6 => format!("{{ let more = |turn| size(turn) + 1; {replaced} more(2) }}"),
            7 => format!(
                "{{ let found = (size(0), {{ {replaced} 1 }}, size(2)); found.0 * 100 + found.2 }}"
            ),
            8 => format!(
                "if let Some(turn) = {{ {replaced} Some(2) }} && size(turn) > 3 {{ size(1) }} \
                 else {{ 0 }}"
            ),
            9 => format!(
                "{{ let mut total = 0; while let Some(turn) = {{ {replaced} Some(total) }} \
                 && turn < 9 {{ total += size(1); }} total }}"
            ),
            10 if is_field => format!("seen.renewed({third}, {taken})"),
            11 if is_field => format!("seen.size_before({third})"),
            _ => format!(
                "match {{ {replaced} size(1) }} {{ turn if size(turn) > 4 => size(2), _ => 0 }}"
            ),
        };
        self.calls += 1;
        let call = self.calls;
        self.calls += 1;
        let last = self.calls;
        format!(
            "{{ let mut other = {third}; let mut seen = {made}; let size = {taken}; \
             trace_usize({call}, {used}); trace_usize({last}, {seen}.len() + other.len()); }}"
        )
    }

    fn built_around(&mut self, values: [&str; 2]) -> [String; 2] {
        let (before, after) = self.one_of(&[
            ("{ ", " }"),
            ("(", ", 1u8)"),
            ("Some(", ")"),
            ("Box::new(", ")"),
            ("vec![", "]"),
            ("Held { value: ", ", items: vec![] }"),
        ]);
        values.map(|value| format!("{before}{value}{after}"))
    }

    fn read_before_a_change(&mut self, scope: &Scope) -> String {
        let typed = Literals::TypedByContext;
        let ty = self.one_of(&[
            Type::U8,
            Type::I64,
            Type::String,
            Type::Tuple(PAIR),
            Type::F64,
        ]);
        let of = ty.in_rust();
        let [made, next, value] = [(); 3].map(|()| self.leaf(ty, typed, scope));
        let form = self.below(5);
        let (held, read, place) = match form {
            0 => (
                format!("let mut held: Box<{of}> = Box::new({made});"),
                "(*held)",
                "held",
            ),
            1 => (
                format!("let mut held: Box<{of}> = Box::new({made}); let read = &held;"),
                "(**read)",
                "held",
            ),
            2 => (
                format!("let mut held: (u8, Box<{of}>) = (0, Box::new({made})); let read = &held;"),
                "(*read.1)",
                "held.1",
            ),
            3 => (
                format!(
                    "let mut held: Held<Box<{of}>> = Held {{ value: Box::new({made}), items: vec![] }}; \
                     let read = &held.value;"
                ),
                "(**read)",
                "held.value",
            ),
            _ => (
                format!(
                    "let mut held: Vec<Box<{of}>> = vec![Box::new({made})]; let read = &held[0];"
                ),
                "(**read)",
                "held[0]",
            ),
        };
        let change = match self.below(7) {
            0 => format!("*{place} = {next};"),
            1 => format!("{place} = Box::new({next});"),
            2 => format!("put_in(&mut *{place}, {next});"),
            3 => format!("put_in(&mut {place}, Box::new({next}));"),
            4 => format!("let other = &mut {place}; **other = {next};"),
            5 => format!("let mut change = || {{ *{place} = {next}; }}; change();"),
            _ => format!("for turn in 0..3 {{ if turn == 1 {{ *{place} = {next}; }} }}"),
        };
        let is_moved = form < 4 && self.below(3) == 0;
        let [later, left] = match is_moved {
            true => [format!("opened({place}, {next})"), String::new()],
            false => {
                self.calls += 1;
                let (name, left) = (ty.in_names(), self.copied(ty, &format!("(*{place})")));
                let left = format!("trace_{name}({}, {left});", self.calls);
                [format!("{{ {change} {value} }}"), left]
            }
        };
        let first = self.copied(ty, read);
        let compared = match ty {
            Type::Tuple(_) => format!("{{ {first} }}"),
            _ => first.clone(),
        };
        let name = ty.in_names();
        self.calls += 1;
        let call = self.calls;
        let [built, other] = self.built_around([&first, &later]);
        let seen = match self.below(12) {
            0 => format!("trace_{name}({call}, choose(true, {first}, {later}));"),
            1 => format!("trace_{name}({call}, ({first}, {later}).0);"),
            2 => {
                format!("let list = vec![{first}, {later}]; trace_{name}({call}, list[0].clone());")
            }
            3 => format!("trace_{name}({call}, paired({first}, {later}).0);"),
            4 => format!(
                "let whole: Held<{of}> = Held {{ value: {first}, items: vec![{later}] }}; \
                 trace_{name}({call}, whole.value);"
            ),
            5 => format!("trace_bool({call}, {compared} == {later});"),
            6 => {
                format!("trace_{name}({call}, match ({first}, {later}) {{ (first, _) => first }});")
            }
            7 | 8 => format!("trace_owned({call}, text_of_lent(&{built}, {later}));"),
            9 => format!("trace_bool({call}, &{built} == &{other});"),
            10 => format!(
                "trace_{name}({call}, Held {{ value: {first}, items: vec![] }}.beside({later}));"
            ),
            _ => match ty {
                Type::U8 | Type::I64 | Type::String | Type::Tuple(_) => {
                    let stored = self.one_of(&["insert", "entry"]);
                    let stored = match stored {
                        "insert" => format!("found.insert({first}, {later});"),
                        _ => format!("found.entry({first}).or_insert({later});"),
                    };
                    format!(
                        "let mut found: HashMap<{of}, {of}> = HashMap::new(); {stored} \
                         trace_bool({call}, found.contains_key(&{made}));"
                    )
                }
                _ => format!("trace_bool({call}, {first} < {later});"),
            },
        };
        format!("{{ {held} {seen} {left} }}")
    }

    fn changed_after_a_new_target(&mut self, scope: &Scope) -> String {
        let typed = Literals::TypedByContext;
        let ty = self.one_of(&[Type::U8, Type::String, Type::Tuple(PAIR), Type::F64]);
        let of = ty.in_rust();
        let (whole, [before, after], place, pattern) = self.one_of(&[
            ("Way<T, u8>", ["Way::V1(", ")"], "held", "Way::V1(named)"),
            (
                "Way<u8, T>",
                ["Way::V2 { len: 1, value: ", " }"],
                "&mut *held",
                "Way::V2 { value: named, .. }",
            ),
            (
                "Way<Way<T, u8>, u8>",
                ["Way::V1(Way::V1(", "))"],
                "held",
                "Way::V1(Way::V1(named))",
            ),
            (
                "Held<Way<T, u8>>",
                ["Held { items: vec![], value: Way::V1(", ") }"],
                "&mut held.value",
                "Way::V1(named)",
            ),
            (
                "Vec<Way<T, u8>>",
                ["vec![Way::V1(", ")]"],
                "&mut held[0]",
                "Way::V1(named)",
            ),
            (
                "Box<Held<Way<T, u8>>>",
                ["Box::new(Held { items: vec![], value: Way::V1(", ") })"],
                "&mut held.value",
                "Way::V1(named)",
            ),
            (
                "Held<Box<(Way<T, u8>, u8)>>",
                [
                    "Held { items: vec![], value: Box::new((Way::V1(",
                    "), 1)) }",
                ],
                "&mut held.value.0",
                "Way::V1(named)",
            ),
            (
                "HashMap<u8, Way<T, u8>>",
                [
                    "{ let mut held = HashMap::new(); held.insert(1, Way::V1(",
                    ")); held }",
                ],
                "held.get_mut(&1).unwrap()",
                "Way::V1(named)",
            ),
            ("Option<T>", ["Some(", ")"], "held", "Some(named)"),
        ]);
        let whole = whole.replace('T', &of);
        let [first, second] = [(); 2].map(|()| self.leaf(ty, typed, scope));
        let [change, other] = [(); 2].map(|()| self.change_of_value(ty, "named", &vec![], 0));
        let capturing = self.one_of(&["move ||", "||"]);
        let closure = format!("{capturing} {{ {change}; }}");
        let made = match self.below(3) {
            0 => format!(
                "let mut change; {{ if let {pattern} = {place} {{ change = {closure}; }} \
                 else {{ panic!(\"other\"); }} }}"
            ),
            1 => format!(
                "let mut change = {{ let {pattern} = {place} else {{ panic!(\"other\"); }}; {closure} }};"
            ),
            _ => format!(
                "let mut change = match {place} {{ {pattern} => {closure}, _ => panic!(\"other\") }};"
            ),
        };
        let early = self.one_of(&["", "change(); "]);
        let used = self.one_of(&[
            "change();",
            "stepped(change);",
            "for _ in 0..2 { change(); }",
            "let mut later = move || change(); later();",
            "let mut later = given_back(change); later();",
        ]);
        let order = match self.below(4) {
            0 => format!("{used} held = next;"),
            _ => format!("{early}held = next; {used}"),
        };
        self.calls += 1;
        let call = self.calls;
        format!(
            "{{ let mut one: {whole} = {before}{first}{after}; let mut two: {whole} = {before}{second}{after}; \
             {{ let mut held = &mut one; let next = &mut two; {made} {order} \
             if let {pattern} = {place} {{ {other}; }} }} \
             trace_owned({call}, format!(\"{{one:?}} {{two:?}}\")); }}"
        )
    }

    fn read_after_a_count(&mut self) -> String {
        let count = "|| { seen.push(1); seen.len() }";
        let step = self.one_of(&[
            "let step = counted_back(COUNT);",
            "let step = counted_back(counted_back(COUNT));",
            "let mut count = COUNT; let step = counted_back(|| count() + 1);",
            "let mut count = counted_back(COUNT); let step = || count() + 1;",
            "let step; let count = COUNT; step = counted_back(count);",
        ]);
        let step = step.replace("COUNT", count);
        let shown = self.one_of(&[
            "format!(\"{1} {0}\", made(step), seen.len())",
            "format!(\"{1} {0}\", made(counted_back(step)), seen.len())",
            "format!(\"{:?}\", (made(step), seen.len()))",
        ]);
        format!("{{ let mut seen = vec![0u8]; {step} {shown} }}")
    }

    fn copied_once(&mut self) -> String {
        let start = self.below(3);
        let used = self.one_of(&[
            "let mut other = count; other() * 10 + other()",
            "let mut other = count; let first = other(); count = other; first * 10 + count()",
            "if count() > 2 { made(count) } else { count() }",
            "let mut other = *&count; other() * 10 + made(other)",
            "let mut once = |ended: Option<usize>| -> Option<usize> { \
             let more = ended?; let mut other = count; let seen = other() + more; count = other; Some(seen) }; \
             once(Some(3)).unwrap_or(0) + once(None).unwrap_or(1) + once(Some(5)).unwrap_or(0) * 10",
        ]);
        format!(
            "{{ let mut turn: usize = {start}; \
             let mut count = counted_back(move || {{ turn += 1; turn }}); {used} }}"
        )
    }

    fn read_after_a_new_target(&mut self, scope: &Scope) -> String {
        let typed = Literals::TypedByContext;
        let ty = self.one_of(&[Type::U8, Type::String, Type::Tuple(PAIR), Type::F64]);
        let of = ty.in_rust();
        let [first, second] = [(); 2].map(|()| self.leaf(ty, typed, scope));
        let read = self.one_of(&["|| held.clone()", "read_back(|| held.clone())"]);
        let later = self.one_of(&[
            "let later = read;",
            "let later = read_back(read);",
            "let later = read_back(|| read());",
            "let later = lent_back(&read);",
            "let kept = Some(&read); let later = || kept.unwrap()();",
            "let kept = (1, &read); let later = move || (kept.1)();",
            "let kept = vec![&read]; let later = read_back(|| kept[0]());",
        ]);
        let seen = self.one_of(&[
            "held = next; let seen = later();",
            "let before = later(); held = next; let seen = (before, later());",
            "let seen = read_beside(read_back(later), { held = next; 1 });",
        ]);
        self.calls += 1;
        let call = self.calls;
        format!(
            "{{ let one: {of} = {first}; let two: {of} = {second}; let mut held = &one; let next = &two; \
             let read = {read}; {later} {seen} \
             trace_owned({call}, format!(\"{{seen:?}} {{held:?}}\")); }}"
        )
    }

    fn changed_while_open(&mut self, scope: &Scope) -> String {
        let typed = Literals::TypedByContext;
        let ty = self.one_of(&[Type::U8, Type::String, Type::Tuple(PAIR), Type::F64]);
        let of = ty.in_rust();
        let (whole, [before, after], place) = self.one_of(&[
            (
                "Box<Held<Way<T, u8>>>",
                ["Box::new(Held { items: vec![], value: Way::V1(", ") })"],
                "held.value",
            ),
            (
                "Held<Box<(Way<T, u8>, u8)>>",
                [
                    "Held { items: vec![], value: Box::new((Way::V1(",
                    "), 1)) }",
                ],
                "held.value.0",
            ),
        ]);
        let whole = whole.replace('T', &of);
        let [first, second, third] = [(); 3].map(|()| self.leaf(ty, typed, scope));
        let [change, other] = [(); 2].map(|()| self.change_of_value(ty, "named", &vec![], 0));
        let changed = match self.below(4) {
            0 => format!("held = next; {change};"),
            1 => format!("{change}; held = next; {other};"),
            2 => format!("put_in(named, {{ held = next; {third} }});"),
            _ => format!("*named = {{ held = next; {third} }};"),
        };
        self.calls += 1;
        let call = self.calls;
        format!(
            "{{ let mut one: {whole} = {before}{first}{after}; let mut two: {whole} = {before}{second}{after}; \
             {{ let mut held = &mut one; let next = &mut two; \
             if let Way::V1(named) = &mut {place} {{ {changed} }} \
             if let Way::V1(named) = &mut {place} {{ {other}; }} }} \
             trace_owned({call}, format!(\"{{one:?}} {{two:?}}\")); }}"
        )
    }

    fn changed_in_steps(&mut self) -> String {
        let steps = (0..3 + self.below(4)).map(|_| {
            let change = match self.below(4) {
                0 | 1 => "count += 1".to_string(),
                2 => "seen.items.push(\"a\")".to_string(),
                _ => {
                    self.calls += 1;
                    format!("trace_usize({}, seen.value.len())", self.calls)
                }
            };
            let text = self.one_of(&TEXTS);
            match self.below(8) {
                0 => format!("count = {};", self.below(9)),
                1 => format!("seen.renew({text});"),
                2 => format!("seen.value = {text};"),
                3 => format!("let mut step = || {{ {change}; }}; step();"),
                4 => format!(
                    "let mut step = || {{ {change}; }}; let mut more = || step(); more(); more();"
                ),
                _ => format!("stepped(|| {{ {change}; }});"),
            }
        });
        let steps: Vec<String> = steps.collect();
        let text = self.one_of(&TEXTS);
        self.calls += 1;
        let call = self.calls;
        self.calls += 1;
        let shown = self.calls;
        format!(
            "{{ let mut count = 0; let mut seen = Held::<&'static str> {{ value: {text}, items: vec![] }}; \
             let show = || {{ trace_usize({shown}, 1); }}; {} show(); \
             trace_usize({call}, count + seen.value.len() + seen.items.len() * 10); }}",
            steps.join(" ")
        )
    }

    fn set_by_calculations(&mut self) -> String {
        let ty = self.one_of(&Type::INTEGERS).in_rust();
        let mut links = vec![format!("third = Some({}{ty});", self.one_of(&[1, 2, 100]))];
        for (from, used) in [
            ("third", "second = Some"),
            ("second", "first = Some"),
            ("first", ""),
        ] {
            let operator = self.one_of(&["+", "-", "*", "/", "%", "&", "|", "^"]);
            let right = self.one_of(&["last", "1", "2", "100"]);
            let used = match used {
                "" if self.below(3) == 0 => {
                    let shift = self.one_of(&["<<", ">>"]);
                    format!("let next = last {shift} {right}; found = next > last;")
                }
                "" => format!("let next = last {operator} {right}; found = next > 5;"),
                _ => format!("{used}(last {operator} {right});"),
            };
            let link = format!("match {from} {{ Some(last) => {{ {used} }} None => {{}} }}");
            links.insert(self.below(links.len() + 1), link);
        }
        self.calls += 1;
        format!(
            "{{ let mut first = None; let mut second = None; let mut third = None; \
             let mut found = false; for _ in 0..4 {{ {} }} trace_bool({}, found); }}",
            links.join(" "),
            self.calls
        )
    }

    fn lowest_by_minus_one(&mut self, scope: &Scope) -> String {
        let condition = self.leaf(Type::Bool, Literals::TypedByContext, scope);
        let ty = self.one_of(&[Type::I8, Type::I32, Type::I64]);
        let (written, name) = (ty.in_rust(), ty.in_names());
        let operator = self.one_of(&["*", "/", "%", "+"]);
        self.calls += 1;
        let call = self.calls;
        format!(
            "if {condition} {{ let last: {written} = -1; \
             trace_{name}({call}, {written}::MIN {operator} last); }}"
        )
    }

    fn guards_that_run_again(&mut self) -> String {
        let arms = (0..2 + self.below(3)).map(|_| {
            let places = self.shuffled(&[
                "(n, _, _)",
                "(_, n, _)",
                "(1 | _, n, None)",
                "(n, 1..=3 | 3, _)",
                "(_, _, Some(n))",
                "(1 | 2, _, Some(n))",
                "((n, _, _) | (_, n, _))",
                "(2, _, Some(n)) | (n, _, Some(_))",
            ]);
            let places = places[..2 + self.below(2)].join(" | ");
            let limit = self.below(5);
            let skipped = self.below(5);
            self.calls += 1;
            let guard = match self.below(4) {
                0 => format!("n > {limit}"),
                1 => format!("{{ trace_u8({}, n); n > {limit} }}", self.calls),
                2 => format!("{{ count += 1; n + count % 3 > {limit} }}"),
                _ => format!("{{ count += 1; if n == {skipped} {{ continue; }} n > {limit} }}"),
            };
            let value = self.one_of(&["n", "n + 10", "count", "20"]);
            format!("{places} if {guard} => {value}, ")
        });
        let arms: String = arms.collect();
        let numbers = [(); 6].map(|()| {
            let [first, second, third] = [(); 3].map(|()| self.below(5));
            let third = self.one_of(&[
                "None",
                ["Some(0)", "Some(1)", "Some(2)", "Some(3)", "Some(4)"][third],
            ]);
            format!("({first}, {second}, {third})")
        });
        self.calls += 1;
        let result = self.calls;
        self.calls += 1;
        format!(
            "{{ let numbers: Vec<(u8, u8, Option<u8>)> = vec![{}]; let mut count: u8 = 0; \
             for numbers in numbers {{ let found = match numbers {{ {arms}_ => 30 }}; \
             trace_u8({result}, found); }} trace_u8({}, count); }}",
            numbers.join(", "),
            self.calls
        )
    }

    fn guards_after_tiny_numbers(&mut self) -> String {
        const TINY: [&str; 8] = [
            "0.0", "-0.0", "1e-46", "-1e-46", "1e-47", "5e-324", "1e-45", "0.1",
        ];
        let ty = self.one_of(&[Type::F32, Type::F64, Type::F64]);
        let (zeros, others): (Vec<&str>, Vec<&str>) = TINY
            .into_iter()
            .partition(|number| nearest(ty, number) == Some(0.0));
        let is_below = self.below(2) == 0;
        let zeros = zeros.into_iter();
        let zeros = zeros.filter(|zero| zero.starts_with('-') == is_below);
        let zeros: Vec<&str> = zeros.collect();
        let arms = (0..1 + self.below(3)).map(|_| {
            let zeros = self.shuffled(&zeros).into_iter().take(self.below(3));
            let others = self.shuffled(&others).into_iter();
            let others = others.take(1 + self.below(4));
            let wide = self.one_of(&["_", "-1.0..=1e-47", "1e-46.."]);
            let written = zeros.chain(others).map(|number| match self.below(3) {
                0 => format!("{number}..={number}"),
                _ => number.to_string(),
            });
            let written = written.chain([wide.to_string()]);
            let written: Vec<String> = written.collect();
            let limit = self.below(3);
            format!(
                "{} if {{ count += 1; count % 3 >= {limit} }} => count, ",
                self.shuffled_text(&written).join(" | ")
            )
        });
        let arms: String = arms.collect();
        self.calls += 1;
        let result = self.calls;
        self.calls += 1;
        format!(
            "{{ let numbers: Vec<{}> = vec![{}]; let mut count: u8 = 0; \
             for number in numbers {{ let found = match number {{ {arms}_ => 200 }}; \
             trace_u8({result}, found); }} trace_u8({}, count); }}",
            ty.in_rust(),
            TINY.join(", "),
            self.calls
        )
    }

    fn left_open(&mut self) -> String {
        let (numbers, changes): (Vec<String>, &[&str]) = match self.below(3) {
            0 => {
                let numbers = DOUBLES.map(String::from).to_vec();
                (
                    numbers,
                    &["+ 0.1", "- 1e21", "* -2.5", "/ 0.0", "/ -3.0", "% 0.7"],
                )
            }
            _ => {
                let numbers = LIMITS.map(|limit| limit.to_string()).to_vec();
                (
                    numbers,
                    &["+ 1", "- 1", "- 2", "* 2", "/ -1", "^ 5", "& 6", ">> 1u8"],
                )
            }
        };
        let [start, other] = [(); 2].map(|()| numbers[self.below(numbers.len())].clone());
        let [first, second] = [(); 2].map(|()| self.one_of(changes));
        let turns = 1 + self.below(3);
        let value = match self.below(3) {
            0 => format!(
                "{{ let mut before = None; for _ in 0..{turns} {{ before = match before {{ \
                 Some(last) => Some(last {first}), None => Some({start}) }}; }} \
                 before != Some({other}) }}"
            ),
            1 => format!(
                "{{ let mut held = Held::new({start}); held.items.push(held.value {first}); \
                 held.value = held.items[0] {second}; held.value > {other} }}"
            ),
            _ => format!(
                "{{ let mut found = HashMap::new(); found.insert(1, {start}); \
                 let old = larger(found[&1], {other}); found.insert(2, old {first}); \
                 repeated(found[&2] {second}, {turns}).len() > {turns} }}"
            ),
        };
        self.calls += 1;
        format!("{{ trace_bool({}, {value}); }}", self.calls)
    }

    fn nested_breaks(
        &mut self,
        value: Type,
        literals: Literals,
        scope: &Scope,
        depth: u32,
    ) -> String {
        let typed = Literals::TypedByContext;
        let limit = 1 + self.below(3);
        let depth = depth.min(2);
        self.loops.push(Enclosing {
            label: None,
            value,
            literals,
        });
        let stop = self.expr(self.result, typed, scope, depth);
        let body = self.body(Type::Unit, typed, scope, depth, Ending::WithValue);
        let condition = self.expr(Type::Bool, typed, scope, depth);
        let first = self.expr(value, literals, scope, depth);
        let last = self.expr(self.result, typed, scope, depth);
        self.loops.pop();
        format!(
            "{{ let mut turns = 0u8; loop {{ turns += 1; if turns > {limit} {{ return {stop}; }} \
             {{ {body} }}; break {{ if {condition} {{ break {first}; }} return {last} }} }} }}"
        )
    }

    fn looping(&mut self, value: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        if value != Type::Unit && self.below(3) == 0 {
            return self.nested_breaks(value, literals, scope, depth);
        }
        let label = LABELS.get(self.loops.len()).copied();
        let label = label.filter(|_| self.below(2) == 0);
        let limit = 1 + self.below(3);
        let form = match value {
            Type::Unit => self.below(4),
            _ => 0,
        };
        let outside = std::mem::take(&mut self.loops);
        let (head, stop, inside) = match form {
            0 => {
                let last = match value {
                    Type::Unit => String::new(),
                    _ => self.expr(value, literals, scope, depth),
                };
                let stop = format!("if turns > {limit} {{ break {last}; }}");
                ("loop".to_string(), stop, scope.clone())
            }
            1 => {
                let (condition, copies, inside) = self.conditions(scope, depth.min(2));
                let head = match self.below(2) {
                    0 => format!("while turns < {limit} && {condition}"),
                    _ if condition.contains("let ") => {
                        format!("while {condition} && turns < {limit}")
                    }
                    _ => format!("while ({condition}) && turns < {limit}"),
                };
                (head, copies, inside)
            }
            2 => return self.loop_over_elements(label, scope, depth, outside),
            _ => {
                let ty = self.one_of(&Type::INTEGERS);
                let operator = self.one_of(&["..", "..="]);
                let ends = innermost(scope)
                    .filter(|(_, other, access)| *other == ty && *access == Access::Assignable);
                let ends: Vec<&str> = ends.map(|(name, _, _)| *name).collect();
                let changed = match ends.is_empty() || self.below(2) == 0 {
                    true => None,
                    false => Some(self.one_of(&ends)),
                };
                let name = self.one_of(&NAMES);
                let changed = changed.filter(|changed| *changed != name);
                let is_reversed = self.below(2) == 0;
                let range = match (self.below(3), ty, is_reversed) {
                    _ if let Some(end) = changed => match is_reversed {
                        false => format!("0{operator}{end}"),
                        true => {
                            let last = self.leaf(ty, Literals::TypedByContext, scope);
                            format!("{end}{operator}({last})")
                        }
                    },
                    (0, Type::U8, false) => format!("{}u8{operator}255", 255 - limit),
                    (0, Type::I8, false) => format!("{}i8{operator}127", 127 - limit),
                    (0, Type::I64, false) => {
                        format!("{}{operator}{}i64", i64::MAX - limit as i64, i64::MAX)
                    }
                    (0, Type::U8 | Type::Usize, true) => {
                        format!("0{operator}{limit}{}", ty.in_rust())
                    }
                    (0, Type::I8, true) => format!("-128i8{operator}{}", limit as i64 - 128),
                    (0, Type::I64, true) => {
                        format!("{}{operator}{}i64", i64::MIN, i64::MIN + limit as i64)
                    }
                    _ => {
                        let depth = depth.min(2);
                        let start = self.expr(ty, Literals::WithSuffix, scope, depth);
                        let end = self.expr(ty, Literals::TypedByContext, scope, depth);
                        format!("{start}{operator}({end})")
                    }
                };
                let (pattern, variable) = match self.below(4) {
                    0 => ("_".to_string(), None),
                    1 => (name.to_string(), Some((name, ty, Access::ReadOnly))),
                    _ => (format!("mut {name}"), Some((name, ty, Access::Assignable))),
                };
                let change = changed.map(|end| {
                    let value = self.leaf(ty, Literals::TypedByContext, scope);
                    format!(" {end} = {value};")
                });
                let change = change.unwrap_or_default();
                let stop = format!("if turns > 3 {{ break; }}{change}");
                let inside = scope.iter().copied().chain(variable).collect();
                let range = match (is_reversed, self.below(2)) {
                    (true, _) => format!("({range}).rev()"),
                    (false, 0) => format!("({range})"),
                    (false, _) => range,
                };
                (format!("for {pattern} in {range}"), stop, inside)
            }
        };
        self.loops = outside;
        self.loops.push(Enclosing {
            label,
            value,
            literals,
        });
        let typed = Literals::TypedByContext;
        let body = self.body(Type::Unit, typed, &inside, depth, Ending::MayLeave);
        self.loops.pop();
        let label = label.map(|label| format!("{label}: ")).unwrap_or_default();
        format!("{{ let mut turns = 0u8; {label}{head} {{ turns += 1; {stop} {body} }} }}")
    }

    fn each(
        &mut self,
        name: &'static str,
        element: Type,
        from: &str,
        form: usize,
        scope: &Scope,
    ) -> (String, String, Scope) {
        match form {
            0 => {
                let value = self.copied_from_reference(element, name);
                let start = format!("let mut {name} = {value};");
                (format!("{name} in &{from}"), start, while_borrowed(scope))
            }
            _ => {
                let head = format!("mut {name} in {from}.clone()");
                (head, String::new(), scope.clone())
            }
        }
    }

    fn vector(&mut self) -> (usize, Type) {
        let vectors = COLLECTIONS.iter().enumerate();
        let vectors = vectors.filter_map(|(id, collection)| match collection {
            Collection::Vec(element) => Some((id, *element)),
            Collection::Map(..) | Collection::Set(_) => None,
        });
        let vectors: Vec<(usize, Type)> = vectors.collect();
        self.one_of(&vectors)
    }

    fn chained(&mut self, scope: &Scope, depth: u32) -> String {
        let scope = &read_only(scope);
        let source = match self.below(3) {
            0 => (OF_BYTES, Type::Collection(BYTES)),
            _ => self.vector(),
        };
        let from = match (self.below(3), source.1) {
            (0, _) => format!("{}.clone()", self.whole(source.0, scope, depth.min(2))),
            (_, element) => {
                let elements = (0..1 + self.below(3)).map(|_| match element {
                    Type::Collection(BYTES) => {
                        format!("vec![{}, {}]", self.below(256), self.below(256))
                    }
                    _ => self.expr(element, Literals::TypedByContext, scope, depth.min(1)),
                });
                format!("vec![{}]", elements.collect::<Vec<_>>().join(", "))
            }
        };
        let written = Type::Collection(source.0).in_rust();
        let (chain, items) = self.steps_of_chain(source, scope);
        let uses = (0..self.below(3)).map(|_| match self.below(2) {
            0 => {
                let shown = self.shown_item(&items);
                format!("if let Some(item) = iter.next() {{ {shown} }}")
            }
            _ => {
                let shown = self.shown_item(&items);
                let stop = self.one_of(&["break", "continue"]);
                let limit = self.below(3);
                format!(
                    "let mut turns = 0; for item in &mut iter {{ turns += 1; \
                     if turns > {limit} {{ {stop}; }} {shown} }}"
                )
            }
        });
        let uses: Vec<String> = uses.collect();
        let extreme = self.one_of(&["max", "min"]);
        let last = match (self.below(6), items.element) {
            (0, _) => String::new(),
            (4, Type::U8 | Type::Char | Type::String) => {
                let shown = self.shown_item(&items);
                format!("if let Some(item) = iter.{extreme}() {{ {shown} }}")
            }
            (4 | 5, _) => {
                let to = self.one_of(&[Type::U8, Type::Char, Type::String]);
                let of = (items.element, usize::from(items.is_reference) + 1);
                let key = self.step_of_chain(3, of, to, scope);
                let shown = self.shown_item(&items);
                format!("if let Some(item) = iter.{extreme}_by_key({key}) {{ {shown} }}")
            }
            (1, _) => {
                let shown = self.shown_item(&items);
                match self.below(2) {
                    0 => format!("for item in iter {{ {shown} }}"),
                    _ => format!("iter.for_each(|item| {{ {shown} }});"),
                }
            }
            (2, Type::U8) => {
                self.calls += 1;
                let sum = self.one_of(&["iter.sum()", "iter.sum::<u8>()"]);
                format!("trace_u8({}, {sum});", self.calls)
            }
            _ => {
                let own = match items.is_reference {
                    true => format!(".{}()", self.cloning(items.element)),
                    false => String::new(),
                };
                let written = items.element.in_rust();
                let collected = match self.below(3) {
                    0 => format!("let mut rest: Vec<{written}> = iter{own}.collect();"),
                    1 => format!("let mut rest: Vec<_> = iter{own}.collect();"),
                    _ => format!("let mut rest = iter{own}.collect::<Vec<_>>();"),
                };
                let change = match items.element {
                    Type::Collection(BYTES) => {
                        "if rest.len() > 0 && rest[0].len() > 0 { rest[0][0] ^= 85; }"
                    }
                    _ => "",
                };
                self.calls += 1;
                format!(
                    "{collected} {change} trace_c{}({}, rest);",
                    items.vector, self.calls
                )
            }
        };
        let (beside, _) = self.steps_of_chain(source, scope);
        let asked = self.one_of(&[
            "next().is_some()",
            "collect::<Vec<_>>().is_empty()",
            "count() > 1",
            "last().is_some()",
            "nth(1).is_some()",
            "any(|_| true)",
            "all(|_| true)",
            "find(|_| true).is_none()",
            "position(|_| false).is_none()",
            "max_by_key(|_| 1).is_some()",
            "min_by_key(|_| 'a').is_none()",
        ]);
        let [first, second] = [(); 2].map(|()| self.one_of(&TEXTS));
        self.calls += 5;
        let call = self.calls;
        format!(
            "{{ let source: {written} = {from}; let mut seen = {first}; \
             let mut count0 = 0; let mut count1 = 0; let mut count2 = 0; let mut count3 = 0; \
             {{ let mut iter = {chain}; seen = {second}; trace_usize({}, seen.len()); {} {last} }} \
             trace_usize({}, count0 + count1 * 100 + count2 * 10000 + count3 * 1000000); \
             let found = (count0, {beside}.{asked}, count0); \
             trace_usize({}, found.0); trace_bool({}, found.1); trace_usize({call}, found.2); \
             trace_c{}({call}, source); }}",
            call - 4,
            uses.join(" "),
            call - 3,
            call - 2,
            call - 1,
            source.0,
        )
    }

    fn steps_of_chain(&mut self, source: (usize, Type), scope: &Scope) -> (String, Items) {
        let is_reference = self.below(2) == 0;
        let start = match is_reference {
            true => "source.iter()",
            false => "source.clone().into_iter()",
        };
        let (vector, element) = source;
        let items = Items {
            vector,
            element,
            is_reference,
        };
        let start = (start.to_string(), items);
        (0..1 + self.below(3)).fold(start, |(chain, items), step| {
            let layers = usize::from(items.is_reference);
            match (self.below(3), items.is_reference) {
                (0, true) => {
                    let own = self.cloning(items.element);
                    let is_reference = false;
                    let items = Items {
                        is_reference,
                        ..items
                    };
                    (format!("{chain}.{own}()"), items)
                }
                (0 | 1, _) => {
                    let of = (items.element, layers + 1);
                    let holds = self.step_of_chain(step, of, Type::Bool, scope);
                    let adapter = self.one_of(&["filter", "filter", "skip_while", "take_while"]);
                    (format!("{chain}.{adapter}({holds})"), items)
                }
                _ => {
                    let (vector, element) = self.vector();
                    let change = self.step_of_chain(step, (items.element, layers), element, scope);
                    let items = Items {
                        vector,
                        element,
                        is_reference: false,
                    };
                    (format!("{chain}.map({change})"), items)
                }
            }
        })
    }

    fn step_of_chain(
        &mut self,
        step: usize,
        (from, layers): (Type, usize),
        to: Type,
        scope: &Scope,
    ) -> String {
        let name = self.one_of(&NAMES);
        let bound = [(name, from, Access::ReadOnly)];
        let scope = scope.iter().copied().chain(bound).collect();
        let body = self.body_of_closure(to, &scope, 1);
        let (pattern, own) = match layers {
            0 => (name.to_string(), String::new()),
            _ if self.is_copy(from) && self.below(2) == 0 => {
                (format!("{}{name}", "&".repeat(layers)), String::new())
            }
            _ => {
                let outer = format!("let {name} = *{name}; ").repeat(layers - 1);
                let copied = self.copied_from_reference(from, name);
                (name.to_string(), format!("{outer}let {name} = {copied}; "))
            }
        };
        self.calls += 1;
        let (written, asked) = (to.in_rust(), from.in_names());
        let shown = self.copied(from, name);
        format!(
            "|{pattern}| -> {written} {{ {own}count{step} += 1 + seen.len(); \
             trace_{asked}({}, {shown}); {body} }}",
            self.calls
        )
    }

    fn shown_item(&mut self, items: &Items) -> String {
        let own = match items.is_reference {
            true => self.copied_from_reference(items.element, "item"),
            false => "item".to_string(),
        };
        let change = match items.element {
            Type::Collection(BYTES) => "if own.len() > 0 { own[0] ^= 85; }",
            _ => "",
        };
        self.calls += 1;
        let name = items.element.in_names();
        format!(
            "let mut own = {own}; {change} trace_{name}({}, own);",
            self.calls
        )
    }

    fn loop_over_elements(
        &mut self,
        label: Option<&'static str>,
        scope: &Scope,
        depth: u32,
        outside: Vec<Enclosing>,
    ) -> String {
        let (id, element) = self.vector();
        let from = self.whole(id, scope, depth.min(2));
        self.loops = outside;
        let name = self.one_of(&NAMES);
        let is_apart = matches!(element, Type::Struct(_) | Type::Tuple(_)) && self.below(2) == 0;
        let ((head, start, scope), bindings) = match (is_apart, self.below(2)) {
            (true, form) => {
                let (borrow, of, bound, scope) = match form {
                    0 => ("&", "", Bound::Reference, while_borrowed(scope)),
                    _ => ("", ".clone()", Bound::Value, scope.clone()),
                };
                let (pattern, bindings) = self.taken_apart(element, bound);
                let head = format!("{pattern} in {borrow}{from}{of}");
                ((head, self.copies(&bindings), scope), bindings)
            }
            (false, form) => (self.each(name, element, &from, form, scope), vec![]),
        };
        let bindings = bindings.iter();
        let bindings = bindings.map(|Binding { name, ty, .. }| (*name, *ty, Access::ReadOnly));
        let whole = (!is_apart).then_some((name, element, Access::Assignable));
        let scope: Scope = scope.into_iter().chain(whole).chain(bindings).collect();
        let value = Type::Unit;
        let typed = Literals::TypedByContext;
        self.loops.push(Enclosing {
            label,
            value,
            literals: typed,
        });
        let body = self.body(Type::Unit, typed, &scope, depth, Ending::MayLeave);
        self.loops.pop();
        let label = label.map(|label| format!("{label}: ")).unwrap_or_default();
        format!("{{ {label}for {head} {{ {start} {body} }} }}")
    }

    fn cast(&mut self, ty: Type, scope: &Scope, depth: u32) -> String {
        let written = ty.in_rust();
        if self.below(6) == 0 && Type::INTEGERS.contains(&ty) {
            let constant = self.one_of(&CONSTANTS);
            return format!("({constant} as {written})");
        }
        let units = [UNITS, NUMBERED, NUMBERED].map(Type::Enum);
        let others = [Type::Bool, Type::Char].into_iter().chain(units);
        let floats = [Type::FLOATS, Type::FLOATS].concat();
        let (from, between): (Vec<Type>, &[&str]) = match ty {
            Type::Char => (vec![Type::U8], &["u8"]),
            Type::F32 | Type::F64 => ([&Type::INTEGERS[..], &floats].concat(), &WIDTHS),
            _ if self.below(3) == 0 => (floats, &["f32", "f64", "u16", "i16", "u32", "u64"]),
            _ => (Type::INTEGERS.into_iter().chain(others).collect(), &WIDTHS),
        };
        let from = self.one_of(&from);
        let operand = self.expr(from, Literals::WithSuffix, scope, depth);
        let operand = match from {
            Type::I32 | Type::F64 if !NAMES.contains(&operand.as_str()) => {
                format!("{{ let value: {} = {operand}; value }}", from.in_rust())
            }
            Type::U8 if ty == Type::Char => format!("{{ let value: u8 = {operand}; value }}"),
            _ => operand,
        };
        let [first, second] = [(); 2].map(|()| self.one_of(between));
        match self.below(6) {
            0 | 1 => format!("({operand} as {written})"),
            2 => format!("{{ let value: {written} = {operand} as _; value }}"),
            3 | 4 => format!("({operand} as {first} as {written})"),
            _ => format!("({operand} as {first} as {second} as {written})"),
        }
    }

    fn method_of_integer(
        &mut self,
        ty: Type,
        literals: Literals,
        scope: &Scope,
        depth: u32,
    ) -> String {
        let (written, typed) = (ty.in_rust(), Literals::TypedByContext);
        if ty == Type::Bool && self.below(4) > 0 {
            self.calls += 1;
            let call = self.calls;
            let value = self.method_of_integer(Type::I64, typed, scope, depth);
            return format!("(trace_i64({call}, {value}) > 3)");
        }
        let signed = self.one_of(&SIGNED_WIDTHS);
        let width = self.one_of(&WIDTHS);
        let [first, second] = [(); 2].map(|()| {
            let from = self.one_of(&Type::INTEGERS);
            let value = self.expr(from, Literals::WithSuffix, scope, depth);
            format!("{{ let value: {} = {value}; value }}", from.in_rust())
        });
        if ty == Type::Bool {
            let method = self.one_of(&["is_positive", "is_negative"]);
            return match self.below(2) {
                0 => format!("({first} as {signed}).{method}()"),
                _ => format!("{signed}::{method}({first} as {signed})"),
            };
        }
        match self.below(11) {
            0 => format!("{written}::{}", self.one_of(&["MAX", "MIN"])),
            1 => {
                let constant = self.one_of(&["MAX", "MIN", "BITS"]);
                format!("({width}::{constant} as {written})")
            }
            2 | 3 => {
                let receiver = self.expr(ty, literals, scope, depth);
                let method = self.one_of(&["min", "max"]);
                let argument = self.expr(ty, typed, scope, depth);
                format!("({receiver}).{method}({argument})")
            }
            4 => {
                let [value, lowest, highest] =
                    [(); 3].map(|()| self.expr(ty, typed, scope, depth.min(1)));
                match self.below(4) {
                    0 => format!("{written}::clamp({value}, {lowest}, {highest})"),
                    _ => format!(
                        "{written}::clamp({value}, ({lowest}).min(50), ({highest}).max(50))"
                    ),
                }
            }
            9 => {
                let method = self.one_of(&["div_euclid", "rem_euclid"]);
                let divisor = self.one_of(&[-7, -7, -3, -1, 0, 3, 7]);
                let not = self.one_of(&["", "!", "!"]);
                format!("(({not}({first} as {signed})).{method}({divisor}) as {written})")
            }
            10 => format!(
                "{{ let value = ({first} as {width}).abs_diff({second} as {width}); \
                 value as {written} }}"
            ),
            5 => {
                let method = self.one_of(&["div_euclid", "rem_euclid", "abs_diff"]);
                match self.below(2) {
                    0 => {
                        format!("(({first} as {width}).{method}({second} as {width}) as {written})")
                    }
                    _ => format!(
                        "({width}::{method}({first} as {width}, {second} as {width}) as {written})"
                    ),
                }
            }
            6 => {
                let exponent = self.one_of(&["& 3", "& 7 | 2", "& 7 | 2", "& 64"]);
                format!("(({first} as {width}).pow({second} as u32 {exponent}) as {written})")
            }
            7 => {
                let method = self.one_of(&["abs", "signum"]);
                format!("(({first} as {signed}).{method}() as {written})")
            }
            _ => {
                let method = self.one_of(&[
                    "count_ones",
                    "count_zeros",
                    "leading_zeros",
                    "trailing_zeros",
                ]);
                format!("(({first} as {width}).{method}() as {written})")
            }
        }
    }

    fn method_of_float(&mut self, ty: Type, scope: &Scope, depth: u32) -> String {
        let written = ty.in_rust();
        let [first, second, third] = [(); 3].map(|()| {
            let value = match self.below(3) {
                0 | 1 if depth > 0 => self.method_of_float(ty, scope, depth - 1),
                _ => self.expr(ty, Literals::TypedByContext, scope, 0),
            };
            format!("{{ let value: {written} = {value}; value }}")
        });
        let number = |value| {
            format!(
                "{{ let value: {written} = {value}; if value.is_nan() {{ -1.5 }} else {{ value }} }}"
            )
        };
        match self.below(12) {
            0 => {
                let constant =
                    self.one_of(&["MAX", "MIN", "EPSILON", "MIN_POSITIVE", "INFINITY", "NAN"]);
                format!("{written}::{constant}")
            }
            1 => {
                let constant = self.one_of(&["PI", "E", "TAU", "LN_2", "FRAC_1_SQRT_2"]);
                let operator = self.one_of(&["+", "-", "*", "/"]);
                format!("({first} {operator} std::{written}::consts::{constant})")
            }
            2 => {
                let (method, value) = (self.one_of(&CLASSES_OF_FLOATS), number(first));
                format!("(if ({value}).{method}() {{ {second} }} else {{ {third} }})")
            }
            3 => {
                let ty = self.one_of(&[Type::U8, Type::I8, Type::Bool]);
                let value = self.expr(ty, Literals::TypedByContext, scope, 0);
                let of = ty.in_rust();
                format!("{written}::from({{ let value: {of} = {value}; value }})")
            }
            4 => {
                let bits = self.one_of(&["1", "3", "0x7f_ffff", "0x3f80_0001"]);
                format!(
                    "{written}::from_bits(({}).to_bits() ^ {bits})",
                    number(first)
                )
            }
            5 => format!("({first}).mul_add({second}, {third})"),
            6 => format!("({first}).clamp(({second}).min(-0.5), ({third}).max(0.5))"),
            7 => format!("({first}).copysign({})", number(second)),
            8 | 9 => {
                let method = self.one_of(&["min", "max", "div_euclid", "rem_euclid", "midpoint"]);
                let second = match self.below(4) {
                    0 => format!("{written}::NAN"),
                    _ => second,
                };
                match self.below(2) {
                    0 => format!("({first}).{method}({second})"),
                    _ => format!("{written}::{method}({first}, {second})"),
                }
            }
            _ => format!("({first}).{}()", self.one_of(&METHODS_OF_ONE_FLOAT)),
        }
    }

    fn method_of_character(&mut self, ty: Type, scope: &Scope, depth: u32) -> String {
        let [character, byte] = [Type::Char, Type::U8].map(|of| {
            let value = match self.below(3) {
                0 | 1 if depth > 0 => self.method_of_character(of, scope, depth - 1),
                _ => self.leaf(of, Literals::TypedByContext, scope),
            };
            format!("{{ let value: {} = {value}; value }}", of.in_rust())
        });
        let radix = self.one_of(&[2, 8, 10, 16, 16, 36, 36, 37]);
        let (letter, other) = (self.one_of(&CHARACTERS), self.one_of(&BYTE_LITERALS));
        match (ty, self.below(4)) {
            (Type::Bool, 0) => {
                format!("({character}).{}()", self.one_of(&CLASSES_OF_CHARACTERS))
            }
            (Type::Bool, 1) => {
                let (written, value) = self.one_of(&[("char", &character), ("u8", &byte)]);
                let class = self.one_of(&CLASSES_OF_ASCII);
                format!("{written}::{class}(&({value}))")
            }
            (Type::Bool, 2) => match self.below(2) {
                0 => format!("({character}).eq_ignore_ascii_case(&{letter})"),
                _ => format!("({byte}).eq_ignore_ascii_case(&{other})"),
            },
            (Type::Bool, _) => format!("({character}).is_digit({radix})"),
            (Type::Char, 0) => format!("char::from({byte})"),
            (Type::Char, 1) => {
                let number = self.one_of(&["0", "0x41", "0xd7ff", "0xd800", "0x10_ffff", "!0"]);
                format!("char::from_u32({number} ^ ({byte}) as u32).unwrap_or({character})")
            }
            (Type::Char, 2) => {
                format!("char::from_digit(({byte}) as u32, {radix}).unwrap_or({character})")
            }
            (Type::Char, _) => self.in_another_case(&character),
            (Type::U8, _) => self.in_another_case(&byte),
            (_, 0) => format!("(({character}).len_utf8() as i64)"),
            (_, 1) => format!("(({character}).len_utf16() as i64)"),
            (_, 2) => format!("(u32::from({character}) as i64)"),
            _ => format!("(({character}).to_digit({radix}).unwrap_or(99) as i64)"),
        }
    }

    fn in_another_case(&mut self, value: &str) -> String {
        let to_ascii = self.one_of(&["ascii_uppercase", "ascii_lowercase"]);
        match self.below(2) {
            0 => format!("({value}).to_{to_ascii}()"),
            _ => format!("{{ let mut value = {value}; value.make_{to_ascii}(); value }}"),
        }
    }

    fn loop_over_numbers(&mut self) -> String {
        let ty = self.one_of(&Type::INTEGERS);
        let (name, written) = (ty.in_names(), ty.in_rust());
        let smallest = [format!("{written}::MIN"), format!("{written}::MIN + 1")];
        let largest = [format!("{written}::MAX - 1"), format!("{written}::MAX")];
        let small = ["0", "1", "3"].map(|number| format!("{number}{written}"));
        let near = [&smallest[..], &largest, &small][self.below(3)];
        let [start, end] = [(); 2].map(|()| {
            let bound = &near[self.below(near.len())];
            match self.below(3) {
                0 => bound.clone(),
                _ => {
                    self.calls += 1;
                    format!("trace_{name}({}, {bound})", self.calls)
                }
            }
        });
        let (range, reversed) = match self.below(7) {
            0 => (format!("({start}..)"), ""),
            1..=3 => (
                format!("({start}..{end})"),
                self.one_of(&["", ".rev()", ".rev()"]),
            ),
            _ => (
                format!("({start}..={end})"),
                self.one_of(&["", ".rev()", ".rev()"]),
            ),
        };
        let step = self.one_of(&["1", "2", "3", "100", "127", "200", "300", "usize::MAX", "0"]);
        let steps = match self.below(2) {
            0 => format!(".step_by({})", self.traced_usize(step)),
            _ => String::new(),
        };
        let (pattern, change) = self.one_of(&[("one", ""), ("mut one", "one /= 2; ")]);
        self.calls += 1;
        let call = self.calls;
        format!(
            "{{ let mut turns = 0; for {pattern} in {range}{reversed}{steps} {{ \
             turns += 1; if turns > 5 {{ break; }} {change}trace_{name}({call}, one); \
             if turns == 2 {{ continue; }} trace_{name}({call}, one / 2); }} }}"
        )
    }

    fn sought_in_a_range(&mut self) -> String {
        let ty = match self.below(4) {
            0 => self.one_of(&Type::INTEGERS),
            1 => Type::Char,
            _ => self.one_of(&Type::FLOATS),
        };
        let near: &[&str] = match (ty, self.below(3)) {
            (Type::Char, _) => &["'a'", "'b'", r"'\u{d7ff}'", r"'\u{e000}'", "char::MAX"],
            (Type::F32 | Type::F64, 0) => &["NUMBER::NAN", "0.0NUMBER", "-0.0NUMBER"],
            (Type::F32 | Type::F64, 1) => {
                &["NUMBER::INFINITY", "NUMBER::NEG_INFINITY", "NUMBER::MAX"]
            }
            (Type::F32 | Type::F64, _) => &[
                "0.1NUMBER",
                "0.100000001NUMBER",
                "0.1000000000000000001NUMBER",
            ],
            (_, 0) => &["NUMBER::MIN", "NUMBER::MIN + 1"],
            (_, 1) => &["NUMBER::MAX - 1", "NUMBER::MAX"],
            (_, _) => &["0NUMBER", "1NUMBER", "3NUMBER"],
        };
        let [start, end, value] = [(); 3].map(|()| {
            let number = self.one_of(near).replace("NUMBER", &ty.in_rust());
            self.at_times_traced(ty, number)
        });
        let (form, limit) = (self.below(7), self.one_of(&["..", "..="]));
        let range = |of: &str| match form {
            0 => format!("({of}..)"),
            1..=4 => format!("({of}{limit}{end})"),
            _ => format!("({limit}{of})"),
        };
        let (of_held, range) = (range("held"), range(&start));
        self.calls += 2;
        let (first, second, name) = (self.calls - 1, self.calls, ty.in_names());
        match self.below(5) {
            0 => format!(
                "{{ let mut held = {start}; \
                 trace_bool({first}, {of_held}.contains(&{{ held = {value}; held }})); \
                 trace_{name}({second}, held); }}"
            ),
            1 => format!(
                "{{ let mut turns = 0u8; while trace_bool({first}, turns < 3) \
                 && {range}.contains(&{{ turns += 1; {value} }}) {{}} \
                 trace_u8({second}, turns); }}"
            ),
            2 => format!(
                "{{ let near = vec![{value}, {end}]; \
                 let near = near.iter().filter(|one| {range}.contains(*one)); \
                 trace_usize({second}, near.count()); }}"
            ),
            3 => format!(
                "if trace_bool({first}, true) && !{range}.contains(&({value})) \
                 {{ trace_bool({second}, false); }}"
            ),
            _ => format!("trace_bool({first}, {range}.contains(&({value})));"),
        }
    }

    fn loop_over_characters(&mut self) -> String {
        let ends = [r"'\u{d7fe}'", r"'\u{d7ff}'", r"'\u{e000}'", r"'\u{e001}'"];
        let [first, last] = [(); 2].map(|()| self.one_of(&ends));
        let reversed = self.one_of(&["", ".rev()"]);
        let range = match self.below(5) {
            0 => format!("({first}..{last}){reversed}"),
            1 => format!("({first}..={last}){reversed}"),
            2 => format!("({first}..).take(3)"),
            3 => r"('\u{10fffd}'..)".to_string(),
            _ => format!(r"('\u{{10fffd}}'..=char::MAX){reversed}"),
        };
        self.calls += 1;
        let (call, change) = (self.calls, self.one_of(&["", "one = 'a'; "]));
        format!("for mut one in {range} {{ {change}trace_i64({call}, one as i64); }}")
    }

    fn mask(&mut self, ty: Type, literals: Literals) -> String {
        let (width, values): (u32, &[&str]) = match ty {
            Type::U8 => (8, &["1", "3", "255"]),
            Type::I8 => (8, &["1", "-1", "-128"]),
            Type::I32 => (32, &["1", "-1", "3"]),
            _ => (64, &["1", "3"]),
        };
        let value = self.one_of(values);
        let suffix = match literals {
            Literals::WithSuffix => ty.in_rust(),
            _ => String::new(),
        };
        let operator = self.one_of(&["<<", "<<", ">>"]);
        let count = self.one_of(&[0, 1, 3, width - 2, width - 1]);
        let not = self.one_of(&["", "", "!"]);
        format!("{not}({value}{suffix} {operator} {count})")
    }

    fn count(&mut self, shifted: Type, scope: &Scope, depth: u32) -> String {
        let width: i32 = match shifted {
            Type::U8 | Type::I8 => 8,
            Type::I32 => 32,
            _ => 64,
        };
        let ty = self.one_of(&Type::INTEGERS);
        match self.below(8) {
            0 => self.expr(ty, Literals::WithSuffix, scope, depth),
            1 => self.one_of(&[width, width + 1, 200]).to_string(),
            2 if self.below(4) == 0 => "-1".to_string(),
            2 | 3 => format!("({} as {})", width - 1, ty.in_rust()),
            4 | 5 => self.one_of(&[0, 1, 3, width - 2, width - 1]).to_string(),
            _ => {
                let count = self.expr(ty, Literals::WithSuffix, scope, depth);
                format!("(({count}) & {})", width - 1)
            }
        }
    }

    fn shifted(&mut self, ty: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        let value = match self.below(4) {
            0 => self.mask(ty, literals),
            _ => self.expr(ty, literals, scope, depth),
        };
        let value = match self.below(4) {
            0 => {
                let operator = self.one_of(&["+", "-", "%"]);
                let right = self.expr(ty, Literals::TypedByContext, scope, depth);
                format!("{value} {operator} {right}")
            }
            _ => value,
        };
        let shifts = (0..self.below(3)).map(|_| {
            let operator = self.one_of(&["<<", ">>"]);
            format!(" {operator} {}", self.count(ty, scope, depth))
        });
        value + &shifts.collect::<String>()
    }

    fn grouped(&mut self, ty: Type, scope: &Scope, depth: u32) -> String {
        let value = match depth.checked_sub(1) {
            Some(depth) if self.below(4) > 0 => {
                let [left, right] = [(); 2].map(|()| self.grouped(ty, scope, depth));
                let operator = match ty {
                    Type::Bool => self.one_of(&["&", "|", "^", "&&", "||"]),
                    _ => self.one_of(&["&", "|", "^"]),
                };
                format!("{left} {operator} {right}")
            }
            _ => self.leaf(ty, Literals::TypedByContext, scope),
        };
        match (self.below(4), ty) {
            (0, Type::Bool) => format!("!({value})"),
            (0, _) => format!("({value}) {} 1", self.one_of(&["<<", ">>"])),
            (1, _) => format!("!({value})"),
            (2, _) => format!("({value})"),
            _ => value,
        }
    }

    fn bits(&mut self, ty: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        let left = self.shifted(ty, literals, scope, depth);
        let more = (0..self.below(3)).map(|_| {
            let operator = self.one_of(&["&", "|", "^"]);
            let typed = Literals::TypedByContext;
            let depth = depth.min(1);
            let right = match self.below(3) {
                0 => self.bits(ty, typed, scope, depth),
                _ => self.shifted(ty, typed, scope, depth),
            };
            format!(" {operator} {right}")
        });
        let more: String = more.collect();
        format!("({left}{more})")
    }

    fn expr(&mut self, ty: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        let Some(depth) = depth.checked_sub(1) else {
            return self.simple(ty, literals, scope);
        };
        let typed = Literals::TypedByContext;
        if self.below(6) == 0
            && let Some(value) = self.early_return(ty, scope, depth)
        {
            return value;
        }
        let choice = self.below(31);
        if self.below(7) == 0
            && let Some(called) = self.method(ty, scope, depth.min(2))
        {
            return called;
        }
        if self.below(9) == 0
            && let Some(found) = self.of_library(ty, scope, depth.min(2))
        {
            return found;
        }
        if self.below(24) == 0 && ty != Type::Unit {
            return self.called_closure(ty, scope, depth.min(2));
        }
        if let 18 | 19 = choice
            && let Some(field) = self.field(ty, scope, depth)
        {
            return field;
        }
        if let 27..=30 = choice
            && let Some(element) = self.element(ty, scope, depth)
        {
            return element;
        }
        if let (13..=17, Type::U8 | Type::Usize) = (choice, ty)
            && let Some(sum) = self.around_change(ty, scope, depth)
        {
            return sum;
        }
        if let (13..=16, Type::Enum(id)) = (choice, ty)
            && let Some(taken) = self.taken(id, scope, depth)
        {
            return taken;
        }
        if self.below(10) == 0
            && let Some(inside) = self.unboxed(ty, scope, depth)
        {
            return inside;
        }
        if self.below(8) == 0 && (ty == Type::Bool || Type::INTEGERS.contains(&ty)) {
            return self.method_of_integer(ty, literals, scope, depth);
        }
        if self.below(16) == 0 && Type::FLOATS.contains(&ty) {
            return self.method_of_float(ty, scope, 1);
        }
        if self.below(12) == 0
            && let Some(called) = self.generic_call(ty, scope, depth.min(2))
        {
            return called;
        }
        match (choice, ty) {
            (_, Type::Unit) => self.unit(scope, depth),
            (0..=2, _) => self.simple(ty, literals, scope),
            (3..=6, _) => {
                self.calls += 1;
                let (name, call) = (ty.in_names(), self.calls);
                let argument = self.expr(ty, typed, scope, depth);
                format!("trace_{name}({call}, {argument})")
            }
            (7..=8, _) => {
                let body = self.body(ty, literals, scope, depth, Ending::WithValue);
                format!("{{ {body} }}")
            }
            (25.., _) => self.looping(ty, literals, scope, depth),
            (9..=11, _) => {
                let (condition, copies, inside) = self.conditions(scope, depth);
                let then = self.body(ty, literals, &inside, depth, Ending::WithValue);
                let literals = literals.after_first();
                let more = self.else_ifs(ty, literals, scope, depth);
                let otherwise = self.body(ty, literals, scope, depth, Ending::MayLeave);
                format!("if {condition} {{ {copies}{then} }}{more} else {{ {otherwise} }}")
            }
            (12, _) => {
                let written = ty.in_rust();
                let which = self.expr(Type::Bool, typed, scope, depth);
                let form = self.below(5);
                let first = self.expr(ty, typed, scope, depth);
                if let 3 | 4 = form {
                    let types = Type::all()
                        .into_iter()
                        .filter(|other| form == 3 || !matches!(other, Type::Str | Type::Chain));
                    let other = self.one_of(&types.collect::<Vec<_>>());
                    let seen = self.expr(other, Literals::WithSuffix, scope, depth);
                    return match form {
                        3 => format!("kept::<{written}>({first}, {seen})"),
                        _ => {
                            format!("(Word {{ text: \"\" }}).kept::<{written}>({first}, &({seen}))")
                        }
                    };
                }
                let second = self.expr(ty, typed, scope, depth);
                match form {
                    0 => format!("choose_{}({which}, {first}, {second})", ty.in_names()),
                    1 => format!("choose::<{written}>({which}, {first}, {second})"),
                    _ => format!(
                        "{{ let value: {written} = choose({which}, {first}, {second}); value }}"
                    ),
                }
            }
            (21 | 22, Type::Bool) => self.matches(scope, depth),
            (21.., _) => self.matching(ty, literals, scope, depth),
            (13.., Type::Str | Type::Chain) => self.leaf(ty, literals, scope),
            (13.., Type::Box(id)) => {
                format!("Box::new({})", self.expr(BOXES[id], literals, scope, depth))
            }
            (13.., Type::Struct(id)) => self.literal(id, scope, depth.min(2)),
            (13.., Type::Tuple(id)) => self.tuple(id, literals, scope, depth.min(2)),
            (13.., Type::Enum(id)) => match literals {
                Literals::WithSuffix => self.typed_variant(id, scope, depth.min(2)),
                _ => self.variant(id, literals, scope, depth.min(2)),
            },
            (13.., Type::Collection(id)) => match literals {
                Literals::WithSuffix => self.typed_collection(id, scope, depth),
                _ => self.collection(id, scope, depth),
            },
            (18, Type::Usize) => self.counted(scope, depth),
            (15 | 16, Type::U8 | Type::I8 | Type::I32 | Type::I64 | Type::Usize) => {
                self.cast(ty, scope, depth)
            }
            (15 | 16, Type::F32 | Type::F64) | (13..=20, Type::Char) => self.cast(ty, scope, depth),
            (17 | 20, Type::U8 | Type::I8 | Type::I32 | Type::I64 | Type::Usize) => {
                self.bits(ty, literals, scope, depth)
            }
            (19, Type::Bool) => {
                let id = self.below(COLLECTIONS.len());
                let places = self.places(scope, Type::Collection(id));
                if let (Collection::Set(member), [(_, place), ..]) = (COLLECTIONS[id], &places[..])
                    && self.below(2) == 0
                {
                    return self.answer_of_set(member, place, &while_borrowed(scope), depth);
                }
                let from = self.whole(id, scope, depth);
                match COLLECTIONS[id] {
                    Collection::Vec(_) => format!("{from}.is_empty()"),
                    Collection::Map(key, _) => {
                        let key = self.key(key, &while_borrowed(scope), depth);
                        format!("{from}.contains_key(&{key})")
                    }
                    Collection::Set(member) => {
                        let member = self.key(member, &while_borrowed(scope), depth);
                        format!("{from}.contains(&{member})")
                    }
                }
            }
            (20, Type::Bool) => match self.below(2) {
                0 => self.comparison_of_tuples(&while_borrowed(scope), depth),
                _ => self.comparison_of_definitions(scope, depth),
            },
            (13, Type::Bool) => format!("!{}", self.expr(ty, typed, scope, depth)),
            (14, Type::Bool) => {
                let operand = match self.below(8) {
                    0 => Type::Char,
                    1..=3 => self.one_of(&Type::FLOATS),
                    _ => self.one_of(&Type::INTEGERS),
                };
                let left = self.expr(operand, Literals::WithSuffix, scope, depth);
                let operator = self.one_of(&["==", "!=", "<", "<=", ">", ">="]);
                let right = self.expr(operand, typed, scope, depth);
                match self.below(4) {
                    3 => {
                        let ends = [left, right].map(|end| self.at_times_traced(operand, end));
                        let ends = ends.join(self.one_of(&["..", "..="]));
                        let value = self.expr(operand, typed, scope, depth);
                        let value = self.at_times_traced(operand, value);
                        format!("({ends}).contains(&({value}))")
                    }
                    0 if operand != Type::Char => {
                        let more = self.expr(operand, typed, scope, depth.min(1));
                        let bitwise = match Type::FLOATS.contains(&operand) {
                            true => self.one_of(&["+", "-", "*", "/", "%"]),
                            false => self.one_of(&["&", "|", "^"]),
                        };
                        format!("({left} {bitwise} {more} {operator} {right})")
                    }
                    _ => format!("({left} {operator} {right})"),
                }
            }
            (13.., Type::String) => match self.below(6) {
                0 => format!("{}.to_string()", self.text(scope, depth)),
                1 => {
                    let (borrow, from) =
                        self.one_of(&[("", Type::Str), ("", Type::String), ("&", Type::String)]);
                    let text = self.expr(from, Literals::WithSuffix, scope, depth);
                    format!("String::from({borrow}({text}))")
                }
                2 | 3 => self.displayed(scope, depth),
                _ => {
                    let text = self.expr(ty, typed, scope, depth);
                    let added = self.added_text(scope, depth);
                    format!("(({text}) + {added})")
                }
            },
            (15, Type::Bool) => self.comparison_of_text(scope, depth),
            (16, Type::Bool) => format!("{}.is_empty()", self.text(scope, depth)),
            (14.., Type::Usize) => format!("{}.len()", self.text(scope, depth)),
            (17, Type::F32 | Type::F64) => {
                let suffix = match literals {
                    Literals::WithSuffix => ty.in_rust(),
                    _ => String::new(),
                };
                let number = self.one_of(&["0.0", "0.0", "1.0", "-1.0"]);
                format!("({number}{suffix} / 0.0)")
            }
            (13, Type::F32 | Type::F64) => {
                format!("-{}", self.expr(ty, literals, scope, depth))
            }
            (13, Type::U8 | Type::I8 | Type::I32 | Type::I64 | Type::Usize) => {
                let operator = match ty {
                    Type::U8 | Type::Usize => "!",
                    _ => self.one_of(&["-", "-", "!"]),
                };
                format!("{operator}{}", self.expr(ty, literals, scope, depth))
            }
            (_, Type::Bool) => {
                let left = self.expr(ty, typed, scope, depth);
                let operator = self.one_of(&["&&", "||", "==", "&", "|", "^", "&", "|"]);
                let right = self.expr(ty, typed, scope, depth);
                let right = match self.below(2) {
                    0 => {
                        self.calls += 1;
                        format!("trace_bool({}, {right})", self.calls)
                    }
                    _ => right,
                };
                match self.below(3) {
                    0 => {
                        let more = self.expr(ty, typed, scope, depth);
                        let bitwise = self.one_of(&["&", "|", "^"]);
                        format!("({left} {operator} {right} {bitwise} {more})")
                    }
                    _ => format!("({left} {operator} {right})"),
                }
            }
            (_, Type::U8 | Type::I8 | Type::I32 | Type::I64 | Type::F32 | Type::F64) => {
                let left = self.expr(ty, literals, scope, depth);
                let operator = self.one_of(&["+", "-", "*", "/", "%"]);
                let right = self.expr(ty, typed, scope, depth);
                format!("({left} {operator} {right})")
            }
        }
    }

    fn generic_call(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<String> {
        let typed = Literals::TypedByContext;
        let written = ty.in_rust();
        match ty {
            Type::Collection(id) => {
                let Collection::Vec(element) = COLLECTIONS[id] else {
                    return None;
                };
                let value = self.expr(element, Literals::WithSuffix, scope, depth);
                let count = self.expr(Type::Usize, typed, scope, depth);
                Some(format!("repeated({value}, {count})"))
            }
            Type::Usize if self.below(2) == 0 => {
                let id = self.below(COLLECTIONS.len());
                let Collection::Vec(element) = COLLECTIONS[id] else {
                    return None;
                };
                let scope = &while_borrowed(scope);
                let from = self.whole(id, scope, depth);
                let sought = self.expr(element, typed, scope, depth);
                let element = element.in_rust();
                Some(format!("place_in::<{element}>(&{from}, &({sought}))"))
            }
            Type::Str if self.below(2) == 0 => {
                let texts = [(); 3].map(|()| self.expr(ty, typed, scope, depth));
                let [text, first, more] = texts;
                let by = self.one_of(&[Type::U8, Type::I64, Type::F64, Type::Str]);
                let [low, high] = [(); 2].map(|()| self.expr(by, typed, scope, depth));
                let by = by.in_rust();
                Some(format!(
                    "read_by::<{by}, Word<'static>>(&Word {{ text: {text} }}, {low}, {high}, \
                     Words {{ first: Word {{ text: {first} }}, more: {more} }})"
                ))
            }
            Type::U8
            | Type::I8
            | Type::I32
            | Type::I64
            | Type::Usize
            | Type::F32
            | Type::F64
            | Type::Char
            | Type::Str
            | Type::String => {
                let [first, second] = [(); 2].map(|()| self.expr(ty, typed, scope, depth));
                let function = match Type::INTEGERS.contains(&ty) {
                    true => self.one_of(&["larger", "combined"]),
                    false => "larger",
                };
                Some(format!("{function}::<{written}>({first}, {second})"))
            }
            _ => None,
        }
    }

    fn method(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<String> {
        let typed = Literals::TypedByContext;
        let borrowed = while_borrowed(scope);
        match (ty, self.below(3)) {
            (Type::Enum(DATA), 0) => {
                let (from, _) = self.one_of(&CONVERTED);
                let from = self.expr(from, Literals::WithSuffix, scope, depth);
                Some(match self.below(2) {
                    0 => format!("E{DATA}::from({from})"),
                    _ => format!("{{ let value: E{DATA} = ({from}).into(); value }}"),
                })
            }
            (Type::Struct(_) | Type::Enum(..ENUMS | WAYS..), 1) => {
                let [from, other] = [Literals::WithSuffix, typed]
                    .map(|literals| self.expr(ty, literals, scope, depth));
                Some(format!("({from}).with({other})"))
            }
            (Type::Struct(_) | Type::Enum(..ENUMS | WAYS..), _) => {
                let Some((place, scope)) = self.receiver(ty, scope, depth) else {
                    let [first, next] = [(); 2].map(|()| self.expr(ty, typed, scope, depth));
                    let exchange = self.exchange(ty, "other", &next);
                    self.calls += 1;
                    let (name, call) = (ty.in_names(), self.calls);
                    return Some(format!(
                        "{{ let mut other = {first}; let old = {exchange}; \
                         trace_{name}({call}, other); old }}"
                    ));
                };
                let other = self.expr(ty, typed, &scope, depth);
                Some(self.exchange(ty, &place, &other))
            }
            (Type::U8, 0) => {
                let receivers = implementing();
                let of = self.one_of(&receivers);
                let method = self.one_of(&["turn", "twice"]);
                let Some((place, scope)) = self.receiver(of, scope, depth) else {
                    let value = self.expr(of, typed, scope, depth);
                    let [first, next] = [(); 2].map(|()| self.expr(ty, typed, scope, depth));
                    let through = self.through_a_trait(of, ("other", method), &first);
                    return Some(format!(
                        "{{ let mut other = {value}; \
                         {through} / 3 + other.turn({next}) / 3 }}"
                    ));
                };
                if self.below(2) == 0 {
                    let by = self.expr(ty, typed, &scope, depth);
                    return Some(format!("{place}.{method}({by})"));
                }
                let root = place.trim_start_matches("(*").split(['.', '[', ')']).next();
                let root = root.unwrap_or(&place);
                let by = self.expr(ty, typed, &without(&scope, root), depth);
                Some(self.through_a_trait(of, (&place, method), &by))
            }
            (Type::U8, 1) => {
                let boxed = (0..2).map(|_| {
                    let of = self.boxed_type();
                    let value = self.expr(of, typed, scope, depth);
                    format!("Box::new({value})")
                });
                let boxed = boxed.collect::<Vec<_>>().join(", ");
                let index = self.index(&borrowed, depth);
                let [first, second] = [(); 2].map(|()| self.expr(ty, typed, scope, depth));
                Some(format!(
                    "{{ let mut boxes: Vec<Box<dyn Turn>> = vec![{boxed}]; \
                     boxes[{index}].twice({first}) / 3 + boxes[0].turn({second}) / 3 }}"
                ))
            }
            (Type::U8, _) if self.below(3) == 0 => {
                let first = self.expr(ty, typed, scope, depth);
                Some(self.passed_later(&first))
            }
            (Type::U8, _) => {
                let of = self.boxed_type();
                let value = self.expr(of, typed, scope, depth);
                let places = self.places(scope, of);
                let (start, value) = match places.first() {
                    None => (String::new(), value),
                    Some((_, place)) => {
                        let start = format!("let other = {value}; ");
                        (start, format!("{place}.exchange(other)"))
                    }
                };
                let [first, second] = [(); 2].map(|()| self.expr(ty, typed, scope, depth));
                Some(format!(
                    "{{ {start}let mut boxed: Box<dyn Turn> = Box::new({value}); \
                     boxed.turn({first}) / 3 + boxed.turn({second}) / 3 }}"
                ))
            }
            (Type::Usize, 0) if self.below(2) == 0 => {
                let [turn, pace] = [(); 2].map(|()| self.bounded_type());
                let turn = self.expr(turn, typed, scope, depth);
                let pace = self.expr(pace, typed, &read_only(scope), depth);
                let by = self.expr(Type::U8, typed, scope, depth);
                Some(format!("pace_in(&{turn}, {pace}, {by})"))
            }
            (Type::Usize, 0) => {
                let of = self.boxed_type();
                let value = self.expr(of, typed, scope, depth);
                Some(format!("len_of(&{value})"))
            }
            (Type::Usize, _) => {
                let receivers = implementing();
                let of = self.one_of(&receivers);
                let value = self.expr(of, typed, scope, depth);
                Some(match self.below(2) {
                    0 => format!("({value}).len()"),
                    _ => format!("{}::len(&{value})", of.in_rust()),
                })
            }
            _ => None,
        }
    }

    fn holding(
        &mut self,
        scope: &Scope,
        depth: u32,
        is_wanted: impl Fn(Library) -> bool,
    ) -> Option<(Library, String, String)> {
        let sources = LIBRARY.iter().enumerate();
        let sources = sources.filter(|(_, library)| is_wanted(**library));
        let sources: Vec<(usize, &Library)> = sources.collect();
        if sources.is_empty() {
            return None;
        }
        let (index, library) = self.one_of(&sources);
        let ty = Type::Enum(ENUMS + index);
        let places = variables(scope, ty);
        if !places.is_empty() && self.below(2) == 0 {
            let place = self.one_of(&places);
            return Some((*library, self.copied(ty, place), place.to_string()));
        }
        let value = self.expr(ty, Literals::WithSuffix, scope, depth);
        Some((*library, format!("({value})"), format!("({value})")))
    }

    fn by_reference(&mut self, library: Library, value: String) -> String {
        let types = library.variants().into_iter();
        let is_copy = types
            .flat_map(|variant| variant.types())
            .all(|ty| self.is_copy(ty));
        match is_copy && self.below(2) == 0 {
            true => format!("(&{value})"),
            false => value,
        }
    }

    fn of_error(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<String> {
        let types = Type::all().into_iter();
        let shown: Vec<Type> = types.filter(|ty| self.is_in_order(*ty)).collect();
        let is_wanted = |library| {
            matches!(library, Library::Result(ok, error)
                if error == ty && (ok == Type::Unit || shown.contains(&ok)))
        };
        let (library, value, _) = self.holding(scope, depth, is_wanted)?;
        let value = self.by_reference(library, value);
        Some(match self.below(2) {
            0 => format!("{value}.unwrap_err()"),
            _ => {
                let message = self.expr(Type::Str, Literals::TypedByContext, scope, depth);
                format!("{value}.expect_err({message})")
            }
        })
    }

    fn of_library(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<String> {
        let typed = Literals::TypedByContext;
        if ty == Type::Bool && self.below(2) == 0 {
            let is_any = |library| !matches!(library, Library::Way(..));
            let (library, value, place) = self.holding(scope, depth, is_any)?;
            if self.below(3) == 0 {
                let (method, of) = match library {
                    Library::Option(of) => ("is_some_and", of),
                    Library::Result(of, _) | Library::Way(of, _) => ("is_ok_and", of),
                };
                let holds = self.closure((Some(of), Type::Bool), scope, depth);
                return Some(format!("{value}.{method}({holds})"));
            }
            let method = match library {
                Library::Option(_) => self.one_of(&["is_some", "is_none"]),
                _ => self.one_of(&["is_ok", "is_err"]),
            };
            let [before, after] = self.one_of(&[["", ""], ["!", ""], ["(&", ")"]]);
            return Some(format!("{before}{place}{after}.{method}()"));
        }
        if let Type::Enum(id) = ty
            && self.below(3) == 0
        {
            let written = ty.in_rust();
            let made = self.by_closures(id, scope, depth)?;
            return Some(format!("{{ let value: {written} = {made}; value }}"));
        }
        if let Type::Enum(id) = ty
            && self.below(2) == 0
        {
            return match Library::of(id)? {
                Library::Option(some) => {
                    let (library, value, place) =
                        self.holding(scope, depth, |library| match library {
                            Library::Option(other) => some == other,
                            Library::Result(ok, err) => some == ok || some == err,
                            Library::Way(..) => false,
                        })?;
                    Some(match library {
                        Library::Result(ok, _) if ok == some => format!("{value}.ok()"),
                        Library::Result(..) => format!("{value}.err()"),
                        _ => format!("{place}.as_ref().{}()", self.cloning(some)),
                    })
                }
                Library::Result(ok, err) => {
                    let is_of_ok = |library| matches!(library, Library::Option(of) if of == ok);
                    let (_, value, _) = self.holding(scope, depth, is_of_ok)?;
                    let error = self.payload(err, Literals::WithSuffix, scope, depth);
                    Some(format!("{value}.ok_or({error})"))
                }
                Library::Way(..) => None,
            };
        }
        if self.below(3) == 0
            && let Some(error) = self.of_error(ty, scope, depth)
        {
            return Some(error);
        }
        let (library, value, place) = self.holding(scope, depth, |library| match library {
            Library::Option(of) | Library::Result(of, _) => of == ty,
            Library::Way(..) => false,
        })?;
        let borrowed = while_borrowed(scope);
        let is_shown = match library {
            Library::Result(_, error) => self.is_in_order(error),
            Library::Option(_) | Library::Way(..) => true,
        };
        Some(match (library, self.below(6)) {
            (_, 0) if is_shown => {
                format!("{}.unwrap()", self.by_reference(library, value))
            }
            (_, 1) if is_shown => {
                let message = self.expr(Type::Str, typed, scope, depth);
                let value = self.by_reference(library, value);
                format!("{value}.expect({message})")
            }
            (Library::Option(Type::String), 2) => {
                let other = self.expr(Type::Str, typed, &borrowed, depth);
                format!("{place}.as_deref().unwrap_or({other}).to_string()")
            }
            (_, 3) if !matches!(ty, Type::Str | Type::Chain) => {
                let other = self.payload(ty, typed, &borrowed, depth);
                let found = format!("{place}.as_ref().unwrap_or(&{other})");
                match self.is_copy(ty) {
                    true => format!("{{ *{found} }}"),
                    false => format!("{found}.clone()"),
                }
            }
            (_, 4) => {
                let failed = match library {
                    Library::Result(_, failed) => Some(failed),
                    Library::Option(_) | Library::Way(..) => None,
                };
                let other = self.closure((failed, ty), scope, depth);
                format!("{value}.unwrap_or_else({other})")
            }
            _ => {
                let other = self.payload(ty, typed, scope, depth);
                format!("{value}.unwrap_or({other})")
            }
        })
    }

    fn body_of_closure(&mut self, result: Type, scope: &Scope, depth: u32) -> String {
        let outside = std::mem::replace(&mut self.result, result);
        let loops = std::mem::take(&mut self.loops);
        let can_move = std::mem::replace(&mut self.can_move, false);
        let typed = Literals::TypedByContext;
        let body = self.body(result, typed, scope, depth, Ending::MayLeave);
        self.can_move = can_move;
        self.loops = loops;
        self.result = outside;
        body
    }

    fn closure(
        &mut self,
        (parameter, result): (Option<Type>, Type),
        scope: &Scope,
        depth: u32,
    ) -> String {
        let name = self.one_of(&NAMES);
        let is_apart = matches!(parameter, Some(Type::Struct(_) | Type::Tuple(_)));
        let (pattern, copies, bound) = match (parameter, self.below(6)) {
            (None, _) => (String::new(), String::new(), vec![]),
            (Some(_), 0) => ("_".to_string(), String::new(), vec![]),
            (Some(ty), 1..=3) if is_apart => {
                let (pattern, bindings) = self.taken_apart(ty, Bound::Value);
                let copies = self.copies(&bindings);
                let bindings = bindings.iter();
                let bindings =
                    bindings.map(|Binding { name, ty, .. }| (*name, *ty, Access::ReadOnly));
                (pattern, copies, bindings.collect())
            }
            (Some(ty), 1 | 2) => {
                let bound = vec![(name, ty, Access::Assignable)];
                (format!("mut {name}"), String::new(), bound)
            }
            (Some(ty), _) => {
                let bound = vec![(name, ty, Access::ReadOnly)];
                (name.to_string(), String::new(), bound)
            }
        };
        let annotation = parameter.map(|ty| format!(": {}", ty.in_rust()));
        let annotation = annotation.unwrap_or_default();
        let scope = scope.iter().copied().chain(bound).collect();
        let body = self.body_of_closure(result, &scope, depth.min(1));
        let result = result.in_rust();
        format!("|{pattern}{annotation}| -> {result} {{ {copies}{body} }}")
    }

    fn functions(&self, from: Type, to: Type) -> Vec<String> {
        let variants = match to {
            Type::Enum(id) if id < ENUMS => &self.enums[id][..],
            _ => &[],
        };
        let variants = variants.iter().enumerate().filter_map(|(index, variant)| {
            let is_same = matches!(variant, Variant::Tuple(types) if types[..] == [from]);
            is_same.then(|| format!("{}::V{index}", to.in_rust()))
        });
        let others = match (from, to) {
            (Type::Str, Type::String) => vec!["String::from".to_string()],
            (from, Type::Enum(DATA)) if CONVERTED.iter().any(|(of, _)| *of == from) => {
                vec![format!("E{DATA}::from")]
            }
            (from, Type::Enum(id)) if matches!(Library::of(id), Some(Library::Option(some)) if some == from) =>
            {
                vec!["Some".to_string()]
            }
            (from, Type::Enum(id)) if matches!(Library::of(id), Some(Library::Result(ok, _)) if ok == from) =>
            {
                vec!["Ok".to_string()]
            }
            (Type::Tuple(from), Type::Tuple(to)) if from == to => vec![format!("rebuilt_t{to}")],
            (Type::I8 | Type::I32 | Type::I64, to) if from == to => {
                vec!["unchanged".to_string(), format!("{}::abs", to.in_rust())]
            }
            (from, to) if from == to => vec!["unchanged".to_string()],
            _ => vec![],
        };
        variants.chain(others).collect()
    }

    fn function_from(&mut self, (from, to): (Type, Type), scope: &Scope, depth: u32) -> String {
        let functions = self.functions(from, to);
        match functions.is_empty() || self.below(3) == 0 {
            true => self.closure((Some(from), to), scope, depth),
            false => functions[self.below(functions.len())].clone(),
        }
    }

    fn predicate(&mut self, of: Type, scope: &Scope, depth: u32) -> String {
        let name = self.one_of(&NAMES);
        let bound = [(name, of, Access::ReadOnly)];
        let scope = scope.iter().copied().chain(bound).collect();
        let body = self.body_of_closure(Type::Bool, &scope, depth.min(1));
        match self.is_copy(of) && self.below(2) == 0 {
            true => format!("|&{name}| {{ {body} }}"),
            false => {
                let copied = self.copied_from_reference(of, name);
                format!("|{name}| {{ let {name} = {copied}; {body} }}")
            }
        }
    }

    fn by_closures(&mut self, id: usize, scope: &Scope, depth: u32) -> Option<String> {
        let to = Type::Enum(id);
        Some(match (Library::of(id)?, self.below(5)) {
            (Library::Way(..), _) => return None,
            (Library::Option(some), 0) => {
                let value = self.expr(to, Literals::WithSuffix, scope, depth);
                format!("({value}).filter({})", self.predicate(some, scope, depth))
            }
            (Library::Option(_), 1) => {
                let value = self.expr(to, Literals::WithSuffix, scope, depth);
                format!(
                    "({value}).or_else({})",
                    self.closure((None, to), scope, depth)
                )
            }
            (Library::Option(some), form) => {
                let is_option = |library| matches!(library, Library::Option(_));
                let (library, value, _) = self.holding(scope, depth, is_option)?;
                let Library::Option(from) = library else {
                    return None;
                };
                match form {
                    2 => {
                        let next = self.function_from((from, to), scope, depth);
                        format!("{value}.and_then({next})")
                    }
                    _ => {
                        let change = self.function_from((from, some), scope, depth);
                        format!("{value}.map({change})")
                    }
                }
            }
            (Library::Result(ok, _), 0) => {
                let is_of_ok = |library| matches!(library, Library::Option(of) if of == ok);
                let (_, value, _) = self.holding(scope, depth, is_of_ok)?;
                let Library::Result(_, err) = Library::of(id)? else {
                    return None;
                };
                let error = self.closure((None, err), scope, depth);
                format!("{value}.ok_or_else({error})")
            }
            (Library::Result(ok, err), form) => {
                let (library, value, _) = self.holding(scope, depth, |library| match library {
                    Library::Result(of, _) if form > 2 => of == ok,
                    Library::Result(_, of) => of == err,
                    Library::Option(_) | Library::Way(..) => false,
                })?;
                let Library::Result(from, failed) = library else {
                    return None;
                };
                let (method, types) = match form {
                    1 => ("map", (from, ok)),
                    2 => ("and_then", (from, to)),
                    3 => ("map_err", (failed, err)),
                    _ => ("or_else", (failed, to)),
                };
                let function = self.function_from(types, scope, depth);
                format!("{value}.{method}({function})")
            }
        })
    }

    fn called_closure(&mut self, ty: Type, scope: &Scope, depth: u32) -> String {
        let typed = Literals::TypedByContext;
        let types = Type::all();
        let from = match self.below(3) {
            0 => ty,
            _ => self.one_of(&types),
        };
        let from = match from {
            Type::Unit => Type::U8,
            from => from,
        };
        let name = ty.in_names();
        let which = self.one_of(&["true", "false"]);
        match self.below(5) {
            4 => {
                let types = types.into_iter();
                let types = types.filter(|from| !self.functions(*from, ty).is_empty());
                let types: Vec<Type> = types.collect();
                let from = self.one_of(&types);
                let functions = self.functions(from, ty);
                let function = &functions[self.below(functions.len())];
                let value = self.payload(from, Literals::WithSuffix, scope, depth);
                let written = ty.in_rust();
                format!("{{ let value: {written} = applied({value}, {function}); value }}")
            }
            0 => {
                let [first, second] = [(); 2].map(|()| self.expr(from, typed, scope, depth));
                let step = self.closure((Some(from), ty), scope, depth);
                let written = from.in_rust();
                let calls = match self.below(2) {
                    0 => "(step(first), step(second))",
                    _ => "twice_changed(first, second, step)",
                };
                format!(
                    "{{ let first: {written} = {first}; let second: {written} = {second}; \
                     let mut step = {step}; let found = {calls}; \
                     choose_{name}({which}, found.0, found.1) }}"
                )
            }
            1 => {
                let scope = &read_only(scope);
                let step = self.closure((Some(from), ty), scope, depth);
                let [first, second] = [(); 2].map(|()| self.expr(from, typed, scope, depth));
                let [first, second] = [first, second].map(|value| match self.below(3) {
                    0 => format!("step({value})"),
                    1 => format!("applied({value}, step)"),
                    _ => format!("passed({value}, &step)"),
                });
                format!("{{ let step = {step}; choose_{name}({which}, {first}, {second}) }}")
            }
            2 => {
                let value = self.closure((None, ty), scope, depth);
                format!("made({value})")
            }
            _ => {
                let copied = innermost(scope).filter(|(_, ty, _)| self.is_copy(*ty));
                let copied = copied.copied().collect();
                let step = self.closure((Some(from), ty), &copied, depth);
                let change = self.assignment(scope, 0);
                let [first, second] = [(); 2].map(|()| self.leaf(from, typed, scope));
                let calls = match self.below(2) {
                    0 => format!("(step({first}), step({second}))"),
                    _ => format!("twice_changed({first}, {second}, step)"),
                };
                format!(
                    "{{ let mut step = move {step}; {change}; let found = {calls}; \
                     choose_{name}({which}, found.0, found.1) }}"
                )
            }
        }
    }

    fn cloning(&mut self, ty: Type) -> &'static str {
        match self.is_copy(ty) {
            true => self.one_of(&["cloned", "copied"]),
            false => "cloned",
        }
    }

    fn exchange(&mut self, ty: Type, place: &str, other: &str) -> String {
        let read = self.copied(ty, place);
        let (name, which) = (ty.in_names(), self.one_of(&["true", "false"]));
        match self.below(3) {
            0 => format!("{place}.exchange({other})"),
            1 => format!("choose_{name}({which}, {read}, {place}.exchange({other}))"),
            _ => format!("choose_{name}({which}, {place}.exchange({other}), {read})"),
        }
    }

    fn through_a_trait(&mut self, of: Type, (place, method): (&str, &str), by: &str) -> String {
        let written = of.in_rust();
        match self.below(5) {
            0 => format!("Turn::{method}(&mut {place}, {by})"),
            1 => format!("<{written} as Turn>::{method}(&mut {place}, {by})"),
            2 => format!("Pace::with(&{place}, {by})"),
            3 => format!("<{written} as Pace>::turn(&{place}, {by})"),
            _ => format!("pace_of(&{place}, {by})"),
        }
    }

    fn passed_later(&mut self, first: &str) -> String {
        let of = self.one_of(&implementing());
        let value = self.leaf(of, Literals::TypedByContext, &vec![]);
        let found = match self.below(5) {
            0 => {
                "waiting.pop() { Some(found) => { let mut boxed: Box<dyn Turn> = Box::new(found); \
                 last = boxed.turn(last) / 2 + boxed.twice(last) / 2; }"
            }
            1 => {
                "waiting.pop() { Some(found) => { let known = Box::new(found); \
                 let mut boxed: Box<dyn Turn> = known; \
                 last = boxed.turn(last) / 2 + boxed.twice(last) / 2; }"
            }
            2 => {
                "waiting.pop() { Some(found) => { let boxed: Box<dyn Pace> = Box::new(found); \
                 last = boxed.with(last); }"
            }
            3 => "waiting.pop() { Some(found) => last = pace_of(&found, last),",
            _ => "waiting.get(0) { Some(found) => last = pace_of(found, last),",
        };
        format!(
            "{{ let mut last = {first}; let mut waiting = Vec::new(); for _ in 0..3 {{ \
             match {found} None => {{}} }} waiting.push({value}); }} last }}"
        )
    }

    fn boxed_type(&mut self) -> Type {
        self.one_of(&implementing())
    }

    fn bounded_type(&mut self) -> Type {
        let unit = [Type::Enum(UNITS)];
        let types = (0..STRUCTS).map(Type::Struct).chain(unit);
        let types: Vec<Type> = types.collect();
        self.one_of(&types)
    }

    fn receiver(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<(String, Scope)> {
        let vectors = COLLECTIONS.iter().enumerate();
        let vectors = vectors.filter(|(_, of)| matches!(of, Collection::Vec(of) if *of == ty));
        let elements = vectors.flat_map(|(id, _)| self.places(scope, Type::Collection(id)));
        let elements: Vec<(&str, String)> = elements.collect();
        let borrowed = while_borrowed(scope);
        if !elements.is_empty() && self.below(2) == 0 {
            let (root, place) = elements[self.below(elements.len())].clone();
            let scope = without(&borrowed, root);
            let index = self.index(&scope, depth);
            return Some((format!("{place}[{index}]"), scope));
        }
        let places = self.places(scope, ty);
        if places.is_empty() {
            return None;
        }
        let (_, place) = places[self.below(places.len())].clone();
        Some((place, borrowed))
    }

    fn methods(&mut self, ty: Type) -> String {
        let written = ty.in_rust();
        let name = ty.in_names();
        let typed = Literals::TypedByContext;
        let scope = vec![("a", Type::U8, Access::ReadOnly)];
        let [next, compared] = [&scope, &vec![]].map(|scope| self.leaf(ty, typed, scope));
        let next_seen = self.leaf(ty, typed, &vec![]);
        let [same, other, seen] = [(); 3].map(|()| self.leaf(Type::U8, typed, &scope));
        let size = match ty {
            Type::Struct(id) => {
                let mut fields = self.structs[id].iter();
                fields.find(|(_, ty)| matches!(ty, Type::Collection(_)))
            }
            _ => None,
        };
        let len = match size {
            Some((field, _)) => format!("self.{field}.len()"),
            None => format!("if *self == ({compared}) {{ 1 }} else {{ 2 }}"),
        };
        let whole = [(); 2].map(|()| {
            let matched = format!("match *self == ({compared}) {{ true => 3, false => 4 }}");
            let copied = "{ let own = self.clone(); own.len() }".to_string();
            let copied_by = match self.is_copy(ty) {
                true => "copy_of",
                false => "same_as",
            };
            let given = format!("{{ let own = {copied_by}(self); own.len() }}");
            let choices = ["self.len()".to_string(), matched, copied, given];
            choices[self.below(4)].clone()
        });
        let [whole, inside] = whole;
        let changed = self.one_of(&["*self = other;", "self.exchange(other);"]);
        let used = match self.below(3) {
            0 => format!("let found = size(); {changed} found * 10 + self.len()"),
            _ => format!("if is_changed {{ {changed} self.len() }} else {{ size() + size() }}"),
        };
        let tried = Form::ALL.map(|form| self.tried(ty, form));
        let tried = tried.concat();
        let twice = match self.below(2) {
            0 => "",
            _ => {
                "    fn twice(&mut self, by: u8) -> u8 {\n        \
                 let first = self.turn(by);\n        \
                 self.turn(first) / 2 + first / 2\n    }\n"
            }
        };
        let with = match self.below(2) {
            0 => "",
            _ => {
                "    fn with(&self, by: u8) -> u8 {\n        \
                 let own = self.clone().with(self.clone());\n        \
                 own.turn(by) / 2 + by / 3\n    }\n"
            }
        };
        format!(
            "impl {written} {{\n    \
             fn exchange(&mut self, other: Self) -> {written} {{\n        \
             let old = self.clone();\n        *self = trace_{name}(1, other);\n        old\n    }}\n    \
             fn with(mut self, other: Self) -> Self {{\n        \
             self.exchange(other);\n        self\n    }}\n    \
             fn seen_by(&mut self, is_changed: bool) -> usize {{\n        \
             let other: {written} = {next_seen};\n        \
             let inside = || {inside};\n        \
             let size = || inside() * 10 + {whole};\n        \
             {used}\n    }}\n{tried}}}\n\
             impl Turn for {written} {{\n    \
             fn turn(&mut self, a: u8) -> u8 {{\n        \
             let old = self.exchange({next});\n        \
             if old == *self {{ trace_u8(2, {same}) }} else {{ trace_u8(3, {other}) }}\n    }}\n    \
             fn len(&self) -> usize {{\n        {len}\n    }}\n{twice}}}\n\
             impl Pace for {written} {{\n    \
             fn turn(&self, a: u8) -> u8 {{\n        \
             if *self == ({compared}) {{ trace_u8(4, {seen}) }} \
             else {{ (Turn::len(self) % 99) as u8 }}\n    }}\n{with}}}\n"
        )
    }

    fn subject_of_receiver(&mut self, ty: Type) -> (&'static str, Bound, Vec<&'static str>) {
        let (subject, bound) = self.one_of(&[
            ("self", Bound::Exclusive),
            ("self", Bound::Exclusive),
            ("&*self", Bound::Reference),
            ("*self", Bound::Value),
        ]);
        let names = match bound == Bound::Value && !self.is_copy(ty) {
            true => vec![],
            false => self.shuffled(&NAMES),
        };
        (subject, bound, names)
    }

    fn patterns_on_receiver(
        &mut self,
        (ty, place): (Type, Place),
        bound: Bound,
        names: Vec<&'static str>,
    ) -> Alternatives {
        let found = self.patterns((ty, place), bound, names, 2);
        let mut bindings = found.bindings.iter();
        match bound == Bound::Exclusive && bindings.any(|binding| binding.ty == ty) {
            true => self.patterns((ty, place), bound, vec![], 2),
            false => found,
        }
    }

    fn found_in_receiver(&mut self, ty: Type) -> (&'static str, Alternatives) {
        let (subject, bound, names) = self.subject_of_receiver(ty);
        let place = self.place();
        (
            subject,
            self.patterns_on_receiver((ty, place), bound, names),
        )
    }

    fn comparison_of_bindings(&mut self, bindings: &[Binding]) -> String {
        let known = bindings.iter().filter(|binding| binding.ty != Type::Unit);
        let known: Vec<&Binding> = known.collect();
        if known.is_empty() || self.below(3) == 0 {
            return format!("by > {}", self.below(3));
        }
        let Binding { name, ty, bound } = self.one_of(&known);
        let literals = match ty {
            Type::Collection(_) => Literals::WithSuffix,
            _ => Literals::TypedByContext,
        };
        let value = self.leaf(*ty, literals, &vec![]);
        let read = match bound {
            Bound::Value | Bound::Changing => "",
            Bound::Reference | Bound::Exclusive | Bound::Kept => "*",
        };
        let operator = self.one_of(&["==", "!=", "!="]);
        format!("{read}{name} {operator} ({value})")
    }

    fn after_a_test(&mut self, ty: Type, bindings: &[Binding]) -> String {
        let copies = self.copies(bindings);
        let scope = with(&vec![], bindings);
        let next = self.leaf(ty, Literals::TypedByContext, &scope);
        let change = match self.below(4) {
            0 => String::new(),
            1 => "self.turn(by); ".to_string(),
            2 => format!("self.exchange({next}); "),
            _ => format!("*self = {next}; "),
        };
        let known = bindings.iter().filter(|binding| binding.ty != Type::Unit);
        let traced =
            known.map(|Binding { name, ty, .. }| format!("trace_{}(4, {name}); ", ty.in_names()));
        let traced: String = traced.collect();
        let value = self.leaf(Type::Usize, Literals::TypedByContext, &vec![]);
        format!("{copies}{change}{traced}trace_usize(5, {value}) + self.len()")
    }

    fn guard_of_bindings(&mut self, found: &Alternatives) -> String {
        match self.below(3) > 0 {
            true => format!(" if {}", self.comparison_of_bindings(&found.bindings)),
            false => String::new(),
        }
    }

    fn tried(&mut self, ty: Type, form: Form) -> String {
        let body = match form {
            Form::IfLet => {
                let (subject, found) = self.found_in_receiver(ty);
                let then = self.after_a_test(ty, &found.bindings);
                let otherwise = self.after_a_test(ty, &[]);
                format!(
                    "if let {} = {subject} {{ {then} }} else {{ {otherwise} }}",
                    found.pattern
                )
            }
            Form::ElseIfLet => {
                let tests = [(); 2].map(|()| {
                    let (subject, found) = self.found_in_receiver(ty);
                    let then = self.after_a_test(ty, &found.bindings);
                    format!("else if let {} = {subject} {{ {then} }}", found.pattern)
                });
                let otherwise = self.after_a_test(ty, &[]);
                format!(
                    "if by == 1 {{ self.len() }} {} else {{ {otherwise} }}",
                    tests.join(" ")
                )
            }
            Form::Chain => {
                let (other, bound, _) = self.subject_of_receiver(ty);
                let first = (ty, self.place());
                let first = self.patterns_on_receiver(first, bound, vec![]).pattern;
                let between = self.one_of(&["", " && self.turn(by) > 1", " && self.len() > 1"]);
                let (subject, found) = self.found_in_receiver(ty);
                let compared = self.comparison_of_bindings(&found.bindings);
                let then = self.after_a_test(ty, &found.bindings);
                let otherwise = self.after_a_test(ty, &[]);
                format!(
                    "if let {first} = {other}{between} && let {} = {subject} && {compared} \
                     {{ {then} }} else {{ {otherwise} }}",
                    found.pattern
                )
            }
            Form::WhileLet => {
                let (subject, found) = self.found_in_receiver(ty);
                let chained = self.one_of(&["", " && turns < 2"]);
                let then = self.after_a_test(ty, &found.bindings);
                format!(
                    "let mut turns = 0; let mut sum = 0; while let {} = {subject}{chained} {{ \
                     turns += 1; let found = {{ {then} }}; sum += found; \
                     if turns > 2 {{ break; }} }} sum * 10 + turns",
                    found.pattern
                )
            }
            Form::LetElse => {
                let (subject, found) = self.found_in_receiver(ty);
                let otherwise = self.after_a_test(ty, &[]);
                let then = self.after_a_test(ty, &found.bindings);
                format!(
                    "let ({}) = {subject} else {{ return {{ {otherwise} }}; }}; {then}",
                    found.pattern
                )
            }
            Form::Matches => {
                let (subject, found) = self.found_in_receiver(ty);
                let guard = self.guard_of_bindings(&found);
                let between = self.one_of(&["&&", "||", "&& self.turn(by) > 1 &&"]);
                let (other, next) = self.found_in_receiver(ty);
                let after = self.after_a_test(ty, &[]);
                format!(
                    "let found = matches!({subject}, {}{guard}) {between} \
                     !matches!({other}, {}); trace_bool(6, found); {after}",
                    found.pattern, next.pattern
                )
            }
            Form::Match => {
                let (subject, bound, names) = self.subject_of_receiver(ty);
                let can_bind = !names.is_empty();
                let place = self.place();
                let first = (0..1 + self.below(3)).map(|_| {
                    let found = self.patterns_on_receiver((ty, place), bound, names.clone());
                    let guard = self.guard_of_bindings(&found);
                    (format!("{}{guard}", found.pattern), found.bindings)
                });
                let first: Vec<(String, Vec<Binding>)> = first.collect();
                let last = match ty {
                    Type::Enum(id) if can_bind && self.below(2) == 0 => {
                        self.every_variant(id, bound)
                    }
                    _ => vec![("_".to_string(), vec![])],
                };
                let arms = first.into_iter().chain(last).map(|(pattern, bindings)| {
                    let body = self.after_a_test(ty, &bindings);
                    format!("{pattern} => {{ {body} }} ")
                });
                format!("match {subject} {{ {}}}", arms.collect::<String>())
            }
        };
        let body = match self.below(3) {
            0 => format!(
                "let mut tried = || {{ {body} }}; let first = tried(); first * 10 + tried()"
            ),
            _ => body,
        };
        let method = form.method();
        format!("    fn {method}(&mut self, by: u8) -> usize {{\n        {body}\n    }}\n")
    }

    fn conversions(&mut self) -> String {
        let conversions = CONVERTED.into_iter().map(|(ty, name)| {
            let scope = vec![(name, ty, Access::ReadOnly)];
            let value = self.variant(DATA, Literals::TypedByContext, &scope, 0);
            let written = ty.in_rust();
            format!(
                "impl From<{written}> for E{DATA} {{\n    fn from({name}: {written}) -> Self {{\n        \
                 trace_{}(4, {name}.clone());\n        {value}\n    }}\n}}\n",
                ty.in_names()
            )
        });
        conversions.collect()
    }

    fn text(&mut self, scope: &Scope, depth: u32) -> String {
        let untyped = Literals::WithSuffix;
        let strings = variables(scope, Type::String);
        match self.below(4) {
            0 | 1 if !strings.is_empty() => {
                let borrow = self.one_of(&["", "&"]);
                format!("({borrow}{})", self.one_of(&strings))
            }
            0 | 1 => format!("({})", self.expr(Type::Str, untyped, scope, depth)),
            2 => format!("({})", self.expr(Type::String, untyped, scope, depth)),
            _ => format!("(&{})", self.expr(Type::String, untyped, scope, depth)),
        }
    }

    fn comparison_of_text(&mut self, scope: &Scope, depth: u32) -> String {
        let scope = &while_borrowed(scope);
        let [str, string] =
            [Type::Str, Type::String].map(|ty| self.expr(ty, Literals::WithSuffix, scope, depth));
        let any = self.text(scope, depth);
        match self.below(4) {
            0 => format!("(({str}) == {any})"),
            1 => format!("({any} != ({str}))"),
            2 => {
                let operator = self.one_of(&["==", "<", "<=", ">", ">="]);
                format!("(({str}) {operator} &({string}))")
            }
            _ => {
                let operator = self.one_of(&["!=", "<", "<=", ">", ">="]);
                format!("(({string}) {operator} ({str}).to_string())")
            }
        }
    }

    fn simple(&mut self, ty: Type, literals: Literals, scope: &Scope) -> String {
        let is_constant = scope.is_empty();
        match !is_constant && self.below(8) == 0 && self.has_default(ty) {
            true => defaulted(ty, literals),
            false => self.leaf(ty, literals, scope),
        }
    }

    fn leaf(&mut self, ty: Type, literals: Literals, scope: &Scope) -> String {
        let variables = variables(scope, ty);
        if !variables.is_empty() && self.below(4) > 0 {
            let variable = self.one_of(&variables);
            return self.copied(ty, variable);
        }
        let suffix = match literals {
            Literals::WithSuffix => ty.in_rust(),
            _ => String::new(),
        };
        match ty {
            Type::Unit => self.assignment(scope, 0),
            Type::Bool => self.one_of(&["true", "false"]).to_string(),
            Type::Char => self.one_of(&CHARACTERS).to_string(),
            Type::F32 => format!("{}{suffix}", self.one_of(&SINGLES)),
            Type::F64 => {
                let suffix = self.one_of(&["", "", &suffix]);
                format!("{}{suffix}", self.one_of(&DOUBLES))
            }
            Type::Str => self.one_of(&TEXTS).to_string(),
            Type::String => match self.below(6) {
                0 => "String::new()".to_string(),
                _ => format!("{}.to_string()", self.one_of(&TEXTS)),
            },
            Type::Box(OF_ITSELF) => format!("Box::new(E{WITH_STRUCTS}::V0)"),
            Type::Box(id) => format!("Box::new({})", self.leaf(BOXES[id], literals, scope)),
            Type::Struct(id) => self.literal(id, scope, 0),
            Type::Tuple(id) => {
                let parts = TUPLES[id].iter();
                let parts = parts.map(|ty| match ty {
                    Type::Unit => "(), ".to_string(),
                    _ => format!("{}, ", self.leaf(*ty, literals, scope)),
                });
                format!("({})", parts.collect::<String>())
            }
            Type::Enum(id) => match literals {
                Literals::WithSuffix => self.typed_variant(id, scope, 0),
                _ => self.variant(id, literals, scope, 0),
            },
            Type::Collection(id) => {
                let count = self.below(3);
                let literal = match COLLECTIONS[id] {
                    Collection::Vec(element) if Type::BASIC.contains(&element) => {
                        let typed = Literals::TypedByContext;
                        let values = (0..count).map(|_| self.leaf(element, typed, scope));
                        format!("vec![{}]", values.collect::<Vec<_>>().join(", "))
                    }
                    Collection::Vec(_) => "vec![]".to_string(),
                    Collection::Map(..) => "HashMap::new()".to_string(),
                    Collection::Set(_) => "HashSet::new()".to_string(),
                };
                match literals {
                    Literals::WithSuffix => format!("{{ let value: {suffix} = {literal}; value }}"),
                    _ => literal,
                }
            }
            Type::Chain => {
                let depth = self.below(4) as u32;
                self.chain(depth)
            }
            Type::U8 if self.below(3) == 0 => self.one_of(&BYTE_LITERALS).to_string(),
            Type::U8 | Type::Usize => format!("{}{suffix}", self.one_of(&[0, 1, 2, 3, 100])),
            Type::I32 => {
                let suffix = self.one_of(&["", "", &suffix]);
                format!("{}{suffix}", self.one_of(&LIMITS))
            }
            Type::I8 | Type::I64 => {
                format!("{}{suffix}", self.one_of(&[-128, -2, -1, 0, 1, 2, 3, 100]))
            }
        }
    }
}

fn defaulted(ty: Type, literals: Literals) -> String {
    let name = ty.in_rust();
    match ty {
        Type::Struct(_) => format!("{}::default()", name.replacen('<', "::<", 1)),
        Type::Enum(id) if id < ENUMS => format!("{name}::default()"),
        Type::Str | Type::Enum(_) | Type::Collection(_) | Type::Tuple(_) | Type::Box(_) => {
            match literals {
                Literals::TypedByContext if ty != Type::Str => "Default::default()".to_string(),
                _ => format!("{{ let value: {name} = Default::default(); value }}"),
            }
        }
        _ => format!("{name}::default()"),
    }
}

fn kept(bound: Bound) -> Bound {
    match bound {
        Bound::Exclusive => Bound::Kept,
        _ => bound,
    }
}

fn implementing() -> Vec<Type> {
    let structs = (0..STRUCTS).map(Type::Struct);
    structs.chain((0..ENUMS).map(Type::Enum)).collect()
}

fn innermost(scope: &Scope) -> impl Iterator<Item = &(&'static str, Type, Access)> {
    NAMES.iter().filter_map(|name| {
        let mut declared = scope.iter().rev();
        declared.find(|(other, _, _)| other == name)
    })
}

fn variables(scope: &Scope, ty: Type) -> Vec<&'static str> {
    let of_type = innermost(scope).filter(|(_, other, _)| *other == ty);
    of_type.map(|(name, _, _)| *name).collect()
}

fn without(scope: &Scope, name: &str) -> Scope {
    let others = scope.iter().filter(|(other, _, _)| *other != name);
    others.copied().collect()
}

fn with(scope: &Scope, bindings: &[Binding]) -> Scope {
    let bindings = bindings.iter().map(|binding| {
        let access = match binding.bound {
            Bound::Changing => Access::Assignable,
            Bound::Value | Bound::Reference | Bound::Exclusive | Bound::Kept => Access::ReadOnly,
        };
        (binding.name, binding.ty, access)
    });
    scope.iter().copied().chain(bindings).collect()
}

fn read_only(scope: &Scope) -> Scope {
    let variables = scope.iter();
    let variables = variables.map(|(name, ty, _)| (*name, *ty, Access::ReadOnly));
    variables.collect()
}

fn while_borrowed(scope: &Scope) -> Scope {
    let variables = scope.iter().map(|(name, ty, access)| {
        let access = match ty {
            Type::Bool | Type::Char | Type::F32 | Type::F64 => *access,
            Type::U8 | Type::I8 | Type::I32 | Type::I64 | Type::Usize => *access,
            _ => Access::ReadOnly,
        };
        (*name, *ty, access)
    });
    variables.collect()
}

fn main() -> Result<(), Error> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [directory, seed, part, parts] = arguments.as_slice() else {
        let usage = "usage: random_programs <directory> <seed> <part> <parts>";
        return Err(Error::other(usage));
    };
    let directory = Path::new(directory);
    let state = format!("{seed}{part}").parse().map_err(Error::other)?;
    let [part, parts] = [part, parts].map(|number| number.parse().map_err(Error::other));
    let share = Share::dealt(part?, parts?).ok_or(Error::other("no feature for the part"))?;

    let types = Type::all();
    let known = types.iter().map(|ty| {
        let (name, written) = (ty.in_names(), ty.in_rust());
        format!(
            "fn trace_{name}(call: u16, traced: {written}) -> {written} {{\n    traced\n}}\n\
             fn choose_{name}(which: bool, first: {written}, second: {written}) -> {written} {{\n    \
             if which {{ first }} else {{ second }}\n}}\n"
        )
    });
    let mut generator = Generator {
        share,
        shared: vec![],
        by_hand: vec![],
        implemented: vec![],
        structs: vec![],
        enums: vec![],
        state,
        calls: 0,
        result: Type::Bool,
        loops: vec![],
        can_move: true,
        binding: Naming::ByMode,
        representation: "",
    };
    for id in 0..ENUMS {
        let enumeration = generator.enumeration(id);
        generator.enums.push(enumeration);
    }
    let library = LIBRARY.into_iter().map(Library::variants);
    generator.enums.extend(library);
    for id in 0..STRUCTS {
        let structure = generator.structure(id);
        generator.structs.push(structure);
    }
    generator.choose_impls();
    generator.structs.extend(HELD.map(|value| {
        let of_value = |collection: &Collection| match collection {
            Collection::Vec(element) => *element == value,
            Collection::Map(..) | Collection::Set(_) => false,
        };
        let items = COLLECTIONS.iter().position(of_value).unwrap_or(BYTES);
        vec![("value", value), ("items", Type::Collection(items))]
    }));
    for _ in 0..GENERICS {
        let implemented = generator.implemented();
        generator.implemented.push(implemented);
    }
    for _ in 0..SHARED {
        let shared = generator.shared();
        generator.shared.push(shared);
    }
    let methods = implementing().into_iter();
    let methods: String = methods.map(|ty| generator.methods(ty)).collect();
    let counted: String = (0..GENERICS).map(|id| generator.impls(id)).collect();
    let shared: String = (0..SHARED).map(|id| generator.sharing(id)).collect();
    let methods = TRAITS.to_string() + &methods + &generator.conversions() + CHOICES + &counted;
    let methods = methods + &shared;
    let reads = (0..generator.structs.len()).map(|id| {
        let written = Type::Struct(id).in_rust();
        let equal = format!(
            "fn same_s{id}(first: &{written}, second: &{written}) -> bool {{\n    first == second\n}}\n"
        );
        let reads = generator.structs[id].iter().map(|(name, ty)| {
            let value = generator.copied(*ty, &format!("from.{name}").replace('é', "e\u{301}"));
            let (name, ty) = (name.trim_start_matches("r#"), ty.in_rust());
            format!("fn read_s{id}_{name}(from: &{written}) -> {ty} {{\n    {value}\n}}\n")
        });
        equal + &reads.collect::<String>()
    });
    let reads: String = reads.collect();
    let by_hand = implementing()
        .into_iter()
        .map(|ty| generator.impls_by_hand(ty));
    let by_hand: String = by_hand.collect();
    let structs = (0..STRUCTS).rev().map(|id| {
        let derives = generator.derives(Type::Struct(id));
        let fields = generator.structs[id]
            .iter()
            .zip(["", "pub ", "pub(crate) "].iter().cycle());
        let fields = fields.map(|((name, ty), visibility)| match id {
            UNNAMED => format!("    {visibility}{},\n", ty.in_rust()),
            _ => format!("    {visibility}{name}: {},\n", ty.in_rust()),
        });
        let left_out = match id {
            UNNAMED => "    #[cfg(test)] String,\n",
            _ => "    #[cfg(test)]\n    left_out: String,\n",
        };
        let fields = [left_out.to_string()].into_iter().chain(fields);
        let fields: String = fields.collect();
        let fields = match id {
            UNNAMED => format!("(\n{fields});"),
            _ => format!(" {{\n{fields}}}"),
        };
        format!("{derives}pub struct S{id}{fields}\n")
    });
    let structs: String = structs.collect();
    let enums = (0..generator.enums.len()).map(|id| {
        let derives = generator.derives(Type::Enum(id));
        let variants = generator.enums[id].iter().enumerate();
        let variants = variants.map(|(index, variant)| {
            let types = variant.types().into_iter().map(Type::in_rust);
            let types: Vec<String> = types.collect();
            let number = match variant {
                Variant::Numbered(number) => format!(" = {number}"),
                _ => String::new(),
            };
            let left_out = match index % 3 {
                1 => format!("    #[cfg(test)]\n    V{index} = 90,\n"),
                _ => String::new(),
            };
            format!("{left_out}    V{index}{}{number},\n", variant.with(&types))
        });
        let variants: String = variants.collect();
        let name = format!("e{id}");
        let representation = match id {
            NUMBERED => generator.representation,
            _ => "",
        };
        let definition = match Library::of(id) {
            Some(Library::Way(..)) if id == WAYS => WAY.to_string(),
            None => format!("{derives}{representation}pub enum E{id} {{\n{variants}}}\n"),
            Some(_) => String::new(),
        };
        let ty = Type::Enum(id).in_rust();
        format!(
            "{definition}\
             fn same_{name}(first: &{ty}, second: &{ty}) -> bool {{\n    first == second\n}}\n"
        )
    });
    let enums: String = enums.collect();
    let collections = (0..COLLECTIONS.len()).map(|id| {
        let ty = Type::Collection(id).in_rust();
        format!("fn same_c{id}(first: &{ty}, second: &{ty}) -> bool {{\n    first == second\n}}\n")
    });
    let boxes = (0..BOXES.len()).map(|id| {
        let ty = Type::Box(id).in_rust();
        format!("fn same_b{id}(first: &{ty}, second: &{ty}) -> bool {{\n    first == second\n}}\n")
    });
    let tuples = (0..TUPLES.len()).map(|id| {
        let written = Type::Tuple(id).in_rust();
        let names: String = (0..TUPLES[id].len()).map(|part| format!("v{part}, ")).collect();
        let reads = generator.fields(Type::Tuple(id)).into_iter();
        let reads = reads.map(|(name, ty)| {
            let value = generator.copied(ty, &format!("from.{name}"));
            let ty = ty.in_rust();
            format!("fn read_t{id}_{name}(from: &{written}) -> {ty} {{\n    {value}\n}}\n")
        });
        format!(
            "fn same_t{id}(first: &{written}, second: &{written}) -> bool {{\n    first == second\n}}\n\
             fn rebuilt_t{id}(({names}): {written}) -> {written} {{\n    ({names})\n}}\n{}",
            reads.collect::<String>()
        )
    });
    let imports = "use std::collections::{HashMap, HashSet};\n".to_string();
    let shared = imports
        + &tuples.collect::<String>()
        + &known.collect::<String>()
        + &collections.collect::<String>()
        + &boxes.collect::<String>()
        + GENERIC
        + WATCHED
        + KEYS
        + SCOPES
        + &structs
        + &enums
        + &by_hand
        + &methods
        + &reads;
    let names = shared.lines().filter_map(|line| {
        let line = line.strip_prefix("pub ").unwrap_or(line);
        let (kind, rest) = line.split_once(' ')?;
        let is_item = matches!(kind, "fn" | "struct" | "enum" | "trait" | "mod");
        let name = rest.split(['(', '<', ' ', ';']).next()?;
        is_item.then_some(name)
    });
    let names = names.collect::<Vec<_>>().join(", ");
    let names = format!("use std::collections::{{HashMap, HashSet}};\nuse super::{{{names}}};\n");
    let room = BYTES_OF_PROGRAM.saturating_sub(shared.len() + names.len());
    let functions = generator.functions_within(room);
    let modules = functions
        .chunks(functions.len().div_ceil(MODULES).max(1))
        .map(<[String]>::concat);
    let modules: Result<[String; MODULES], _> = modules.collect::<Vec<_>>().try_into();
    let [beside, within, inline, listed] =
        modules.map_err(|_| Error::other("no room for functions in every module"))?;
    let listed = names + &listed;
    let sample = shared
        + "mod beside;\npub mod within;\nmod listed;\n\
           pub use beside::*;\npub use within::*;\npub use inline::inner::*;\npub use listed::*;\n\
           mod inline {\npub mod inner {\nuse super::super::*;\n"
        + &inline
        + "}\n}\n";
    std::fs::write(directory.join("listed.rs"), listed)?;
    std::fs::write(
        directory.join("beside.rs"),
        format!("use super::*;\n{beside}"),
    )?;
    std::fs::create_dir(directory.join("within"))?;
    let within = format!("use super::*;\n{within}");
    std::fs::write(directory.join("within/mod.rs"), within)?;
    std::fs::write(directory.join("sample.rs"), sample)?;

    let of_enums = (0..ENUMS).map(|id| {
        let variants = generator.enums[id].iter().enumerate();
        let arms = variants.map(|(index, variant)| {
            let count = variant.types().len();
            let names: Vec<String> = (0..count).map(|index| format!("v{index}")).collect();
            let values = names.iter().map(|name| format!("{name}.show()"));
            let values = values.collect::<Vec<_>>().join(", ");
            let pattern = variant.with(&names);
            format!(
                "            E{id}::V{index}{pattern} => shown(\"E{id}V{index}\", &[{values}]),\n"
            )
        });
        let arms: String = arms.collect();
        format!(
            "impl Show for E{id} {{\n    fn show(&self) -> String {{\n        \
             match self {{\n{arms}        }}\n    }}\n}}\n"
        )
    });
    let of_enums: String = of_enums.collect();
    let shown = (0..STRUCTS).map(|id| {
        let fields = generator.structs[id].iter();
        let values = fields.map(|(name, _)| format!("self.{name}.show()"));
        let values = values.collect::<Vec<_>>().join(", ");
        format!(
            "impl Show for S{id} {{\n    fn show(&self) -> String {{\n        \
             shown(\"\", &[{values}])\n    }}\n}}\n"
        )
    });
    let imports = "use crate::{Show, shown};\n".to_string();
    let shown = imports + SHOWN_IN_RUST + &shown.collect::<String>() + &of_enums;
    std::fs::write(directory.join("shown.rs"), shown)?;

    let units = [UNITS, NUMBERED].map(|id| {
        let cases = (0..generator.enums[id].len())
            .map(|index| format!("\tcase E{id}V{index}:\n\t\treturn \"E{id}V{index}{{}}\"\n"));
        let cases: String = cases.collect();
        format!(
            "func (shown E{id}) String() string {{\n\tswitch shown {{\n{cases}\t}}\n\t\
             return \"no variant\"\n}}\n"
        )
    });
    let units = units.concat();
    let variants = (DATA..ENUMS).flat_map(|id| {
        let indices = 0..generator.enums[id].len();
        indices.map(move |index| {
            let name = format!("E{id}V{index}");
            format!(
                "\nfunc (shown {name}) String() string {{\n\ttype fields {name}\n\t\
                 return \"{name}\" + Shown(fields(shown))\n}}\n"
            )
        })
    });
    let in_go = format!(
        "package sample\n\n{units}{}{SHOWN_IN_GO}",
        variants.collect::<String>()
    );
    std::fs::write(directory.join("shown.go"), in_go)?;

    let numbers = |index| (index..functions.len()).step_by(types.len());
    let in_rust = (0..types.len()).map(|index| {
        let functions =
            numbers(index).map(|number| format!("        ({number}, sample::f{number}),\n"));
        format!("    show(&[\n{}    ]);\n", functions.collect::<String>())
    });
    let in_rust: String = in_rust.collect();
    let in_rust = format!("use crate::{{sample, show}};\n\npub fn run() {{\n{in_rust}}}\n");
    std::fs::write(directory.join("calls.rs"), in_rust)?;

    let in_go = types.iter().enumerate().map(|(index, ty)| {
        let functions =
            numbers(index).map(|number| format!("\t\t{{{number}, sample.F{number}}},\n"));
        let functions: String = functions.collect();
        format!("\tshow([]function[{}]{{\n{functions}\t}})\n", ty.in_go())
    });
    let in_go: String = in_go.collect();
    let in_go = format!("package main\n\nimport \"fixture/sample\"\n\nfunc run() {{\n{in_go}}}\n");
    std::fs::write(directory.join("calls.go"), in_go)
}
