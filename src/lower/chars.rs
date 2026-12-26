use crate::chars::{Alone, AsciiClass, Case, CharFunction, Class, Encoding, With};
use crate::go;
use crate::lower::{Lifted, Lowering, ty, type_argument};
use crate::names::HelperName;
use crate::primitive::{Integer, Operator, Ordering};
use crate::program::{Expr, Type};

pub(super) fn to_ascii(case: Case) -> HelperName {
    match case {
        Case::Upper => HelperName::ToAsciiUppercase,
        Case::Lower => HelperName::ToAsciiLowercase,
    }
}

impl Lowering<'_, '_> {
    pub(super) fn function_of_char(
        &mut self,
        first: &Expr<Type>,
        function: &CharFunction<Box<Expr<Type>>>,
    ) -> Lifted {
        match function.borrowed() {
            CharFunction::Alone(function) => {
                let Lifted { before, value } = self.value(first);
                let value = self.of_one_char(&first.ty, function, value);
                Lifted { before, value }
            }
            CharFunction::With(function, argument) => {
                let (before, operands) = self.pair(first, argument);
                let value = match function {
                    With::IsDigit => self.helped(HelperName::IsDigit, None, operands.into()),
                    With::ToDigit => self.helped(HelperName::ToDigit, None, operands.into()),
                    With::FromDigit => self.helped(HelperName::FromDigit, None, operands.into()),
                    With::EqIgnoreAsciiCase => {
                        self.of_ascii(HelperName::EqualIgnoringAsciiCase, &first.ty, operands)
                    }
                };
                Lifted { before, value }
            }
        }
    }

    pub(super) fn unicode(&mut self, function: go::UnicodeFunction, value: go::Expr) -> go::Expr {
        self.support.packages.insert(function.package());
        go::Expr::Call {
            callee: go::Callee::Unicode(function),
            arguments: vec![value],
        }
    }

    fn of_ascii<const N: usize>(
        &mut self,
        helper: HelperName,
        of: &Type,
        operands: [go::Expr; N],
    ) -> go::Expr {
        let type_argument = type_argument(&ty(self.support.named, of), &operands);
        self.helped(helper, type_argument, operands.into())
    }

