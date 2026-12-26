use crate::decimal::Decimal;
use crate::floats::{Alone, Class, Direction, FloatConstant, FloatMethod, Rounding, With, WithTwo};
use crate::go;
use crate::lower::{Lifted, Lowering, converted, type_argument};
use crate::names::{HelperName, Package};
use crate::primitive::{Division, Extreme, Float, Operator, Ordering, Sign};
use crate::program::{Expr, Type};

impl Lowering<'_, '_> {
    pub(super) fn constant_of_float(&mut self, constant: FloatConstant, of: Float) -> go::Expr {
        let itself = go::Type::Float(of);
        match constant {
            FloatConstant::NotANumber => {
                self.helped(HelperName::QuietNan, Some(itself), Vec::new())
            }
            FloatConstant::Infinity(sign) => {
                let infinity = self.infinity(sign);
                narrowed(of, infinity)
            }
            FloatConstant::Largest(sign) => {
                self.support.packages.insert(Package::Math);
                go::Expr::Named(go::NamedNumber::Float(sign, go::NamedFloat::Largest(of)))
            }
            FloatConstant::Math(constant) => {
                self.support.packages.insert(Package::Math);
                go::Expr::Named(go::NamedNumber::Float(
                    Sign::Positive,
                    go::NamedFloat::Math(constant),
                ))
            }
            FloatConstant::Number(number) => go::Expr::Float(Decimal::from(number)),
        }
    }

    pub(super) fn math(
        &mut self,
        function: go::MathFunction,
        arguments: Vec<go::Expr>,
    ) -> go::Expr {
        self.support.packages.insert(Package::Math);
        go::Expr::Call {
            callee: go::Callee::Math(function),
            arguments,
        }
    }

    fn infinity(&mut self, sign: Sign) -> go::Expr {
        let sign = go::Expr::Integer { sign, magnitude: 1 };
        self.math(go::MathFunction::Inf, vec![sign])
    }

    pub(super) fn rounded(
        &mut self,
        of: Float,
        function: go::MathFunction,
        operands: Vec<go::Expr>,
    ) -> go::Expr {
        let operands = operands.into_iter().map(|operand| doubled(of, operand));
        let result = self.math(function, operands.collect());
        narrowed(of, result)
    }

    pub(super) fn method_of_float(
        &mut self,
        of: Float,
        receiver: &Expr<Type>,
        method: &FloatMethod<Box<Expr<Type>>>,
    ) -> Lifted {
        match method {
            FloatMethod::Alone(method) => {
                let Lifted { before, value } = self.value(receiver);
                let value = self.of_one_float(of, *method, value);
                Lifted { before, value }
            }
            FloatMethod::With(method, argument) => {
                let (before, operands) = self.pair(receiver, argument);
                let helper = match (method, of) {
                    (With::Extreme(Extreme::Min), _) => HelperName::MinFloat,
                    (With::Extreme(Extreme::Max), _) => HelperName::MaxFloat,
                    (With::Euclid(Division::Quotient), _) => HelperName::DivEuclidFloat,
                    (With::Euclid(Division::Remainder), _) => HelperName::RemEuclidFloat,
                    (With::Midpoint, _) => HelperName::MidpointFloat,
                    (With::Copysign, Float::F32) => {
                        let value = self.helped(HelperName::Copysign32, None, operands.into());
                        return Lifted { before, value };
                    }
                    (With::Copysign, Float::F64) => {
                        let value = self.math(go::MathFunction::Copysign, operands.into());
                        return Lifted { before, value };
                    }
                };
                let value = self.helped_with_floats(helper, of, operands.into());
                Lifted { before, value }
            }
            FloatMethod::WithTwo(method, [first, second]) => {
                let (before, operands) = self.operands([receiver, first, second]);
                let value = match (method, of) {
                    (WithTwo::Clamp, _) => {
                        self.helped_with_floats(HelperName::ClampFloat, of, operands)
                    }
                    (WithTwo::MulAdd, Float::F32) => {
                        self.helped(HelperName::MulAdd32, None, operands)
                    }
                    (WithTwo::MulAdd, Float::F64) => {
                        self.math(go::MathFunction::FusedMultiplyAdd, operands)
                    }
                };
                Lifted { before, value }
            }
        }
    }

    fn helped_with_floats(
        &mut self,
        helper: HelperName,
        of: Float,
        operands: Vec<go::Expr>,
    ) -> go::Expr {
        let type_argument = type_argument(&go::Type::Float(of), &operands);
        self.helped(helper, type_argument, operands)
    }

