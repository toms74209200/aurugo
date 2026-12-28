use std::num::IntErrorKind::{self, Empty, NegOverflow, PosOverflow};
use std::num::{ParseFloatError, ParseIntError};
use std::str::ParseBoolError;

pub fn texts() -> Vec<&'static str> {
    vec![
        "", "+", "-", "+-1", "--1", "0", "-0", "+0", "+5", "-5", "007", "-007", "+007", " 5", "5 ",
        "5\n", "1_000", "0x10", "0b1", "1e2", "2.0", "٣", "é", "a", "99x", "999999x", "-99x",
        "-999999x", "5-", "5+",
    ]
}

pub fn limits() -> Vec<String> {
    let limits = vec![
        "127",
        "128",
        "-128",
        "-129",
        "255",
        "256",
        "32767",
        "32768",
        "-32768",
        "-32769",
        "65535",
        "65536",
        "2147483647",
        "2147483648",
        "-2147483648",
        "-2147483649",
        "4294967295",
        "4294967296",
        "9223372036854775807",
        "9223372036854775808",
        "-9223372036854775808",
        "-9223372036854775809",
        "18446744073709551615",
        "18446744073709551616",
        "340282366920938463463374607431768211456",
    ];
    let around = |limit| {
        vec![
            format!("{limit}"),
            format!("{limit}x"),
            format!("{limit}0x"),
            format!("+000{limit}"),
        ]
    };
    limits.iter().flat_map(around).collect()
}

pub fn texts_of_floats() -> Vec<&'static str> {
    vec![
        "",
        "+",
        "-",
        ".",
        "-.",
        "e",
        "e5",
        ".e5",
        "1e",
        "1e+",
        "1e-",
        "1",
        "+1.5",
        "-0",
        "-0.0",
        "5.",
        ".5",
        "-.5e1",
        "5.e-1",
        "1E5",
        "1e+05",
        "1e5.0",
        "1.2.3",
        " 1",
        "1 ",
        "1f",
        "1,5",
        "nan",
        "NaN",
        "+NAN",
        "-nan",
        "--nan",
        "nana",
        "inf",
        "+Inf",
        "-INF",
        "infinity",
        "-Infinity",
        "infinit",
        "1_0",
        "1__0",
        "_1",
        "1e1_0",
        "0x10",
        "0x1p4",
        "0X1P-2",
        "0b1",
        "1p4",
        "٣",
        "0.1",
        "16777217",
        "16777217.0000000001",
        "9007199254740993",
        "1.00000017881393432617187499",
        "1.00000017881393432617187500",
        "1.00000017881393432617187501",
        "7.0064923216240853e-46",
        "7.0064923216240854e-46",
        "1.1754942e-38",
        "1.1754943e-38",
        "3.4028234e38",
        "3.4028235677973366e38",
        "3.4028235677973365e38",
        "-3.5e38",
        "2.4703282292062327e-324",
        "2.4703282292062328e-324",
        "2.2250738585072011e-308",
        "2.2250738585072014e-308",
        "1.7976931348623157e308",
        "1.7976931348623158e308",
        "1.7976931348623159e308",
        "1e400",
        "-1e400",
        "1e-400",
        "-1e-400",
        "0e99999999999999999999",
        "1e99999999999999999999",
        "-1e-99999999999999999999",
        "1e00000000000000000000002",
        "3.141592653589793238462643383279502884197169399375105820",
    ]
}

pub fn integers(text: &str) {
    println!(
        "{text:?}: {:?}, {:?}",
        text.parse::<u8>(),
        text.parse::<i8>()
    );
    println!("{:?}, {:?}", text.parse::<u16>(), text.parse::<i16>());
    println!("{:?}, {:?}", text.parse::<u32>(), text.parse::<i32>());
    println!("{:?}, {:?}", text.parse::<u64>(), text.parse::<i64>());
    println!("{:?}, {:?}", text.parse::<usize>(), text.parse::<isize>());
}

pub fn floats(text: &str) {
    let single = text.parse::<f32>().map(|float| float.to_bits());
    let double = text.parse::<f64>().map(|float| float.to_bits());
    println!("{text:?}: {single:?}, {double:?}");
}

pub fn long_floats(zeros: usize, exponent: &str) {
    let zeros = "0".repeat(zeros);
    let texts = vec![
        format!("1{zeros}{exponent}"),
        format!("-0.{zeros}25{exponent}"),
        format!("+{zeros}7.5{exponent}"),
        format!("{zeros}.{zeros}{exponent}"),
        format!("1{zeros}{exponent}_0"),
    ];
    for text in texts {
        println!("{} {exponent}", text.len());
        println!("{:?} {:?}", text.parse::<f32>(), text.parse::<f64>());
    }
}

