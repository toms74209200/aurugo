mod sample;

use std::fmt::Display;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn show(what: &str, text: &str) {
    let bytes: String = text.bytes().map(|byte| format!("{byte:02x}")).collect();
    println!("{what} = {bytes}");
}

fn attempt<T: Display>(what: String, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(payload) => println!("{what} stops: {}", payload.downcast_ref::<&str>().unwrap()),
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    show("escapes", sample::escapes());
    show("invisible", sample::invisible());
    show("blank", sample::blank());
    show("joined_and_varied", sample::joined_and_varied());
    show("marks_and_directions", sample::marks_and_directions());
    show("outside_ascii", sample::outside_ascii());
    show("raw", sample::raw());
    show("raw_with_quotes", sample::raw_with_quotes());
    show("many_lines", sample::many_lines());
    show("joined_lines", sample::joined_lines());
    println!("comment_marks {}", sample::comment_marks());
    println!("lengths_of_literals {}", sample::lengths_of_literals());
    for which in [false, true] {
        show("method_at_the_end", &sample::method_at_the_end(which));
    }

    let texts = ["", "a", "ab", "b", "B", "é", "e\u{301}", "値", "\u{ffff}", "\u{10000}", "a\0"];
    for (i, a) in texts.into_iter().enumerate() {
        show("variables", &sample::variables(a));
        show("owned", &sample::owned(a.to_string()));
        show("borrowed", sample::borrowed(a));
        show("as_str", sample::as_str(&a.to_string()));
        println!("passed {i} {}", sample::passed(a.to_string()));
        println!("chains {i} {}", sample::chains(a));
        for which in [false, true] {
            println!("either_kind {i} {which} {}", sample::either_kind(which, &a.to_string()));
            println!("method_of_branches {i} {which} {}", sample::method_of_branches(a, which));
        }
        for (j, b) in texts.into_iter().enumerate() {
            show("longer", &sample::longer(a, b));
            println!("same {i} {j} {}", sample::same(a, b.to_string(), &b.to_string()));
            println!("before {i} {j} {}", sample::before(a, b));
            println!("owned_order {i} {j} {}", sample::owned_order(a.to_string(), b.to_string()));
            println!("go_words {i} {j} {}", sample::go_words(a, b));
        }
    }
    for a in ["", "abc", "abcd"] {
        for b in [1, 2, 200] {
            attempt(format!("order_of_arguments {a} {b}"), || sample::order_of_arguments(a, b));
            attempt(format!("order_of_comparison {a} {b}"), || sample::order_of_comparison(a, b));
        }
    }
}
