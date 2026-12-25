pub struct Meter {
    pub level: i32,
    pub scale: Box<u8>,
}

fn told(value: i32) -> i32 {
    println!("told {value}");
    value
}

pub fn calculated_i8(method: &str, a: i8, b: i8) -> i8 {
    match method {
        "abs" => a.abs(),
        "signum" => a.signum(),
        "pow" => a.pow(b as u32),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        "min" => a.min(b),
        "max" => a.max(b),
        _ => a.clamp(b, 5),
    }
}

pub fn called_i8(method: &str, a: i8, b: i8) -> i8 {
    match method {
        "abs" => i8::abs(a),
        "signum" => i8::signum(a),
        "pow" => i8::pow(a, b as u32),
        "div_euclid" => i8::div_euclid(a, b),
        "rem_euclid" => i8::rem_euclid(a, b),
        "min" => i8::min(a, b),
        "max" => i8::max(a, b),
        _ => i8::clamp(a, b, 5),
    }
}

pub fn distance_i8(a: i8, b: i8) -> u8 {
    a.abs_diff(b)
}

pub fn bits_i8(a: i8) -> (u32, u32, u32, u32) {
    (
        a.count_ones(),
        a.count_zeros(),
        a.leading_zeros(),
        a.trailing_zeros(),
    )
}

pub fn limits_i8() -> (i8, i8, u32) {
    (i8::MIN, i8::MAX, i8::BITS)
}

pub fn signs_i8(a: i8) -> (bool, bool) {
    (a.is_positive(), i8::is_negative(a))
}

pub fn calculated_u8(method: &str, a: u8, b: u8) -> u8 {
    match method {
        "pow" => a.pow(b as u32),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        "min" => a.min(b),
        "max" => a.max(b),
        _ => a.clamp(b, 5),
    }
}

pub fn called_u8(method: &str, a: u8, b: u8) -> u8 {
    match method {
        "pow" => u8::pow(a, b as u32),
        "div_euclid" => u8::div_euclid(a, b),
        "rem_euclid" => u8::rem_euclid(a, b),
        "min" => u8::min(a, b),
        "max" => u8::max(a, b),
        _ => u8::clamp(a, b, 5),
    }
}

pub fn distance_u8(a: u8, b: u8) -> u8 {
    a.abs_diff(b)
}

pub fn bits_u8(a: u8) -> (u32, u32, u32, u32) {
    (
        a.count_ones(),
        a.count_zeros(),
        a.leading_zeros(),
        a.trailing_zeros(),
    )
}

pub fn limits_u8() -> (u8, u8, u32) {
    (u8::MIN, u8::MAX, u8::BITS)
}

pub fn calculated_i16(method: &str, a: i16, b: i16) -> i16 {
    match method {
        "abs" => a.abs(),
        "signum" => a.signum(),
        "pow" => a.pow(b as u32),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        "min" => a.min(b),
        "max" => a.max(b),
        _ => a.clamp(b, 5),
    }
}

pub fn called_i16(method: &str, a: i16, b: i16) -> i16 {
    match method {
        "abs" => i16::abs(a),
        "signum" => i16::signum(a),
        "pow" => i16::pow(a, b as u32),
        "div_euclid" => i16::div_euclid(a, b),
        "rem_euclid" => i16::rem_euclid(a, b),
        "min" => i16::min(a, b),
        "max" => i16::max(a, b),
        _ => i16::clamp(a, b, 5),
    }
}

pub fn distance_i16(a: i16, b: i16) -> u16 {
    a.abs_diff(b)
}

pub fn bits_i16(a: i16) -> (u32, u32, u32, u32) {
    (
        a.count_ones(),
        a.count_zeros(),
        a.leading_zeros(),
        a.trailing_zeros(),
    )
}

pub fn limits_i16() -> (i16, i16, u32) {
    (i16::MIN, i16::MAX, i16::BITS)
}

pub fn signs_i16(a: i16) -> (bool, bool) {
    (a.is_positive(), i16::is_negative(a))
}

pub fn calculated_u16(method: &str, a: u16, b: u16) -> u16 {
    match method {
        "pow" => a.pow(b as u32),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        "min" => a.min(b),
        "max" => a.max(b),
        _ => a.clamp(b, 5),
    }
}

