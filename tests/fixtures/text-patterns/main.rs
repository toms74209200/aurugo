mod sample;

use std::panic::{catch_unwind, set_hook};

const CASES: [(&str, fn()); 13] = [
    ("by_text", sample::by_text),
    ("by_character", sample::by_character),
    ("by_set", sample::by_set),
    ("by_closure", sample::by_closure),
    ("by_function", sample::by_function),
    ("of_other_places", sample::of_other_places),
    ("chosen", sample::chosen),
    ("taken_apart", sample::taken_apart),
    ("without_a_value", sample::without_a_value),
    ("in_order", sample::in_order),
    ("counted", sample::counted),
    ("panicking", sample::panicking),
    ("panicking_from_the_end", sample::panicking_from_the_end),
];

fn main() {
    set_hook(Box::new(|_| ()));
    for (name, run) in CASES {
        println!("{name}");
        let Err(payload) = catch_unwind(run) else {
            continue;
        };
        let message = payload
            .downcast_ref::<&str>()
            .map(|message| message.to_string());
        let message = message
            .or(payload.downcast_ref::<String>().cloned())
            .unwrap();
        println!("panics: {message}");
    }
}
