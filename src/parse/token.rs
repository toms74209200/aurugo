use crate::error::{Error, Reason};
use crate::parse::combinator::{
    Failure, Input, Parsed, Parser, Unexpected, either, nested, refused, sequence, token,
};
use crate::parse::lexer::{Kind, Token};
use crate::syntax;

const A_NAME_IN_GO: &str = "a name of letters and digits that Go allows";

impl Failure {
    pub(crate) fn among(self, tokens: &[Token<'_>], end: (usize, &str)) -> Error {
        let unexpected = match self {
            Failure::Declined(unexpected) | Failure::Refused(unexpected) => unexpected,
            Failure::Inside(error) => return error,
        };
        let (line_of_end, end) = end;
        let found = tokens.get(tokens.len() - unexpected.unread);
        let line = found.map_or(line_of_end, |token| token.line);
        let expected = unexpected.expected;
        let found = match found.map(|token| token.text.lines().next().unwrap_or_default()) {
            None => end,
            Some("") => "end of line",
            Some(text) => text,
        };
        let found = found.to_string();
        Error {
            line,
            reason: Reason::Syntax { found, expected },
        }
    }
}

pub(crate) fn symbol<'a>(symbol: &'static str) -> impl Parser<'a, ()> {
    token(symbol, move |token| {
        (token.kind == Kind::Symbol && token.text == symbol).then_some(())
    })
}

pub(crate) fn keyword<'a>(keyword: &'static str) -> impl Parser<'a, ()> {
    token(keyword, move |token| {
        (token.kind == Kind::Keyword && token.text == keyword).then_some(())
    })
}

pub(crate) fn word<'a>(word: &'static str) -> impl Parser<'a, ()> {
    token(word, move |token| {
        (matches!(token.kind, Kind::Name(_)) && token.text == word).then_some(())
    })
}

