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
    sample::orders();
    sample::answers();
    sample::consumed();
    sample::loops();
    sample::operators();
    sample::new_sets();
    sample::operands();
    sample::references();
    sample::sources();
    sample::kinds();
    sample::known_later();
    sample::own_methods();
    sample::places();
    attempt("total", || sample::total(5));
    attempt("total", || sample::total(200));
}
