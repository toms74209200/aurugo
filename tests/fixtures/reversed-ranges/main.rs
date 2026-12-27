mod sample;

use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::Limits;

fn attempt(what: &str, run: impl FnOnce() + UnwindSafe) {
    println!("{what}");
    if catch_unwind(run).is_err() {
        println!(" stops");
    }
}

macro_rules! pairs {
    ($($ty:ident $function:ident),+) => {
        $(
            let (least, most) = ($ty::MIN, $ty::MAX);
            let ends = [least, least + 1, least + 2, 0, 1, 3, most - 2, most - 1, most];
            for a in ends {
                for b in ends {
                    println!("{} {a} {b}", stringify!($function));
                    sample::$function(a, b);
                }
            }
        )+
    };
}

fn main() {
    set_hook(Box::new(|_| {}));
    pairs!(
        u8 bytes,
        i8 signed_bytes,
        u64 numbers,
        i64 signed_numbers,
        usize sizes,
        isize signed_sizes
    );
    let ends = [
        '\0', '\u{1}', 'a', '\u{d7fe}', '\u{d7ff}', '\u{e000}', '\u{e001}', '\u{10fffe}', char::MAX,
    ];
    for a in ends {
        for b in ends {
            println!("characters {} {}", a as u32, b as u32);
            sample::characters(a, b);
        }
    }
    sample::literals();
    sample::names_of_the_smallest_and_the_largest();
    for a in 0..12 {
        println!("turns {a}");
        sample::in_parentheses(a);
        sample::jumps(a);
        sample::assigned_variable(a);
        println!("{}", sample::without_variable(a));
        sample::kept_by_closures(a.into());
        for b in 0..5 {
            sample::equal_names(a, b);
            sample::changed_bounds(Limits { first: a, last: b });
        }
    }
    for a in [0, 1, 3, 201, 255] {
        for b in [0, 1, 4, 201, 255] {
            attempt("order_of_bounds", || sample::order_of_bounds(a, b));
        }
    }
    for values in [&[][..], &[7], &[1, 2, 3]] {
        println!("{}", sample::types_known_later(values));
    }
}