pub fn called_u16(method: &str, a: u16, b: u16) -> u16 {
    match method {
        "pow" => u16::pow(a, b as u32),
        "div_euclid" => u16::div_euclid(a, b),
        "rem_euclid" => u16::rem_euclid(a, b),
        "min" => u16::min(a, b),
        "max" => u16::max(a, b),
        _ => u16::clamp(a, b, 5),
    }
}

pub fn distance_u16(a: u16, b: u16) -> u16 {
    a.abs_diff(b)
}

pub fn bits_u16(a: u16) -> (u32, u32, u32, u32) {
    (
        a.count_ones(),
        a.count_zeros(),
        a.leading_zeros(),
        a.trailing_zeros(),
    )
}

pub fn limits_u16() -> (u16, u16, u32) {
    (u16::MIN, u16::MAX, u16::BITS)
}

pub fn calculated_i32(method: &str, a: i32, b: i32) -> i32 {
    match method {
        "abs" => a.abs(),
        "signum" => a.signum(),
        "pow" => a.pow(b as u32),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        "min" => a.min(b),
        "max" => a.max(b),
        _ => a.clamp(b, 5),
    }
}

pub fn called_i32(method: &str, a: i32, b: i32) -> i32 {
    match method {
        "abs" => i32::abs(a),
        "signum" => i32::signum(a),
        "pow" => i32::pow(a, b as u32),
        "div_euclid" => i32::div_euclid(a, b),
        "rem_euclid" => i32::rem_euclid(a, b),
        "min" => i32::min(a, b),
        "max" => i32::max(a, b),
        _ => i32::clamp(a, b, 5),
    }
}

pub fn distance_i32(a: i32, b: i32) -> u32 {
    a.abs_diff(b)
}

pub fn bits_i32(a: i32) -> (u32, u32, u32, u32) {
    (
        a.count_ones(),
        a.count_zeros(),
        a.leading_zeros(),
        a.trailing_zeros(),
    )
}

pub fn limits_i32() -> (i32, i32, u32) {
    (i32::MIN, i32::MAX, i32::BITS)
}

pub fn signs_i32(a: i32) -> (bool, bool) {
    (a.is_positive(), i32::is_negative(a))
}

pub fn calculated_u32(method: &str, a: u32, b: u32) -> u32 {
    match method {
        "pow" => a.pow(b as u32),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        "min" => a.min(b),
        "max" => a.max(b),
        _ => a.clamp(b, 5),
    }
}

pub fn called_u32(method: &str, a: u32, b: u32) -> u32 {
    match method {
        "pow" => u32::pow(a, b as u32),
        "div_euclid" => u32::div_euclid(a, b),
        "rem_euclid" => u32::rem_euclid(a, b),
        "min" => u32::min(a, b),
        "max" => u32::max(a, b),
        _ => u32::clamp(a, b, 5),
    }
}

pub fn distance_u32(a: u32, b: u32) -> u32 {
    a.abs_diff(b)
}

pub fn bits_u32(a: u32) -> (u32, u32, u32, u32) {
    (
        a.count_ones(),
        a.count_zeros(),
        a.leading_zeros(),
        a.trailing_zeros(),
    )
}

pub fn limits_u32() -> (u32, u32, u32) {
    (u32::MIN, u32::MAX, u32::BITS)
}

pub fn calculated_i64(method: &str, a: i64, b: i64) -> i64 {
    match method {
        "abs" => a.abs(),
        "signum" => a.signum(),
        "pow" => a.pow(b as u32),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        "min" => a.min(b),
        "max" => a.max(b),
        _ => a.clamp(b, 5),
    }
}

pub fn called_i64(method: &str, a: i64, b: i64) -> i64 {
    match method {
        "abs" => i64::abs(a),
        "signum" => i64::signum(a),
        "pow" => i64::pow(a, b as u32),
        "div_euclid" => i64::div_euclid(a, b),
        "rem_euclid" => i64::rem_euclid(a, b),
        "min" => i64::min(a, b),
        "max" => i64::max(a, b),
        _ => i64::clamp(a, b, 5),
    }
}

pub fn distance_i64(a: i64, b: i64) -> u64 {
    a.abs_diff(b)
}

pub fn bits_i64(a: i64) -> (u32, u32, u32, u32) {
    (
        a.count_ones(),
        a.count_zeros(),
        a.leading_zeros(),
        a.trailing_zeros(),
    )
}

