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
    for start in (0..0x500).step_by(16).chain((0x2000..0x2100).step_by(16)) {
        let text: String = (start..start + 16).filter_map(char::from_u32).collect();
        if !(0x2080..0x20d0).contains(&start) {
            sample::text(&text);
            text.chars().for_each(sample::character);
        }
    }
    sample::text("\u{e0001}\u{e000}\u{10ffff}\u{fffd}\u{feff}\u{1f600}\u{3164}\u{9be}");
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
