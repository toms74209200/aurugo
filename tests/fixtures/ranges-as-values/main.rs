mod sample;

use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn attempt(name: &str, run: impl FnOnce() + UnwindSafe) {
    println!("{name}");
    if catch_unwind(run).is_err() {
        println!("stops");
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    let values = [7, 8, 1, 3];
    for start in 0..4 {
        for end in 0..5 {
            attempt("shown", || sample::shown(start, end));
            attempt("places", || sample::places(start, end));
            for value in 0..4 {
                attempt("asked", || sample::asked(&(start..end), value));
            }
            for length in 0..5 {
                let values = &values[..length];
                attempt("chains", || sample::chains(start..end, values));
                attempt("sliced", || sample::sliced(values, start..end));
                attempt("sliced_through", || {
                    sample::sliced_through(values, start..=end)
                });
                attempt("sliced_from", || sample::sliced_from(values, start..));
                attempt("sliced_by_calls", || {
                    sample::sliced_by_calls(values.to_vec(), start)
                });
                attempt("reversed", || {
                    let left = sample::reversed(values.to_vec(), start..end);
                    let left: Vec<String> = left.iter().map(u8::to_string).collect();
                    println!("[{}]", left.join(" "))
                });
            }
            attempt("text_of", || {
                println!("{}", sample::text_of("aéb", start..end))
            });
        }
    }
    attempt("sliced_through", || {
        sample::sliced_through(&values, 0..=usize::MAX)
    });
    attempt("sliced_through", || {
        sample::sliced_through(&values, usize::MAX..=usize::MAX)
    });
    for end in 0..5 {
        attempt("in_turn", || sample::in_turn(end));
        attempt("copies", || println!("{:?}", sample::copies(1..end)));
    }
    for a in [0, 8, 9, 10, 253, 255] {
        attempt("lengths", || sample::lengths(a, a as i8));
        if a > 250 {
            attempt("to_the_largest", || sample::to_the_largest(a));
        }
    }
    for start in [0.0, 1.5, f64::NAN] {
        for end in [1.5, f64::INFINITY, f64::NAN] {
            for value in [0.0, 1.5, f64::NAN] {
                attempt("of_floats", || sample::of_floats(start, end, value));
            }
        }
    }
}