    fn of_one_float(&mut self, of: Float, method: Alone, value: go::Expr) -> go::Expr {
        let helper = match (method, of) {
            (Alone::Signum, _) => HelperName::SignumFloat,
            (Alone::Fract, _) => HelperName::FractFloat,
            (Alone::ToDegrees, _) => HelperName::ToDegrees,
            (Alone::ToRadians, _) => HelperName::ToRadians,
            (Alone::Next(Direction::Up), _) => HelperName::NextUp,
            (Alone::Next(Direction::Down), _) => HelperName::NextDown,
            (Alone::Is(class), _) => return self.is_of_class(of, class, value),
            (Alone::ToBits, _) => return self.math(go::MathFunction::Bits(of), vec![value]),
            (Alone::Recip, _) => {
                let one = go::Expr::Float(Decimal::from(1.0));
                return self.of_floats(go::FloatOperator::Divide, of, [one, value]);
            }
            (Alone::Abs, Float::F32) => {
                return self.helped(HelperName::Abs32, None, vec![value]);
            }
            (Alone::Abs, Float::F64) => return self.math(go::MathFunction::Abs, vec![value]),
            (Alone::SquareRoot, _) => {
                return self.rounded(of, go::MathFunction::Sqrt, vec![value]);
            }
            (Alone::Rounded(rounding), _) => {
                let function = match rounding {
                    Rounding::Down => go::MathFunction::Floor,
                    Rounding::Up => go::MathFunction::Ceil,
                    Rounding::TowardsZero => go::MathFunction::Trunc,
                    Rounding::HalfAwayFromZero => go::MathFunction::Round,
                    Rounding::HalfToEven => go::MathFunction::RoundToEven,
                };
                return self.rounded(of, function, vec![value]);
            }
        };
        self.helped_with_floats(helper, of, vec![value])
    }

    fn is_of_class(&mut self, of: Float, class: Class, value: go::Expr) -> go::Expr {
        let (function, more) = match class {
            Class::Normal => {
                return self.helped_with_floats(HelperName::IsNormal, of, vec![value]);
            }
            Class::Subnormal => {
                return self.helped_with_floats(HelperName::IsSubnormal, of, vec![value]);
            }
            Class::Finite => {
                let size = self.math(go::MathFunction::Abs, vec![doubled(of, value)]);
                return go::Expr::Binary {
                    operator: Operator::Ordering(Ordering::Less),
                    left: Box::new(size),
                    right: Box::new(self.infinity(Sign::Positive)),
                };
            }
            Class::Signed(Sign::Positive) => {
                let is_negative = Class::Signed(Sign::Negative);
                let is_negative = self.is_of_class(of, is_negative, value);
                return go::Expr::Not(Box::new(is_negative));
            }
            Class::Signed(Sign::Negative) => (go::MathFunction::Signbit, None),
            Class::NotANumber => (go::MathFunction::IsNan, None),
            Class::Infinite => {
                let either = go::Expr::Integer {
                    sign: Sign::Positive,
                    magnitude: 0,
                };
                (go::MathFunction::IsInf, Some(either))
            }
        };
        let arguments = [doubled(of, value)].into_iter().chain(more);
        self.math(function, arguments.collect())
    }
}

fn narrowed(of: Float, value: go::Expr) -> go::Expr {
    match of {
        Float::F64 => value,
        Float::F32 => go::Expr::Call {
            callee: go::Callee::Conversion(go::Type::Float(of)),
            arguments: vec![value],
        },
    }
}

