mod sample;

use std::panic::{AssertUnwindSafe, catch_unwind, set_hook};

fn main() {
    set_hook(Box::new(|_| ()));
    for kind in 0..4 {
        attempt("size", || sample::size(&sample::made(kind)).to_string());
    }
    for form in 0..7 {
        attempt("alone", || sample::alone("é%d", form));
    }
    for number in [0, 1, 200, 201] {
        attempt("values", || sample::values(number).to_string());
    }
    attempt("in_loop", || sample::in_loop(&[1, 2, 0]).to_string());
    attempt("in_loop", || sample::in_loop(&[1, 10, 0]).to_string());
    for form in 0..10 {
        attempt("consumed", || {
            sample::consumed(form, &[9, 4, 0, 30]).to_string()
        });
    }
    for (a, b, width) in [(1, 1, 3), (1, 2, 0), (1, 3, 0), (3, 1, 0), (1, 1, 65535), (1, 1, 65536)] {
        attempt("before_print", || {
            sample::before_print(a, b, width);
            "returned".to_string()
        });
    }
    for a in [2, 3] {
        attempt("before_panic", || {
            sample::before_panic(a);
            "returned".to_string()
        });
    }
}

fn attempt(what: &str, calculate: impl Fn() -> String) {
    match catch_unwind(AssertUnwindSafe(calculate)) {
        Ok(text) => println!("{what} {text}"),
        Err(payload) => {
            let message = payload.downcast_ref::<&str>().map(|message| message.to_string());
            let message = message.or(payload.downcast_ref::<String>().cloned());
            println!("{what} panics: {}", message.unwrap());
        }
    }
}