pub(crate) fn name(input: Input<'_>) -> Parsed<'_, syntax::Name> {
    let name = token("a name", |token| match &token.kind {
        Kind::Name(text) => Some(syntax::Name {
            line: token.line,
            text: text.to_string(),
        }),
        _ => None,
    });
    let not_in_go = token("a name", |token| {
        (token.kind == Kind::NotInGo).then_some(())
    });
    either((refused(A_NAME_IN_GO, not_in_go), name))(input)
}

pub(crate) fn inner_attribute(input: Input<'_>) -> Parsed<'_, ()> {
    let start = token("#!", |token| {
        (token.kind == Kind::InnerAttribute).then_some(())
    });
    start(input)
}

pub(crate) fn keyword_among<'a>(keywords: &'static [&'static str]) -> impl Parser<'a, ()> {
    token("a keyword", |token| {
        (token.kind == Kind::Keyword && keywords.contains(&token.text)).then_some(())
    })
}

fn keyword_as_name<'a>(keywords: &'static [&'static str]) -> impl Parser<'a, syntax::Name> {
    token("a name", |token| {
        let is_name = token.kind == Kind::Keyword && keywords.contains(&token.text);
        is_name.then(|| syntax::Name {
            line: token.line,
            text: token.text.to_string(),
        })
    })
}

pub(crate) fn own(input: Input<'_>) -> Parsed<'_, syntax::Name> {
    keyword_as_name(&["Self", "self", "crate", "super"])(input)
}

pub(crate) fn outer(input: Input<'_>) -> Parsed<'_, syntax::Name> {
    keyword_as_name(&["super"])(input)
}

pub(crate) const BRACKETS: [&str; 6] = ["(", ")", "[", "]", "{", "}"];

pub(crate) fn other_than<'a>(symbols: &'static [&'static str]) -> impl Parser<'a, ()> {
    token("another token", |token| {
        (token.kind != Kind::Symbol || !symbols.contains(&token.text)).then_some(())
    })
}

pub(crate) fn integer(input: Input<'_>) -> Parsed<'_, (u128, Option<String>)> {
    let integer = token("an integer", |token| match &token.kind {
        Kind::Integer { magnitude, suffix } => Some((*magnitude, suffix.map(str::to_string))),
        _ => None,
    });
    integer(input)
}

pub(crate) fn float(input: Input<'_>) -> Parsed<'_, syntax::Float> {
    let float = token("a float", |token| match &token.kind {
        Kind::Float { value, suffix } => Some(syntax::Float {
            written: token.text.to_string(),
            value: value.clone(),
            suffix: suffix.map(str::to_string),
        }),
        _ => None,
    });
    float(input)
}

pub(crate) fn position(input: Input<'_>) -> Parsed<'_, syntax::Name> {
    let position = token("a position", |token| {
        matches!(token.kind, Kind::Integer { .. }).then(|| syntax::Name {
            line: token.line,
            text: token.text.to_string(),
        })
    });
    position(input)
}

pub(crate) fn character(input: Input<'_>) -> Parsed<'_, char> {
    let character = token("a character", |token| match token.kind {
        Kind::Character(character) => Some(character),
        _ => None,
    });
    character(input)
}

pub(crate) fn byte(input: Input<'_>) -> Parsed<'_, u8> {
    let byte = token("a byte", |token| match token.kind {
        Kind::Byte(byte) => Some(byte),
        _ => None,
    });
    byte(input)
}

pub(crate) fn string(input: Input<'_>) -> Parsed<'_, String> {
    let string = token("a string", |token| match &token.kind {
        Kind::Text(text) => Some(text.value.clone()),
        _ => None,
    });
    string(input)
}

pub(crate) fn lifetime(input: Input<'_>) -> Parsed<'_, ()> {
    let lifetime = token("a lifetime", |token| {
        matches!(token.kind, Kind::Lifetime(_)).then_some(())
    });
    lifetime(input)
}

pub(crate) fn label(input: Input<'_>) -> Parsed<'_, syntax::Name> {
    let label = token("a label", |token| match &token.kind {
        Kind::Lifetime(Ok(text)) => Some(syntax::Name {
            line: token.line,
            text: text.to_string(),
        }),
        _ => None,
    });
    let not_in_go = token("a label", |token| {
        matches!(token.kind, Kind::Lifetime(Err(_))).then_some(())
    });
    either((refused(A_NAME_IN_GO, not_in_go), label))(input)
}

pub(crate) fn line(input: Input<'_>) -> Parsed<'_, usize> {
    match input.tokens {
        [next, ..] => Ok((next.line, input)),
        [] => Err(Failure::Declined(Unexpected {
            unread: 0,
            expected: "a token",
        })),
    }
}

pub(crate) fn end(input: Input<'_>) -> Parsed<'_, ()> {
    match input.tokens {
        [] => Ok(((), input)),
        unread => Err(Failure::Declined(Unexpected {
            unread: unread.len(),
            expected: "the end of the file",
        })),
    }
}

pub(crate) fn closing(input: Input<'_>) -> Parsed<'_, ()> {
    let closing = token(">", |token| {
        (token.kind == Kind::Symbol && token.text.starts_with('>')).then_some(())
    });
    closing(input)
}

pub(crate) fn enclosed<'a, T>(
    open: &'static str,
    inside: impl Parser<'a, T>,
    close: &'static str,
) -> impl Parser<'a, T> {
    sequence(
        (symbol(open), nested(inside), symbol(close)),
        |(_, value, _)| value,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::lexer::lex;

    #[test]
    fn when_symbol_with_tokens_then_returns_whether_it_is_first() {
        for (source, matched) in [("< a", true), ("<= a", false), ("a <", false), ("", false)] {
            let tokens = lex(source);
            assert_eq!(
                symbol("<")(Input::new(&tokens)).is_ok(),
                matched,
                "{source}"
            );
        }
    }

    #[test]
    fn when_keyword_with_words_then_returns_whether_it_is_first() {
        for (source, matched) in [("fn f", true), ("fnord", false), ("r#fn", false)] {
            let tokens = lex(source);
            assert_eq!(
                keyword("fn")(Input::new(&tokens)).is_ok(),
                matched,
                "{source}"
            );
        }
    }

    #[test]
    fn when_keyword_among_with_words_then_returns_whether_one_is_first() {
        for (source, matched) in [
            ("fn f", true),
            ("mod f", true),
            ("use", false),
            ("r#fn", false),
        ] {
            let tokens = lex(source);
            let is_first = keyword_among(&["mod", "fn"])(Input::new(&tokens)).is_ok();
            assert_eq!(is_first, matched, "{source}");
        }
    }

    #[test]
    fn when_other_than_with_tokens_then_returns_whether_the_first_is_none_of_the_symbols() {
        for (source, matched) in [
            ("(", false),
            (";", false),
            (")", true),
            ("a", true),
            ("", false),
        ] {
            let tokens = lex(source);
            let is_first = other_than(&["(", ";"])(Input::new(&tokens)).is_ok();
            assert_eq!(is_first, matched, "{source}");
        }
    }

    #[test]
    fn when_word_with_names_then_returns_whether_it_is_first() {
        for (source, matched) in [("derive(", true), ("derived", false), ("r#derive", false)] {
            let tokens = lex(source);
            assert_eq!(
                word("derive")(Input::new(&tokens)).is_ok(),
                matched,
                "{source}"
            );
        }
    }

    #[test]
    fn when_name_with_tokens_then_returns_name_at_its_line() {
        let cases = [("\nr#type", Some((2, "type"))), ("type", None), ("1", None)];
        for (source, expected) in cases {
            let tokens = lex(source);
            let name = name(Input::new(&tokens)).ok().map(|(name, _)| name);
            let expected = expected.map(|(line, text)| syntax::Name {
                line,
                text: text.to_string(),
            });
            assert_eq!(name, expected, "{source}");
        }
    }

    #[test]
    fn when_integer_with_tokens_then_returns_magnitude_with_suffix() {
        let cases = [
            ("7u8", Some((7, Some("u8")))),
            ("7", Some((7, None))),
            ("a", None),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let integer = integer(Input::new(&tokens))
                .ok()
                .map(|(integer, _)| integer);
            let expected =
                expected.map(|(magnitude, suffix)| (magnitude, suffix.map(str::to_string)));
            assert_eq!(integer, expected, "{source}");
        }
    }

    #[test]
    fn when_character_with_tokens_then_returns_its_value() {
        let cases = [("'\\n'", Some('\n')), ("'a", None), ("b'a'", None)];
        for (source, expected) in cases {
            let tokens = lex(source);
            let character = character(Input::new(&tokens));
            let character = character.ok().map(|(character, _)| character);
            assert_eq!(character, expected, "{source}");
        }
    }

    #[test]
    fn when_byte_with_tokens_then_returns_its_value() {
        let cases = [("b'\\n'", Some(b'\n')), ("'a'", None), ("b", None)];
        for (source, expected) in cases {
            let tokens = lex(source);
            let byte = byte(Input::new(&tokens)).ok().map(|(byte, _)| byte);
            assert_eq!(byte, expected, "{source}");
        }
    }

    #[test]
    fn when_string_with_tokens_then_returns_its_value() {
        let cases = [(r#""a\n""#, Some("a\n")), ("a", None), (r#"b"a""#, None)];
        for (source, expected) in cases {
            let tokens = lex(source);
            let string = string(Input::new(&tokens)).ok().map(|(string, _)| string);
            assert_eq!(string.as_deref(), expected, "{source}");
        }
    }

    #[test]
    fn when_lifetime_with_tokens_then_returns_whether_it_is_first() {
        for (source, matched) in [
            ("'static str", true),
            ("'की str", true),
            ("'a'", false),
            ("a", false),
        ] {
            let tokens = lex(source);
            assert_eq!(lifetime(Input::new(&tokens)).is_ok(), matched, "{source}");
        }
    }

    #[test]
    fn when_label_with_tokens_then_returns_its_name_without_the_apostrophe() {
        for (source, expected) in [
            ("'a1: loop", Some("a1")),
            ("'é: loop", Some("é")),
            ("'की: loop", None),
            ("a", None),
        ] {
            let tokens = lex(source);
            let label = label(Input::new(&tokens)).ok().map(|(label, _)| label.text);
            assert_eq!(label.as_deref(), expected, "{source}");
        }
    }

    #[test]
    fn when_line_with_tokens_then_returns_line_of_the_next() {
        for (source, expected) in [("\n\na", Some(3)), ("", None)] {
            let tokens = lex(source);
            let line = line(Input::new(&tokens)).ok().map(|(line, _)| line);
            assert_eq!(line, expected, "{source:?}");
        }
    }

    #[test]
    fn when_end_with_tokens_then_returns_whether_none_is_left() {
        for (source, matched) in [("", true), ("// a", true), ("a", false)] {
            let tokens = lex(source);
            assert_eq!(end(Input::new(&tokens)).is_ok(), matched, "{source}");
        }
    }

    #[test]
    fn when_enclosed_with_brackets_then_returns_value_between_them() {
        for (source, expected) in [("(7)", true), ("7", false), ("(7", false), ("()", false)] {
            let tokens = lex(source);
            let parser = enclosed("(", integer, ")");
            let value = parser(Input::new(&tokens)).ok().map(|(value, _)| value);
            assert_eq!(value, expected.then_some((7, None)), "{source}");
        }
    }
}
