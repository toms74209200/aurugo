use crate::decimal::Decimal;
use crate::parse::quoted::quoted;
use crate::spelling::{NotInGo, Spelling};

#[derive(Debug, PartialEq)]
pub(crate) struct Token<'a> {
    pub(crate) line: usize,
    pub(crate) text: &'a str,
    pub(crate) kind: Kind<'a>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Kind<'a> {
    Name(Spelling),
    NotInGo,
    Integer {
        magnitude: u128,
        suffix: Option<&'a str>,
    },
    Float {
        value: Decimal,
        suffix: Option<&'a str>,
    },
    Character(char),
    Byte(u8),
    Text(Text),
    Lifetime(Result<Spelling, NotInGo>),
    Keyword,
    Symbol,
    InnerAttribute,
    Unknown,
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Text {
    pub(crate) value: String,
    pub(crate) line_ends: Vec<usize>,
}

const KEYWORDS: [&str; 39] = [
    "_", "Self", "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
    "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
    "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while",
];

const SYMBOLS: [&str; 48] = [
    "+=", "-=", "*=", "/=", "%=", "<<=", ">>=", "&=", "|=", "^=", "->", "=>", "::", "..=", "..",
    "==", "!=", "<=", ">=", "<<", ">>", "&&", "||", "(", ")", "{", "}", ",", ":", ";", "=", "<",
    ">", "!", "+", "-", "*", "/", "%", "&", "|", "^", ".", "?", "#", "[", "]", "@",
];

const RADIXES: [(&str, u32); 3] = [("0x", 16), ("0o", 8), ("0b", 2)];

pub(crate) struct Word<'a>(pub(crate) &'a str);

impl<'a> From<&'a str> for Word<'a> {
    fn from(text: &'a str) -> Self {
        let end = text.find(|c: char| match c.is_ascii() {
            true => !c.is_ascii_alphanumeric() && c != '_',
            false => c.is_whitespace(),
        });
        Word(&text[..end.unwrap_or(text.len())])
    }
}

pub(crate) fn lex(source: &str) -> Vec<Token<'_>> {
    let start = Rest {
        line: 1,
        text: source,
    };
    let first = start.token(first_kind);
    let tokens = std::iter::successors(first, |(before, rest)| match before.text {
        "." => rest.token(|text| position(text).or_else(|| first_kind(text))),
        _ => rest.token(first_kind),
    });
    tokens.map(|(token, _)| token).collect()
}

pub(crate) fn lex_format(line: usize, text: &Text) -> Vec<Token<'_>> {
    let Text { value, line_ends } = text;
    let next = |start: usize| {
        let rest = &value[start..];
        let mut characters = rest.chars();
        let first = characters.next()?;
        let is_fill = value[..start].ends_with(':')
            && characters.next().is_some_and(|next| "<^>".contains(next));
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let Word(word) = Word::from(rest);
        let length = match (is_fill, first) {
            (true, _) => first.len_utf8() + 1,
            (false, '0') => 1,
            (false, '1'..='9') => digits,
            _ => word.len().max(first.len_utf8()),
        };
        let text = &rest[..length];
        let kind = match (integer(text), Spelling::try_from(text)) {
            (Some(integer), _) => integer,
            (None, Ok(name)) => Kind::Name(name),
            (None, Err(NotInGo)) if text == word => Kind::NotInGo,
            (None, Err(NotInGo)) => Kind::Symbol,
        };
        let line = line + line_ends.partition_point(|end| *end <= start);
        Some((Token { line, text, kind }, start + length))
    };
    let tokens = std::iter::successors(next(0), |(_, end)| next(*end));
    tokens.map(|(token, _)| token).collect()
}

#[derive(Clone, Copy)]
struct Rest<'a> {
    line: usize,
    text: &'a str,
}

