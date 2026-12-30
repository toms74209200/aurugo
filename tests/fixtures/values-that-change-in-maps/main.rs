mod sample;

use std::panic::{catch_unwind, set_hook};

fn attempt(what: &str, run: fn()) {
    let outcome = match catch_unwind(run) {
        Ok(()) => "returned",
        Err(_) => "panicked",
    };
    println!("{what} {outcome}");
}

fn main() {
    set_hook(Box::new(|_| ()));
    sample::one_order();
    sample::sources();
    sample::places();
    sample::kinds();
    sample::parts_of_values();
    sample::left_early();
    sample::key_that_is_replaced();
    sample::new_target();
    sample::for_each();
    sample::found_first(1);
    sample::found_first(3);
    attempt("overflow", || sample::overflow(2));
    attempt("overflow", || sample::overflow(i32::MAX));
}
