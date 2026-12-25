use crate::error::{Error, Reason};
use crate::integers::{Declared, Parameter, Returned};
use crate::primitive::Integer;
use crate::program::{Expr, Kind};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Unknown, Value};
use crate::syntax;

impl Inference<'_> {
    pub(super) fn method_of_integer(
        &mut self,
        method: &syntax::Name,
        (receiver, of): (OpenExpr, Unknown),
        arguments: &[syntax::Expr],
    ) -> Result<OpenExpr, Error> {
        let unsupported = |construct| {
            let line = method.line;
            let name = method.text.clone();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let itself = Inferred::Value(Value::OpenInteger(of));
        let declared = Declared::named(&method.text);
        let declared = declared.ok_or_else(|| unsupported("method of an integer"))?;
        let (method, ty) = match (declared, self.unknowns.found(itself)) {
            (Declared::Ord(method), _) => (method, itself),
            (Declared::SignedIntegers(..), Inferred::Value(Value::Integer(integer)))
                if !integer.is_signed() =>
            {
                return Err(unsupported("method of an unsigned integer"));
            }
            (
                Declared::EveryInteger(method, returned)
                | Declared::SignedIntegers(method, returned),
                Inferred::Value(Value::Integer(integer)),
            ) => {
                let returned = match returned {
                    Returned::Itself => Value::Integer(integer),
                    Returned::Unsigned => Value::Integer(integer.unsigned()),
                    Returned::U32 => Value::Integer(Integer::U32),
                    Returned::Bool => Value::Bool,
                };
                (method, Inferred::Value(returned))
            }
            (Declared::EveryInteger(..) | Declared::SignedIntegers(..), _) => {
                return Err(unsupported("method of an integer without a known type"));
            }
        };
        let given = method.given(arguments);
        let given = given.ok_or_else(|| unsupported("number of arguments for"))?;
        let method = given.map(|(parameter, argument)| {
            let expected = match parameter {
                Parameter::Itself => itself,
                Parameter::U32 => Inferred::Value(Value::Integer(Integer::U32)),
            };
            self.typed(argument, expected).map(Box::new)
        });
        let kind = Kind::IntegerMethod {
            of,
            receiver: Box::new(receiver),
            method: method.transposed()?,
        };
        Ok(Expr { ty, kind })
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_method_of_integer_with_each_method_then_returns_program_only_for_the_type_of_rust() {
        let types = [
            "i8", "u8", "i16", "u16", "i32", "u32", "i64", "u64", "isize", "usize", "bool",
        ];
        let cases = [
            ("a.min(1)", "i16"),
            ("a.max(a)", "i16"),
            ("a.clamp(1, a)", "i16"),
            ("a.pow(b)", "i16"),
            ("a.abs_diff(1)", "u16"),
            ("a.div_euclid(a)", "i16"),
            ("a.rem_euclid(3)", "i16"),
            ("a.abs()", "i16"),
            ("a.signum()", "i16"),
            ("a.is_positive()", "bool"),
            ("a.is_negative()", "bool"),
            ("a.count_ones()", "u32"),
            ("a.count_zeros()", "u32"),
            ("a.leading_zeros()", "u32"),
            ("a.trailing_zeros()", "u32"),
            ("r.abs()", "i16"),
            ("m.pow(2)", "i16"),
            ("x.abs_diff(a)", "u16"),
            ("b.abs_diff(1)", "u32"),
            ("5i8.abs_diff(1)", "u8"),
            ("5i64.abs_diff(1)", "u64"),
            ("5isize.abs_diff(1)", "usize"),
            ("5usize.abs_diff(1)", "usize"),
            ("i16::min(a, 1)", "i16"),
            ("i16::pow(a, b)", "i16"),
            ("i64::max(1, 2)", "i64"),
            ("i64::pow(1, 2)", "i64"),
            ("i64::is_positive(1)", "bool"),
            ("i64::MAX", "i64"),
            ("u8::MIN", "u8"),
            ("u8::BITS", "u32"),
            ("{ let c = 5; let d: u64 = c; c.pow(2) }", "u64"),
        ];
        for (value, expected) in cases {
            for ty in types {
                let source = format!(
                    "fn f(a: i16, b: u32, r: &i16, m: &mut i16, x: Box<i16>) -> {ty} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(program.is_ok(), ty == expected, "{value}: {ty}");
            }
        }
    }

    #[test]
    fn when_method_of_integer_with_type_set_by_another_place_then_returns_it() {
        let cases = [
            ("let a = 5; let b = a.min(3); let c: u64 = b;", "a", "u64"),
            ("let a = 5; let b = a.max(3); let c: u64 = a;", "b", "u64"),
            ("let a = 5; let b = 3.min(a); let c: u64 = b;", "a", "u64"),
            ("let a = 5; let b = 3u64; b.max(a);", "a", "u64"),
            ("let a = 5; let b = 3u64; a.max(b);", "a", "u64"),
            ("let a = 5; 7.clamp(3, a).clamp(1, 9u64);", "a", "u64"),
            ("let a = 5; u64::rem_euclid(3, a);", "a", "u64"),
            ("let a = 5; u64::pow(a, 2);", "a", "u64"),
            ("let a = 5; 3u64.pow(a);", "a", "u32"),
            ("let a = 5; 3i64.abs_diff(a);", "a", "i64"),
        ];
        for (body, name, expected) in cases {
            for ty in ["i32", "u32", "i64", "u64"] {
                let source = format!("fn g(a: &{ty}) {{}} fn f() {{ {body} g(&{name}); }}");
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(program.is_ok(), ty == expected, "{body} {name}: {ty}");
            }
        }
    }

    #[test]
    fn when_method_of_integer_with_unsupported_form_then_returns_it_with_its_line() {
        let unknown = "method of an integer without a known type";
        let unsigned = "method of an unsigned integer";
        let reference = "method of a reference or a Box";
        let number = "number of arguments for";
        let cases = [
            ("a\n.unsigned_abs()", "method of an integer", "unsigned_abs"),
            ("let c = 5; c\n.pow(2); let d: u8 = c;", unknown, "pow"),
            ("(-5)\n.abs()", unknown, "abs"),
            ("b\n.abs()", unsigned, "abs"),
            ("\nu8::is_negative(b)", unsigned, "is_negative"),
            ("r\n.min(&a)", reference, "min"),
            ("(&5)\n.max(r)", reference, "max"),
            ("x\n.clamp(x, x)", reference, "clamp"),
            ("a\n.min()", number, "min"),
            ("a\n.abs(1)", number, "abs"),
            ("\ni16::clamp(a, 1)", number, "clamp"),
            ("\ni16::isqrt(a)", "path", "i16::isqrt"),
            ("\ni16::LARGEST", "path", "i16::LARGEST"),
            ("\nf64::MAX", "path", "f64::MAX"),
            ("\ni16::MAX()", "path", "i16::MAX"),
            ("let c =\ni16::min;", "path", "i16::min"),
        ];
        for (body, construct, name) in cases {
            let source = format!("fn f(a: i16, b: u8, r: &i16, x: Box<i16>) {{ {body} }}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_integer_with_argument_of_another_type_then_returns_error() {
        let cases = [
            "a.min(b)",
            "b.pow(a)",
            "a.clamp(1, b)",
            "a.clamp(b, 1)",
            "a.min(&a)",
            "i16::abs(b)",
            "i16::abs(&a)",
        ];
        for value in cases {
            let source = format!("fn f(a: i16, b: u8) {{ {value}; }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_err(), "{value}");
        }
    }
}
