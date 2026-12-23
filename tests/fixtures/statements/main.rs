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
    attempt("nothing", sample::nothing);
    for a in 0..=20 {
        attempt("with_end", || sample::with_end(a));
        attempt("without_else", || sample::without_else(a));
        attempt("chosen", || sample::chosen(a));
        attempt("scopes", || sample::scopes(a));
        attempt("unused", || sample::unused(a, "b".to_string()));
        attempt("options", || sample::options(Some(Some(a))));
        for b in 0..=8 {
            attempt("at_least", || sample::at_least(a, b));
            attempt("both", || sample::both(a, b));
        }
    }
    attempt("unused", || sample::unused(100, "b".to_string()));
    attempt("options", || sample::options(Some(None)));
    attempt("options", || sample::options(None));
    for a in [Ok(0), Ok(101), Err("a".to_string())] {
        for b in [Ok(true), Err("b".to_string())] {
            attempt("first_error", || sample::first_error(a.clone(), b));
        }
    }
}