impl<'a> Rest<'a> {
    fn token(
        self,
        kind: impl Fn(&'a str) -> Option<(Kind<'a>, &'a str)>,
    ) -> Option<(Token<'a>, Self)> {
        let start = self.after(self.text.len() - after_trivia(self.text).len());
        let (kind, text) = kind(start.text)?;
        let length = match text.starts_with('>') {
            true => 1,
            false => text.len(),
        };
        let token = Token {
            line: start.line,
            text,
            kind,
        };
        Some((token, start.after(length)))
    }

    fn after(self, length: usize) -> Self {
        let (passed, text) = self.text.split_at(length);
        let line = self.line + passed.matches('\n').count();
        Rest { line, text }
    }
}

fn after_trivia(text: &str) -> &str {
    let rests = std::iter::successors(Some(text), |rest| Some(&rest[trivia_length(rest)?..]));
    rests.last().unwrap_or(text)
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

fn position(text: &str) -> Option<(Kind<'_>, &str)> {
    let end = text.find(|c: char| !c.is_ascii_digit());
    let digits = &text[..end.unwrap_or(text.len())];
    Some((integer(digits)?, digits))
}

fn first_kind(text: &str) -> Option<(Kind<'_>, &str)> {
    if let Some(literal) = quoted(text) {
        return Some(literal);
    }
    let name = |word| Spelling::try_from(word).map_or(Kind::NotInGo, Kind::Name);

    let first = text.chars().next()?;
    let Word(word) = Word::from(text);
    if first.is_ascii_digit() {
        let integer = || (integer(word).unwrap_or(Kind::Unknown), word);
        return Some(float(text).unwrap_or_else(integer));
    }
    if let Some(after) = text.strip_prefix("r#") {
        let Word(word) = Word::from(after);
        let raw = &text[..2 + word.len()];
        return Some(match word {
            "" | "_" => (Kind::Unknown, raw),
            _ => (name(word), raw),
        });
    }
    if KEYWORDS.contains(&word) {
        return Some((Kind::Keyword, word));
    }
    if !word.is_empty() {
        return Some((name(word), word));
    }
    let after_hash = text.strip_prefix('#').map(after_trivia);
    if let Some(rest) = after_hash.and_then(|after| after.strip_prefix('!')) {
        let start = &text[..text.len() - rest.len()];
        return Some((Kind::InnerAttribute, start));
    }
    match SYMBOLS.into_iter().find(|symbol| text.starts_with(symbol)) {
        Some(symbol) => Some((Kind::Symbol, symbol)),
        None => Some((Kind::Unknown, &text[..first.len_utf8()])),
    }
}

fn float(text: &str) -> Option<(Kind<'_>, &str)> {
    let digits = |text: &str| {
        let after = text.trim_start_matches(|c: char| c.is_ascii_digit() || c == '_');
        text.len() - after.len()
    };
    let whole = digits(text);
    let is_field = |after: &str| after.starts_with(|c: char| "._".contains(c) || c.is_alphabetic());
    let fraction = match text[whole..].strip_prefix('.') {
        Some(after) if !is_field(after) => 1 + digits(after),
        _ => 0,
    };
    let exponent = text[whole + fraction..].strip_prefix(['e', 'E']);
    let exponent = exponent.map_or(0, |exponent| {
        let unsigned = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        match digits(unsigned) {
            0 => 0,
            digits => 1 + exponent.len() - unsigned.len() + digits,
        }
    });
    let end = whole + fraction + exponent;
    let Word(suffix) = Word::from(&text[end..]);
    if end == whole && !["f32", "f64"].contains(&suffix) {
        return None;
    }
    let value = Decimal::try_from(&text[..end]).ok()?;
    let suffix = Some(suffix).filter(|suffix| !suffix.is_empty());
    let length = end + suffix.map_or(0, str::len);
    Some((Kind::Float { value, suffix }, &text[..length]))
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
    fn when_word_with_text_then_returns_the_start_up_to_a_space_or_a_symbol() {
        let cases = [
            ("a_1 b", "a_1"),
            ("値+a", "値"),
            ("e\u{301}\u{2028}a", "e\u{301}"),
            ("+a", ""),
            ("", ""),
        ];
        for (text, word) in cases {
            assert_eq!(Word::from(text).0, word, "{text}");
        }
    }

    #[test]
    fn when_lex_with_words_then_returns_names_apart_from_keywords() {
        let cases = [
            ("a_1", Some("a_1")),
            ("_a", Some("_a")),
            ("fnord", Some("fnord")),
            ("r#type", Some("type")),
            ("値", Some("値")),
            ("r#e\u{301}", Some("é")),
            ("type", None),
            ("fn", None),
            ("_", None),
        ];
        for (text, name) in cases {
            let name = name.map(|name| Spelling::try_from(name).unwrap());
            let kind = name.map_or(Kind::Keyword, Kind::Name);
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
    fn when_lex_format_with_text_then_returns_words_and_numbers_apart() {
        let cases = [
            ("a b_1", vec!["a", " ", "b_1"]),
            ("{12$}", vec!["{", "12", "$", "}"]),
            ("{:010e$}", vec!["{", ":", "0", "10", "e", "$", "}"]),
            ("{:値>5}", vec!["{", ":", "値>", "5", "}"]),
            ("{:}^5}", vec!["{", ":", "}^", "5", "}"]),
            ("{:>5}", vec!["{", ":", ">", "5", "}"]),
            ("a<5", vec!["a", "<", "5"]),
        ];
        for (value, expected) in cases {
            let text = Text {
                value: value.to_string(),
                line_ends: Vec::new(),
            };
            let tokens = lex_format(1, &text);
            let found: Vec<&str> = tokens.iter().map(|token| token.text).collect();
            assert_eq!(found, expected, "{value}");
        }
    }

    #[test]
    fn when_lex_format_with_line_ends_then_returns_the_line_of_each_token_in_the_source() {
        let text = Text {
            value: "a\n{\n}".to_string(),
            line_ends: vec![1, 4],
        };
        let tokens = lex_format(2, &text);
        let lines: Vec<(&str, usize)> = tokens
            .iter()
            .map(|token| (token.text, token.line))
            .collect();
        assert_eq!(lines, [("a", 2), ("\n", 3), ("{", 3), ("\n", 3), ("}", 4)]);
    }

    #[test]
    fn when_lex_with_words_that_are_no_names_in_go_then_returns_their_kind() {
        let cases = [
            ("की", Kind::NotInGo),
            ("aकी", Kind::NotInGo),
            ("r#की", Kind::NotInGo),
            ("r#_", Kind::Unknown),
            ("r#", Kind::Unknown),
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
    fn when_lex_with_integers_then_returns_magnitude_with_suffix() {
        let cases = [
            ("1_000", 1000, None),
            ("0x1Fu8", 31, Some("u8")),
            ("0b101", 5, None),
            ("0o17", 15, None),
            ("7usize", 7, Some("usize")),
            ("1u8_", 1, Some("u8_")),
            ("0x1f32", 0x1f32, None),
            ("1e", 1, Some("e")),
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
    fn when_lex_with_start_of_inner_attribute_then_returns_one_token_with_the_trivia_inside() {
        let cases = [
            (
                "#![",
                vec![(1, "#!", Kind::InnerAttribute), (1, "[", Kind::Symbol)],
            ),
            (
                "#\n // !\n /* ! */ !\n[",
                vec![
                    (1, "#\n // !\n /* ! */ !", Kind::InnerAttribute),
                    (4, "[", Kind::Symbol),
                ],
            ),
            (
                "#[!",
                vec![
                    (1, "#", Kind::Symbol),
                    (1, "[", Kind::Symbol),
                    (1, "!", Kind::Symbol),
                ],
            ),
            ("# // !", vec![(1, "#", Kind::Symbol)]),
        ];
        for (source, expected) in cases {
            let tokens = lex(source).into_iter();
            let seen: Vec<_> = tokens
                .map(|token| (token.line, token.text, token.kind))
                .collect();
            assert_eq!(seen, expected, "{source}");
        }
    }

    #[test]
    fn when_lex_with_symbols_then_returns_the_longest_first() {
        let cases: [(&str, &[(&str, Kind)]); 13] = [
            ("->", &[("->", Kind::Symbol)]),
            ("=>=", &[("=>", Kind::Symbol), ("=", Kind::Symbol)]),
            (":::", &[("::", Kind::Symbol), (":", Kind::Symbol)]),
            ("...", &[("..", Kind::Symbol), (".", Kind::Symbol)]),
            ("|||", &[("||", Kind::Symbol), ("|", Kind::Symbol)]),
            ("<=<", &[("<=", Kind::Symbol), ("<", Kind::Symbol)]),
            ("<<<", &[("<<", Kind::Symbol), ("<", Kind::Symbol)]),
            ("^^=", &[("^", Kind::Symbol), ("^=", Kind::Symbol)]),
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
    fn when_lex_with_symbol_that_can_close_types_then_returns_its_rest_at_each_character() {
        let cases = [
            (">", vec![">"]),
            (">=", vec![">=", "="]),
            (">>", vec![">>", ">"]),
            (">>=", vec![">>=", ">=", "="]),
            (">>>=", vec![">>", ">>=", ">=", "="]),
            ("> >", vec![">", ">"]),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let seen: Vec<_> = tokens.iter().map(|token| token.text).collect();
            assert_eq!(seen, expected, "{source}");
        }
    }

    #[test]
    fn when_lex_with_digits_after_a_dot_then_returns_each_position_apart() {
        let cases = [
            ("a.0.1", vec!["a", ".", "0", ".", "1"]),
            ("a. 0.b", vec!["a", ".", "0", ".", "b"]),
            ("a.10..2", vec!["a", ".", "10", "..", "2"]),
            ("a..0.1", vec!["a", "..", "0.1"]),
            ("a.b.1_", vec!["a", ".", "b", ".", "1", "_"]),
        ];
        for (source, expected) in cases {
            let tokens = lex(source).into_iter().map(|token| token.text);
            assert_eq!(tokens.collect::<Vec<_>>(), expected, "{source}");
        }
    }

    #[test]
    fn when_lex_with_floats_then_returns_value_with_suffix() {
        let cases = [
            ("1.0", "1.0", None),
            ("1.", "1.", None),
            ("1_000.2_5", "1000.25", None),
            ("1.0_f32", "1.0", Some("f32")),
            ("1f64", "1", Some("f64")),
            (
                "340282366920938463463374607431768211456f32",
                "340282366920938463463374607431768211456",
                Some("f32"),
            ),
            ("1e3", "1e3", None),
            ("1.5E-3f32", "1.5e-3", Some("f32")),
            ("2e+7", "2e+7", None),
            ("1.5e", "1.5", Some("e")),
        ];
        for (text, value, suffix) in cases {
            let value = Decimal::try_from(value).unwrap();
            let kind = Kind::Float { value, suffix };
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
    fn when_lex_with_dot_after_integer_then_returns_a_float_only_without_a_member() {
        let cases = [
            ("1.0.b", vec!["1.0", ".", "b"]),
            ("1.;", vec!["1.", ";"]),
            ("1e3.b", vec!["1e3", ".", "b"]),
            ("1.e3", vec!["1", ".", "e3"]),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let texts: Vec<_> = tokens.iter().map(|token| token.text).collect();
            assert_eq!(texts, expected, "{source}");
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
        let tokens = lex("$\\");
        let seen: Vec<_> = tokens
            .into_iter()
            .map(|token| (token.text, token.kind))
            .collect();
        assert_eq!(seen, [("$", Kind::Unknown), ("\\", Kind::Unknown)]);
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
