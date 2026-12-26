mod sample;

use std::panic::{catch_unwind, set_hook};

const CASES: [(&str, fn(usize, usize)); 20] = [
    ("sorted", sample::sorted),
    ("converted", sample::converted),
    ("with_a_type", sample::with_a_type),
    (
        "owners_after_changes_of_length",
        sample::owners_after_changes_of_length,
    ),
    ("borrowed_again", sample::borrowed_again),
    ("shorter_each_time", sample::shorter_each_time),
    ("elements", sample::elements),
    ("kinds_of_elements", sample::kinds_of_elements),
    ("without_size", sample::without_size),
    ("read", sample::read),
    ("clones", sample::clones),
    ("generic", sample::generic),
    ("by_traits", sample::by_traits),
    ("in_closures", sample::in_closures),
    ("in_order", sample::in_order),
    ("copies_before_changes", sample::copies_before_changes),
    ("in_patterns", sample::in_patterns),
    ("inside_others", sample::inside_others),
    ("chosen", sample::chosen),
    ("temporary", sample::temporary),
];

fn main() {
    set_hook(Box::new(|_| ()));
    let ends = (0..6).chain([usize::MAX - 1, usize::MAX]);
    for (name, run) in CASES {
        for start in ends.clone() {
            for end in ends.clone() {
                println!("{name} {start} {end}");
                let Err(payload) = catch_unwind(|| run(start, end)) else {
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
    }
}
