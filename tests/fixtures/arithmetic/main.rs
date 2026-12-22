mod sample;

use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn show<T: std::fmt::Display>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(_) => println!("{what} stops"),
    }
}

macro_rules! show_binary {
    ($ty:ident, $values:expr, $sum:ident, $difference:ident, $product:ident, $quotient:ident, $remainder:ident) => {
        for a in $values {
            for b in $values {
                let ty = stringify!($ty);
                show(&format!("{ty} {a} + {b}"), || sample::$sum(a, b));
                show(&format!("{ty} {a} - {b}"), || sample::$difference(a, b));
                show(&format!("{ty} {a} * {b}"), || sample::$product(a, b));
                show(&format!("{ty} {a} / {b}"), || sample::$quotient(a, b));
                show(&format!("{ty} {a} % {b}"), || sample::$remainder(a, b));
            }
        }
    };
}

macro_rules! show_signed {
    ($ty:ident, $sum:ident, $difference:ident, $product:ident, $quotient:ident, $remainder:ident, $opposite:ident) => {
        let (min, max) = ($ty::MIN, $ty::MAX);
        let values = [
            min,
            min + 1,
            min / 2,
            -7,
            -2,
            -1,
            0,
            1,
            2,
            3,
            7,
            max / 2,
            max / 2 + 1,
            max - 1,
            max,
        ];
        show_binary!(
            $ty,
            values,
            $sum,
            $difference,
            $product,
            $quotient,
            $remainder
        );
        for a in values {
            show(&format!("{} -({a})", stringify!($ty)), || {
                sample::$opposite(a)
            });
        }
    };
}

macro_rules! show_unsigned {
    ($ty:ident, $sum:ident, $difference:ident, $product:ident, $quotient:ident, $remainder:ident) => {
        let max = $ty::MAX;
        let root = 1 << ($ty::BITS / 2);
        let values = [
            0,
            1,
            2,
            3,
            7,
            root - 1,
            root,
            root + 1,
            max / 2,
            max / 2 + 1,
            max - 1,
            max,
        ];
        show_binary!(
            $ty,
            values,
            $sum,
            $difference,
            $product,
            $quotient,
            $remainder
        );
    };
}

fn main() {
    set_hook(Box::new(|_| ()));
    show_signed!(
        i8,
        sum_i8,
        difference_i8,
        product_i8,
        quotient_i8,
        remainder_i8,
        opposite_i8
    );
    show_signed!(
        i16,
        sum_i16,
        difference_i16,
        product_i16,
        quotient_i16,
        remainder_i16,
        opposite_i16
    );
    show_signed!(
        i32,
        sum_i32,
        difference_i32,
        product_i32,
        quotient_i32,
        remainder_i32,
        opposite_i32
    );
    show_signed!(
        i64,
        sum_i64,
        difference_i64,
        product_i64,
        quotient_i64,
        remainder_i64,
        opposite_i64
    );
    show_signed!(
        isize,
        sum_isize,
        difference_isize,
        product_isize,
        quotient_isize,
        remainder_isize,
        opposite_isize
    );
    show_unsigned!(
        u8,
        sum_u8,
        difference_u8,
        product_u8,
        quotient_u8,
        remainder_u8
    );
    show_unsigned!(
        u16,
        sum_u16,
        difference_u16,
        product_u16,
        quotient_u16,
        remainder_u16
    );
    show_unsigned!(
        u32,
        sum_u32,
        difference_u32,
        product_u32,
        quotient_u32,
        remainder_u32
    );
    show_unsigned!(
        u64,
        sum_u64,
        difference_u64,
        product_u64,
        quotient_u64,
        remainder_u64
    );
    show_unsigned!(
        usize,
        sum_usize,
        difference_usize,
        product_usize,
        quotient_usize,
        remainder_usize
    );
}
