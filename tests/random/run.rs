mod calls;
#[path = "sample.rs"]
mod sample;

use std::collections::{HashMap, HashSet};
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

impl Show for char {
    fn show(&self) -> String {
        u32::from(*self).to_string()
    }
}

macro_rules! show_floats_as_go {
    ($($ty:ty)*) => {
        $(impl Show for $ty {
            fn show(&self) -> String {
                if self.is_infinite() {
                    return format!("{self:+}").replace("inf", "Inf");
                }
                let shortest = format!("{self:e}");
                let (digits, _) = shortest.split_once('e').unwrap_or_default();
                let digits = digits.trim_start_matches('-').replace('.', "");
                let even = format!("{self:.*e}", digits.len().saturating_sub(1));
                let is_same = even.parse() == Ok(*self);
                as_go(if is_same { &even } else { &shortest })
            }
        })*
    };
}

show_floats_as_go!(f32 f64);

fn as_go(scientific: &str) -> String {
    let Some((mantissa, exponent)) = scientific.split_once('e') else {
        return scientific.to_string();
    };
    let exponent: i32 = exponent.parse().unwrap();
    let (sign, digits) = match mantissa.strip_prefix('-') {
        Some(digits) => ("-", digits.replace('.', "")),
        None => ("", mantissa.replace('.', "")),
    };
    match exponent {
        -4..0 => {
            let zeros = "0".repeat(exponent.unsigned_abs() as usize - 1);
            format!("{sign}0.{zeros}{digits}")
        }
        0..6 => {
            let whole = exponent as usize + 1;
            let padded = format!("{digits:0<whole$}");
            let (whole, decimals) = padded.split_at(whole);
            let point = if decimals.is_empty() { "" } else { "." };
            format!("{sign}{whole}{point}{decimals}")
        }
        _ => format!("{mantissa}e{exponent:+03}"),
    }
}

impl<T: Show + ?Sized> Show for &T {
    fn show(&self) -> String {
        (**self).show()
    }
}

impl<T: Show> Show for Box<T> {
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

impl Show for () {
    fn show(&self) -> String {
        shown("", &[])
    }
}

macro_rules! show_tuples {
    ($(($($ty:ident $position:tt)*))*) => {
        $(impl<$($ty: Show),*> Show for ($($ty,)*) {
            fn show(&self) -> String {
                shown("", &[$(self.$position.show()),*])
            }
        })*
    };
}

show_tuples!((A 0) (A 0 B 1) (A 0 B 1 C 2) (A 0 B 1 C 2 D 3));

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

impl<T: Show + Ord> Show for HashSet<T> {
    fn show(&self) -> String {
        let mut members: Vec<&T> = self.iter().collect();
        members.sort();
        let members = members.into_iter();
        let members = members.map(|member| format!("{}:{}", member.show(), ().show()));
        format!("map[{}]", members.collect::<Vec<_>>().join(" "))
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
            (1, -1, true, ""),
            (3, 2, false, "B"),
            (100, -128, true, "a"),
            (255, 127, false, "é"),
            (1, 3, false, "ab"),
            (50, -7, true, "値"),
            (0, 0, true, "a"),
            (129, 5, true, ""),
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
