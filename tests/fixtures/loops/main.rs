mod sample;

use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Counter, Step};

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(_) => println!("{what} stops"),
    }
}

fn main() {
    set_hook(Box::new(|_| {}));
    for a in 0..=255 {
        attempt("sum", || sample::sum(a));
        attempt("value_of_break", || sample::value_of_break(a));
        attempt("returned_from_loops", || sample::returned_from_loops(a));
        attempt("value_at_the_end", || sample::value_at_the_end(a));
        attempt("value_with_a_label", || sample::value_with_a_label(a));
        attempt("condition_with_statements", || sample::condition_with_statements(a));
        attempt("condition_with_a_label", || sample::condition_with_a_label(a));
        attempt("assigned_in_a_loop", || sample::assigned_in_a_loop(a));
        attempt("unused_value", || sample::unused_value(a));
        for step in [Step::Stop, Step::Skip, Step::Back(0), Step::Back(7), Step::Back(60)] {
            attempt("left_from_a_match", || sample::left_from_a_match(a, step));
        }
        for limit in [None, Some(0), Some(90), Some(130), Some(255)] {
            attempt("fields", || {
                let Counter { number, limit } = sample::fields(Counter { number: a, limit });
                (number, limit)
            });
        }
        for b in [0, 1, 2, 3, 4, 5, 8, 100] {
            attempt("labels", || sample::labels(a, b));
            attempt("condition_with_a_question", || sample::condition_with_a_question(a, b));
        }
    }
    for (a, b) in [(0, 0), (12, 18), (4_000_000_000, 3_000_000_000), (17, 5)] {
        attempt("largest_divisor", || sample::largest_divisor(a, b));
    }
    for a in [false, true] {
        attempt("without_end", || sample::without_end(a));
    }
}
