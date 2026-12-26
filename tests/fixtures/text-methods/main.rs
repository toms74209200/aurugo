mod sample;

use std::panic::{catch_unwind, set_hook};

const CASES: [(&str, fn(usize)); 20] = [
    ("boundaries", sample::boundaries),
    ("removed_from_the_first", sample::removed_from_the_first),
    ("removed_from_the_second", sample::removed_from_the_second),
    ("removed_from_nothing", sample::removed_from_nothing),
    ("inserted", sample::inserted),
    ("inserted_into_nothing", sample::inserted_into_nothing),
    ("inserted_texts", sample::inserted_texts),
    ("truncated", sample::truncated),
    ("truncated_by_one", sample::truncated_by_one),
    ("popped", sample::popped),
    ("repeated", sample::repeated),
    ("repeated_too_often", sample::repeated_too_often),
    ("trimmed", sample::trimmed),
    (
        "trimmed_of_every_character",
        sample::trimmed_of_every_character,
    ),
    ("copied", sample::copied),
    ("as_bytes", sample::as_bytes),
    ("of_ascii", sample::of_ascii),
    ("in_other_places", sample::in_other_places),
    ("in_order", sample::in_order),
    ("in_order_of_element", sample::in_order_of_element),
];

fn main() {
    set_hook(Box::new(|_| ()));
    for (name, run) in CASES {
        for at in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, usize::MAX] {
            println!("{name} {at}");
            let Err(payload) = catch_unwind(|| run(at)) else {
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
