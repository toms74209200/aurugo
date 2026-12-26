use crate::error::{Error, Reason};
use crate::floats::{Alone, ConstantOfType, Declared, FloatMethod};
use crate::primitive::{Float, Integer, Sign};
use crate::program::{Expr, Kind};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::names::{NamedItem, Namespace};
use crate::resolve::unknowns::{Inferred, Unknown, Value};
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

    pub(super) fn method_of_float(
        &mut self,
        (declared, method): (Declared, &syntax::Name),
        (receiver, of): (OpenExpr, Option<Float>),
        arguments: &[syntax::Expr],
    ) -> Result<OpenExpr, Error> {
        let unsupported = |construct| {
            let line = method.line;
            let name = method.text.clone();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let Declared::Fixed(method) = declared else {
            return Err(unsupported("method of a float without a fixed result"));
        };
        let unknown = "method of a float without a known type";
        let of = of.ok_or_else(|| unsupported(unknown))?;
        let given = method.given(arguments);
        let given = given.ok_or_else(|| unsupported("number of arguments for"))?;
        let itself = Inferred::Value(Value::Float(of));
        let method = given.map(|((), argument)| self.typed(argument, itself).map(Box::new));
        let method = method.transposed()?;
        let ty = match method {
            FloatMethod::Alone(Alone::Is(_)) => Inferred::Value(Value::Bool),
            FloatMethod::Alone(Alone::ToBits) => Inferred::Value(Value::Integer(of.bits())),
            FloatMethod::Alone(
                Alone::Abs
                | Alone::Signum
                | Alone::Fract
                | Alone::Recip
                | Alone::ToDegrees
                | Alone::ToRadians
                | Alone::SquareRoot
                | Alone::Rounded(_)
                | Alone::Next(_),
            )
            | FloatMethod::With(..)
            | FloatMethod::WithTwo(..) => itself,
        };
        let receiver = Box::new(receiver);
        let kind = Kind::FloatMethod {
            of,
            receiver,
            method,
        };
        Ok(Expr { ty, kind })
    }

    pub(super) fn float_by_path(
        &mut self,
        of: Float,
        function: &syntax::Name,
        arguments: &[syntax::Expr],
    ) -> Result<Option<OpenExpr>, Error> {
        let itself = Inferred::Value(Value::Float(of));
        let kind = match (function.text.as_str(), arguments) {
            ("from", [argument]) => self.float_from(function.line, of, argument)?,
            ("from_bits", [bits]) => {
                let expected = Inferred::Value(Value::Integer(of.bits()));
                let bits = Box::new(self.typed(bits, expected)?);
                Kind::FromBits { of, bits }
            }
            (name, [receiver, arguments @ ..]) if let Some(declared) = Declared::named(name) => {
                let receiver = (self.typed(receiver, itself)?, Some(of));
                let method = self.method_of_float((declared, function), receiver, arguments)?;
                return Ok(Some(method));
            }
            _ => return Ok(None),
        };
        Ok(Some(Expr { ty: itself, kind }))
    }

    fn float_from(
        &mut self,
        line: usize,
        of: Float,
        argument: &syntax::Expr,
    ) -> Result<Kind<Inferred, Unknown>, Error> {
        let argument = self.expr(argument, None)?;
        let argument = match (self.unknowns.found(argument.ty), of) {
            (Inferred::Value(Value::Bool), _) => Expr {
                ty: Inferred::Value(Value::Integer(Integer::U8)),
                kind: Kind::Cast(Box::new(argument)),
            },
            (Inferred::Value(Value::OpenFloat(_)), Float::F32) => {
                self.same(line, argument.ty, Inferred::Value(Value::Float(of)))?;
                argument
            }
            (
                Inferred::Value(
                    Value::Integer(Integer::I8 | Integer::U8 | Integer::I16 | Integer::U16)
                    | Value::OpenInteger(_)
                    | Value::Float(Float::F32)
                    | Value::OpenFloat(_),
                ),
                _,
            )
            | (
                Inferred::Value(
                    Value::Integer(Integer::I32 | Integer::U32) | Value::Float(Float::F64),
                ),
                Float::F64,
            ) => argument,
            _ => {
                let construct = "type of the argument of";
                let name = "from".to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
        };
        Ok(Kind::Cast(Box::new(argument)))
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::floats::{FloatConstant, MathConstant};
    use crate::parse::parse;
    use crate::primitive::{Float, Integer, Sign};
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
    fn when_constant_of_float_with_size_of_the_type_then_returns_an_integer() {
        let cases = [
            ("f64::DIGITS", Integer::U32, Sign::Positive, 15),
            ("f32::MAX_EXP", Integer::I32, Sign::Positive, 128),
            ("f32::MIN_EXP", Integer::I32, Sign::Negative, 125),
        ];
        for (value, integer, sign, magnitude) in cases {
            let source = format!("fn f() {{ {value}; }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = Expr {
                ty: Type::Integer(integer),
                kind: Kind::Integer {
                    ty: integer,
                    sign,
                    magnitude,
                },
            };
            let statement = &program.functions[0].body.statements[0];
            assert_eq!(*statement, Statement::Evaluate(expected), "{value}");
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

    #[test]
    fn when_method_of_float_with_each_method_then_returns_program_only_for_the_type_of_rust() {
        let cases = [
            ("a.abs()", "f64"),
            ("b.abs()", "f32"),
            ("a.signum()", "f64"),
            ("a.fract()", "f64"),
            ("a.recip()", "f64"),
            ("a.to_degrees()", "f64"),
            ("a.to_radians()", "f64"),
            ("b.sqrt()", "f32"),
            ("a.floor()", "f64"),
            ("a.next_up()", "f64"),
            ("a.is_nan()", "bool"),
            ("a.to_bits()", "u64"),
            ("b.to_bits()", "u32"),
            ("a.max(1.0)", "f64"),
            ("b.copysign(1.0)", "f32"),
            ("b.clamp(1.0, 2.0)", "f32"),
            ("a.mul_add(1.0, 2.0)", "f64"),
            ("r.max(1.0)", "f64"),
            ("m.sqrt()", "f64"),
            ("x.min(a)", "f64"),
            ("(2.0 * a).sqrt()", "f64"),
            ("{ let c = 2.0; let d: f32 = c; c.sqrt() }", "f32"),
            ("f32::max(1.0, 2.0)", "f32"),
            ("f32::is_nan(1.0)", "bool"),
            ("f64::from_bits(1)", "f64"),
            ("f32::from_bits(1)", "f32"),
        ];
        for (value, expected) in cases {
            for ty in ["f32", "f64", "bool", "u32", "u64"] {
                let source = format!(
                    "fn f(a: f64, b: f32, r: &f64, m: &mut f64, x: Box<f64>) -> {ty} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(program.is_ok(), ty == expected, "{value}: {ty}");
            }
        }
    }

    #[test]
    fn when_method_of_float_with_unsupported_form_then_returns_it_with_its_line() {
        let unknown = "method of a float without a known type";
        let open = "method of a float without a fixed result";
        let number = "number of arguments for";
        let cases = [
            ("a\n.total_cmp(r)", "method of a float", "total_cmp"),
            ("a\n.powi(2)", open, "powi"),
            ("\nf64::sin(a)", open, "sin"),
            ("2.0\n.sqrt()", unknown, "sqrt"),
            ("let c = 2.0; c\n.sqrt(); let d: f64 = c;", unknown, "sqrt"),
            ("a\n.sqrt(1.0)", number, "sqrt"),
            ("a\n.max()", number, "max"),
            ("\nf64::clamp(a, 1.0)", number, "clamp"),
            ("\nf64::total_cmp(&a, r)", "path", "f64::total_cmp"),
            ("\nf64::sqrt()", "path", "f64::sqrt"),
            ("let c =\nf64::sqrt;", "path", "f64::sqrt"),
        ];
        for (body, construct, name) in cases {
            let source = format!("fn f(a: f64, r: &f64) {{ {body} }}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_float_with_value_of_another_type_then_returns_error() {
        let cases = [
            "a.max(b)",
            "a.max(1)",
            "a.mul_add(1.0, b)",
            "f64::sqrt(b)",
            "f64::sqrt(&a)",
            "f32::from_bits(n)",
        ];
        for value in cases {
            let source = format!("fn f(a: f64, b: f32, n: u64) {{\n{value}; }}");
            let line = 2;
            let reason = Reason::Types;
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, Err(Error { line, reason }), "{value}");
        }
    }

    #[test]
    fn when_float_from_with_each_type_then_returns_program_only_for_those_without_loss() {
        let of_both = ["i8", "u8", "i16", "u16", "bool", "f32"];
        let only_of_double = ["i32", "u32", "f64"];
        let of_none = ["i64", "u64", "isize", "usize", "char", "&f32"];
        for argument in of_both.into_iter().chain(only_of_double).chain(of_none) {
            for of in ["f32", "f64"] {
                let source = format!("fn f(a: {argument}) -> {of} {{\n{of}::from(a) }}");
                let program = resolve(&parse(0, &source).unwrap().items.into());
                let is_supported = of_both.contains(&argument)
                    || of == "f64" && only_of_double.contains(&argument);
                let expected = match is_supported {
                    true => Ok(()),
                    false => Err(Error {
                        line: 2,
                        reason: Reason::Meaning {
                            construct: "type of the argument of",
                            name: "from".to_string(),
                        },
                    }),
                };
                assert_eq!(program.map(|_| ()), expected, "{of}::from({argument})");
            }
        }
    }

    #[test]
    fn when_float_from_with_open_number_then_returns_the_type_of_its_later_use() {
        let integers = &["u8", "i16", "i32"][..];
        let cases = [
            ("let a = 3; f64::from(a); let c: u8 = a;", &["u8"][..]),
            ("let a = 3; f32::from(a); let c: i16 = a;", &["i16"]),
            ("let a = 3; f64::from(a);", integers),
            ("let a = 0.5; f64::from(a); let c: f32 = a;", &["f32"]),
            ("let a = 0.5; f64::from(a);", &["f32", "f64"]),
            ("let a = 0.5; f32::from(a);", &["f32"]),
        ];
        for (body, expected) in cases {
            for ty in ["u8", "i16", "i32", "f32", "f64"] {
                let source = format!("fn g(a: &{ty}) {{}} fn f() {{ {body} g(&a); }}");
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(program.is_ok(), expected.contains(&ty), "{body} {ty}");
            }
        }
    }
}
