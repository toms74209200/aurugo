#[expect(
    arithmetic_overflow,
    reason = "rustc refuses the shifts it can see, and the fixture shows that Go stops at them"
)]
mod sample;

use std::fmt::Display;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::Mask;

fn attempt<T: Display>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(payload) => println!("{what} panics: {}", payload.downcast_ref::<&str>().unwrap()),
    }
}

fn main() {
    set_hook(Box::new(|_| {}));
    for count in [-128, -1, 0, 1, 6, 7, 8, 9, 15, 16, 31, 32, 63, 64, 65, 127] {
        for a in [i8::MIN, -77, -1, 0, 1, 90, i8::MAX] {
            attempt("left_of_i8", || sample::left_of_i8(a, count as u32));
            attempt("right_of_i8", || sample::right_of_i8(a, count.into()));
            attempt("left_of_u8", || sample::left_of_u8(a as u8, count));
            attempt("right_of_u16", || sample::right_of_u16(a as u16, count.into()));
            attempt("left_of_i32", || sample::left_of_i32(a.into(), count.into()));
            attempt("right_of_i64", || sample::right_of_i64(a.into(), count as u8));
            attempt("left_of_u64", || sample::left_of_u64(a as u64, count as usize));
            attempt("left_of_usize", || sample::left_of_usize(a as usize, count as u64));
            attempt("right_of_isize", || sample::right_of_isize(a.into(), count.into()));
        }
    }
    for a in [0, 1, 3, 200, 255] {
        for b in [i16::MIN, -9, 0, 5, i16::MAX] {
            attempt("literal_counts", || sample::literal_counts(a, b));
        }
        for b in [-1, 0, 1, 3, 8] {
            attempt("compound", || sample::compound(a, b));
        }
        attempt("too_large", || sample::too_large(a));
        attempt("far_too_large", || sample::far_too_large(a));
        attempt("negative_count", || sample::negative_count(a));
    }
    for count in [0, 5, 63, 64] {
        attempt("literal_values", || sample::literal_values(count));
    }
    for a in [0, 5, 8, 255] {
        attempt("masks", || sample::masks(a));
        attempt("conditions", || sample::conditions(a));
        attempt("quotients", || sample::quotients(a));
    }
    attempt("unsigned_limits", || format!("{:?}", sample::unsigned_limits()).replace(',', ""));
    attempt("signed_limits", || format!("{:?}", sample::signed_limits()).replace(',', ""));
    attempt("wide_signed_limits", || format!("{:?}", sample::wide_signed_limits()).replace(',', ""));
    attempt("casts_of_constants", || format!("{:?}", sample::casts_of_constants()).replace(',', ""));
    attempt("sum_of_constants", sample::sum_of_constants);
    attempt("overflowing_sum", sample::overflowing_sum);
    attempt("overflowing_product", sample::overflowing_product);
    attempt("negated_limit", sample::negated_limit);
    attempt("shifted_twice", sample::shifted_twice);
    for a in [0, 1, 3, 77, 4_000] {
        for b in [0, 1, 6, 32, 90_000] {
            attempt("precedence", || sample::precedence(a, b));
            attempt("of_references", || sample::of_references(&a, &(b as u8)));
            attempt("in_order", || sample::in_order(a, b));
            attempt("blocks", || sample::blocks(a, b));
        }
    }
    for a in [-128, -3, 5, 127] {
        for count in [0, 1, 7, 8] {
            attempt("compound_signed", || sample::compound_signed(a, &count));
        }
    }
    for count in [-1, 0, 2, 8] {
        for index in 0..2 {
            attempt("compound_places", || {
                let mask = Mask { bits: vec![9, 1], count };
                let changed = sample::compound_places(mask, index);
                format!("{} {} {}", changed.bits[0], changed.bits[1], changed.count)
            });
        }
        attempt("shift", || Mask { bits: vec![], count }.shift(15));
    }
    for count in 0..3 {
        attempt("index", || sample::index(&[3, 5, 9, 17, 33], count));
    }
    for values in [&[1, 2, 3, 4][..], &[60_000, 50_000, 40_000], &[60_000; 9], &[]] {
        attempt("typed_later", || sample::typed_later(values));
    }
}
