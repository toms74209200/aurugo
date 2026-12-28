mod sample;

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind, set_hook};

fn attempt(what: &str, run: impl FnOnce()) {
    match catch_unwind(AssertUnwindSafe(run)) {
        Ok(()) => println!("{what} returned"),
        Err(payload) => {
            let message = payload.downcast_ref::<&str>().map(|message| message.to_string());
            let message = message.or(payload.downcast_ref::<String>().cloned()).unwrap();
            let kind = match message.starts_with("index out of bounds") {
                true => "index",
                false => &message,
            };
            println!("{what} panics: {kind}");
        }
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    sample::uses();
    sample::keys(3);
    sample::values();
    sample::vectors();
    sample::structs();
    sample::read();
    sample::orders();
    sample::changed_keys(1);
    sample::early_exits();
    attempt("missing", || sample::missing(&mut HashMap::new()));
    attempt("message", || sample::missing_with_a_message(&mut HashMap::new(), "value"));
    attempt("argument", || sample::missing_before_an_argument(&mut HashMap::new()));
    attempt("overflow", || sample::overflow(&mut HashMap::new()));
    attempt("before", || sample::overflow_before_the_entry(&mut HashMap::new(), 0));
    attempt("default", || sample::overflow_in_the_default(&mut HashMap::new(), 0));
    attempt("no map", || sample::no_map(&mut vec![]));
}