pub fn limits_i64() -> (i64, i64, u32) {
    (i64::MIN, i64::MAX, i64::BITS)
}

pub fn signs_i64(a: i64) -> (bool, bool) {
    (a.is_positive(), i64::is_negative(a))
}

pub fn calculated_u64(method: &str, a: u64, b: u64) -> u64 {
    match method {
        "pow" => a.pow(b as u32),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        "min" => a.min(b),
        "max" => a.max(b),
        _ => a.clamp(b, 5),
    }
}

pub fn called_u64(method: &str, a: u64, b: u64) -> u64 {
    match method {
        "pow" => u64::pow(a, b as u32),
        "div_euclid" => u64::div_euclid(a, b),
        "rem_euclid" => u64::rem_euclid(a, b),
        "min" => u64::min(a, b),
        "max" => u64::max(a, b),
        _ => u64::clamp(a, b, 5),
    }
}

pub fn distance_u64(a: u64, b: u64) -> u64 {
    a.abs_diff(b)
}

pub fn bits_u64(a: u64) -> (u32, u32, u32, u32) {
    (
        a.count_ones(),
        a.count_zeros(),
        a.leading_zeros(),
        a.trailing_zeros(),
    )
}

pub fn limits_u64() -> (u64, u64, u32) {
    (u64::MIN, u64::MAX, u64::BITS)
}

pub fn calculated_isize(method: &str, a: isize, b: isize) -> isize {
    match method {
        "abs" => a.abs(),
        "signum" => a.signum(),
        "pow" => a.pow(b as u32),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        "min" => a.min(b),
        "max" => a.max(b),
        _ => a.clamp(b, 5),
    }
}

pub fn called_isize(method: &str, a: isize, b: isize) -> isize {
    match method {
        "abs" => isize::abs(a),
        "signum" => isize::signum(a),
        "pow" => isize::pow(a, b as u32),
        "div_euclid" => isize::div_euclid(a, b),
        "rem_euclid" => isize::rem_euclid(a, b),
        "min" => isize::min(a, b),
        "max" => isize::max(a, b),
        _ => isize::clamp(a, b, 5),
    }
}

pub fn distance_isize(a: isize, b: isize) -> usize {
    a.abs_diff(b)
}

pub fn bits_isize(a: isize) -> (u32, u32, u32, u32) {
    (
        a.count_ones(),
        a.count_zeros(),
        a.leading_zeros(),
        a.trailing_zeros(),
    )
}

pub fn limits_isize() -> (isize, isize, u32) {
    (isize::MIN, isize::MAX, isize::BITS)
}

pub fn signs_isize(a: isize) -> (bool, bool) {
    (a.is_positive(), isize::is_negative(a))
}

pub fn calculated_usize(method: &str, a: usize, b: usize) -> usize {
    match method {
        "pow" => a.pow(b as u32),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        "min" => a.min(b),
        "max" => a.max(b),
        _ => a.clamp(b, 5),
    }
}

pub fn called_usize(method: &str, a: usize, b: usize) -> usize {
    match method {
        "pow" => usize::pow(a, b as u32),
        "div_euclid" => usize::div_euclid(a, b),
        "rem_euclid" => usize::rem_euclid(a, b),
        "min" => usize::min(a, b),
        "max" => usize::max(a, b),
        _ => usize::clamp(a, b, 5),
    }
}

pub fn distance_usize(a: usize, b: usize) -> usize {
    a.abs_diff(b)
}

pub fn bits_usize(a: usize) -> (u32, u32, u32, u32) {
    (
        a.count_ones(),
        a.count_zeros(),
        a.leading_zeros(),
        a.trailing_zeros(),
    )
}

pub fn limits_usize() -> (usize, usize, u32) {
    (usize::MIN, usize::MAX, usize::BITS)
}

pub fn receivers(a: &i32, meter: &Meter) -> i64 {
    let mut level = meter.level;
    let changed = &mut level;
    *changed += 1;
    let boxed = Box::new(-7i64);
    let levels = vec![3, meter.level];
    println!("{} {} {}", a.abs(), changed.pow(2), boxed.signum());
    println!("{} {}", meter.scale.count_ones(), levels[1].is_positive());
    boxed.rem_euclid(5) + Some(9i64).unwrap().min(8)
}

