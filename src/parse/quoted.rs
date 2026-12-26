use crate::parse::lexer::{Kind, Text, Word};
use crate::spelling::Spelling;

pub(crate) fn quoted(text: &str) -> Option<(Kind<'_>, &str)> {
    string(text).or_else(|| character_or_lifetime(text))
}

fn string(text: &str) -> Option<(Kind<'_>, &str)> {
    let prefixes = ["", "r", "b", "br", "c", "cr"].into_iter();
    let (prefix, closing, body) = prefixes
        .filter_map(|prefix| Some((prefix, text.strip_prefix(prefix)?)))
        .find_map(|(prefix, after)| {
            let hashes = match prefix.ends_with('r') {
                true => after.len() - after.trim_start_matches('#').len(),
                false => 0,
            };
            let (hashes, quoted) = after.split_at(hashes);
            Some((prefix, format!("\"{hashes}"), quoted.strip_prefix('"')?))
        })?;

    let mut quotes = body.match_indices(&closing).map(|(at, _)| at);
    let end = quotes.find(|at| {
        let before = &body[..*at];
        let backslashes = before.len() - before.trim_end_matches('\\').len();
        prefix.ends_with('r') || backslashes % 2 == 0
    });
    let Some(end) = end else {
        return Some((Kind::Unknown, text));
    };

    let start = text.len() - body.len();
    let body = &body[..end];
    let value = match prefix {
        "" => read(body, first_character),
        "r" => read(body, first_raw_character),
        _ => None,
    };
    let whole = &text[..start + end + closing.len()];
    Some((value.map_or(Kind::Unknown, Kind::Text), whole))
}

type First = fn(&str) -> Option<(Option<char>, &str)>;

fn read(body: &str, first: First) -> Option<Text> {
    let read = std::iter::successors(first(body), |(_, rest)| first(rest));
    let start = (Text::default(), body);
    let (text, unread) = read.fold(start, |(mut text, unread), (character, rest)| {
        let passed = &unread[..unread.len() - rest.len()];
        text.value.extend(character);
        let ends = passed.matches('\n').map(|_| text.value.len());
        text.line_ends.extend(ends);
        (text, rest)
    });
    unread.is_empty().then_some(text)
}

fn first_raw_character(text: &str) -> Option<(Option<char>, &str)> {
    let mut characters = text.chars();
    let first = characters.next()?;
    Some((Some(first), characters.as_str()))
}

fn first_character(text: &str) -> Option<(Option<char>, &str)> {
    let mut characters = text.chars();
    let first = characters.next()?;
    if first != '\\' {
        return Some((Some(first), characters.as_str()));
    }

    let escape = characters.next()?;
    let rest = characters.as_str();
    let scalar = |digits: &str| char::from_u32(u32::from_str_radix(digits, 16).ok()?);
    let (character, rest) = match escape {
        'n' => ('\n', rest),
        'r' => ('\r', rest),
        't' => ('\t', rest),
        '0' => ('\0', rest),
        '\\' | '\'' | '"' => (escape, rest),
        'x' => {
            let (digits, rest) = rest.split_at_checked(2)?;
            (scalar(digits).filter(char::is_ascii)?, rest)
        }
        'u' => {
            let (digits, rest) = rest.strip_prefix('{')?.split_once('}')?;
            (scalar(&digits.replace('_', ""))?, rest)
        }
        '\n' => return Some((None, rest.trim_start_matches([' ', '\n', '\t', '\r']))),
        _ => return None,
    };
    Some((Some(character), rest))
}

fn byte(text: &str) -> Option<u8> {
    if let Some(digits) = text.strip_prefix("\\x") {
        return match digits.len() {
            2 => u8::from_str_radix(digits, 16).ok(),
            _ => None,
        };
    }
    match first_character(text)? {
        (Some(character), "") if !text.starts_with("\\u") => {
            let ascii = Some(character).filter(char::is_ascii);
            ascii.and_then(|character| u8::try_from(character).ok())
        }
        _ => None,
    }
}

