use crate::floats::ConstantOfType;
use crate::primitive::Sign;
use crate::program::{Expr, Kind};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::names::{NamedItem, Namespace};
use crate::resolve::unknowns::{Inferred, Value};
use crate::resolve::{PathTarget, float};
use crate::syntax;

impl Inference<'_> {
    pub(super) fn constant_of_float(&mut self, path: &syntax::Path) -> Option<OpenExpr> {
        let named = self.types().named(Namespace::Values, &path.segments());
        let (of, constant) = match (named, self.types().target(Namespace::Values, path)) {
            (NamedItem::LibraryConstant(of, constant), _) => (of, ConstantOfType::Float(constant)),
            (_, PathTarget::Inside(NamedItem::Library(library), _)) => {
                let of = float(&library)?;
                (of, ConstantOfType::named(&path.last.name.text, of)?)
            }
            _ => return None,
        };
        let (ty, kind) = match constant {
            ConstantOfType::Float(constant) => {
                (Value::Float(of), Kind::FloatConstant { constant, of })
            }
            ConstantOfType::Integer(integer, number) => {
                let sign = match number {
                    0.. => Sign::Positive,
                    _ => Sign::Negative,
                };
                let kind = Kind::Integer {
                    ty: self.unknowns.integer(Some(integer)),
                    sign,
                    magnitude: number.unsigned_abs().into(),
                };
                (Value::Integer(integer), kind)
            }
        };
        let ty = Inferred::Value(ty);
        Some(Expr { ty, kind })
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::floats::{FloatConstant, MathConstant};
    use crate::parse::parse;
    use crate::primitive::{Float, Sign};
    use crate::program::{Expr, Kind, Statement, Type};
    use crate::resolve::resolve;

    #[test]
    fn when_constant_of_float_with_each_path_then_returns_it_with_its_type() {
        let pi = FloatConstant::Math(MathConstant::Pi);
        let largest = FloatConstant::Largest(Sign::Positive);
        let cases = [
            ("", "f64::MAX", Float::F64, largest),
            ("", "f32::MAX", Float::F32, largest),
            ("", "std::f32::MAX", Float::F32, largest),
            ("use std::f64;", "f64::MAX", Float::F64, largest),
            ("", "std::f64::consts::PI", Float::F64, pi),
            ("", "core::f32::consts::PI", Float::F32, pi),
            ("use std::f64;", "f64::consts::PI", Float::F64, pi),
            ("use std::f32::consts;", "consts::PI", Float::F32, pi),
            ("use std::f64::consts::PI;", "PI", Float::F64, pi),
            ("use std::f64::consts::PI as P;", "P", Float::F64, pi),
        ];
        for (used, value, of, constant) in cases {
            let source = format!("{used} fn f() {{ {value}; }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = Expr {
                ty: Type::Float(of),
                kind: Kind::FloatConstant { constant, of },
            };
            let statement = &program.functions[0].body.statements[0];
            assert_eq!(*statement, Statement::Evaluate(expected), "{used} {value}");
        }
    }

    #[test]
    fn when_constant_of_float_with_name_that_is_not_supported_then_returns_it_with_its_line() {
        let cases = [
            ("path", "f64::LARGEST", "f64::LARGEST"),
            ("path", "f64::MAX()", "f64::MAX"),
            ("path", "std::f64::consts::MAX", "std::f64::consts::MAX"),
        ];
        for (construct, value, name) in cases {
            let source = format!("fn f() {{\n{value}; }}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{value}");
        }
    }
}
