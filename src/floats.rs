use crate::method::Method;
use crate::primitive::{Division, Extreme, Float, Integer, Sign};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum FloatConstant {
    NotANumber,
    Infinity(Sign),
    Largest(Sign),
    Math(MathConstant),
    Number(f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum MathConstant {
    Pi,
    E,
    GoldenRatio,
    Sqrt2,
    Ln2,
    Ln10,
    Log2E,
    Log10E,
}

impl FloatConstant {
    pub(crate) fn of_consts(name: &str) -> Option<Self> {
        use std::f64::consts;
        let number = match name {
            "PI" => return Some(FloatConstant::Math(MathConstant::Pi)),
            "E" => return Some(FloatConstant::Math(MathConstant::E)),
            "GOLDEN_RATIO" => return Some(FloatConstant::Math(MathConstant::GoldenRatio)),
            "SQRT_2" => return Some(FloatConstant::Math(MathConstant::Sqrt2)),
            "LN_2" => return Some(FloatConstant::Math(MathConstant::Ln2)),
            "LN_10" => return Some(FloatConstant::Math(MathConstant::Ln10)),
            "LOG2_E" => return Some(FloatConstant::Math(MathConstant::Log2E)),
            "LOG10_E" => return Some(FloatConstant::Math(MathConstant::Log10E)),
            "TAU" => consts::TAU,
            "EULER_GAMMA" => consts::EULER_GAMMA,
            "FRAC_PI_2" => consts::FRAC_PI_2,
            "FRAC_PI_3" => consts::FRAC_PI_3,
            "FRAC_PI_4" => consts::FRAC_PI_4,
            "FRAC_PI_6" => consts::FRAC_PI_6,
            "FRAC_PI_8" => consts::FRAC_PI_8,
            "FRAC_1_PI" => consts::FRAC_1_PI,
            "FRAC_2_PI" => consts::FRAC_2_PI,
            "FRAC_2_SQRT_PI" => consts::FRAC_2_SQRT_PI,
            "FRAC_1_SQRT_2" => consts::FRAC_1_SQRT_2,
            "LOG2_10" => consts::LOG2_10,
            "LOG10_2" => consts::LOG10_2,
            _ => return None,
        };
        Some(FloatConstant::Number(number))
    }
}

impl MathConstant {
    pub(crate) fn number(self) -> f64 {
        use std::f64::consts;
        match self {
            MathConstant::Pi => consts::PI,
            MathConstant::E => consts::E,
            MathConstant::GoldenRatio => consts::GOLDEN_RATIO,
            MathConstant::Sqrt2 => consts::SQRT_2,
            MathConstant::Ln2 => consts::LN_2,
            MathConstant::Ln10 => consts::LN_10,
            MathConstant::Log2E => consts::LOG2_E,
            MathConstant::Log10E => consts::LOG10_E,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ConstantOfType {
    Float(FloatConstant),
    Integer(Integer, i64),
}

impl ConstantOfType {
    pub(crate) fn named(name: &str, of: Float) -> Option<Self> {
        let number = |single: f32, double| {
            FloatConstant::Number(match of {
                Float::F32 => single.into(),
                Float::F64 => double,
            })
        };
        let integer = |integer, single: i64, double| {
            let number = match of {
                Float::F32 => single,
                Float::F64 => double,
            };
            Some(ConstantOfType::Integer(integer, number))
        };
        let count = |single: u32, double: u32| integer(Integer::U32, single.into(), double.into());
        let exponent =
            |single: i32, double: i32| integer(Integer::I32, single.into(), double.into());
        Some(ConstantOfType::Float(match name {
            "NAN" => FloatConstant::NotANumber,
            "INFINITY" => FloatConstant::Infinity(Sign::Positive),
            "NEG_INFINITY" => FloatConstant::Infinity(Sign::Negative),
            "MAX" => FloatConstant::Largest(Sign::Positive),
            "MIN" => FloatConstant::Largest(Sign::Negative),
            "MIN_POSITIVE" => number(f32::MIN_POSITIVE, f64::MIN_POSITIVE),
            "EPSILON" => number(f32::EPSILON, f64::EPSILON),
            "RADIX" => return count(f32::RADIX, f64::RADIX),
            "MANTISSA_DIGITS" => return count(f32::MANTISSA_DIGITS, f64::MANTISSA_DIGITS),
            "DIGITS" => return count(f32::DIGITS, f64::DIGITS),
            "MIN_EXP" => return exponent(f32::MIN_EXP, f64::MIN_EXP),
            "MAX_EXP" => return exponent(f32::MAX_EXP, f64::MAX_EXP),
            "MIN_10_EXP" => return exponent(f32::MIN_10_EXP, f64::MIN_10_EXP),
            "MAX_10_EXP" => return exponent(f32::MAX_10_EXP, f64::MAX_10_EXP),
            _ => return None,
        }))
    }
}

pub(crate) type FloatMethod<A> = Method<Alone, With, WithTwo, A>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Alone {
    Abs,
    Signum,
    Fract,
    Recip,
    ToDegrees,
    ToRadians,
    SquareRoot,
    Rounded(Rounding),
    Next(Direction),
    Is(Class),
    ToBits,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Rounding {
    Down,
    Up,
    TowardsZero,
    HalfAwayFromZero,
    HalfToEven,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Direction {
    Down,
    Up,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Class {
    NotANumber,
    Infinite,
    Finite,
    Normal,
    Subnormal,
    Signed(Sign),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum With {
    Extreme(Extreme),
    Copysign,
    Euclid(Division),
    Midpoint,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum WithTwo {
    Clamp,
    MulAdd,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Declared {
    Fixed(FloatMethod<()>),
    LeftToPlatform,
}

impl Declared {
    pub(crate) fn named(name: &str) -> Option<Self> {
        let alone = |method| Declared::Fixed(FloatMethod::Alone(method));
        let is = |class| alone(Alone::Is(class));
        let rounded = |rounding| alone(Alone::Rounded(rounding));
        let with = |method| Declared::Fixed(FloatMethod::With(method, ()));
        let with_two = |method| Declared::Fixed(FloatMethod::WithTwo(method, [(); 2]));
        Some(match name {
            "abs" => alone(Alone::Abs),
            "signum" => alone(Alone::Signum),
            "fract" => alone(Alone::Fract),
            "recip" => alone(Alone::Recip),
            "to_degrees" => alone(Alone::ToDegrees),
            "to_radians" => alone(Alone::ToRadians),
            "sqrt" => alone(Alone::SquareRoot),
            "floor" => rounded(Rounding::Down),
            "ceil" => rounded(Rounding::Up),
            "trunc" => rounded(Rounding::TowardsZero),
            "round" => rounded(Rounding::HalfAwayFromZero),
            "round_ties_even" => rounded(Rounding::HalfToEven),
            "next_down" => alone(Alone::Next(Direction::Down)),
            "next_up" => alone(Alone::Next(Direction::Up)),
            "is_nan" => is(Class::NotANumber),
            "is_infinite" => is(Class::Infinite),
            "is_finite" => is(Class::Finite),
            "is_normal" => is(Class::Normal),
            "is_subnormal" => is(Class::Subnormal),
            "is_sign_positive" => is(Class::Signed(Sign::Positive)),
            "is_sign_negative" => is(Class::Signed(Sign::Negative)),
            "to_bits" => alone(Alone::ToBits),
            "min" => with(With::Extreme(Extreme::Min)),
            "max" => with(With::Extreme(Extreme::Max)),
            "copysign" => with(With::Copysign),
            "div_euclid" => with(With::Euclid(Division::Quotient)),
            "rem_euclid" => with(With::Euclid(Division::Remainder)),
            "midpoint" => with(With::Midpoint),
            "clamp" => with_two(WithTwo::Clamp),
            "mul_add" => with_two(WithTwo::MulAdd),
            "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "atan2" | "sin_cos" | "sinh"
            | "cosh" | "tanh" | "asinh" | "acosh" | "atanh" | "exp" | "exp2" | "exp_m1" | "ln"
            | "ln_1p" | "log" | "log2" | "log10" | "powf" | "powi" | "cbrt" | "hypot"
            | "abs_sub" | "algebraic_add" | "algebraic_sub" | "algebraic_mul" | "algebraic_div"
            | "algebraic_rem" => Declared::LeftToPlatform,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_of_consts_with_each_name_then_returns_the_constant_of_the_module() {
        use std::f64::consts;
        let math = |constant| Some(FloatConstant::Math(constant));
        let number = |number| Some(FloatConstant::Number(number));
        let cases = [
            ("PI", math(MathConstant::Pi)),
            ("E", math(MathConstant::E)),
            ("GOLDEN_RATIO", math(MathConstant::GoldenRatio)),
            ("SQRT_2", math(MathConstant::Sqrt2)),
            ("LN_2", math(MathConstant::Ln2)),
            ("LN_10", math(MathConstant::Ln10)),
            ("LOG2_E", math(MathConstant::Log2E)),
            ("LOG10_E", math(MathConstant::Log10E)),
            ("TAU", number(consts::TAU)),
            ("EULER_GAMMA", number(consts::EULER_GAMMA)),
            ("FRAC_PI_2", number(consts::FRAC_PI_2)),
            ("FRAC_PI_3", number(consts::FRAC_PI_3)),
            ("FRAC_PI_4", number(consts::FRAC_PI_4)),
            ("FRAC_PI_6", number(consts::FRAC_PI_6)),
            ("FRAC_PI_8", number(consts::FRAC_PI_8)),
            ("FRAC_1_PI", number(consts::FRAC_1_PI)),
            ("FRAC_2_PI", number(consts::FRAC_2_PI)),
            ("FRAC_2_SQRT_PI", number(consts::FRAC_2_SQRT_PI)),
            ("FRAC_1_SQRT_2", number(consts::FRAC_1_SQRT_2)),
            ("LOG2_10", number(consts::LOG2_10)),
            ("LOG10_2", number(consts::LOG10_2)),
            ("MAX", None),
        ];
        for (name, expected) in cases {
            assert_eq!(FloatConstant::of_consts(name), expected, "{name}");
        }
    }

    #[test]
    fn when_constant_named_with_each_float_then_returns_the_constant_of_that_type() {
        let float = |constant| Some(ConstantOfType::Float(constant));
        let same = |constant| [float(constant); 2];
        let numbers = |single: f32, double| {
            [single.into(), double].map(|number| float(FloatConstant::Number(number)))
        };
        let counts = |numbers: [i64; 2]| {
            numbers.map(|number| Some(ConstantOfType::Integer(Integer::U32, number)))
        };
        let exponents = |numbers: [i64; 2]| {
            numbers.map(|number| Some(ConstantOfType::Integer(Integer::I32, number)))
        };
        let cases = [
            ("NAN", same(FloatConstant::NotANumber)),
            ("INFINITY", same(FloatConstant::Infinity(Sign::Positive))),
            (
                "NEG_INFINITY",
                same(FloatConstant::Infinity(Sign::Negative)),
            ),
            ("MAX", same(FloatConstant::Largest(Sign::Positive))),
            ("MIN", same(FloatConstant::Largest(Sign::Negative))),
            (
                "MIN_POSITIVE",
                numbers(f32::MIN_POSITIVE, f64::MIN_POSITIVE),
            ),
            ("EPSILON", numbers(f32::EPSILON, f64::EPSILON)),
            ("RADIX", counts([2, 2])),
            ("MANTISSA_DIGITS", counts([24, 53])),
            ("DIGITS", counts([6, 15])),
            ("MIN_EXP", exponents([-125, -1021])),
            ("MAX_EXP", exponents([128, 1024])),
            ("MIN_10_EXP", exponents([-37, -307])),
            ("MAX_10_EXP", exponents([38, 308])),
            ("PI", [None; 2]),
        ];
        for (name, expected) in cases {
            let found = [Float::F32, Float::F64].map(|of| ConstantOfType::named(name, of));
            assert_eq!(found, expected, "{name}");
        }
    }

    #[test]
    fn when_declared_named_with_each_name_then_returns_what_rust_fixes_about_the_method() {
        let alone = |method| Some(Declared::Fixed(FloatMethod::Alone(method)));
        let is = |class| alone(Alone::Is(class));
        let rounded = |rounding| alone(Alone::Rounded(rounding));
        let with = |method| Some(Declared::Fixed(FloatMethod::With(method, ())));
        let with_two = |method| Some(Declared::Fixed(FloatMethod::WithTwo(method, [(); 2])));
        let cases = [
            ("abs", alone(Alone::Abs)),
            ("signum", alone(Alone::Signum)),
            ("fract", alone(Alone::Fract)),
            ("recip", alone(Alone::Recip)),
            ("to_degrees", alone(Alone::ToDegrees)),
            ("to_radians", alone(Alone::ToRadians)),
            ("sqrt", alone(Alone::SquareRoot)),
            ("floor", rounded(Rounding::Down)),
            ("ceil", rounded(Rounding::Up)),
            ("trunc", rounded(Rounding::TowardsZero)),
            ("round", rounded(Rounding::HalfAwayFromZero)),
            ("round_ties_even", rounded(Rounding::HalfToEven)),
            ("next_down", alone(Alone::Next(Direction::Down))),
            ("next_up", alone(Alone::Next(Direction::Up))),
            ("is_nan", is(Class::NotANumber)),
            ("is_infinite", is(Class::Infinite)),
            ("is_finite", is(Class::Finite)),
            ("is_normal", is(Class::Normal)),
            ("is_subnormal", is(Class::Subnormal)),
            ("is_sign_positive", is(Class::Signed(Sign::Positive))),
            ("is_sign_negative", is(Class::Signed(Sign::Negative))),
            ("to_bits", alone(Alone::ToBits)),
            ("min", with(With::Extreme(Extreme::Min))),
            ("max", with(With::Extreme(Extreme::Max))),
            ("copysign", with(With::Copysign)),
            ("div_euclid", with(With::Euclid(Division::Quotient))),
            ("rem_euclid", with(With::Euclid(Division::Remainder))),
            ("midpoint", with(With::Midpoint)),
            ("clamp", with_two(WithTwo::Clamp)),
            ("mul_add", with_two(WithTwo::MulAdd)),
            ("powi", Some(Declared::LeftToPlatform)),
            ("total_cmp", None),
        ];
        for (name, expected) in cases {
            assert_eq!(Declared::named(name), expected, "{name}");
        }
    }

    #[test]
    fn when_number_with_constant_then_returns_what_rust_prints_for_it() {
        let cases = [
            (MathConstant::Pi, "3.14159265358"),
            (MathConstant::E, "2.71828182845"),
            (MathConstant::GoldenRatio, "1.61803398874"),
            (MathConstant::Sqrt2, "1.41421356237"),
            (MathConstant::Ln2, "0.69314718055"),
            (MathConstant::Ln10, "2.30258509299"),
            (MathConstant::Log2E, "1.44269504088"),
            (MathConstant::Log10E, "0.43429448190"),
        ];
        for (constant, digits) in cases {
            let number = format!("{:.20}", constant.number());
            assert!(number.starts_with(digits), "{digits}: {number}");
        }
    }
}