    fn of_one_char(&mut self, of: &Type, function: Alone, value: go::Expr) -> go::Expr {
        match function {
            Alone::Is(class) => {
                let helper = match class {
                    Class::Alphabetic => HelperName::IsAlphabetic,
                    Class::Numeric => HelperName::IsNumeric,
                    Class::Alphanumeric => HelperName::IsAlphanumeric,
                    Class::Whitespace => HelperName::IsWhitespace,
                    Class::Uppercase => HelperName::IsUppercase,
                    Class::Lowercase => HelperName::IsLowercase,
                    Class::Control => return self.unicode(go::UnicodeFunction::IsControl, value),
                };
                self.helped(helper, None, vec![value])
            }
            Alone::IsAscii(class) => {
                let helper = match class {
                    AsciiClass::Any => {
                        return go::Expr::Binary {
                            operator: Operator::Ordering(Ordering::LessEqual),
                            left: Box::new(value),
                            right: Box::new(go::Expr::Byte(0x7f)),
                        };
                    }
                    AsciiClass::Alphabetic => HelperName::IsAsciiAlphabetic,
                    AsciiClass::Uppercase => HelperName::IsAsciiUppercase,
                    AsciiClass::Lowercase => HelperName::IsAsciiLowercase,
                    AsciiClass::Alphanumeric => HelperName::IsAsciiAlphanumeric,
                    AsciiClass::Digit => HelperName::IsAsciiDigit,
                    AsciiClass::HexDigit => HelperName::IsAsciiHexDigit,
                    AsciiClass::Punctuation => HelperName::IsAsciiPunctuation,
                    AsciiClass::Graphic => HelperName::IsAsciiGraphic,
                    AsciiClass::Whitespace => HelperName::IsAsciiWhitespace,
                    AsciiClass::Control => HelperName::IsAsciiControl,
                };
                self.of_ascii(helper, of, [value])
            }
            Alone::ToAscii(case) => self.of_ascii(to_ascii(case), of, [value]),
            Alone::Length(encoding) => {
                let function = match encoding {
                    Encoding::Utf8 => go::UnicodeFunction::LengthInUtf8,
                    Encoding::Utf16 => go::UnicodeFunction::LengthInUtf16,
                };
                go::Expr::Call {
                    callee: go::Callee::Conversion(go::Type::Integer(Integer::Usize)),
                    arguments: vec![self.unicode(function, value)],
                }
            }
            Alone::FromU32 => self.helped(HelperName::RuneFrom, None, vec![value]),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_function_of_char_with_each_function_then_returns_the_operation_of_go() {
        let cases = [
            ("bool", "a.is_alphabetic()", "isAlphabetic(a)"),
            ("bool", "a.is_numeric()", "isNumeric(a)"),
            ("bool", "a.is_alphanumeric()", "isAlphanumeric(a)"),
            ("bool", "a.is_whitespace()", "isWhitespace(a)"),
            ("bool", "a.is_uppercase()", "isUppercase(a)"),
            ("bool", "a.is_lowercase()", "isLowercase(a)"),
            ("bool", "a.is_control()", "unicode.IsControl(a)"),
            ("bool", "a.is_ascii()", "a <= '\\x7f'"),
            ("bool", "b.is_ascii()", "b <= '\\x7f'"),
            ("bool", "a.is_ascii_alphabetic()", "isASCIIAlphabetic(a)"),
            ("bool", "a.is_ascii_uppercase()", "isASCIIUppercase(a)"),
            ("bool", "a.is_ascii_lowercase()", "isASCIILowercase(a)"),
            (
                "bool",
                "a.is_ascii_alphanumeric()",
                "isASCIIAlphanumeric(a)",
            ),
            ("bool", "b.is_ascii_digit()", "isASCIIDigit(b)"),
            ("bool", "b.is_ascii_hexdigit()", "isASCIIHexDigit(b)"),
            ("bool", "b.is_ascii_punctuation()", "isASCIIPunctuation(b)"),
            ("bool", "b.is_ascii_graphic()", "isASCIIGraphic(b)"),
            ("bool", "b.is_ascii_whitespace()", "isASCIIWhitespace(b)"),
            ("bool", "b.is_ascii_control()", "isASCIIControl(b)"),
            ("bool", "b'a'.is_ascii_digit()", "isASCIIDigit[uint8]('a')"),
            ("bool", "'a'.is_ascii_digit()", "isASCIIDigit('a')"),
            ("char", "a.to_ascii_uppercase()", "toASCIIUppercase(a)"),
            ("u8", "b.to_ascii_lowercase()", "toASCIILowercase(b)"),
            (
                "u8",
                "b'a'.to_ascii_lowercase()",
                "toASCIILowercase[uint8]('a')",
            ),
            (
                "bool",
                "a.eq_ignore_ascii_case(&'a')",
                "equalIgnoringASCIICase(a, 'a')",
            ),
            (
                "bool",
                "b'a'.eq_ignore_ascii_case(&b)",
                "equalIgnoringASCIICase('a', b)",
            ),
            (
                "bool",
                "b'a'.eq_ignore_ascii_case(&98)",
                "equalIgnoringASCIICase[uint8]('a', 98)",
            ),
            ("usize", "a.len_utf8()", "uint(utf8.RuneLen(a))"),
            ("usize", "a.len_utf16()", "uint(utf16.RuneLen(a))"),
            ("bool", "a.is_digit(16)", "isDigit(a, 16)"),
            ("Option<u32>", "a.to_digit(n)", "toDigit(a, n)"),
            ("Option<char>", "char::from_u32(n)", "runeFrom(n)"),
            ("Option<char>", "char::from_digit(5, n)", "fromDigit(5, n)"),
            ("char", "char::from(b)", "rune(b)"),
            ("u32", "u32::from(a)", "uint32(a)"),
            ("u64", "u64::from('a')", "uint64('a')"),
            ("char", "char::MIN", "'\\u0000'"),
            ("char", "char::REPLACEMENT_CHARACTER", "'\u{fffd}'"),
        ];
        for (ty, value, expected) in cases {
            let source = format!("fn f(a: char, b: u8, n: u32) -> {ty} {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(&format!("\treturn {expected}\n")), "{file}");
        }
    }

    #[test]
    fn when_function_of_char_with_function_of_a_package_then_returns_its_import() {
        let cases = [
            ("a.is_control();", "\"unicode\""),
            ("a.len_utf8();", "\"unicode/utf8\""),
            ("a.len_utf16();", "\"unicode/utf16\""),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: char) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(&format!("\nimport {expected}\n")), "{file}");
        }
    }

    #[test]
    fn when_function_of_char_with_helper_then_returns_the_files_it_needs() {
        let cases = [
            (
                "a.is_alphanumeric();",
                "isAlphabetic isNumeric isAlphanumeric isInRanges alphabeticRunes numericRunes",
            ),
            (
                "a.is_whitespace();",
                "isWhitespace isInRanges whitespaceRunes",
            ),
            ("a.is_uppercase();", "isUppercase isInRanges uppercaseRunes"),
            ("a.is_lowercase();", "isLowercase isInRanges lowercaseRunes"),
            (
                "a.is_ascii_punctuation();",
                "isASCIIAlphabetic isASCIIUppercase isASCIILowercase isASCIIAlphanumeric isASCIIDigit isASCIIPunctuation isASCIIGraphic",
            ),
            (
                "a.to_ascii_uppercase();",
                "isASCIILowercase toASCIIUppercase",
            ),
            (
                "a.eq_ignore_ascii_case(&a);",
                "isASCIIUppercase toASCIILowercase equalIgnoringASCIICase",
            ),
            ("a.is_digit(10);", "isDigit"),
            ("a.to_digit(10);", "Option isDigit toDigit"),
            ("char::from_digit(1, 10);", "Option fromDigit"),
            ("char::from_u32(1);", "Option runeFrom"),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: char) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let shared = lower(&package, &program).shared;
            let shared: Vec<String> = shared.iter().map(ToString::to_string).collect();
            assert_eq!(shared.join(" "), expected, "{body}");
        }
    }

    #[test]
    fn when_function_of_char_with_change_in_an_operand_then_returns_values_stored_before() {
        let cases = [
            (
                "a.is_digit({ a = 'b'; 1 })",
                "\t}\n\treturn isDigit(value2, value)\n",
            ),
            (
                "a == 'b' && a.is_digit({ a = 'b'; 1 })",
                "\tif a == 'b' {\n",
            ),
            (
                "a == 'b' && (if a == 'c' { 'd' } else { a }).is_ascii()",
                "\tif a == 'b' {\n",
            ),
        ];
        for (value, expected) in cases {
            let source = format!("fn f(mut a: char) -> bool {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{file}");
        }
    }
}
