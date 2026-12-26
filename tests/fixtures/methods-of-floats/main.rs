mod sample;

use std::fmt::Display;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::Ball;

const OF_ONE: [&str; 14] = [
    "abs",
    "signum",
    "fract",
    "recip",
    "to_degrees",
    "to_radians",
    "sqrt",
    "floor",
    "ceil",
    "trunc",
    "round",
    "round_ties_even",
    "next_down",
    "next_up",
];
const OF_TWO: [&str; 6] = [
    "min",
    "max",
    "copysign",
    "div_euclid",
    "rem_euclid",
    "midpoint",
];
const KEPT: [&str; 5] = ["abs", "signum", "copysign", "next_down", "next_up"];
const BITS_F64: [u64; 28] = [
    0x0,
    0x8000000000000000,
    0x1,
    0x8000000000000001,
    0xfffffffffffff,
    0x10000000000000,
    0x3fb999999999999a,
    0x3fdfffffffffffff,
    0x3fe0000000000000,
    0xbfe0000000000000,
    0x3ff0000000000000,
    0x3fefffffffffffff,
    0x3ff8000000000000,
    0x4004000000000000,
    0xc004000000000000,
    0x4008000000000000,
    0xc01c000000000000,
    0x404ca5dc1a63c1f8,
    0x4330000000000001,
    0x432fffffffffffff,
    0x7e37e43c8800759c,
    0x7fefffffffffffff,
    0xffefffffffffffff,
    0x7ff0000000000000,
    0xfff0000000000000,
    0x7ff8000000000000,
    0x7ff0000000000001,
    0xfff8000000001234,
];
const FEW_BITS_F64: [u64; 12] = [
    0x0,
    0x8000000000000000,
    0x1,
    0x3fb999999999999a,
    0x3ff0000000000000,
    0x3ff8000000000000,
    0xc004000000000000,
    0x3ca0000000000001,
    0x8010000000000000,
    0x7fefffffffffffff,
    0xfff0000000000000,
    0x7ff8000000000000,
];
const BITS_F32: [u32; 28] = [
    0x0, 0x80000000, 0x1, 0x80000001, 0x7fffff, 0x800000, 0x3dcccccd, 0x3effffff, 0x3f000000,
    0xbf000000, 0x3f800000, 0x3f7fffff, 0x3fc00000, 0x40200000, 0xc0200000, 0x40400000, 0xc0e00000,
    0x42652ee1, 0x4b000001, 0x4affffff, 0x7149f2ca, 0x7f7fffff, 0xff7fffff, 0x7f800000, 0xff800000,
    0x7fc00000, 0x7f800001, 0xffc01234,
];
const FEW_BITS_F32: [u32; 15] = [
    0x0, 0x80000000, 0x1, 0x3dcccccd, 0x3f800000, 0x3fc00000, 0xc0200000, 0x501502f9, 0x80800000,
    0xb5b33333, 0x35b33333, 0xbfc00000, 0x7f7fffff, 0xff800000, 0x7fc00000,
];

fn attempt<T: Display>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(payload) => println!(
            "{what} panics: {}",
            payload.downcast_ref::<String>().unwrap()
        ),
    }
}

fn shown(values: Vec<f64>) {
    for value in values {
        println!("{}", shown_f64("", value));
    }
}

fn shown_f64(method: &str, value: f64) -> String {
    match value.is_nan() && !KEPT.contains(&method) {
        true => "NaN".to_string(),
        false => format!("{:#x}", value.to_bits()),
    }
}

