#[expect(
    arithmetic_overflow,
    unconditional_panic,
    reason = "rustc refuses the overflows it can see, and the fixture shows that Go stops at them"
)]
mod sample;

use std::fmt::Display;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::Meter;

fn attempt<T: Display>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(payload) => match payload.downcast_ref::<&str>() {
            Some(message) if message.contains("zero") => println!("{what} divides by zero"),
            Some(message) => println!("{what} panics: {message}"),
            None => println!("{what} panics: {}", payload.downcast_ref::<String>().unwrap()),
        },
    }
}

fn main() {
    set_hook(Box::new(|_| {}));
    let methods = ["pow", "div_euclid", "rem_euclid", "min", "max", "clamp"];
    let of_one = ["abs", "signum"];
    for a in [i8::MIN, i8::MIN + 1, -3, -2, -1, 0, 1, 2, 3, 7, i8::MAX - 1, i8::MAX] {
        for b in [i8::MIN, i8::MIN + 1, -3, -2, -1, 0, 1, 2, 3, 7, i8::MAX - 1, i8::MAX] {
            for method in methods {
                attempt(method, || sample::calculated_i8(method, a, b));
                attempt(method, || sample::called_i8(method, a, b));
            }
            println!("{a} {b} {}", sample::distance_i8(a, b));
        }
        for method in of_one {
            attempt(method, || sample::calculated_i8(method, a, 0));
            attempt(method, || sample::called_i8(method, a, 0));
        }
        println!("{:?}", sample::signs_i8(a));
        println!("{:?}", sample::bits_i8(a));
    }
    println!("{:?}", sample::limits_i8());
    for a in [0, 1, 2, 3, 7, 8, 16, 200, u8::MAX - 1, u8::MAX] {
        for b in [0, 1, 2, 3, 7, 8, 16, 200, u8::MAX - 1, u8::MAX] {
            for method in methods {
                attempt(method, || sample::calculated_u8(method, a, b));
                attempt(method, || sample::called_u8(method, a, b));
            }
            println!("{a} {b} {}", sample::distance_u8(a, b));
        }
        println!("{:?}", sample::bits_u8(a));
    }
    println!("{:?}", sample::limits_u8());
    for a in [i16::MIN, i16::MIN + 1, -3, -2, -1, 0, 1, 2, 3, 7, i16::MAX - 1, i16::MAX] {
        for b in [i16::MIN, i16::MIN + 1, -3, -2, -1, 0, 1, 2, 3, 7, i16::MAX - 1, i16::MAX] {
            for method in methods {
                attempt(method, || sample::calculated_i16(method, a, b));
                attempt(method, || sample::called_i16(method, a, b));
            }
            println!("{a} {b} {}", sample::distance_i16(a, b));
        }
        for method in of_one {
            attempt(method, || sample::calculated_i16(method, a, 0));
            attempt(method, || sample::called_i16(method, a, 0));
        }
        println!("{:?}", sample::signs_i16(a));
        println!("{:?}", sample::bits_i16(a));
    }
    println!("{:?}", sample::limits_i16());
    for a in [0, 1, 2, 3, 7, 8, 16, 200, u16::MAX - 1, u16::MAX] {
        for b in [0, 1, 2, 3, 7, 8, 16, 200, u16::MAX - 1, u16::MAX] {
            for method in methods {
                attempt(method, || sample::calculated_u16(method, a, b));
                attempt(method, || sample::called_u16(method, a, b));
            }
            println!("{a} {b} {}", sample::distance_u16(a, b));
        }
        println!("{:?}", sample::bits_u16(a));
    }
    println!("{:?}", sample::limits_u16());
    for a in [i32::MIN, i32::MIN + 1, -3, -2, -1, 0, 1, 2, 3, 7, i32::MAX - 1, i32::MAX] {
        for b in [i32::MIN, i32::MIN + 1, -3, -2, -1, 0, 1, 2, 3, 7, i32::MAX - 1, i32::MAX] {
            for method in methods {
                attempt(method, || sample::calculated_i32(method, a, b));
                attempt(method, || sample::called_i32(method, a, b));
            }
            println!("{a} {b} {}", sample::distance_i32(a, b));
        }
        for method in of_one {
            attempt(method, || sample::calculated_i32(method, a, 0));
            attempt(method, || sample::called_i32(method, a, 0));
        }
        println!("{:?}", sample::signs_i32(a));
        println!("{:?}", sample::bits_i32(a));
    }
    println!("{:?}", sample::limits_i32());
    for a in [0, 1, 2, 3, 7, 8, 16, 200, u32::MAX - 1, u32::MAX] {
        for b in [0, 1, 2, 3, 7, 8, 16, 200, u32::MAX - 1, u32::MAX] {
            for method in methods {
                attempt(method, || sample::calculated_u32(method, a, b));
                attempt(method, || sample::called_u32(method, a, b));
            }
            println!("{a} {b} {}", sample::distance_u32(a, b));
        }
        println!("{:?}", sample::bits_u32(a));
    }
    println!("{:?}", sample::limits_u32());
    for a in [i64::MIN, i64::MIN + 1, -3, -2, -1, 0, 1, 2, 3, 7, i64::MAX - 1, i64::MAX] {
        for b in [i64::MIN, i64::MIN + 1, -3, -2, -1, 0, 1, 2, 3, 7, i64::MAX - 1, i64::MAX] {
            for method in methods {
                attempt(method, || sample::calculated_i64(method, a, b));
                attempt(method, || sample::called_i64(method, a, b));
            }
            println!("{a} {b} {}", sample::distance_i64(a, b));
        }
        for method in of_one {
            attempt(method, || sample::calculated_i64(method, a, 0));
            attempt(method, || sample::called_i64(method, a, 0));
        }
        println!("{:?}", sample::signs_i64(a));
        println!("{:?}", sample::bits_i64(a));
    }
    println!("{:?}", sample::limits_i64());
    for a in [0, 1, 2, 3, 7, 8, 16, 200, u64::MAX - 1, u64::MAX] {
        for b in [0, 1, 2, 3, 7, 8, 16, 200, u64::MAX - 1, u64::MAX] {
            for method in methods {
                attempt(method, || sample::calculated_u64(method, a, b));
                attempt(method, || sample::called_u64(method, a, b));
            }
            println!("{a} {b} {}", sample::distance_u64(a, b));
        }
        println!("{:?}", sample::bits_u64(a));
    }
    println!("{:?}", sample::limits_u64());
    for a in [isize::MIN, isize::MIN + 1, -3, -2, -1, 0, 1, 2, 3, 7, isize::MAX - 1, isize::MAX] {
        for b in [isize::MIN, isize::MIN + 1, -3, -2, -1, 0, 1, 2, 3, 7, isize::MAX - 1, isize::MAX] {
            for method in methods {
                attempt(method, || sample::calculated_isize(method, a, b));
                attempt(method, || sample::called_isize(method, a, b));
            }
            println!("{a} {b} {}", sample::distance_isize(a, b));
        }
        for method in of_one {
            attempt(method, || sample::calculated_isize(method, a, 0));
            attempt(method, || sample::called_isize(method, a, 0));
        }
        println!("{:?}", sample::signs_isize(a));
        println!("{:?}", sample::bits_isize(a));
    }
    println!("{:?}", sample::limits_isize());
    for a in [0, 1, 2, 3, 7, 8, 16, 200, usize::MAX - 1, usize::MAX] {
        for b in [0, 1, 2, 3, 7, 8, 16, 200, usize::MAX - 1, usize::MAX] {
            for method in methods {
                attempt(method, || sample::calculated_usize(method, a, b));
                attempt(method, || sample::called_usize(method, a, b));
            }
            println!("{a} {b} {}", sample::distance_usize(a, b));
        }
        println!("{:?}", sample::bits_usize(a));
    }
    println!("{:?}", sample::limits_usize());
    for a in [-7, 0, 1, 5] {
        let meter = || Meter { level: a, scale: Box::new(77) };
        attempt("receivers", || sample::receivers(&-a, &meter()));
        attempt("in_order", || sample::in_order(a));
        attempt("skipped", || sample::skipped(a));
        attempt("passed", || sample::passed(a));
    }
    attempt("typed_later", || sample::typed_later(40));
    attempt("never_typed", sample::never_typed);
    attempt("literals", sample::literals);
    attempt("constants", || sample::constants(&[9, 4, 6], 3));
    attempt("next_of_largest", sample::next_of_largest);
    attempt("overflowing_constant", sample::overflowing_constant);
    attempt("oversized_shift", || sample::oversized_shift(1));
    attempt("divided_by_constant", || sample::divided_by_constant(1));
    attempt("names", || sample::names(200));
    println!("{}", catch_unwind(|| sample::index_of_largest(&[1])).is_err());
}
