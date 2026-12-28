mod sample;

use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn attempt(name: &str, step: usize, run: impl FnOnce() + UnwindSafe) {
    println!("{name} {step}");
    if let Err(payload) = catch_unwind(run) {
        let text = payload.downcast_ref::<&str>().map(|text| text.to_string());
        let text = text.or(payload.downcast_ref::<String>().cloned());
        println!("stops: {}", text.unwrap());
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    for step in [0, 1, 2, 3, 5, 200, 300, usize::MAX] {
        for length in 0..7 {
            let values = &[1, 2, 3, 4, 5, 6][..length];
            attempt("forwards", step, || sample::forwards(values, step));
            attempt("one_by_one", step, || sample::one_by_one(values, step));
            attempt("from_the_end", step, || sample::from_the_end(values, step));
            attempt("never_asked", step, || sample::never_asked(values, step));
            attempt("elements", step, || sample::elements(values));
            attempt("places", step, || sample::places(length, step));
        }
        for start in [0, 3, 250, 255] {
            for end in [0, 7, 254, 255] {
                attempt("bytes", step, || sample::bytes(start, end, step));
            }
            for count in 0..4 {
                attempt("without_an_end", step, || {
                    sample::without_an_end(start, step, count)
                });
            }
        }
        for start in [i8::MIN, -1, 5] {
            for end in [i8::MIN, 0, 126, i8::MAX] {
                attempt("signed", step, || sample::signed(start, end, step));
            }
        }
        for end in ['a', '\u{d7ff}', '\u{e003}'] {
            attempt("characters", step, || sample::characters(end, step));
        }
    }
}
