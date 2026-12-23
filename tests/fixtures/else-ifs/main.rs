mod sample;

use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(_) => println!("{what} stops"),
    }
}

fn main() {
    set_hook(Box::new(|_| {}));
    let bytes = [0, 1, 2, 3, 4, 5, 8, 9, 10, 40, 100, 254, 255];
    for a in bytes {
        for b in bytes {
            attempt("without_value", || sample::without_value(a, b));
            attempt("result", || sample::result(a, b));
            attempt("values", || sample::values(a, b));
            attempt("in_braces", || sample::in_braces(a, b));
            attempt("more_than_an_if", || sample::more_than_an_if(a, b));
            attempt("conditions_with_blocks", || sample::conditions_with_blocks(a, b));
            attempt("conditions_with_values", || sample::conditions_with_values(a, b));
            attempt("conditions_in_order", || sample::conditions_in_order(a, b));
            attempt("conditions_that_return", || sample::conditions_that_return(a, b));
            attempt("names", || sample::names(a, b));
            attempt("after_match", || sample::after_match(Some(a), b));
            attempt("jumps", || sample::jumps(a, b));
        }
        attempt("after_match", || sample::after_match(None, a));
    }
}
