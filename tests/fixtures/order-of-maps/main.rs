mod sample;

use std::panic::{AssertUnwindSafe, catch_unwind, set_hook};

fn message<T>(run: impl FnOnce() -> T) -> String {
    match catch_unwind(AssertUnwindSafe(run)) {
        Ok(_) => "returned".to_string(),
        Err(payload) => payload.downcast_ref::<String>().cloned().unwrap_or_default(),
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    sample::of_every_key();
    sample::of_large_maps();
    sample::of_jumps();
    sample::of_names();
    for start in 0..20 {
        let (m, other) = (sample::fragile_values(start), sample::fragile_values(start));
        let first = sample::first_fragile(&m);
        println!("clone {}", message(|| sample::copied(&m)) == format!("clone of {first}"));
        let equality = message(|| sample::compared(&m, &other));
        println!("equality {}", equality == format!("equality of {first}"));
    }
}
