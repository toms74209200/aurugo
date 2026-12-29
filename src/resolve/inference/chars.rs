use crate::chars::{Alone, CharFunction, CharOrByte, Declared, Operand, With};
use crate::error::{Error, Reason};
use crate::primitive::Integer;
use crate::program::{Expr, Kind};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Origin, SlotOf, Value};
use crate::syntax;

impl Inference<'_> {
    pub(super) fn method_of_char(
        &mut self,
        (declared, method): (Declared, &syntax::Name),
        receiver: OpenExpr,
        arguments: &[syntax::Expr],
    ) -> Result<OpenExpr, Error> {
        let (_, itself) = self.unknowns.behind(receiver.ty);
        self.function_of_char((declared, method), receiver, itself, arguments)
    }

    pub(super) fn char_by_path(
        &mut self,
        of: CharOrByte,
        function: &syntax::Name,
        arguments: &[syntax::Expr],
    ) -> Result<Option<OpenExpr>, Error> {
        let itself = match of {
            CharOrByte::Char => Value::Char,
            CharOrByte::Byte => Value::Integer(Integer::U8),
        };
        let name = function.text.as_str();
        if let (CharOrByte::Char, "from", [argument]) = (of, name, arguments) {
            let line = argument.line;
            let argument = self.expr(argument, None)?;
            if let Inferred::Value(Value::Char) = self.unknowns.found(argument.ty) {
                return Ok(None);
            }
            let byte = Inferred::Value(Value::Integer(Integer::U8));
            self.coerce(line, argument.ty, byte)?;
            let ty = Inferred::Value(itself);
            let kind = Kind::Cast(Box::new(argument));
            return Ok(Some(Expr { ty, kind }));
        }
        let (Some(declared), [first, arguments @ ..]) = (Declared::by_path(name, of), arguments)
        else {
            return Ok(None);
        };
        let expected = self.type_of_operand(function.line, declared.first, itself);
        let first = self.typed(first, expected)?;
        let called = self.function_of_char((declared, function), first, itself, arguments)?;
        Ok(Some(called))
    }

    fn type_of_operand(&mut self, line: usize, operand: Operand, itself: Value) -> Inferred {
        let itself = Inferred::Value(itself);
        match operand {
            Operand::Itself => itself,
            Operand::Reference => self.unknowns.reference(line, itself),
            Operand::U32 => Inferred::Value(Value::Integer(Integer::U32)),
        }
    }

    fn function_of_char(
        &mut self,
        (declared, name): (Declared, &syntax::Name),
        first: OpenExpr,
        itself: Value,
        arguments: &[syntax::Expr],
    ) -> Result<OpenExpr, Error> {
        let line = name.line;
        let given = declared.function.given(arguments);
        let given = given.ok_or_else(|| {
            let construct = "number of arguments for";
            let name = name.text.clone();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        })?;
        let function = given.map(|(operand, argument)| {
            let expected = self.type_of_operand(line, operand, itself);
            self.typed(argument, expected).map(Box::new)
        });
        let function = function.transposed()?;
        let option_of = |inference: &mut Self, value| {
            let origin = Origin {
                line,
                of: SlotOf::BuiltIn("Option"),
            };
            let slot = inference
                .unknowns
                .slot(origin, Some(Inferred::Value(value)));
            Value::Option(slot)
        };
        let value = match function {
            CharFunction::Alone(Alone::Is(_) | Alone::IsAscii(_))
            | CharFunction::With(With::IsDigit | With::EqIgnoreAsciiCase, _) => Value::Bool,
            CharFunction::Alone(Alone::ToAscii(_)) => itself,
            CharFunction::Alone(Alone::Length(_)) => Value::USIZE,
            CharFunction::Alone(Alone::FromU32) | CharFunction::With(With::FromDigit, _) => {
                option_of(self, Value::Char)
            }
            CharFunction::With(With::ToDigit, _) => option_of(self, Value::Integer(Integer::U32)),
        };
        let kind = Kind::CharFunction {
            first: Box::new(first),
            function,
        };
        let ty = Inferred::Value(value);
        Ok(Expr { ty, kind })
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_method_of_char_with_each_method_then_returns_program_only_for_the_type_of_rust() {
        let types = [
            "bool",
            "char",
            "u8",
            "usize",
            "u32",
            "u64",
            "Option<u32>",
            "Option<char>",
        ];
        let cases = [
            ("a.is_alphabetic()", "bool"),
            ("a.is_ascii()", "bool"),
            ("a.is_ascii_digit()", "bool"),
            ("a.eq_ignore_ascii_case(r)", "bool"),
            ("a.eq_ignore_ascii_case(&'b')", "bool"),
            ("a.to_ascii_uppercase()", "char"),
            ("a.len_utf8()", "usize"),
            ("a.len_utf16()", "usize"),
            ("a.is_digit(10)", "bool"),
            ("a.to_digit(10)", "Option<u32>"),
            ("b.is_ascii()", "bool"),
            ("b.to_ascii_lowercase()", "u8"),
            ("b.eq_ignore_ascii_case(&b'a')", "bool"),
            ("b'a'.to_ascii_uppercase()", "u8"),
            ("r.to_ascii_uppercase()", "char"),
            ("m.to_ascii_uppercase()", "char"),
            ("x.is_alphabetic()", "bool"),
            ("{ let c = 5; b == c; c.to_ascii_uppercase() }", "u8"),
            ("char::is_alphabetic(a)", "bool"),
            ("char::is_ascii(&a)", "bool"),
            ("char::to_ascii_uppercase(r)", "char"),
            ("char::to_digit(a, 10)", "Option<u32>"),
            ("u8::is_ascii(&b)", "bool"),
            ("u8::to_ascii_uppercase(&5)", "u8"),
            ("char::from_u32(5)", "Option<char>"),
            ("char::from_digit(5, 10)", "Option<char>"),
            ("char::from(b)", "char"),
            ("char::from(5)", "char"),
            ("u32::from(a)", "u32"),
            ("u64::from(a)", "u64"),
            ("char::MAX", "char"),
            ("char::MIN", "char"),
            ("char::REPLACEMENT_CHARACTER", "char"),
            ("Some(a).map(char::is_numeric).unwrap()", "bool"),
            ("Some(5).and_then(char::from_u32)", "Option<char>"),
        ];
        for (value, expected) in cases {
            for ty in types {
                let source = format!(
                    "fn f(a: char, b: u8, r: &char, m: &mut char, x: Box<char>) -> {ty} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(program.is_ok(), ty == expected, "{value}: {ty}");
            }
        }
    }

    #[test]
    fn when_method_of_char_with_unsupported_form_then_returns_it_with_its_line() {
        let number = "number of arguments for";
        let cases = [
            ("a\n.to_uppercase()", "method of a char", "to_uppercase"),
            ("a\n.escape_debug()", "method of a char", "escape_debug"),
            ("b\n.escape_ascii()", "method of an integer", "escape_ascii"),
            (
                "b\n.is_alphabetic()",
                "method of an integer",
                "is_alphabetic",
            ),
            ("n\n.is_ascii()", "method of an integer", "is_ascii"),
            ("a\n.from_u32()", "method of a char", "from_u32"),
            ("a\n.is_alphabetic(1)", number, "is_alphabetic"),
            ("a\n.to_digit()", number, "to_digit"),
            ("\nchar::to_digit(a)", number, "to_digit"),
            (
                "a\n.make_ascii_uppercase(1)",
                "method of a char",
                "make_ascii_uppercase",
            ),
            (
                "'a'\n.make_ascii_uppercase()",
                "target of the method",
                "make_ascii_uppercase",
            ),
            ("\nchar::is_alphabetic()", "path", "char::is_alphabetic"),
            ("\nchar::to_uppercase(a)", "path", "char::to_uppercase"),
            ("\nchar::from(b, b)", "path", "char::from"),
            ("\nchar::from(a)", "path", "char::from"),
            (
                "\nu8::make_ascii_uppercase(&mut b)",
                "path",
                "u8::make_ascii_uppercase",
            ),
            ("\nu8::from_u32(n)", "path", "u8::from_u32"),
            ("\nu8::from_digit(n, 10)", "path", "u8::from_digit"),
            ("\nu8::len_utf8(b)", "path", "u8::len_utf8"),
            ("\nu8::from(true)", "path", "u8::from"),
            ("\nu32::from(b)", "path", "u32::from"),
            ("\nchar::try_from(n)", "path", "char::try_from"),
            ("\nchar::UNICODE_VERSION", "path", "char::UNICODE_VERSION"),
            (
                "\nu8::REPLACEMENT_CHARACTER",
                "path",
                "u8::REPLACEMENT_CHARACTER",
            ),
        ];
        for (body, construct, name) in cases {
            let source = format!("fn f(a: char, mut b: u8, n: u32) {{ {body}; }}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_char_with_value_of_another_type_then_returns_error() {
        let cases = [
            "a.eq_ignore_ascii_case(a)",
            "a.eq_ignore_ascii_case(&b)",
            "b.eq_ignore_ascii_case(&a)",
            "a.to_digit(b)",
            "char::is_alphabetic(b)",
            "char::is_alphabetic(&a)",
            "char::is_ascii(a)",
            "u8::is_ascii(&a)",
            "char::from_u32(b)",
            "char::from(n)",
        ];
        for value in cases {
            let source = format!("fn f(a: char, b: u8, n: u32) {{\n{value}; }}");
            let line = 2;
            let reason = Reason::Types;
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, Err(Error { line, reason }), "{value}");
        }
    }
}