pub fn bools(text: &str) {
    match text.parse::<bool>() {
        Ok(value) => println!("{text:?}: {value}"),
        Err(e) => println!("{text:?}: {e:>50}, {e:?}, {e:#?}, {e:.8}"),
    }
}

fn reason(text: &str) -> &'static str {
    match text.parse::<i16>() {
        Ok(0..=9) => "a digit",
        Ok(_) => "a number",
        Err(e) => match e.kind() {
            Empty => "nothing",
            IntErrorKind::InvalidDigit => "no digit",
            PosOverflow | NegOverflow => "too far from 0",
            _ => "another reason",
        },
    }
}

fn is_too_large(text: &str) -> bool {
    let Err(e) = text.parse::<u8>() else {
        return false;
    };
    let kind = e.kind().clone();
    kind == PosOverflow && *e.kind() != IntErrorKind::Zero && e.kind() == &PosOverflow
}

fn half(number: i16) -> i16 {
    number / 2
}

pub fn types_from_elsewhere(text: &str) {
    let declared: Result<u8, ParseIntError> = text.parse();
    let given = half(text.trim().parse().unwrap_or(-2));
    let or_one = text.parse().unwrap_or(1);
    let later = text.parse();
    if let Ok(number) = &later {
        println!("{}", half(*number));
    }
    let open = text.parse().unwrap_or(3000000000);
    println!("{declared:?} {given} {} {later:?}", half(or_one));
    println!("{}", open == 4000000000u32);
    let compared = text.parse() == Ok(-1.5f32);
    let same = text.parse::<i64>() == text.trim().parse::<i64>();
    println!("{compared} {same}");
}

fn sum(text: &str) -> i32 {
    let numbers = text.split(',').filter_map(|part| part.parse::<i32>().ok());
    numbers.sum()
}

fn every(text: &String) -> Vec<Result<i8, ParseIntError>> {
    text.split(',').map(|part| part.trim().parse()).collect()
}

fn mean(first: &str, second: &str) -> Result<i64, ParseIntError> {
    let first: i64 = first.parse()?;
    let second = second.parse::<i64>()?;
    Ok(first / 2 + second / 2)
}

fn in_words(text: &str) -> Result<u32, String> {
    let number: u32 = text.parse::<u32>().map_err(|e| e.to_string())?;
    let half: f32 = "0.5".parse().map_err(|e| format!("{e}"))?;
    Ok((number as f32 * half) as u32)
}

pub fn uses(text: &str) {
    println!("{} {}", reason(text), is_too_large(text));
    println!("{:?} {:?}", mean(text, "1"), mean("-1", text));
    println!("{:?}", in_words(text));
}

pub fn parts(text: &str) {
    println!("{} {:?}", sum(text), every(&text.to_string()));
}

#[derive(Debug, Clone, PartialEq)]
enum Failure {
    NoNumber(ParseIntError),
    NoFloat { reason: ParseFloatError },
    NoBool(ParseBoolError),
    Missing,
}

impl From<ParseIntError> for Failure {
    fn from(e: ParseIntError) -> Self {
        Failure::NoNumber(e)
    }
}

impl From<ParseFloatError> for Failure {
    fn from(reason: ParseFloatError) -> Self {
        Failure::NoFloat { reason }
    }
}

impl From<ParseBoolError> for Failure {
    fn from(e: ParseBoolError) -> Self {
        Failure::NoBool(e)
    }
}

#[derive(Debug, PartialEq)]
struct Setting {
    count: usize,
    share: f64,
    is_set: bool,
}

fn read_setting(text: &str) -> Result<Setting, Failure> {
    let (count, more) = text.split_once(' ').ok_or(Failure::Missing)?;
    let (share, is_set) = more.split_once(' ').ok_or(Failure::Missing)?;
    let share: f64 = share.parse()?;
    Ok(Setting {
        count: count.parse()?,
        share,
        is_set: is_set.parse()?,
    })
}

pub fn settings(text: &str) {
    let found = read_setting(text);
    println!("{found:?} {}", found == read_setting("1 2.5 true"));
    let again = found.as_ref().err().map(|failure| failure.clone());
    println!("{again:#?} {}", again == found.err());
}

pub fn unwrapped(text: &str) {
    println!("{}", text.parse::<u8>().unwrap());
}

pub fn expected(text: &str) {
    let float: f64 = text.parse().expect("a float");
    println!("{float}");
}

pub fn bool_expected(text: &str) {
    println!("{}", text.parse::<bool>().expect("a bool"));
}
