mod sample;

use std::panic::{AssertUnwindSafe, catch_unwind, set_hook};

use sample::Ids;

fn attempt(name: &str, run: impl FnOnce()) {
    println!("{name}");
    if catch_unwind(AssertUnwindSafe(run)).is_err() {
        println!("stops");
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    let bounds = [
        (0, 0),
        (0, 1),
        (0, 4),
        (1, 9),
        (5, 3),
        (i8::MIN, i8::MIN + 3),
        (i8::MAX - 3, i8::MAX),
        (i8::MAX, i8::MIN),
    ];
    for (start, end) in bounds {
        println!("{start} {end}");
        let mut ids = Ids::new(start, end);
        attempt("of_a_field", || ids.of_a_field());
        println!("{} {}", ids.left.start, ids.left.end);
        attempt("of_a_part", || ids.of_a_part());
        let mut range = start..end;
        attempt("in_the_order_written", || {
            sample::in_the_order_written(&mut range)
        });
        println!("{} {}", range.start, range.end);
        for limit in [-127, 1, 6, 125] {
            let mut ids = Ids::new(start, end);
            attempt("run", || ids.state.run(limit));
            attempt("in_conditions", || sample::in_conditions(start..end, limit));
            attempt("in_loops", || sample::in_loops(start..end, limit));
            attempt("sought", || sample::sought(&mut (start..end), limit));
        }
        for length in 0..4 {
            let mut range = start..end;
            attempt("through_chains", || {
                sample::through_chains(&mut range, &[7, 8, 9][..length])
            });
            println!("{} {}", range.start, range.end);
        }
        for length in 0..4 {
            let mut range = start..end;
            attempt("by_their_count", || {
                sample::by_their_count(&mut range, &[7, 8, 9][..length])
            });
        }
        attempt("captured", || sample::captured(start..end));
    }
    let mut ids = Ids::new(0, 0);
    for _ in 0..5 {
        attempt("fresh", || println!("{}", ids.fresh()));
        println!("{}", ids.fresh.start);
    }
    for start in [0, 246, 247, 249, 252, 253, 255] {
        let mut numbers = start..;
        attempt("without_an_end", || {
            sample::without_an_end(&mut numbers);
            println!("{}", numbers.start);
        });
    }
}
