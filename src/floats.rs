use crate::primitive::{Float, Integer, Sign};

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
}
