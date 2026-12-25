mod sample;

use std::panic::{catch_unwind, set_hook};

const SIZES: [f64; 24] = [
    0.0,
    -0.0,
    1.0,
    0.1,
    1.5,
    123456.789,
    1e15,
    9999999999999998.0,
    1e16,
    1.2345e17,
    1e21,
    1e300,
    1e-4,
    9.999e-5,
    1e-5,
    -1.5e-7,
    5e-324,
    f64::MAX,
    f64::MIN_POSITIVE,
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    2.9802322387695313e-8,
    0.00001220703125,
];

fn main() {
    set_hook(Box::new(|_| ()));
    sample::leaves();
    for size in SIZES {
        sample::double(size);
        sample::single(size as f32);
    }
    characters();
    println!(
        "{}",
        sample::text("\"'\u{301}e\u{301}ｶ\u{ff9e}\u{200d}\u{10ffff}")
    );
    sample::types();
    sample::maps();
    sample::referred(&mut sample::Point { x: 4, r#type: 0.25 }, 6, 9);
    sample::names(sample::Kind::Match(3));
    sample::names(sample::Kind::Loop { r#fn: 4 });
    sample::in_order(&mut Vec::new());
    sample::too_wide(3);
    for which in 0..10 {
        attempt(|| sample::panics(which));
    }
    attempt(|| sample::too_wide(65536));
    let results = [Ok('a'), Ok('\''), Err(sample::Level::Low)];
    for wanted in results {
        for which in 0..17 {
            attempt(|| sample::behind(which, &wanted, wanted));
        }
    }
}

fn characters() {
    let mut last = [String::new(), String::new()];
    for c in '\0'..=char::MAX {
        let texts = [
            (sample::character(c), '\''),
            (sample::text(&c.to_string()), '"'),
        ];
        let shown = texts.map(|(text, quote)| {
            if text == format!("{quote}{c}{quote}") {
                "shown".to_string()
            } else if text == format!("{quote}\\u{{{:x}}}{quote}", u32::from(c)) {
                "escaped".to_string()
            } else {
                text
            }
        });
        if shown != last {
            println!("{:x} {} {}", u32::from(c), shown[0], shown[1]);
        }
        last = shown;
    }
}

fn attempt(run: impl Fn() + std::panic::UnwindSafe) {
    if let Err(payload) = catch_unwind(run) {
        let message = payload
            .downcast_ref::<&str>()
            .map(|message| message.to_string());
        let message = message
            .or(payload.downcast_ref::<String>().cloned())
            .unwrap();
        println!("panic: {message}");
    }
}