pub fn typed_later(wide: u64) -> u64 {
    let low = 5;
    let high = low.max(300);
    let least = 7.min(low).clamp(1, 6);
    let power = 3;
    println!("{}", 2u8.pow(power));
    let sum: u64 = high + wide;
    sum + least
}

pub fn never_typed() -> bool {
    let large = 2_147_483_647.max(3);
    large.min(-1) < 0
}

pub fn in_order(mut a: i32) -> i32 {
    let first = told(a).min(told(2)).max(told(3));
    let second = i32::clamp(told(a), told(-4), told(4));
    let third = a.min({
        a = -9;
        4
    });
    let changed = &mut a;
    let fourth = changed.pow({
        *changed = 5;
        2
    });
    let fifth = a.clamp(
        {
            a += 1;
            -100
        },
        {
            a += 1;
            100
        },
    );
    println!("{first} {second} {third} {fourth} {fifth}");
    a.abs_diff(if fifth > 3 { told(7) } else { 1 }) as i32
}

pub fn skipped(a: i32) -> bool {
    a.is_positive() == (a > 3) && told(a).pow(2) > 10 || told(a).is_negative()
}

pub fn literals() -> i64 {
    println!("{} {} {}", 5u8.pow(2), (-5i8).count_ones(), 5i8.abs_diff(-3));
    println!("{} {} {}", 5u8.min(3), 200u8.max(3) as i8, (-5i8).max(-7) as u8);
    println!("{} {} {}", i8::pow(-2, 7), (-5i64).signum(), 9u16.clamp(1, 3));
    println!("{} {}", 0u32.leading_zeros(), i16::MIN.trailing_zeros());
    println!("{} {}", isize::MIN.count_ones(), usize::MAX.count_zeros());
    println!("{} {}", 1 << 5u32.min(3), 1u8 << (-1i32).max(2));
    5u8.min(3);
    5i8.is_positive();
    5i8.signum();
    u8::MAX;
    5.max(3)
}

pub fn constants(values: &[u8], a: u8) -> usize {
    println!("{} {} {}", u8::MAX as i8, i32::MIN as u8, u32::MAX as i64);
    println!("{} {}", usize::MAX as u8, usize::BITS as i8);
    println!("{} {}", u64::MAX as f64, u8::MAX as char);
    println!("{} {}", u64::MAX >> 3, 1u64 << (u64::BITS - 1));
    println!("{} {} {}", !u8::MAX, -i32::MAX, u8::MAX - a);
    println!("{} {}", a & u8::MAX, a == u8::MAX || a > i8::MAX as u8);
    println!("{} {}", values[usize::MIN], values[usize::MAX.min(1)]);
    println!("{}", values.get(usize::MAX).is_some());
    let pair = (u8::MAX, i8::MIN);
    let found = match pair.0 {
        255 => Some(i64::MIN),
        _ => None,
    };
    println!("{} {}", pair.1, found.unwrap());
    for i in 0..i8::MAX.min(2) {
        println!("{i}");
    }
    for i in i8::MAX - 1..=i8::MAX {
        println!("{i}");
    }
    let mut lowest = usize::MAX;
    for value in values {
        lowest = lowest.min(*value as usize);
    }
    lowest
}

pub fn next_of_largest() -> u8 {
    let largest = u8::MAX;
    largest + 1
}

pub fn overflowing_constant() -> i8 {
    i8::MAX + 1
}

pub fn oversized_shift(a: u32) -> u32 {
    a << usize::BITS
}

pub fn index_of_largest(values: &[u8]) -> u8 {
    values[usize::MAX]
}

pub fn divided_by_constant(a: u8) -> u8 {
    a / u8::MIN
}

fn combined<F: Fn(i32, u32) -> i32>(a: i32, combine: F) -> i32 {
    combine(a, 3)
}

pub fn passed(a: i32) -> i32 {
    let size = Some(a).map(i32::abs).unwrap_or(0);
    println!("{}", Some(a).is_some_and(i32::is_positive));
    combined(size, i32::pow)
}

pub fn names(a: u8) -> u32 {
    let min = a.min(3);
    let max = a.max(min);
    let bits = max.count_ones();
    let math = u8::BITS;
    let pow = bits.pow(2);
    let abs = (pow as i32).abs();
    abs as u32 + math
}
