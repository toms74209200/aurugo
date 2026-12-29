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
    sample::collected();
    sample::stopped();
    sample::iterated();
    sample::extended();
    sample::places();
    sample::operands();
    sample::closures();
    sample::early_returns();
    sample::copies();
    sample::keys();
    sample::own_methods();
    attempt("place", || sample::without_a_place(0));
    attempt("place", || sample::without_a_place(1));
    attempt("value", || sample::without_a_value(1));
    attempt("value", || sample::without_a_value(2));
    attempt("division", || sample::division(&vec![5, 2]));
    attempt("division", || sample::division(&vec![5, 0, 2]));
    attempt("overflow", || sample::division(&vec![5, 56, 2]));
}
