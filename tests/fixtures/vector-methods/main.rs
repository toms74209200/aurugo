mod sample;

use std::panic::{catch_unwind, set_hook};

const CASES: [(&str, fn(usize)); 21] = [
    ("inserted", sample::inserted),
    ("removed", sample::removed),
    ("swap_removed", sample::swap_removed),
    ("swapped", sample::swapped),
    ("truncated", sample::truncated),
    ("appended", sample::appended),
    ("extended", sample::extended),
    ("retained", sample::retained),
    ("retained_until_a_panic", sample::retained_until_a_panic),
    ("combined", sample::combined),
    ("found", sample::found),
    ("copied", sample::copied),
    ("in_fields", sample::in_fields),
    ("in_other_places", sample::in_other_places),
    ("in_order_of_row", sample::in_order_of_row),
    ("in_order_of_element", sample::in_order_of_element),
    ("in_order_of_arguments", sample::in_order_of_arguments),
    ("reserved_without_a_size", sample::reserved_without_a_size),
    ("reserved_for_a_parameter", sample::reserved_for_a_parameter),
    ("reserved_with_a_size", sample::reserved_with_a_size),
    ("reserved_by_a_constant", sample::reserved_by_a_constant),
];

fn main() {
    set_hook(Box::new(|_| ()));
    for (name, run) in CASES {
        for at in [0, 1, 2, 3, 4, 9, usize::MAX - 9] {
            println!("{name} {at}");
            let Err(payload) = catch_unwind(|| run(at)) else {
                continue;
            };
            let message = payload.downcast_ref::<&str>().map(|message| message.to_string());
            let message = message.or(payload.downcast_ref::<String>().cloned()).unwrap();
            println!("panics: {message}");
        }
    }
}
