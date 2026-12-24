#[expect(
    unconditional_panic,
    reason = "rustc refuses the panics it can see, and the fixture shows that Go stops at them"
)]
mod sample;

use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::Flags;

fn show(what: &str, calculate: impl FnOnce() -> String + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(_) => println!("{what} stops"),
    }
}

fn flags(is_set: bool) -> Flags {
    Flags { rows: vec![5, 258], is_set }
}

fn main() {
    set_hook(Box::new(|_| {}));
    let bytes = [0, 1, 2, 3, 5, 9, 64, 127, 128, 200, 254, 255];
    for a in bytes {
        println!("of_literals {}", sample::of_literals(a));
        for b in bytes {
            println!("with_arithmetic {}", sample::with_arithmetic(a, b));
            println!("compared {}", sample::compared(a, b));
            println!("patterns {}", sample::patterns(a, b));
            println!("compound {}", sample::compound(a, &b));
            for c in bytes {
                println!("precedence {}", sample::precedence(a, b, c));
            }
        }
    }
    for a in [i16::MIN, -300, -7, -1, 0, 1, 90, i16::MAX] {
        for b in [i16::MIN, -110, -1, 0, 3, i16::MAX] {
            println!("complements {}", sample::complements(a, b));
        }
    }
    for a in [i64::MIN, -300, -1, 0, 1, 300, i64::MAX] {
        println!("of_signed_literals {}", sample::of_signed_literals(a));
    }
    for a in [0, 1, 6, u32::MAX] {
        for b in [0, 3, 70_000, u32::MAX] {
            println!("of_references {}", sample::of_references(&a, &b));
        }
    }
    let values = [1, 2, 4, 9];
    println!("literal_index {}", sample::literal_index(&values));
    show("index_of_all_bits", move || sample::index_of_all_bits(&values).to_string());
    for a in 0..9 {
        println!("index_of_some_bits {}", sample::index_of_some_bits(&values, a));
    }
    show("order_of_integers", move || sample::order_of_integers(6, 3, &values).to_string());
    println!("order_of_integers {}", sample::order_of_integers(6, 3, &[8; 8]));
    for a in [false, true] {
        println!("skipped {}", sample::skipped(false, &[]));
        show("never_skipped", move || sample::never_skipped(a, &[]).to_string());
        println!("never_skipped {}", sample::never_skipped(a, &[true; 4]));
        for b in [false, true] {
            println!("both_sides {}", sample::both_sides(a, b));
            println!("blocks_on_the_right {}", sample::blocks_on_the_right(a, b));
            for c in [false, true] {
                println!("of_bools {}", sample::of_bools(a, b, c));
                println!("compound_bools {}", sample::compound_bools(a, b, &c));
            }
        }
        for index in 0..3 {
            show("compound_places", move || {
                let Flags { rows, is_set } = sample::compound_places(flags(a), index, 9);
                format!("{} {} {is_set}", rows[0], rows[1])
            });
        }
        let mut changed = flags(a);
        println!("toggle_twice {}", changed.toggle_twice(6));
        println!("rows {} {}", changed.rows[0], changed.is_set);
        println!("typed_later {}", sample::typed_later(&[12, 9, 65_535], a).unwrap_or(0));
        println!("typed_later {}", sample::typed_later(&[12, 9], a).unwrap_or(0));
    }
}
