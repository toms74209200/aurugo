use crate::parse::combinator::{Failure, Parsed, Parser};
use crate::parse::input::Input;
use crate::syntax::{Integer, Name};

const KEYWORDS: [&str; 38] = [
    "Self", "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

const SUFFIXES: [&str; 12] = [
    "i128", "i16", "i32", "i64", "i8", "isize", "u128", "u16", "u32", "u64", "u8", "usize",
];

const RADIXES: [(&str, u32); 3] = [("0x", 16), ("0o", 8), ("0b", 2)];

fn word_length(text: &str) -> usize {
    text.find(|c: char| !c.is_alphanumeric() && c != '_')
        .unwrap_or(text.len())
}

pub(crate) fn symbol<'a>(symbol: &'static str) -> impl Parser<'a, ()> {
    move |input: Input<'a>| {
        if input.text().starts_with(symbol) {
            let (_, rest) = input.split_token(symbol.len());
            Ok(((), rest))
        } else {
            Err(Failure {
                at: input,
                expected: symbol,
            })
        }
    }
}

pub(crate) fn keyword<'a>(keyword: &'static str) -> impl Parser<'a, ()> {
    move |input: Input<'a>| {
        let (word, rest) = input.split_token(word_length(input.text()));
        if word == keyword {
            Ok(((), rest))
        } else {
            Err(Failure {
                at: input,
                expected: keyword,
            })
        }
    }
}

pub(crate) fn name(input: Input<'_>) -> Parsed<'_, Name> {
    let raw = if input.text().starts_with("r#") { 2 } else { 0 };
    let length = word_length(&input.text()[raw..]);
    let (token, rest) = input.split_token(raw + length);
    let text = &token[raw..];
    let starts_name = text.starts_with(|c: char| c.is_alphabetic() || c == '_');
    let reserved = raw == 0 && KEYWORDS.contains(&text);
    if starts_name && !reserved && text != "_" {
        let name = Name {
            line: input.line(),
            text: text.to_string(),
        };
        Ok((name, rest))
    } else {
        Err(Failure {
            at: input,
            expected: "a name",
        })
    }
}

pub(crate) fn integer(input: Input<'_>) -> Parsed<'_, Integer> {
    let (token, rest) = input.split_token(word_length(input.text()));
    let suffix = SUFFIXES
        .into_iter()
        .find(|suffix| token.starts_with(|c: char| c.is_ascii_digit()) && token.ends_with(suffix));
    let number = &token[..token.len() - suffix.map_or(0, str::len)];
    let (digits, radix) = RADIXES
        .into_iter()
        .find_map(|(prefix, radix)| Some((number.strip_prefix(prefix)?, radix)))
        .unwrap_or((number, 10));
    let value = u128::from_str_radix(&digits.replace('_', ""), radix);
    match value {
        Ok(value) if token.starts_with(|c: char| c.is_ascii_digit()) => {
            Ok((Integer { value, suffix }, rest))
        }
        _ => Err(Failure {
            at: input,
            expected: "an integer",
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_keyword_with_words_then_returns_whole_word_match() {
        for (text, matched) in [("fn f", true), ("fnord", false), ("f", false)] {
            assert_eq!(keyword("fn")(Input::new(text)).is_ok(), matched, "{text}");
        }
    }

    #[test]
    fn when_name_with_words_then_returns_names_only() {
        let cases = [
            ("a_1 b", Some("a_1")),
            ("_a", Some("_a")),
            ("r#type", Some("type")),
            ("値", Some("値")),
            ("type", None),
            ("_", None),
            ("1a", None),
            ("+", None),
        ];
        for (text, expected) in cases {
            let parsed = name(Input::new(text)).ok();
            assert_eq!(
                parsed.map(|(name, _)| name.text).as_deref(),
                expected,
                "{text}"
            );
        }
    }

    #[test]
    fn when_integer_with_literals_then_returns_value_with_suffix() {
        let cases = [
            ("1_000", Some((1000, None))),
            ("0x1Fu8", Some((31, Some("u8")))),
            ("0b101", Some((5, None))),
            ("0o17", Some((15, None))),
            ("7usize", Some((7, Some("usize")))),
            ("1f32", None),
            ("1e5", None),
            ("i32", None),
            ("_1", None),
            ("340282366920938463463374607431768211456", None),
        ];
        for (text, expected) in cases {
            let parsed = integer(Input::new(text)).ok();
            let seen = parsed.map(|(integer, _)| (integer.value, integer.suffix));
            assert_eq!(seen, expected, "{text}");
        }
    }
}
