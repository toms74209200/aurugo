mod sample;

use std::panic::{catch_unwind, set_hook};

const CASES: [(&str, fn()); 16] = [
    ("split_by_each_pattern", sample::split_by_each_pattern),
    (
        "split_by_literals_and_constants",
        sample::split_by_literals_and_constants,
    ),
    ("lines_and_words", sample::lines_and_words),
    (
        "every_character_as_whitespace",
        sample::every_character_as_whitespace,
    ),
    ("characters_and_bytes", sample::characters_and_bytes),
    ("patterns_of_indices", sample::patterns_of_indices),
    ("jumps", sample::jumps),
    ("chains", sample::chains),
    ("in_variables", sample::in_variables),
    ("replaced_while_used", sample::replaced_while_used),
    ("of_other_places", sample::of_other_places),
    ("calls_between_the_turns", sample::calls_between_the_turns),
    ("counted", sample::counted),
    ("in_order", sample::in_order),
    ("panicking", sample::panicking),
    (
        "panicking_before_the_loop",
        sample::panicking_before_the_loop,
    ),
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
