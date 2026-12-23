mod sample;

use std::fmt::Display;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Counter, Room};

fn attempt<T: Display>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} {value}"),
        Err(_) => println!("{what} stops"),
    }
}

fn shown(counters: &[Counter]) -> String {
    let shown = counters.iter();
    let shown: Vec<String> = shown
        .map(|counter| {
            let seen: Vec<String> = counter.seen.iter().map(u32::to_string).collect();
            format!("{}[{}]", counter.turns, seen.join(" "))
        })
        .collect();
    shown.join(" ")
}

fn main() {
    set_hook(Box::new(|_| ()));
    let functions: [(&str, fn(u32) -> u32); 14] = [
        ("of_variable", sample::of_variable),
        ("read_before", sample::read_before),
        ("in_arguments", sample::in_arguments),
        ("with_itself", sample::with_itself),
        ("order_of_places", sample::order_of_places),
        ("place_after_value", sample::place_after_value),
        ("in_conditions", sample::in_conditions),
        ("in_match", sample::in_match),
        ("lights", sample::lights),
        ("shapes", sample::shapes),
        ("chains", sample::chains),
        ("chained", sample::chained),
        ("returned", |a| sample::returned(a).unwrap()),
        ("rooms", |a| sample::rooms(a, a as usize)),
    ];
    for a in [0, 1, 2, 3, 7] {
        for (name, function) in functions {
            attempt(name, || function(a));
        }
        attempt("copies", || sample::copies(a));
        attempt("overwritten", || sample::overwritten(a));
        attempt("of_parameter", || {
            shown(&[sample::of_parameter(Counter::new(a), a)])
        });
        attempt("of_elements", || shown(&sample::of_elements(a, 1, 0)));
        attempt("of_elements", || shown(&sample::of_elements(a, a as usize, 1)));
    }
    for (index, zero) in [(0, 1), (1, 0), (2, 1), (2, 0)] {
        match catch_unwind(|| sample::order_of_index(Room::new(1), index, zero)) {
            Ok(value) => println!("order_of_index {value}"),
            Err(payload) => {
                let is_index = payload.downcast_ref::<String>().is_some();
                println!("order_of_index stops at the index: {is_index}");
            }
        }
    }
}
