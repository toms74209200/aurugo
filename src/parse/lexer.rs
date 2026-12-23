use crate::parse::quoted::quoted;

#[derive(Debug, PartialEq)]
pub(crate) struct Token<'a> {
    pub(crate) line: usize,
    pub(crate) text: &'a str,
    pub(crate) kind: Kind<'a>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Kind<'a> {
    Name(&'a str),
    Integer {
        magnitude: u128,
        suffix: Option<&'a str>,
    },
    Text(String),
    Lifetime(&'a str),
    Keyword,
    Symbol,
    Unknown,
}

const KEYWORDS: [&str; 39] = [
    "_", "Self", "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
    "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
    "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while",
];

const SYMBOLS: [&str; 42] = [
    "+=", "-=", "*=", "/=", "%=", "<<=", "&=", "|=", "^=", "->", "=>", "::", "..=", "..", "==",
    "!=", "<=", "&&", "||", "(", ")", "{", "}", ",", ":", ";", "=", "<", ">", "!", "+", "-", "*",
    "/", "%", "&", "|", ".", "?", "#", "[", "]",
];

const RADIXES: [(&str, u32); 3] = [("0x", 16), ("0o", 8), ("0b", 2)];

pub(crate) fn lex(source: &str) -> Vec<Token<'_>> {
    let start = Rest {
        line: 1,
        text: source,
    };
    let tokens = std::iter::successors(start.token(), |(_, rest)| rest.token());
    tokens.map(|(token, _)| token).collect()
}

#[derive(Clone, Copy)]
struct Rest<'a> {
    line: usize,
    text: &'a str,
}

impl<'a> Rest<'a> {
    fn token(self) -> Option<(Token<'a>, Self)> {
        let trivia = std::iter::successors(Some(self), |rest| {
            Some(rest.after(trivia_length(rest.text)?))
        });
        let start = trivia.last()?;
        let (kind, text) = first_kind(start.text)?;
        let token = Token {
            line: start.line,
            text,
            kind,
        };
        Some((token, start.after(text.len())))
    }

    fn after(self, length: usize) -> Self {
        let (passed, text) = self.text.split_at(length);
        let line = self.line + passed.matches('\n').count();
        Rest { line, text }
    }
}

fn trivia_length(text: &str) -> Option<usize> {
    let space = text.len() - text.trim_start().len();
    if space > 0 {
        return Some(space);
    }
    if text.starts_with("//") {
        return Some(text.find('\n').unwrap_or(text.len()));
    }
    if !text.starts_with("/*") {
        return None;
    }

    let marks = std::iter::successors(Some((2_usize, 1_usize)), |&(read, open)| {
        if open == 0 {
            return None;
        }
        let mut pairs = text.as_bytes()[read..].windows(2).zip(read + 2..);
        pairs.find_map(|(pair, after)| match pair {
            b"/*" => Some((after, open + 1)),
            b"*/" => Some((after, open - 1)),
            _ => None,
        })
    });
    match marks.last() {
        Some((read, 0)) => Some(read),
        _ => Some(text.len()),
    }
}

fn first_kind(text: &str) -> Option<(Kind<'_>, &str)> {
    if let Some(literal) = quoted(text) {
        return Some(literal);
    }
    let word_from = |start: usize| {
        let word = &text[start..];
        let end = word.find(|c: char| match c.is_ascii() {
            true => !c.is_ascii_alphanumeric() && c != '_',
            false => c.is_whitespace(),
        });
        &word[..end.unwrap_or(word.len())]
    };
    let is_name = |word: &str| {
        let starts_name = word.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
        starts_name && word.is_ascii() && word != "_"
    };

    let first = text.chars().next()?;
    let word = word_from(0);
    if first.is_ascii_digit() {
        if let Some(fraction) = text[word.len()..].strip_prefix('.')
            && !fraction.starts_with(|c: char| c == '.' || c == '_' || c.is_alphabetic())
        {
            let float = word.len() + 1 + word_from(word.len() + 1).len();
            return Some((Kind::Unknown, &text[..float]));
        }
        return Some((integer(word).unwrap_or(Kind::Unknown), word));
    }
    if text.starts_with("r#") {
        let name = word_from(2);
        let raw = &text[..2 + name.len()];
        return Some(match is_name(name) {
            true => (Kind::Name(name), raw),
            false => (Kind::Unknown, raw),
        });
    }
    if KEYWORDS.contains(&word) {
        return Some((Kind::Keyword, word));
    }
    if is_name(word) {
        return Some((Kind::Name(word), word));
    }
    if !word.is_empty() {
        return Some((Kind::Unknown, word));
    }
    match SYMBOLS.into_iter().find(|symbol| text.starts_with(symbol)) {
        Some(symbol) => Some((Kind::Symbol, symbol)),
        None => Some((Kind::Unknown, &text[..first.len_utf8()])),
    }
}

