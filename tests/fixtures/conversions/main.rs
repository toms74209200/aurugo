mod sample;

use sample::{AppError, ParseError, RangeError};

fn shown(error: &AppError) -> String {
    match error {
        AppError::Parse(ParseError::Empty) => "empty".to_string(),
        AppError::Parse(ParseError::Long(length)) => format!("long {length}"),
        AppError::Range(RangeError::Low) => "low".to_string(),
        AppError::Range(RangeError::High) => "high".to_string(),
        AppError::Text(text) => format!("text {text}"),
        AppError::Code(code) => format!("code {code}"),
        AppError::Codes(codes) => format!("codes {}", codes.len()),
    }
}

fn print(result: Result<usize, AppError>) {
    match result {
        Ok(value) => println!("{value}"),
        Err(error) => println!("{}", shown(&error)),
    }
}

fn main() {
    for text in ["", "a", "ab", "abc", "abcd", "abcde", "abcdef"] {
        print(sample::read(text));
        print(sample::refused(text));
    }
    for error in sample::codes(4) {
        println!("{}", shown(&error));
    }
    for value in [-300, 0, 21] {
        println!("{} {}", sample::warmer(value), sample::levels(value));
    }
}
