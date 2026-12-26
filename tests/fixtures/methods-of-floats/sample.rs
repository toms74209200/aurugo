use std::f32::consts::{self as singles, FRAC_1_SQRT_2 as HALF_ROOT};
use std::f64;
use std::f64::consts::{PI, TAU};

pub struct Ball {
    pub radius: f64,
    pub weight: Box<f32>,
}

fn told(value: f64) -> f64 {
    println!("told {value}");
    value
}

pub fn of_one_f64(method: &str, a: f64) -> f64 {
    match method {
        "abs" => a.abs(),
        "signum" => a.signum(),
        "fract" => a.fract(),
        "recip" => a.recip(),
        "to_degrees" => a.to_degrees(),
        "to_radians" => a.to_radians(),
        "sqrt" => a.sqrt(),
        "floor" => a.floor(),
        "ceil" => a.ceil(),
        "trunc" => a.trunc(),
        "round" => a.round(),
        "round_ties_even" => a.round_ties_even(),
        "next_down" => a.next_down(),
        _ => a.next_up(),
    }
}

pub fn of_one_by_path_f64(method: &str, a: f64) -> f64 {
    match method {
        "abs" => f64::abs(a),
        "signum" => f64::signum(a),
        "fract" => f64::fract(a),
        "recip" => f64::recip(a),
        "to_degrees" => f64::to_degrees(a),
        "to_radians" => f64::to_radians(a),
        "sqrt" => f64::sqrt(a),
        "floor" => f64::floor(a),
        "ceil" => f64::ceil(a),
        "trunc" => f64::trunc(a),
        "round" => f64::round(a),
        "round_ties_even" => f64::round_ties_even(a),
        "next_down" => f64::next_down(a),
        _ => f64::next_up(a),
    }
}

pub fn of_two_f64(method: &str, a: f64, b: f64) -> f64 {
    match method {
        "min" => a.min(b),
        "max" => a.max(b),
        "copysign" => a.copysign(b),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        _ => a.midpoint(b),
    }
}

pub fn mul_add_f64(a: f64, b: f64, c: f64) -> f64 {
    a.mul_add(b, c)
}

pub fn clamp_f64(a: f64, lowest: f64, highest: f64) -> f64 {
    a.clamp(lowest, highest)
}

pub fn classes_f64(a: f64) -> Vec<bool> {
    vec![
        a.is_nan(),
        a.is_infinite(),
        a.is_finite(),
        a.is_normal(),
        a.is_subnormal(),
        a.is_sign_positive(),
        a.is_sign_negative(),
    ]
}

pub fn kept_f64(bits: u64) -> u64 {
    f64::from_bits(bits).to_bits()
}

pub fn constants_f64() -> Vec<f64> {
    vec![
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        f64::EPSILON,
        std::f64::consts::PI,
        std::f64::consts::E,
        std::f64::consts::TAU,
        std::f64::consts::GOLDEN_RATIO,
        std::f64::consts::EULER_GAMMA,
        std::f64::consts::SQRT_2,
        std::f64::consts::LN_2,
        std::f64::consts::LN_10,
        std::f64::consts::LOG2_E,
        std::f64::consts::LOG10_E,
        std::f64::consts::LOG2_10,
        std::f64::consts::LOG10_2,
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::FRAC_PI_3,
        std::f64::consts::FRAC_PI_4,
        std::f64::consts::FRAC_PI_6,
        std::f64::consts::FRAC_PI_8,
        std::f64::consts::FRAC_1_PI,
        std::f64::consts::FRAC_2_PI,
        std::f64::consts::FRAC_2_SQRT_PI,
        std::f64::consts::FRAC_1_SQRT_2,
    ]
}

pub fn sizes_f64() -> (u32, u32, u32, i32, i32, i32, i32) {
    (
        f64::RADIX,
        f64::MANTISSA_DIGITS,
        f64::DIGITS,
        f64::MIN_EXP,
        f64::MAX_EXP,
        f64::MIN_10_EXP,
        f64::MAX_10_EXP,
    )
}