fn doubled(of: Float, operand: go::Expr) -> go::Expr {
    match of {
        Float::F64 => operand,
        Float::F32 => go::Expr::Call {
            callee: go::Callee::Conversion(go::Type::Float(Float::F64)),
            arguments: vec![converted(operand, go::Type::Float(of))],
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::go;
    use crate::library::Shared;
    use crate::lower::{Support, function, lower};
    use crate::modules::ModuleId;
    use crate::names::{HelperName, Package, PackageName};
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::collections::BTreeSet;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_constant_of_float_with_each_place_then_returns_what_go_accepts_there() {
        let cases = [
            ("f64", "f64::NAN", "quietNaN[float64]()"),
            ("f32", "f32::NAN", "quietNaN[float32]()"),
            ("f64", "f64::INFINITY", "math.Inf(1)"),
            ("f32", "f32::NEG_INFINITY", "float32(math.Inf(-1))"),
            ("f64", "f64::MAX", "math.MaxFloat64"),
            ("f32", "f32::MIN", "-math.MaxFloat32"),
            ("f32", "f32::EPSILON", "1.1920928955078125e-7"),
            ("u32", "f64::DIGITS", "15"),
            ("i32", "f64::MIN_EXP", "-1021"),
            ("f64", "consts::TAU", "6.283185307179586"),
            ("f64", "-consts::PI", "-math.Pi"),
            ("f64", "- -consts::PI", "-itself[float64](-math.Pi)"),
            ("f64", "-f64::INFINITY", "-math.Inf(1)"),
            ("f64", "a * consts::PI", "float64(a * math.Pi)"),
            ("f64", "consts::PI / 2.0", "itself[float64](math.Pi) / 2.0"),
            (
                "f32",
                "consts::PI as f32",
                "float32(itself[float64](math.Pi))",
            ),
            (
                "f64",
                "f32::MAX as f64",
                "float64(itself[float32](math.MaxFloat32))",
            ),
            ("Option<f64>", "Some(f64::MAX)", "Some(math.MaxFloat64)"),
            (
                "Option<f32>",
                "Some(f32::MAX)",
                "Some(float32(math.MaxFloat32))",
            ),
            ("bool", "a > consts::PI", "a > math.Pi"),
            ("bool", "consts::PI > 3.0", "itself[float64](math.Pi) > 3.0"),
        ];
        for (ty, value, expected) in cases {
            let source = format!("use std::f64::consts; fn f(a: f64) -> {ty} {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{value}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_constant_of_float_with_each_constant_then_returns_the_helpers_and_packages_it_needs() {
        let cases = [
            ("f64::NAN", vec![HelperName::QuietNan], vec![]),
            ("f64::INFINITY", vec![], vec![Package::Math]),
            ("f64::MAX", vec![], vec![Package::Math]),
            ("std::f64::consts::PI", vec![], vec![Package::Math]),
            ("f64::EPSILON", vec![], vec![]),
        ];
        for (value, helpers, packages) in cases {
            let source = format!("fn f() {{ let a = {value}; }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut support = Support::default();
            function(&mut support, &program.functions[0]);
            assert_eq!(support.helpers, BTreeSet::from_iter(helpers), "{value}");
            assert_eq!(support.packages, BTreeSet::from_iter(packages), "{value}");
        }
    }

    #[test]
    fn when_method_of_float_with_each_method_then_returns_the_operation_of_go() {
        let cases = [
            ("f64", "a.abs()", "math.Abs(a)"),
            ("f32", "b.abs()", "abs32(b)"),
            ("f32", "2f32.abs()", "abs32(2.0)"),
            ("f64", "a.signum()", "signumFloat(a)"),
            ("f32", "2f32.signum()", "signumFloat[float32](2.0)"),
            ("f64", "a.fract()", "fractFloat(a)"),
            ("f64", "a.recip()", "1.0 / a"),
            ("f32", "b.recip()", "float32(1.0 / b)"),
            ("f64", "2f64.recip()", "itself[float64](1.0) / 2.0"),
            ("f64", "a.to_degrees()", "toDegrees(a)"),
            ("f64", "a.to_radians()", "toRadians(a)"),
            ("f64", "a.sqrt()", "math.Sqrt(a)"),
            ("f32", "b.sqrt()", "float32(math.Sqrt(float64(b)))"),
            (
                "f32",
                "0.1f32.sqrt()",
                "float32(math.Sqrt(float64(float32(0.1))))",
            ),
            ("f64", "a.floor()", "math.Floor(a)"),
            ("f64", "a.ceil()", "math.Ceil(a)"),
            ("f64", "a.trunc()", "math.Trunc(a)"),
            ("f64", "a.round()", "math.Round(a)"),
            ("f64", "a.round_ties_even()", "math.RoundToEven(a)"),
            ("f32", "b.floor()", "float32(math.Floor(float64(b)))"),
            ("f64", "a.next_down()", "nextDown(a)"),
            ("f64", "a.next_up()", "nextUp(a)"),
            ("bool", "a.is_nan()", "math.IsNaN(a)"),
            ("bool", "b.is_nan()", "math.IsNaN(float64(b))"),
            ("bool", "a.is_infinite()", "math.IsInf(a, 0)"),
            ("bool", "a.is_finite()", "math.Abs(a) < math.Inf(1)"),
            (
                "bool",
                "b.is_finite()",
                "math.Abs(float64(b)) < math.Inf(1)",
            ),
            ("bool", "a.is_normal()", "isNormal(a)"),
            ("bool", "a.is_subnormal()", "isSubnormal(a)"),
            ("bool", "a.is_sign_positive()", "!math.Signbit(a)"),
            ("bool", "a.is_sign_negative()", "math.Signbit(a)"),
            ("u64", "a.to_bits()", "math.Float64bits(a)"),
            ("u32", "b.to_bits()", "math.Float32bits(b)"),
            ("f64", "f64::from_bits(n)", "math.Float64frombits(n)"),
            ("f32", "f32::from_bits(1)", "math.Float32frombits(1)"),
            ("f64", "a.min(1.0)", "minFloat(a, 1.0)"),
            ("f64", "f64::max(1.0, 2.0)", "maxFloat[float64](1.0, 2.0)"),
            ("f64", "a.copysign(-1.0)", "math.Copysign(a, -1.0)"),
            ("f32", "b.copysign(-1.0)", "copysign32(b, -1.0)"),
            ("f64", "a.div_euclid(3.0)", "divEuclidFloat(a, 3.0)"),
            ("f64", "a.rem_euclid(3.0)", "remEuclidFloat(a, 3.0)"),
            ("f64", "a.midpoint(3.0)", "midpointFloat(a, 3.0)"),
            ("f64", "a.clamp(1.0, 2.0)", "clampFloat(a, 1.0, 2.0)"),
            ("f64", "a.mul_add(2.0, 1.0)", "math.FMA(a, 2.0, 1.0)"),
            ("f32", "b.mul_add(2.0, 1.0)", "mulAdd32(b, 2.0, 1.0)"),
        ];
        for (ty, value, expected) in cases {
            let source = format!("fn f(a: f64, b: f32, n: u64) -> {ty} {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{value}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_method_of_float_with_change_in_an_argument_then_returns_values_stored_before() {
        let cases = [
            ("a.min({ a = 2.0; 1.0 })", "minFloat(value2, value)"),
            (
                "a.clamp({ a = 2.0; 1.0 }, { a = 3.0; 4.0 })",
                "clampFloat(value3, value, value2)",
            ),
            ("(if a > 1.0 { 2.0 } else { a }).sqrt()", "math.Sqrt(value)"),
        ];
        for (value, expected) in cases {
            let source = format!("fn f(mut a: f64) -> f64 {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [.., go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{value}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_method_of_float_with_each_method_then_returns_the_helpers_and_packages_it_needs() {
        let cases = [
            ("a.sqrt();", vec![], vec![Package::Math]),
            ("a.is_finite();", vec![], vec![Package::Math]),
            ("f64::from_bits(1);", vec![], vec![Package::Math]),
            ("a.recip();", vec![], vec![]),
            ("a.clamp(1.0, 2.0);", vec![HelperName::ClampFloat], vec![]),
            ("a.signum();", vec![HelperName::SignumFloat], vec![]),
        ];
        for (body, helpers, packages) in cases {
            let source = format!("fn f(a: f64) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut support = Support::default();
            function(&mut support, &program.functions[0]);
            assert_eq!(support.helpers, BTreeSet::from_iter(helpers), "{body}");
            assert_eq!(support.packages, BTreeSet::from_iter(packages), "{body}");
        }
    }

    #[test]
    fn when_lower_with_from_of_a_float_then_returns_a_conversion_of_go() {
        let cases = [
            ("f64::from(i)", "float64(i)"),
            ("f64::from(b)", "float64(b)"),
            ("f64::from(t)", "float64(fromBool[uint8](t))"),
            ("f64::from(3)", "float64(3)"),
            ("f64::from(f32::from(0.1))", "float64(itself(float32(0.1)))"),
        ];
        for (value, expected) in cases {
            let source = format!("fn f(i: i32, b: f32, t: bool) -> f64 {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{value}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_helper_of_floats_then_returns_the_helpers_it_calls() {
        let cases = [
            ("a.max(1.0);", vec![HelperName::MaxFloat]),
            (
                "a.signum();",
                vec![HelperName::QuietNan, HelperName::SignumFloat],
            ),
            (
                "a.next_down();",
                vec![HelperName::NextUp, HelperName::NextDown],
            ),
            (
                "a.is_normal();",
                vec![HelperName::IsNormal, HelperName::IsSubnormal],
            ),
            (
                "a.clamp(1.0, 2.0);",
                vec![
                    HelperName::ClampFloat,
                    HelperName::DebugFormat,
                    HelperName::DebugFloat,
                    HelperName::PadStart,
                    HelperName::PadEnd,
                    HelperName::PadZeros,
                    HelperName::FormatFloat,
                    HelperName::FormatDecimals,
                ],
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: f64) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let shared = lower(&PackageName::Library(package.parse().unwrap()), &program).shared;
            let expected = BTreeSet::from_iter(expected.into_iter().map(Shared::Helper));
            assert_eq!(BTreeSet::from_iter(shared), expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_floats_after_a_condition_then_returns_statements_inside_of_an_if() {
        let cases = [
            (
                "a.min({ a = 2.0; 1.0 }) > 0.0",
                "\tif a > 1.0 {\n\t\tvar value2 float64 = a\n",
            ),
            (
                "(if a > 2.0 { 1.0 } else { a }).sqrt() > 0.0",
                "\tif a > 1.0 {\n\t\tvar value float64\n",
            ),
            (
                "f64::from_bits(if a > 2.0 { 1 } else { 2 }) > 0.0",
                "\tif a > 1.0 {\n\t\tvar value uint64\n",
            ),
        ];
        for (value, expected) in cases {
            let source = format!("fn f(mut a: f64) -> bool {{ a > 1.0 && {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{file}");
        }
    }
}
