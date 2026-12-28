mod sample;

use std::panic::{catch_unwind, set_hook};

const PLACES: [(usize, usize); 5] = [(0, 0), (0, 1), (1, 1), (0, 9), (2, 0)];

fn main() {
    set_hook(Box::new(|_| ()));
    let cases: [(&str, u8, fn(u8, usize, usize)); 3] = [
        ("read", 18, sample::read),
        ("read_slices", 3, sample::read_slices),
        ("assigned", 7, sample::assigned),
    ];
    for (name, kinds, run) in cases {
        for kind in 0..kinds {
            for (at, cell) in PLACES {
                println!("{name} {kind} {at} {cell}");
                if let Err(payload) = catch_unwind(|| run(kind, at, cell)) {
                    println!("panics: {}", payload.downcast_ref::<String>().unwrap());
                }
            }
        }
    }
}