pub fn of_one_f32(method: &str, a: f32) -> f32 {
    match method {
        "abs" => a.abs(),
        "signum" => a.signum(),
        "fract" => a.fract(),
        "recip" => a.recip(),
        "to_degrees" => a.to_degrees(),
        "to_radians" => a.to_radians(),
        "sqrt" => a.sqrt(),
        "floor" => a.floor(),
        "ceil" => a.ceil(),
        "trunc" => a.trunc(),
        "round" => a.round(),
        "round_ties_even" => a.round_ties_even(),
        "next_down" => a.next_down(),
        _ => a.next_up(),
    }
}

pub fn of_one_by_path_f32(method: &str, a: f32) -> f32 {
    match method {
        "abs" => f32::abs(a),
        "signum" => f32::signum(a),
        "fract" => f32::fract(a),
        "recip" => f32::recip(a),
        "to_degrees" => f32::to_degrees(a),
        "to_radians" => f32::to_radians(a),
        "sqrt" => f32::sqrt(a),
        "floor" => f32::floor(a),
        "ceil" => f32::ceil(a),
        "trunc" => f32::trunc(a),
        "round" => f32::round(a),
        "round_ties_even" => f32::round_ties_even(a),
        "next_down" => f32::next_down(a),
        _ => f32::next_up(a),
    }
}

pub fn of_two_f32(method: &str, a: f32, b: f32) -> f32 {
    match method {
        "min" => a.min(b),
        "max" => a.max(b),
        "copysign" => a.copysign(b),
        "div_euclid" => a.div_euclid(b),
        "rem_euclid" => a.rem_euclid(b),
        _ => a.midpoint(b),
    }
}

pub fn mul_add_f32(a: f32, b: f32, c: f32) -> f32 {
    a.mul_add(b, c)
}

pub fn clamp_f32(a: f32, lowest: f32, highest: f32) -> f32 {
    a.clamp(lowest, highest)
}

pub fn classes_f32(a: f32) -> Vec<bool> {
    vec![
        a.is_nan(),
        a.is_infinite(),
        a.is_finite(),
        a.is_normal(),
        a.is_subnormal(),
        a.is_sign_positive(),
        a.is_sign_negative(),
    ]
}

pub fn kept_f32(bits: u32) -> u32 {
    f32::from_bits(bits).to_bits()
}

pub fn constants_f32() -> Vec<f32> {
    vec![
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::MAX,
        f32::MIN,
        f32::MIN_POSITIVE,
        f32::EPSILON,
        std::f32::consts::PI,
        std::f32::consts::E,
        std::f32::consts::TAU,
        std::f32::consts::GOLDEN_RATIO,
        std::f32::consts::EULER_GAMMA,
        std::f32::consts::SQRT_2,
        std::f32::consts::LN_2,
        std::f32::consts::LN_10,
        std::f32::consts::LOG2_E,
        std::f32::consts::LOG10_E,
        std::f32::consts::LOG2_10,
        std::f32::consts::LOG10_2,
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::FRAC_PI_3,
        std::f32::consts::FRAC_PI_4,
        std::f32::consts::FRAC_PI_6,
        std::f32::consts::FRAC_PI_8,
        std::f32::consts::FRAC_1_PI,
        std::f32::consts::FRAC_2_PI,
        std::f32::consts::FRAC_2_SQRT_PI,
        std::f32::consts::FRAC_1_SQRT_2,
    ]
}

pub fn sizes_f32() -> (u32, u32, u32, i32, i32, i32, i32) {
    (
        f32::RADIX,
        f32::MANTISSA_DIGITS,
        f32::DIGITS,
        f32::MIN_EXP,
        f32::MAX_EXP,
        f32::MIN_10_EXP,
        f32::MAX_10_EXP,
    )
}

pub fn converted(a: i8, b: u16, c: i32, d: u32, e: f32, f: bool) -> Vec<f64> {
    let later = 7;
    let sum = f64::from(later) + f64::from(9);
    let of_byte: u8 = later;
    vec![
        f64::from(a),
        f64::from(b),
        f64::from(c),
        f64::from(d),
        f64::from(e),
        f64::from(f),
        f64::from(0.1),
        f64::from(0.1f32),
        f64::from(f32::from(a) + f32::from(b) + f32::from(f)),
        f64::from(f32::from(0.1)),
        sum + f64::from(of_byte),
    ]
}

