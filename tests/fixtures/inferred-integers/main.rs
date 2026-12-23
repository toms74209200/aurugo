mod sample;

use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn show<T: std::fmt::Display>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(_) => println!("{what} stops"),
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    println!("literals {}", sample::literals());
    let functions: [(&str, fn(bool) -> bool); 17] = [
        ("above", sample::above),
        ("below", sample::below),
        ("opposite", sample::opposite),
        ("chain", sample::chain),
        ("unused", sample::unused),
        ("declared_first", sample::declared_first),
        ("from_block", sample::from_block),
        ("from_break", sample::from_break),
        ("matched", sample::matched),
        ("elements", sample::elements),
        ("entries", sample::entries),
        ("options", sample::options),
        ("results", sample::results),
        ("fields", sample::fields),
        ("functions", sample::functions),
        ("references", sample::references),
        ("from_match", |over| sample::from_match(over, 0)),
    ];
    for over in [false, true] {
        for (name, function) in functions {
            show(&format!("{name} {over}"), || function(over));
        }
        for a in [1, 2] {
            show(&format!("from_match {over} {a}"), || {
                sample::from_match(over, a)
            });
        }
    }
    for a in [0, 1, 2, 3, 7, 8] {
        show(&format!("ranges {a}"), || sample::ranges(a));
        show(&format!("variants {a}"), || sample::variants(a));
    }
}
