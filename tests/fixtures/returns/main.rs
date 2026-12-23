mod sample;

use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::Pair;

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(_) => println!("{what} stops"),
    }
}

fn main() {
    set_hook(Box::new(|_| {}));
    for a in [0, 1, 2, 3, 4, 5, 9, 10, 127, 128, 255] {
        attempt("early", || sample::early(a));
        attempt("of_branches", || sample::of_branches(a));
        attempt("of_a_call", || sample::of_a_call(a));
        attempt("on_every_way", || sample::on_every_way(Ok(a)));
        attempt("first_of", || sample::first_of(None, Some(a)));
        attempt("first_of", || sample::first_of(Some(a), None));
        attempt("in_a_field", || {
            let Pair { first, second } = sample::in_a_field(a, None);
            (first, second)
        });
        for b in [0, 1, 2, 5, 128] {
            attempt("at_least", || sample::at_least(a, b));
            attempt("first_of", || sample::first_of(Some(a), Some(b)));
            attempt("in_an_operand", || sample::in_an_operand(a, b));
            attempt("before_other_code", || sample::before_other_code(a, b));
            attempt("in_a_field", || {
                let Pair { first, second } = sample::in_a_field(a, Some(b));
                (first, second)
            });
        }
    }
    attempt("first_of", || sample::first_of(None, None));
    for a in [false, true] {
        attempt("on_every_way", || sample::on_every_way(Err(a)));
    }
}
