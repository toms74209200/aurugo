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
    sample::numbers();
    sample::results();
    sample::values_of_every_kind();
    sample::order_of_calls();
    sample::changed_operands();
    sample::early_ends();
    sample::places();
    sample::boxes_beside_changes();
    sample::own_methods();
    attempt("division", || sample::division_by_zero(0, true));
    attempt("division", || sample::division_by_zero(1, true));
    attempt("division", || sample::division_by_zero(0, false));
    attempt("overflow", || sample::overflow(255));
    attempt("overflow", || sample::overflow(254));
}
