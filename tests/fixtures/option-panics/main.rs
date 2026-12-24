mod sample;

use std::panic::{AssertUnwindSafe, catch_unwind, set_hook};

const TEXTS: [&str; 10] = [
    "",
    "plain é 値",
    "\0\t\r\n\u{7} \" ' \\ \u{7f}",
    "\u{a0}\u{ad}\u{200b}\u{feff}\u{2028}",
    "e\u{301} \u{301} \u{e0001}",
    "\u{1f600} \u{e000} \u{10ffff}",
    "\u{20dd}",
    "\u{9be}",
    "\u{3164}",
    "%d {}",
];

fn main() {
    set_hook(Box::new(|_| ()));
    for a in [None, Some(2)] {
        attempt("value", || sample::value(a).to_string());
        attempt("expected", || sample::expected(&a, "value").to_string());
        attempt("before", || sample::before(a, &[]).to_string());
        attempt("unused", || {
            sample::unused(a);
            "returned".to_string()
        });
        for b in [None, Some(100)] {
            attempt("in_order", || sample::in_order(a, b).to_string());
        }
        attempt("after", || sample::after(a, 60).to_string());
    }
    for text in TEXTS {
        attempt("text", || sample::text(Err(text)).to_string());
        attempt("owned", || sample::owned(Err(text.to_string())).to_string());
        attempt("borrowed", || sample::borrowed(&Err(text.to_string())).to_string());
    }
    attempt("text", || sample::text(Ok(1)).to_string());
    attempt("owned", || sample::owned(Ok(1)).to_string());
    for r in [Ok(true), Err(-5)] {
        attempt("number", || sample::number(r).to_string());
    }
    for r in [Ok("a".to_string()), Err(true), Err(false)] {
        attempt("truth", || sample::truth(r.clone()));
    }
    for r in [Ok(1), Err(())] {
        attempt("unit", || sample::unit(r).to_string());
    }
    for index in [0, 1] {
        attempt("found", || sample::found(&["ab".to_string()], index).to_string());
    }
}

fn attempt(what: &str, calculate: impl Fn() -> String) {
    match catch_unwind(AssertUnwindSafe(calculate)) {
        Ok(text) => println!("{what} {text}"),
        Err(payload) => {
            let message = payload.downcast_ref::<&str>().map(|message| message.to_string());
            let message = message.or(payload.downcast_ref::<String>().cloned()).unwrap();
            let kind = match message.starts_with("index out of bounds") {
                true => "index",
                false => &message,
            };
            println!("{what} panics: {kind}");
        }
    }
}