fn character_or_lifetime(text: &str) -> Option<(Kind<'_>, &str)> {
    let after = text.strip_prefix("b'").or(text.strip_prefix('\''))?;
    let start = text.len() - after.len();
    let first = after.chars().next().map_or(0, char::len_utf8);
    let closing = match after.strip_prefix('\\') {
        Some(escape) => {
            let mut after_escape = escape.char_indices().skip(1);
            after_escape.find_map(|(at, c)| (c == '\'').then_some(first + at))
        }
        None => after[first..].starts_with('\'').then_some(first),
    };
    if let Some(closing) = closing {
        let inside = &after[..closing];
        let kind = match (start, first_character(inside)) {
            (1, Some((Some(character), ""))) => Kind::Character(character),
            (1, _) => Kind::Unknown,
            _ => byte(inside).map_or(Kind::Unknown, Kind::Byte),
        };
        return Some((kind, &text[..start + closing + 1]));
    }

    let Word(word) = Word::from(after);
    let kind = match (start, word.is_empty()) {
        (1, false) => Kind::Lifetime(Spelling::try_from(word)),
        _ => Kind::Unknown,
    };
    Some((kind, &text[..start + word.len()]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spelling::NotInGo;

    #[test]
    fn when_quoted_with_escapes_then_returns_the_characters_they_mean() {
        let cases = [
            (r#""""#, ""),
            (r#""\n\r\t\0""#, "\n\r\t\0"),
            (r#""\\ \' \"""#, "\\ ' \""),
            (r#""\\""#, "\\"),
            (r#""\x00\x7F\x4a""#, "\0\u{7f}J"),
            (r#""\u{41}\u{1_F6_00__}\u{10FFFF}""#, "A\u{1f600}\u{10ffff}"),
            (r#""\\u{41}""#, "\\u{41}"),
            (r#""\\\n""#, "\\\n"),
        ];
        for (text, value) in cases {
            let (value, line_ends) = (value.to_string(), Vec::new());
            let kind = Kind::Text(Text { value, line_ends });
            assert_eq!(quoted(text), Some((kind, text)), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_backslash_at_line_end_then_returns_text_without_the_indent() {
        let cases = [
            ("\"a\\\n  b\"", "ab", vec![1]),
            ("\"a \\\n\n \t\r b\nc\"", "a b\nc", vec![2, 2, 4]),
            ("\"a\\\n\u{a0}b\"", "a\u{a0}b", vec![1]),
            ("\"a\\\n\"", "a", vec![1]),
        ];
        for (text, value, line_ends) in cases {
            let value = value.to_string();
            let kind = Kind::Text(Text { value, line_ends });
            assert_eq!(quoted(text), Some((kind, text)), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_plain_characters_then_returns_them_as_written() {
        let cases = [
            ("a\n  b\n", vec![2, 6]),
            ("// a", vec![]),
            ("/* a", vec![]),
            ("値 é e\u{301}", vec![]),
            ("'a", vec![]),
            ("r#b", vec![]),
        ];
        for (value, line_ends) in cases {
            let text = format!("\"{value}\"");
            let value = value.to_string();
            let kind = Kind::Text(Text { value, line_ends });
            assert_eq!(quoted(&text), Some((kind, text.as_str())), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_raw_string_then_returns_backslashes_as_written() {
        let cases = [
            (r#"r"a\n\""#, r"a\n\", vec![]),
            (r##"r#"a"b"#"##, r#"a"b"#, vec![]),
            (r###"r##"a"#b"##"###, r##"a"#b"##, vec![]),
            ("r\"a\nb\"", "a\nb", vec![2]),
        ];
        for (text, value, line_ends) in cases {
            let value = value.to_string();
            let kind = Kind::Text(Text { value, line_ends });
            assert_eq!(quoted(text), Some((kind, text)), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_text_after_the_literal_then_returns_only_the_literal() {
        let cases = [
            (r#""a" "b""#, r#""a""#),
            (r##"r#"a"# "#"##, r##"r#"a"#"##),
            (r#""\\" ""#, r#""\\""#),
            (r#"b"a" ""#, r#"b"a""#),
            ("'a' 'b'", "'a'"),
            ("'a, 'b", "'a"),
        ];
        for (text, literal) in cases {
            assert_eq!(quoted(text).map(|(_, text)| text), Some(literal), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_character_then_returns_the_one_it_means() {
        let cases = [
            ("'a'", 'a'),
            ("'\"'", '"'),
            ("'é'", 'é'),
            ("' '", ' '),
            (r"'\''", '\''),
            (r"'\\'", '\\'),
            (r"'\0'", '\0'),
            (r"'\x41'", 'A'),
            (r"'\u{1F600}'", '\u{1f600}'),
        ];
        for (text, character) in cases {
            let kind = Kind::Character(character);
            assert_eq!(quoted(text), Some((kind, text)), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_byte_then_returns_its_value() {
        let cases = [
            ("b'a'", 0x61),
            ("b'\"'", 0x22),
            ("b' '", 0x20),
            (r"b'\''", 0x27),
            (r"b'\\'", 0x5c),
            (r"b'\n'", 0x0a),
            (r"b'\0'", 0x00),
            (r"b'\x7f'", 0x7f),
            (r"b'\xFF'", 0xff),
        ];
        for (text, value) in cases {
            assert_eq!(quoted(text), Some((Kind::Byte(value), text)), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_other_literals_then_returns_unknown() {
        let cases = [r#"b"a\"b""#, r##"br#"a"b"#"##, r#"c"a""#, r##"cr#"a"#"##];
        for text in cases {
            assert_eq!(quoted(text), Some((Kind::Unknown, text)), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_escapes_that_rust_does_not_have_then_returns_unknown() {
        let cases = [
            r#""\a""#,
            r#""\x8""#,
            r#""\x80""#,
            r#""\xg0""#,
            r#""\u41""#,
            r#""\u{41""#,
            r#""\u{}""#,
            r#""\u{D800}""#,
            r"'\a'",
            r"'\x80'",
            r"'\nn'",
            r"b'\u{41}'",
            r"b'\x8'",
            r"b'\x800'",
            r"b'\xg0'",
            r"b'\nn'",
            "b'é'",
            "'\\\n'",
        ];
        for text in cases {
            assert_eq!(quoted(text), Some((Kind::Unknown, text)), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_missing_end_then_returns_all_as_unknown() {
        for text in ["\"a\nb", r#""a\""#, r##"r#"a""##, "b\"a"] {
            assert_eq!(quoted(text), Some((Kind::Unknown, text)), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_lifetimes_then_returns_lifetime() {
        for (text, name) in [
            ("'static", "static"),
            ("'_", "_"),
            ("'a1", "a1"),
            ("'e\u{301}", "é"),
        ] {
            let name = Spelling::try_from(name).unwrap();
            assert_eq!(
                quoted(text),
                Some((Kind::Lifetime(Ok(name)), text)),
                "{text}"
            );
        }
    }

    #[test]
    fn when_quoted_with_lifetime_that_go_does_not_allow_as_a_name_then_returns_lifetime() {
        let text = "'की";
        assert_eq!(quoted(text), Some((Kind::Lifetime(Err(NotInGo)), text)));
    }

    #[test]
    fn when_quoted_with_lonely_apostrophe_then_returns_it_as_unknown() {
        for (text, unknown) in [("'", "'"), ("' a", "'"), ("'\\", "'"), ("b'a", "b'a")] {
            assert_eq!(quoted(text), Some((Kind::Unknown, unknown)), "{text}");
        }
    }

    #[test]
    fn when_quoted_with_other_words_then_returns_none() {
        for text in ["", "a", "r#type", "r##", "b", "br", "bc\"a\"", "#\"a\"#"] {
            assert_eq!(quoted(text), None, "{text}");
        }
    }
}