fn show_f64() {
    for a in BITS_F64 {
        println!(
            "{a:#x} {:#x} {:?}",
            sample::kept_f64(a),
            sample::classes_f64(f64::from_bits(a))
        );
        for method in OF_ONE {
            let value = sample::of_one_f64(method, f64::from_bits(a));
            println!("{a:#x}.{method}() = {}", shown_f64(method, value));
            let value = sample::of_one_by_path_f64(method, f64::from_bits(a));
            println!("{method}({a:#x}) = {}", shown_f64(method, value));
        }
        for b in BITS_F64 {
            for method in OF_TWO {
                let value = sample::of_two_f64(method, f64::from_bits(a), f64::from_bits(b));
                println!("{a:#x}.{method}({b:#x}) = {}", shown_f64(method, value));
            }
        }
    }
    for a in FEW_BITS_F64 {
        for b in FEW_BITS_F64 {
            for c in FEW_BITS_F64 {
                let floats = [a, b, c].map(f64::from_bits);
                let value = sample::mul_add_f64(floats[0], floats[1], floats[2]);
                println!("{a:#x} * {b:#x} + {c:#x} = {}", shown_f64("mul_add", value));
                attempt("clamp", || {
                    shown_f64("clamp", sample::clamp_f64(floats[0], floats[1], floats[2]))
                });
            }
        }
    }
    for (index, value) in sample::constants_f64().into_iter().enumerate() {
        println!("constant {index} = {:#x}", value.to_bits());
    }
    println!("{:?}", sample::sizes_f64());
}

fn shown_f32(method: &str, value: f32) -> String {
    match value.is_nan() && !KEPT.contains(&method) {
        true => "NaN".to_string(),
        false => format!("{:#x}", value.to_bits()),
    }
}

fn show_f32() {
    for a in BITS_F32 {
        println!(
            "{a:#x} {:#x} {:?}",
            sample::kept_f32(a),
            sample::classes_f32(f32::from_bits(a))
        );
        for method in OF_ONE {
            let value = sample::of_one_f32(method, f32::from_bits(a));
            println!("{a:#x}.{method}() = {}", shown_f32(method, value));
            let value = sample::of_one_by_path_f32(method, f32::from_bits(a));
            println!("{method}({a:#x}) = {}", shown_f32(method, value));
        }
        for b in BITS_F32 {
            for method in OF_TWO {
                let value = sample::of_two_f32(method, f32::from_bits(a), f32::from_bits(b));
                println!("{a:#x}.{method}({b:#x}) = {}", shown_f32(method, value));
            }
        }
    }
    for a in FEW_BITS_F32 {
        for b in FEW_BITS_F32 {
            for c in FEW_BITS_F32 {
                let floats = [a, b, c].map(f32::from_bits);
                let value = sample::mul_add_f32(floats[0], floats[1], floats[2]);
                println!("{a:#x} * {b:#x} + {c:#x} = {}", shown_f32("mul_add", value));
                attempt("clamp", || {
                    shown_f32("clamp", sample::clamp_f32(floats[0], floats[1], floats[2]))
                });
            }
        }
    }
    for (index, value) in sample::constants_f32().into_iter().enumerate() {
        println!("constant {index} = {:#x}", value.to_bits());
    }
    println!("{:?}", sample::sizes_f32());
}

fn main() {
    set_hook(Box::new(|_| {}));
    show_f64();
    show_f32();
    shown(sample::converted(
        -128,
        65535,
        i32::MIN,
        u32::MAX,
        0.1,
        true,
    ));
    shown(sample::literals());
    println!("{}", sample::shown_constants());
    for a in [-7.75, -0.0, 0.5, 2.5, 1e300, f64::INFINITY, f64::NAN] {
        let ball = Ball {
            radius: 1.25,
            weight: Box::new(2.5),
        };
        let mut single = -0.75;
        shown(sample::receivers(a, &mut single, &ball));
        shown(sample::calculated_constants(a, single));
        println!("{:?}", sample::compared_constants(a));
        shown(vec![
            sample::in_order(a),
            sample::turned(a, a),
            sample::norm(&[a, 2.0, 0.1]),
        ]);
        let (root, floor, highest) = sample::passed(a);
        shown(vec![root.unwrap(), floor, highest]);
    }
}
