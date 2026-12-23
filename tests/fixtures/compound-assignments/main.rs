mod sample;

use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Entry, Limit, Total};

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(_) => println!("{what} stops"),
    }
}

fn main() {
    set_hook(Box::new(|_| {}));
    let bytes = [-128, -127, -100, -64, -7, -3, -2, -1, 0, 1, 2, 3, 5, 8, 11, 63, 64, 100, 126, 127];
    for a in bytes {
        attempt("by_literals", || sample::by_literals(a));
        attempt("never_read", || sample::never_read(a));
        attempt("option_first", || sample::option_first(a, None));
        for b in bytes {
            attempt("added", || sample::added(a, b));
            attempt("subtracted", || sample::subtracted(a, b));
            attempt("multiplied", || sample::multiplied(a, b));
            attempt("divided", || sample::divided(a, b));
            attempt("remainder", || sample::remainder(a, b));
            attempt("value_first", || sample::value_first(a, b));
            attempt("option_first", || sample::option_first(a, Some(b)));
            for c in [-5, 0, 1, 2, 60] {
                let total = Total { last: None, sum: c, limit: Limit { most: b } };
                let entry = Entry { total, number: a };
                attempt("in_fields", || {
                    let Entry { total, number } = sample::in_fields(entry, &Some(c));
                    (number, total.sum, total.limit.most, total.last.is_some())
                });
                attempt("of_a_reference", || sample::of_a_reference(b, &entry));
            }
        }
    }
    for a in [0, 35, 36, 65_000] {
        attempt("typed_later", || sample::typed_later(a));
    }
}
