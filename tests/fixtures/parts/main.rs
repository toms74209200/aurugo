mod sample;

use std::panic::{catch_unwind, set_hook};

const CASES: [(&str, fn(usize, usize)); 40] = [
    ("whole", sample::whole),
    ("from", sample::from),
    ("to", sample::to),
    ("through", sample::through),
    ("between", sample::between),
    ("between_through", sample::between_through),
    ("of_slice", sample::of_slice),
    ("text_from", sample::text_from),
    ("text_to", sample::text_to),
    ("text_through", sample::text_through),
    ("text_between", sample::text_between),
    ("text_between_through", sample::text_between_through),
    ("text_of_quotes", sample::text_of_quotes),
    ("text_of_controls", sample::text_of_controls),
    ("nested", sample::nested),
    ("of_types_without_size", sample::of_types_without_size),
    ("from_the_largest", sample::from_the_largest),
    ("with_ends_known_later", sample::with_ends_known_later),
    ("as_receiver", sample::as_receiver),
    ("compared", sample::compared),
    ("as_argument", sample::as_argument),
    ("in_order", sample::in_order),
    ("in_order_of_checks", sample::in_order_of_checks),
    (
        "in_order_of_checks_without_calls",
        sample::in_order_of_checks_without_calls,
    ),
    ("beside_changes", sample::beside_changes),
    ("walked", sample::walked),
    ("shorter_each_time", sample::shorter_each_time),
    ("chosen", sample::chosen),
    ("in_fields", sample::in_fields),
    ("in_boxes", sample::in_boxes),
    ("dereferenced", sample::dereferenced),
    ("changed", sample::changed),
    ("changed_inside", sample::changed_inside),
    ("changed_in_order", sample::changed_in_order),
    ("changed_inside_in_order", sample::changed_inside_in_order),
    ("copied", sample::copied),
    ("in_other_values", sample::in_other_values),
    ("in_closures", sample::in_closures),
    ("unused", sample::unused),
    ("before_a_block", sample::before_a_block),
];

fn main() {
    set_hook(Box::new(|_| ()));
    let ends = (0..15).chain([usize::MAX - 1, usize::MAX]);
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
