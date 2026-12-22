#[expect(
    arithmetic_overflow,
    unconditional_panic,
    reason = "rustc refuses the overflows it can see, and the fixture shows that Go stops at them"
)]
mod sample;

use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn show<T: std::fmt::Display>(what: String, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(_) => println!("{what} stops"),
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    for a in [i32::MIN, -17, -1, 0, 1, 5, i32::MAX] {
        for b in [i32::MIN, -4, -1, 0, 3, i32::MAX] {
            for c in [-7, 0, 2, 9] {
                show(format!("grouped_as_written {a} {b} {c}"), || {
                    sample::grouped_as_written(a, b, c)
                });
                show(format!("grouped_by_precedence {a} {b} {c}"), || {
                    sample::grouped_by_precedence(a, b, c)
                });
            }
            show(format!("guarded {a} {b}"), || sample::guarded(a, b));
        }
    }
    for a in [i16::MIN, -300, -7, -1, 0, 1, 5, i16::MAX] {
        for b in [i16::MIN, -110, -3, 0, 3, 110, i16::MAX] {
            show(format!("minus_before_product {a} {b}"), || {
                sample::minus_before_product(a, b)
            });
        }
    }
    for a in i8::MIN..=i8::MAX {
        show(format!("minus_of_minus {a}"), || sample::minus_of_minus(a));
        show(format!("divided_by_literals {a}"), || {
            sample::divided_by_literals(a)
        });
        show(format!("half_of_half {a}"), || sample::half_of_half(a));
        show(format!("quotient_of_minus_one {a}"), || {
            sample::quotient_of_minus_one(a)
        });
        show(format!("remainder_of_minus_one {a}"), || {
            sample::remainder_of_minus_one(a)
        });
    }
    for a in [0, 1, 7, 100, 127, 128, 200, 254, 255] {
        for b in [0, 1, 5, 66, 67, 127, 128, 255] {
            show(format!("compared {a} {b}"), || sample::compared(a, b));
            show(format!("overflow_before_division {a} {b}"), || {
                sample::overflow_before_division(a, b)
            });
        }
        show(format!("unused_overflow {a}"), || {
            sample::unused_overflow(a)
        });
        show(format!("overflow_in_an_argument {a}"), || {
            sample::overflow_in_an_argument(a)
        });
    }
    for a in [
        0,
        1,
        72_057_594_037_927_935,
        72_057_594_037_927_936,
        u64::MAX,
    ] {
        show(format!("literals_of_the_other_type {a}"), || {
            sample::literals_of_the_other_type(a)
        });
    }
    for a in [
        i64::MIN,
        -3,
        0,
        658_812_288_346_769_700,
        658_812_288_346_769_701,
    ] {
        show(format!("literal_typed_later {a}"), || {
            sample::literal_typed_later(a)
        });
    }
    for which in 0..8 {
        show(format!("literals_only {which}"), || {
            sample::literals_only(which)
        });
        show(format!("overflow_of_literals {which}"), || {
            sample::overflow_of_literals(which)
        });
        show(format!("overflow_of_signed_literals {which}"), || {
            sample::overflow_of_signed_literals(which)
        });
    }
    for n in 0..15 {
        show(format!("factorial {n}"), || sample::factorial(n));
    }
    for (a, b) in [(0, 0), (12, 18), (usize::MAX, 15), (17, usize::MAX)] {
        show(format!("greatest_common_divisor {a} {b}"), || {
            sample::greatest_common_divisor(a, b)
        });
    }
    for neg in [i8::MIN, 0, 9] {
        show(format!("named_as_helpers {neg}"), || {
            sample::named_as_helpers(20, 6, 9, 4, 11, neg, 1)
        });
    }
}
