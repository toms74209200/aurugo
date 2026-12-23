mod calls;
#[path = "sample.rs"]
mod sample;

use std::collections::HashMap;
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

show_as_displayed!(bool u8 i8 i32 i64 usize str String);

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

impl<T: Show> Show for Vec<T> {
    fn show(&self) -> String {
        let elements: Vec<String> = self.iter().map(Show::show).collect();
        format!("[{}]", elements.join(" "))
    }
}

impl<K: Show + Ord, V: Show> Show for HashMap<K, V> {
    fn show(&self) -> String {
        let mut entries: Vec<(&K, &V)> = self.iter().collect();
        entries.sort_by_key(|(key, _)| *key);
        let entries = entries.into_iter();
        let entries = entries.map(|(key, value)| format!("{}:{}", key.show(), value.show()));
        format!("map[{}]", entries.collect::<Vec<_>>().join(" "))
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
                Err(payload) => {
                    let text = payload.downcast_ref::<&str>().map(|text| text.to_string());
                    let text = text.or(payload.downcast_ref::<String>().cloned());
                    println!("stops: {}", go_message(text.as_deref()));
                }
            }
        }
    }
}

fn go_message(message: Option<&str>) -> String {
    let message = message.unwrap_or("another panic");
    let index = message.strip_prefix("index out of bounds: the len is ");
    match (
        message,
        index.and_then(|index| index.split_once(" but the index is ")),
    ) {
        (
            "attempt to divide by zero"
            | "attempt to calculate the remainder with a divisor of zero",
            _,
        ) => "runtime error: integer divide by zero".to_string(),
        (_, Some((length, index))) => {
            format!("runtime error: index out of range [{index}] with length {length}")
        }
        _ => message.to_string(),
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    calls::run();
}
