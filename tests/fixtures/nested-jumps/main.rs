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
            attempt("break_before_return", || sample::break_before_return(a, b));
            attempt("break_before_value", || sample::break_before_value(a, b));
            attempt("break_of_the_outer_loop", || sample::break_of_the_outer_loop(a, b));
            attempt("break_in_a_match", || sample::break_in_a_match(a, b));
            attempt("break_without_value", || sample::break_without_value(a, b));
            attempt("return_in_return", || sample::return_in_return(a, b));
            attempt("return_in_break", || sample::return_in_break(a, b));
            attempt("break_in_a_condition", || sample::break_in_a_condition(a, b));
            attempt("break_in_bounds", || sample::break_in_bounds(a, b));
            attempt("assignment_in_assignment", || sample::assignment_in_assignment(a, b));
            attempt("assignment_of_a_loop", || sample::assignment_of_a_loop(a, b));
            attempt("assignment_to_a_field", || sample::assignment_to_a_field(a, b));
            attempt("operands_around_jumps", || sample::operands_around_jumps(a, b));
        }
    }
}
