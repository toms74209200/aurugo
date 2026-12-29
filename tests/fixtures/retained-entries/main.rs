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
    sample::order_of_calls();
    sample::texts();
    sample::vectors();
    sample::structs();
    sample::enums();
    sample::options();
    sample::boxes();
    sample::tuples();
    sample::nested();
    sample::keys();
    sample::fields();
    sample::given_closures();
    sample::operands();
    attempt("division", || sample::division_by_zero(0));
    attempt("division", || sample::division_by_zero(1));
    attempt("overflow", || sample::overflow(255));
    attempt("overflow", || sample::overflow(254));
}
