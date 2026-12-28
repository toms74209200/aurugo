mod sample;

use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn attempt(name: &str, a: impl std::fmt::Display, run: impl FnOnce() + UnwindSafe) {
    println!("{name} {a}");
    if let Err(payload) = catch_unwind(run) {
        let text = payload.downcast_ref::<&str>().map(|text| text.to_string());
        let text = text.or(payload.downcast_ref::<String>().cloned());
        println!("stops: {}", text.unwrap());
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    let bytes = [0, 1, 6, 100, 247, 248, 249, 250, 251, 252, 253, 254, 255];
    for a in bytes {
        attempt("mapped", a, || sample::mapped(a));
        attempt("sought", a, || sample::sought(a));
        attempt("while_it_holds", a, || sample::while_it_holds(a));
        attempt("counted", a, || println!("{}", sample::counted(a)));
        attempt("first_from", a, || {
            println!("{}", sample::first_from(a, |x| x == 254))
        });
        for count in [0, 1, 2, 3, 4, 5, 256] {
            attempt("by_number", a, || sample::by_number(a, count));
        }
        for length in 0..5 {
            let values = &[7, 8, 9, 10][..length];
            attempt("numbered", a, || sample::numbered(a, values));
            attempt("numbered_first", a, || sample::numbered_first(a, values));
            attempt("in_turn", a, || sample::in_turn(a, values));
            attempt("chained", a, || sample::chained(a, values));
            attempt("held", a, || sample::held(a, length == 2, values));
        }
        if a > 100 {
            attempt("to_the_largest", a, || sample::to_the_largest(a));
            attempt("counted_to_the_largest", a, || {
                sample::counted_to_the_largest(a)
            });
        }
    }
    for a in [i8::MIN, -1, 0, 124, 125, 126, 127] {
        attempt("signed", a, || sample::signed(a));
    }
    for a in [
        'a',
        '\u{d7fe}',
        '\u{d7ff}',
        '\u{e000}',
        '\u{10fffd}',
        char::MAX,
    ] {
        for count in 0..4 {
            attempt("characters", count, || sample::characters(a, count));
        }
    }
    for length in 0..5 {
        let values = &[7, 0, 9, 0][..length];
        attempt("literals", length, || sample::literals(values));
        attempt("after", length, || {
            println!("{}", sample::after(values, 2).map_or(-1, |x| x as i32))
        });
    }
}
