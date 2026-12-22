mod calls;
mod sample;

use std::fmt::Display;
use std::panic::{catch_unwind, set_hook};

fn traced<T: Display>(call: u16, value: T) -> T {
    println!("  call {call} {value}");
    value
}

fn show<T: Display>(functions: &[(u32, fn(u8, i8, bool) -> T)]) {
    for (number, function) in functions {
        for (a, b, c) in [(0, 1, false), (7, -2, true), (2, 0, true), (200, 100, false)] {
            println!("f{number} {a} {b} {c}");
            match catch_unwind(|| function(a, b, c)) {
                Ok(value) => println!("= {value}"),
                Err(payload) => println!("stops: {}", go_message(payload.downcast_ref::<&str>())),
            }
        }
    }
}

fn go_message(message: Option<&&'static str>) -> &'static str {
    match message {
        Some(
            &"attempt to divide by zero"
            | &"attempt to calculate the remainder with a divisor of zero",
        ) => "runtime error: integer divide by zero",
        Some(message) => message,
        None => "another panic",
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    calls::run();
}