fn integer(word: &str) -> Option<Kind<'_>> {
    let (radix, digits) = RADIXES
        .into_iter()
        .find_map(|(prefix, radix)| Some((radix, word.strip_prefix(prefix)?)))
        .unwrap_or((10, word));
    let end = digits.find(|c: char| !c.is_digit(radix) && c != '_');
    let (digits, suffix) = digits.split_at(end.unwrap_or(digits.len()));
    let magnitude = u128::from_str_radix(&digits.replace('_', ""), radix).ok()?;
    let suffix = Some(suffix).filter(|suffix| !suffix.is_empty());
    Some(Kind::Integer { magnitude, suffix })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_lex_with_words_then_returns_names_apart_from_keywords() {
        let cases = [
            ("a_1", Kind::Name("a_1")),
            ("_a", Kind::Name("_a")),
            ("fnord", Kind::Name("fnord")),
            ("r#type", Kind::Name("type")),
            ("type", Kind::Keyword),
            ("fn", Kind::Keyword),
            ("_", Kind::Keyword),
        ];
        for (text, kind) in cases {
            assert_eq!(
                lex(text),
                [Token {
                    line: 1,
                    text,
                    kind
                }],
                "{text}"
            );
        }
    }

    #[test]
    fn when_lex_with_words_that_are_not_names_then_returns_unknown() {
        for text in ["値", "a値", "r#値", "\u{212b}", "A\u{30a}b", "r#_", "r#"] {
            let kind = Kind::Unknown;
            assert_eq!(
                lex(text),
                [Token {
                    line: 1,
                    text,
                    kind
                }],
                "{text}"
            );
        }
    }

    #[test]
    fn when_lex_with_integers_then_returns_magnitude_with_suffix() {
        let cases = [
            ("1_000", 1000, None),
            ("0x1Fu8", 31, Some("u8")),
            ("0b101", 5, None),
            ("0o17", 15, None),
            ("7usize", 7, Some("usize")),
            ("1f32", 1, Some("f32")),
            ("340282366920938463463374607431768211455", u128::MAX, None),
        ];
        for (text, magnitude, suffix) in cases {
            let kind = Kind::Integer { magnitude, suffix };
            assert_eq!(
                lex(text),
                [Token {
                    line: 1,
                    text,
                    kind
                }],
                "{text}"
            );
        }
    }

    #[test]
    fn when_lex_with_integers_outside_the_limits_then_returns_unknown() {
        for text in ["0x", "0b2", "340282366920938463463374607431768211456"] {
            let kind = Kind::Unknown;
            assert_eq!(
                lex(text),
                [Token {
                    line: 1,
                    text,
                    kind
                }],
                "{text}"
            );
        }
    }

    #[test]
    fn when_lex_with_symbols_then_returns_the_longest_first() {
        let cases: [(&str, &[(&str, Kind)]); 12] = [
            ("->", &[("->", Kind::Symbol)]),
            ("=>=", &[("=>", Kind::Symbol), ("=", Kind::Symbol)]),
            (":::", &[("::", Kind::Symbol), (":", Kind::Symbol)]),
            ("...", &[("..", Kind::Symbol), (".", Kind::Symbol)]),
            ("|||", &[("||", Kind::Symbol), ("|", Kind::Symbol)]),
            ("<=<", &[("<=", Kind::Symbol), ("<", Kind::Symbol)]),
            (
                ">>=",
                &[
                    (">", Kind::Symbol),
                    (">", Kind::Symbol),
                    ("=", Kind::Symbol),
                ],
            ),
            ("=!", &[("=", Kind::Symbol), ("!", Kind::Symbol)]),
            ("+-", &[("+", Kind::Symbol), ("-", Kind::Symbol)]),
            ("<<=<", &[("<<=", Kind::Symbol), ("<", Kind::Symbol)]),
            ("|=|", &[("|=", Kind::Symbol), ("|", Kind::Symbol)]),
            ("&&&", &[("&&", Kind::Symbol), ("&", Kind::Symbol)]),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let seen: Vec<_> = tokens
                .into_iter()
                .map(|token| (token.text, token.kind))
                .collect();
            assert_eq!(seen, expected, "{source}");
        }
    }

    #[test]
    fn when_lex_with_floats_then_returns_each_as_one_unknown() {
        for text in ["1.0", "1.", "0.5f32", "1_0.2_5"] {
            let kind = Kind::Unknown;
            assert_eq!(
                lex(text),
                [Token {
                    line: 1,
                    text,
                    kind
                }],
                "{text}"
            );
        }
    }

    #[test]
    fn when_lex_with_integer_before_a_dot_then_returns_the_integer_alone() {
        for (source, dots) in [("1.max", "."), ("1..2", ".."), ("1._a", ".")] {
            let tokens = lex(source);
            assert_eq!((tokens[0].text, tokens[1].text), ("1", dots), "{source}");
        }
    }

    #[test]
    fn when_lex_with_quotes_in_literals_and_comments_then_returns_the_tokens_around_them() {
        let cases: [(&str, &[(&str, usize)]); 6] = [
            (
                r#""/*" a "*/""#,
                &[(r#""/*""#, 1), ("a", 1), (r#""*/""#, 1)],
            ),
            ("\"a\n//\" b", &[("\"a\n//\"", 1), ("b", 2)]),
            ("'\"' a", &[("'\"'", 1), ("a", 1)]),
            ("&'a b", &[("&", 1), ("'a", 1), ("b", 1)]),
            ("// \"\na", &[("a", 2)]),
            ("/* ' \" */ a", &[("a", 1)]),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let seen: Vec<_> = tokens
                .iter()
                .map(|token| (token.text, token.line))
                .collect();
            assert_eq!(seen, expected, "{source}");
        }
    }

    #[test]
    fn when_lex_with_unknown_characters_then_returns_each_alone() {
        let tokens = lex("@é");
        let seen: Vec<_> = tokens
            .into_iter()
            .map(|token| (token.text, token.kind))
            .collect();
        assert_eq!(seen, [("@", Kind::Unknown), ("é", Kind::Unknown)]);
    }

    #[test]
    fn when_lex_with_trivia_then_returns_each_token_at_its_line() {
        let cases: [(&str, &[(&str, usize)]); 12] = [
            ("", &[]),
            ("a", &[("a", 1)]),
            ("\n\n  a\nb", &[("a", 3), ("b", 4)]),
            ("/// doc\n// b\na", &[("a", 3)]),
            ("// 値\n/* é */ a", &[("a", 2)]),
            ("/* x /* \n y */ */ a", &[("a", 2)]),
            ("/**/a/*/ */b", &[("a", 1), ("b", 1)]),
            ("a /* b */ */ c", &[("a", 1), ("*", 1), ("/", 1), ("c", 1)]),
            (
                "a / b // c\n/ d",
                &[("a", 1), ("/", 1), ("b", 1), ("/", 2), ("d", 2)],
            ),
            ("// end", &[]),
            ("a /* open", &[("a", 1)]),
            ("a /* /* open */", &[("a", 1)]),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let seen: Vec<_> = tokens
                .iter()
                .map(|token| (token.text, token.line))
                .collect();
            assert_eq!(seen, expected, "{source:?}");
        }
    }

    #[test]
    fn when_lex_with_many_comments_then_returns_the_token_after_them() {
        let nested = format!("{}{}", "/*".repeat(100_000), "*/".repeat(100_000));
        for comments in ["// b\n".repeat(100_000), "/**/".repeat(100_000), nested] {
            let source = format!("{comments}a");
            assert_eq!(lex(&source).len(), 1);
        }
    }
}