pub fn receivers(a: f64, single: &mut f32, ball: &Ball) -> Vec<f64> {
    let values = vec![a, 2.25];
    let first = &values[0];
    *single = single.abs().max(1.5);
    vec![
        first.abs().sqrt().floor(),
        values[1].sqrt(),
        ball.radius.max(a),
        f64::from(ball.weight.ceil()),
        f64::from(single.fract()),
        -a.abs(),
        (-a).abs(),
        (2.0 * a).round(),
        (a - 1.0).copysign(-1.0) * PI,
        f64::sqrt(f64::abs(*first)),
        if a.is_nan() || !a.is_finite() {
            0.0
        } else {
            a.trunc()
        },
        a.max(1.0) / a.min(1.0),
    ]
}

pub fn literals() -> Vec<f64> {
    vec![
        2f64.sqrt(),
        2.5f64.round_ties_even(),
        (-0.0f64).signum(),
        3f64.recip(),
        f64::max(1.0, 2.0),
        f64::mul_add(0.1, 10.0, -1.0),
        7.5f64.rem_euclid(-2.0),
        1e300f64.to_degrees(),
        f64::from(0.1f32.sqrt()),
        f64::from(0.1f32.mul_add(10.0, -1.0)),
        f64::from(f32::copysign(3.0, -0.0)),
        f64::from(3f32.recip()),
        f64::MAX.sqrt(),
        f64::MIN.abs(),
        f64::NAN.max(1.0),
        f64::INFINITY.min(f64::EPSILON),
        f64::MIN_POSITIVE.next_down(),
        PI.floor(),
    ]
}

pub fn calculated_constants(a: f64, single: f32) -> Vec<f64> {
    let mut turn = TAU;
    turn += PI;
    turn *= f64::EPSILON;
    vec![
        turn,
        a * PI / 180.0,
        PI * 2.0,
        PI / 3.0,
        -PI,
        --PI,
        PI - -PI,
        a - f64::MIN,
        f64::MAX * 2.0,
        f64::MAX + f64::MIN,
        PI % 2.0,
        f64::consts::E * PI,
        f64::from(singles::PI),
        f64::from(singles::PI * 2.0),
        f64::from(single * singles::E),
        f64::from(-f32::MAX),
        f64::from(f32::MAX * 2.0),
        f64::from(HALF_ROOT),
        PI as f32 as f64,
        singles::PI as f64,
        f64::MAX as f32 as f64,
    ]
}

pub fn shown_constants() -> String {
    format!(
        "{} {:?} {:.3} {} {:?} {} {} {}",
        PI,
        f64::MAX,
        singles::PI,
        singles::PI,
        f32::MIN_POSITIVE,
        f64::NAN,
        f64::NEG_INFINITY,
        PI as u8 as i32 + f64::MAX as i32 / 2 + f64::NAN as i32,
    )
}

pub fn compared_constants(a: f64) -> (bool, bool, bool, bool, bool, bool) {
    (
        a < PI,
        PI > 3.0,
        f64::NAN == f64::NAN,
        a == f64::INFINITY,
        f64::MIN < f64::MAX,
        a > -f64::MAX,
    )
}

pub fn in_order(a: f64) -> f64 {
    let mut changed = a;
    let kept = changed.max({
        changed = told(3.0);
        changed - 1.0
    });
    kept + told(changed).clamp(told(0.0), told(2.0)) + told(1.0).mul_add(told(2.0), told(3.0))
}

fn applied(function: impl Fn(f64) -> f64, a: f64) -> f64 {
    function(a)
}

fn combined(function: impl Fn(f64, f64) -> f64, a: f64, b: f64) -> f64 {
    function(a, b)
}

pub fn passed(a: f64) -> (Option<f64>, f64, f64) {
    (
        Some(a).map(f64::abs).map(|value| value.sqrt()),
        applied(f64::floor, a),
        combined(f64::max, a, 1.5),
    )
}

pub fn norm(values: &[f64]) -> f64 {
    let mut sum = 0.0;
    for value in values {
        sum += value * value;
    }
    sum.sqrt()
}

pub fn turned(degrees: f64, more: f64) -> f64 {
    degrees.to_radians() + more * PI
}
