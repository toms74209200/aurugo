mod sample;

use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn attempt(run: impl FnOnce() + UnwindSafe) {
    if let Err(payload) = catch_unwind(run) {
        println!("stops: {}", payload.downcast_ref::<String>().unwrap());
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    let limits = sample::limits();
    let texts = sample::texts()
        .into_iter()
        .chain(limits.iter().map(String::as_str));
    for text in texts {
        sample::integers(text);
        sample::uses(text);
        attempt(|| sample::unwrapped(text));
    }
    for text in sample::texts_of_floats() {
        sample::floats(text);
        sample::types_from_elsewhere(text);
        attempt(|| sample::expected(text));
    }
    for zeros in [0, 1, 30, 400, 8_990, 9_010, 20_000, 100_001] {
        for exponent in [
            "", "e5", "e-30", "e-400", "e-8990", "e+9010", "E-20000", "e100001", "e-100000",
        ] {
            sample::long_floats(zeros, exponent);
        }
    }
    sample::long_floats(700_000, "e-700000");
    for text in ["true", "false", "", "True", "TRUE", "true ", "1", "yes"] {
        sample::bools(text);
        attempt(|| sample::bool_expected(text));
    }
    for text in ["", "1", "1,2,x,,-4", "128,-128,+5, 6"] {
        sample::parts(text);
    }
    for text in [
        "",
        "1",
        "1 2",
        "1 2.5 true",
        "-1 2.5 true",
        "1 2,5 true",
        "x y z",
        "1 2.5 no",
    ] {
        sample::settings(text);
    }
}
