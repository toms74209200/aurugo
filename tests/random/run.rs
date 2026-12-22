mod calls;
mod sample;

use std::panic::{catch_unwind, set_hook};

trait Show {
    fn show(&self) -> String;
}

macro_rules! show_as_displayed {
    ($($ty:ty)*) => {
        $(impl Show for $ty {
            fn show(&self) -> String {
                self.to_string()
            }
        })*
    };
}

show_as_displayed!(bool u8 i8 i64 usize str String);

impl<T: Show + ?Sized> Show for &T {
    fn show(&self) -> String {
        (**self).show()
    }
}

impl<T: Show> Show for Option<T> {
    fn show(&self) -> String {
        match self {
            Some(value) => shown("Some", &[value.show()]),
            None => shown("None", &[]),
        }
    }
}

impl<T: Show, E: Show> Show for Result<T, E> {
    fn show(&self) -> String {
        match self {
            Ok(value) => shown("Ok", &[value.show()]),
            Err(error) => shown("Err", &[error.show()]),
        }
    }
}

fn shown(name: &str, fields: &[String]) -> String {
    format!("{name}{{{}}}", fields.join(" "))
}

fn traced<T: Show>(call: u16, value: T) -> T {
    println!("  call {call} {}", value.show());
    value
}

fn show<T: Show>(functions: &[(u32, fn(u8, i8, bool, &'static str) -> T)]) {
    for (number, function) in functions {
        for (a, b, c, d) in [
            (0, 1, false, ""),
            (7, -2, true, "ab"),
            (2, 0, true, "é"),
            (200, 100, false, "a"),
        ] {
            println!("f{number} {a} {b} {c} {d}");
            match catch_unwind(|| function(a, b, c, d)) {
                Ok(value) => println!("= {}", value.show()),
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
