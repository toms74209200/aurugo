mod sample;

use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Holder, Pair};

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(_) => println!("{what} stops"),
    }
}

fn main() {
    set_hook(Box::new(|_| {}));
    for a in [0, 1, 2, 5, 9, 10, 11, 200] {
        attempt("digit", || sample::digit(a));
        attempt("in_result", || sample::in_result(a));
        attempt("in_subject", || sample::in_subject(a));
        attempt("of_block", || sample::of_block(a));
        for b in [0, 1, 2, 5, 9] {
            attempt("less", || sample::less(a, b));
            attempt("in_let", || sample::in_let(a, b));
            attempt("in_operands", || sample::in_operands(a, b));
            attempt("in_condition", || sample::in_condition(a, b));
            attempt("after_and", || sample::after_and(a, b));
            attempt("after_or", || sample::after_or(a, b));
            attempt("in_fields", || {
                sample::in_fields(a, b).map(|Pair { first, second }| (first, second))
            });
            attempt("of_match", || sample::of_match(a, Some(b)));
            for c in [0, 1, 3] {
                attempt("in_arguments", || sample::in_arguments(a, b, c));
            }
        }
        attempt("of_match", || sample::of_match(a, None));
    }
    attempt("nested", || sample::nested(3));
    attempt("first", || sample::first(None));
    attempt("first", || sample::first(Some(Pair { first: 0, second: 1 })));
    for a in [None, Some(None), Some(Some(0)), Some(Some(7))] {
        attempt("twice", || sample::twice(a));
        attempt("once", || sample::once(a));
        attempt("of_field", || sample::of_field(&Holder { inside: a }));
    }
    for a in [None, Some(0), Some(1)] {
        attempt("behind", || sample::behind(&a));
    }
    for a in [false, true] {
        attempt("of_literals", || sample::of_literals(a));
    }
    for a in [Ok(0), Ok(1), Err(None), Err(Some(true))] {
        attempt("error_of_option", || sample::error_of_option(a));
    }
    for a in [None, Some(""), Some("abc")] {
        attempt("text", || sample::text(a));
    }
}
