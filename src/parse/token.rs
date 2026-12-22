use crate::parse::combinator::{Failure, Input, Parsed, Parser, token};
use crate::parse::lexer::Kind;
use crate::syntax;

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

pub(crate) fn name(input: Input<'_>) -> Parsed<'_, syntax::Name> {
    let name = token("a name", |token| match token.kind {
        Kind::Name(text) => Some(syntax::Name {
            line: token.line,
            text: text.to_string(),
        }),
        _ => None,
    });
    name(input)
}

pub(crate) fn integer(input: Input<'_>) -> Parsed<'_, syntax::Kind> {
    let integer = token("an integer", |token| match token.kind {
        Kind::Integer { magnitude, suffix } => Some(syntax::Kind::Integer {
            magnitude,
            suffix: suffix.map(str::to_string),
        }),
        _ => None,
    });
    integer(input)
}

pub(crate) fn line(input: Input<'_>) -> Parsed<'_, usize> {
    match input.tokens {
        [next, ..] => Ok((next.line, input)),
        [] => Err(Failure {
            unread: 0,
            expected: "a token",
        }),
    }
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
            let expected = expected.map(|(magnitude, suffix)| syntax::Kind::Integer {
                magnitude,
                suffix: suffix.map(str::to_string),
            });
            assert_eq!(integer, expected, "{source}");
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
}
