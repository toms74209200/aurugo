use crate::decimal::Decimal;
use crate::floats::FloatConstant;
use crate::go;
use crate::lower::Lowering;
use crate::names::{HelperName, Package};
use crate::primitive::{Float, Sign};

impl Lowering<'_, '_> {
    pub(super) fn constant_of_float(&mut self, constant: FloatConstant, of: Float) -> go::Expr {
        let itself = go::Type::Float(of);
        match constant {
            FloatConstant::NotANumber => {
                self.helped(HelperName::QuietNan, Some(itself), Vec::new())
            }
            FloatConstant::Infinity(sign) => {
                self.support.packages.insert(Package::Math);
                let infinity = go::Expr::Call {
                    callee: go::Callee::Math(go::MathFunction::Inf),
                    arguments: vec![go::Expr::Integer { sign, magnitude: 1 }],
                };
                match of {
                    Float::F64 => infinity,
                    Float::F32 => go::Expr::Call {
                        callee: go::Callee::Conversion(itself),
                        arguments: vec![infinity],
                    },
                }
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
}

#[cfg(test)]
mod tests {
    use crate::go;
    use crate::lower::{Support, function};
    use crate::names::{HelperName, Package};
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::collections::BTreeSet;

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
}
