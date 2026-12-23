mod sample;

use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Limits, Turns};

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(_) => println!("{what} stops"),
    }
}

fn parts(turns: Turns) -> (u32, Option<u8>) {
    (turns.count, turns.last)
}

macro_rules! limits {
    ($($ty:ident $excluded:ident $included:ident),+) => {
        $(
            let (least, most) = ($ty::MIN, $ty::MAX);
            for (a, b) in [
                (least, least), (least, least + 3), (least + 3, least), (0, 5), (5, 5), (5, 0),
                (most, most), (most - 3, most), (most, most - 3), (most, least),
            ] {
                attempt(stringify!($excluded), || sample::$excluded(a, b));
                attempt(stringify!($included), || sample::$included(a, b));
            }
        )+
    };
}

fn main() {
    set_hook(Box::new(|_| {}));
    limits!(
        i8 excluded_i8 included_i8,
        i16 excluded_i16 included_i16,
        i32 excluded_i32 included_i32,
        i64 excluded_i64 included_i64,
        isize excluded_isize included_isize,
        u8 excluded_u8 included_u8,
        u16 excluded_u16 included_u16,
        u32 excluded_u32 included_u32,
        u64 excluded_u64 included_u64,
        usize excluded_usize included_usize
    );
    attempt("every_byte", || parts(sample::every_byte()));
    attempt("every_signed_byte", sample::every_signed_byte);
    attempt("negative_literals", sample::negative_literals);
    for a in [0, 1, 5, 6, 7, 8, 9, 10, 30, 97] {
        attempt("without_variable", || sample::without_variable(a));
        attempt("first_divisor", || sample::first_divisor(a));
    }
    for text in ["", "a", "loops"] {
        attempt("length_as_a_bound", || sample::length_as_a_bound(text));
    }
    let bytes = [0, 1, 2, 3, 7, 10, 20, 50, 51, 90, 100, 101, 128, 246, 254, 255];
    for a in bytes {
        attempt("below", || sample::below(a));
        attempt("variable_only_written", || sample::variable_only_written(a));
        attempt("shadowed_variable", || sample::shadowed_variable(a));
        for b in bytes {
            attempt("bounds_evaluated_once", || parts(sample::bounds_evaluated_once(a, b)));
            attempt("fields_as_bounds", || sample::fields_as_bounds(Limits { first: a, last: b }));
            attempt("changed_variable", || sample::changed_variable(a, b));
            attempt("names_of_the_clause", || sample::names_of_the_clause(a, b, 8));
            attempt("left_and_continued", || sample::left_and_continued(a, b));
            attempt("bounds_with_statements", || sample::bounds_with_statements(a, b));
            attempt("bounds_that_stop", || sample::bounds_that_stop(a, b));
        }
    }
}
