use std::convert::Infallible;

use crate::method::Method;

pub(crate) fn constant_of_char(name: &str) -> Option<char> {
    match name {
        "MIN" => Some(char::MIN),
        "MAX" => Some(char::MAX),
        "REPLACEMENT_CHARACTER" => Some(char::REPLACEMENT_CHARACTER),
        _ => None,
    }
}

pub(crate) type CharFunction<A> = Method<Alone, With, Infallible, A>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Alone {
    Is(Class),
    IsAscii(AsciiClass),
    ToAscii(Case),
    Length(Encoding),
    FromU32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Class {
    Alphabetic,
    Numeric,
    Alphanumeric,
    Whitespace,
    Uppercase,
    Lowercase,
    Control,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum AsciiClass {
    Any,
    Alphabetic,
    Uppercase,
    Lowercase,
    Alphanumeric,
    Digit,
    HexDigit,
    Punctuation,
    Graphic,
    Whitespace,
    Control,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Case {
    Upper,
    Lower,
}

impl Case {
    pub(crate) fn made(name: &str) -> Option<Self> {
        match name {
            "make_ascii_uppercase" => Some(Case::Upper),
            "make_ascii_lowercase" => Some(Case::Lower),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Encoding {
    Utf8,
    Utf16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum With {
    IsDigit,
    ToDigit,
    FromDigit,
    EqIgnoreAsciiCase,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum CharOrByte {
    Char,
    Byte,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Operand {
    Itself,
    Reference,
    U32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Declared {
    pub(crate) first: Operand,
    pub(crate) function: CharFunction<Operand>,
}

impl CharOrByte {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "char" => Some(CharOrByte::Char),
            "u8" => Some(CharOrByte::Byte),
            _ => None,
        }
    }
}

impl Declared {
    pub(crate) fn method(name: &str, of: CharOrByte) -> Option<Self> {
        let by_reference = |method| Declared {
            first: Operand::Reference,
            function: CharFunction::Alone(method),
        };
        let is_ascii = |class| by_reference(Alone::IsAscii(class));
        let of_char = |first, function| match of {
            CharOrByte::Char => Some(Declared { first, function }),
            CharOrByte::Byte => None,
        };
        let alone = |method| of_char(Operand::Itself, CharFunction::Alone(method));
        let is = |class| alone(Alone::Is(class));
        let digit = |method| of_char(Operand::Itself, CharFunction::With(method, Operand::U32));
        Some(match name {
            "is_ascii" => is_ascii(AsciiClass::Any),
            "is_ascii_alphabetic" => is_ascii(AsciiClass::Alphabetic),
            "is_ascii_uppercase" => is_ascii(AsciiClass::Uppercase),
            "is_ascii_lowercase" => is_ascii(AsciiClass::Lowercase),
            "is_ascii_alphanumeric" => is_ascii(AsciiClass::Alphanumeric),
            "is_ascii_digit" => is_ascii(AsciiClass::Digit),
            "is_ascii_hexdigit" => is_ascii(AsciiClass::HexDigit),
            "is_ascii_punctuation" => is_ascii(AsciiClass::Punctuation),
            "is_ascii_graphic" => is_ascii(AsciiClass::Graphic),
            "is_ascii_whitespace" => is_ascii(AsciiClass::Whitespace),
            "is_ascii_control" => is_ascii(AsciiClass::Control),
            "to_ascii_uppercase" => by_reference(Alone::ToAscii(Case::Upper)),
            "to_ascii_lowercase" => by_reference(Alone::ToAscii(Case::Lower)),
            "eq_ignore_ascii_case" => Declared {
                first: Operand::Reference,
                function: CharFunction::With(With::EqIgnoreAsciiCase, Operand::Reference),
            },
            "is_alphabetic" => return is(Class::Alphabetic),
            "is_numeric" => return is(Class::Numeric),
            "is_alphanumeric" => return is(Class::Alphanumeric),
            "is_whitespace" => return is(Class::Whitespace),
            "is_uppercase" => return is(Class::Uppercase),
            "is_lowercase" => return is(Class::Lowercase),
            "is_control" => return is(Class::Control),
            "len_utf8" => return alone(Alone::Length(Encoding::Utf8)),
            "len_utf16" => return alone(Alone::Length(Encoding::Utf16)),
            "is_digit" => return digit(With::IsDigit),
            "to_digit" => return digit(With::ToDigit),
            _ => return None,
        })
    }

    pub(crate) fn by_path(name: &str, of: CharOrByte) -> Option<Self> {
        let function = match (name, of) {
            ("from_u32", CharOrByte::Char) => CharFunction::Alone(Alone::FromU32),
            ("from_digit", CharOrByte::Char) => CharFunction::With(With::FromDigit, Operand::U32),
            _ => return Declared::method(name, of),
        };
        let first = Operand::U32;
        Some(Declared { first, function })
    }
}
