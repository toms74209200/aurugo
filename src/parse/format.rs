use crate::parse::combinator::{
    Input, Parsed, checked, either, expecting, many, map, optional, sequence, token,
};
use crate::parse::lexer::{Kind, lex_format};
use crate::parse::token::{end, line, name, symbol};
use crate::primitive::{Alignment, Layout, Padding, Presentation, Width};
use crate::syntax::{Piece, Placeholder, PlaceholderForm, Reference};

pub(crate) fn format(input: Input<'_>) -> Parsed<'_, Vec<Piece>> {
    let format = token("a format string", |token| match &token.kind {
        Kind::Text(text) => {
            let tokens = lex_format(token.line, text);
            let pieces = pieces(Input::new(&tokens)).map(|(pieces, _)| pieces);
            let end = (token.line + text.line_ends.len(), "end of format string");
            Some(pieces.map_err(|failure| failure.among(&tokens, end)))
        }
        _ => None,
    });
    checked(format)(input)
}

enum Read {
    Text(String),
    Placeholder {
        line: usize,
        argument: Option<Reference>,
        form: PlaceholderForm,
    },
}

fn pieces(input: Input<'_>) -> Parsed<'_, Vec<Piece>> {
    let brace = |brace| map(symbol(brace), move |()| Read::Text(brace.to_string()));
    let opened = sequence(
        (
            symbol("{"),
            either((brace("{"), expecting("}", placeholder))),
        ),
        |(_, read)| read,
    );
    let closed = sequence((symbol("}"), brace("}")), |(_, read)| read);
    let plain = map(no_brace, Read::Text);
    let read = many(either((opened, closed, plain)));
    let pieces = sequence((read, end), |(read, ())| {
        let start = (Vec::new(), 0);
        let (pieces, _) = read.into_iter().fold(start, |(mut pieces, next), read| {
            let (piece, next) = match (read, pieces.last_mut()) {
                (Read::Text(more), Some(Piece::Text(text))) => {
                    text.push_str(&more);
                    return (pieces, next);
                }
                (Read::Text(text), _) => (Piece::Text(text), next),
                (
                    Read::Placeholder {
                        line,
                        argument,
                        form,
                    },
                    _,
                ) => {
                    let (argument, next) = match argument {
                        Some(argument) => (argument, next),
                        None => (Reference::At(next), next + 1),
                    };
                    let placeholder = Placeholder {
                        line,
                        argument,
                        form,
                    };
                    (Piece::Placeholder(placeholder), next)
                }
            };
            pieces.push(piece);
            (pieces, next)
        });
        pieces
    });
    pieces(input)
}

fn no_brace(input: Input<'_>) -> Parsed<'_, String> {
    let no_brace = token("a character", |token| {
        (!["{", "}"].contains(&token.text)).then(|| token.text.to_string())
    });
    no_brace(input)
}

fn number(input: Input<'_>) -> Parsed<'_, u16> {
    let number = token("a number", |token| match token.kind {
        Kind::Integer { magnitude, .. } => u16::try_from(magnitude).ok(),
        _ => None,
    });
    number(input)
}

fn placeholder(input: Input<'_>) -> Parsed<'_, Read> {
    let argument = either((
        map(number, Reference::At),
        map(name, |name| Reference::Named(name.text)),
    ));
    let form = sequence((symbol(":"), form), |(_, form)| form);
    let blank = token("a blank", |token| {
        token.text.trim().is_empty().then_some(())
    });
    let parts = (
        line,
        optional(argument),
        optional(form),
        many(blank),
        symbol("}"),
    );
    let placeholder = sequence(parts, |(line, argument, form, _, ())| Read::Placeholder {
        line,
        argument,
        form: form.unwrap_or(PlaceholderForm::Supported {
            presentation: Presentation::Display,
            padding: None,
            precision: None,
        }),
    });
    placeholder(input)
}

enum Count {
    Width(Width<Reference>),
    Option(String),
}

fn form(input: Input<'_>) -> Parsed<'_, PlaceholderForm> {
    let alignment = token("an alignment", |token| {
        let mut characters = token.text.chars().rev();
        let alignment = match characters.next()? {
            '<' => Alignment::Left,
            '^' => Alignment::Center,
            '>' => Alignment::Right,
            _ => return None,
        };
        Some((alignment, characters.next().unwrap_or(' ')))
    });
    let of_number = sequence((number, optional(symbol("$"))), |(number, of_argument)| {
        Count::Width(match of_argument {
            None => Width::Literal(number),
            Some(()) => Width::Argument(Reference::At(number)),
        })
    });
    let of_name = sequence(
        (name, optional(symbol("$"))),
        |(name, of_argument)| match of_argument {
            None => Count::Option(name.text),
            Some(()) => Count::Width(Width::Argument(Reference::Named(name.text))),
        },
    );
    let count = either((of_number, of_name));
    let zero = token("0", |token| (token.text == "0").then_some(()));
    let first = map(symbol("$"), |()| {
        (false, Some(Count::Width(Width::Argument(Reference::At(0)))))
    });
    let after_zero = either((first, map(optional(&count), |count| (true, count))));
    let count = either((
        sequence((zero, after_zero), |(_, count)| count),
        map(optional(&count), |count| (false, count)),
    ));
    let precision = sequence((symbol("."), optional(number)), |((), precision)| precision);
    let flags = (optional(symbol("+")), optional(symbol("#")));
    let flags = sequence(flags, |(sign, alternate)| {
        (sign.is_some(), alternate.is_some())
    });
    let parts = (
        optional(alignment),
        flags,
        count,
        optional(precision),
        many(no_brace),
    );
    let form = sequence(parts, |(alignment, flags, count, precision, more)| {
        let (has_zeros, count) = count;
        let (width, option) = match count {
            None => (None, String::new()),
            Some(Count::Width(width)) => (Some(width), String::new()),
            Some(Count::Option(option)) => (None, option),
        };
        let more = more.concat();
        let presentation = match (flags, option.as_str(), precision, more.trim()) {
            (_, "", Some(None), _) => None,
            ((false, false), "", _, "") => Some(Presentation::Display),
            ((has_sign, is_alternate), "", _, "?") => Some(Presentation::Debug {
                layout: match is_alternate {
                    true => Layout::Indented,
                    false => Layout::Line,
                },
                has_sign,
            }),
            _ => None,
        };
        let Some(presentation) = presentation else {
            let (has_sign, is_alternate) = flags;
            let flags = [(has_sign, "+"), (is_alternate, "#")].into_iter();
            let flags = flags.filter_map(|(is_written, flag)| is_written.then_some(flag));
            let precision = precision.map(|precision| match precision {
                Some(precision) => format!(".{precision}"),
                None => ".".to_string(),
            });
            let written = flags.map(str::to_string).chain([option]).chain(precision);
            let written: String = written.chain([more.trim().to_string()]).collect();
            return PlaceholderForm::Unsupported(written);
        };
        let (alignment, fill) = alignment.unzip();
        PlaceholderForm::Supported {
            presentation,
            padding: width.map(|width| Padding {
                fill: fill.unwrap_or(' '),
                alignment,
                has_zeros,
                width,
            }),
            precision: precision.flatten(),
        }
    });
    form(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{Error, Reason};
    use crate::parse::combinator::Failure;
    use crate::parse::lexer::lex;

    #[test]
    fn when_format_with_doubled_braces_then_returns_one_text() {
        let cases = [
            ("a b", vec!["a b"]),
            ("", vec![]),
            ("{{a}}", vec!["{a}"]),
            ("}}{{{{", vec!["}{{"]),
            ("a: <b", vec!["a: <b"]),
        ];
        for (text, expected) in cases {
            let source = format!("\"{text}\"");
            let tokens = lex(&source);
            let (pieces, _) = format(Input::new(&tokens)).unwrap();
            let expected = expected.into_iter().map(str::to_string);
            let expected: Vec<Piece> = expected.map(Piece::Text).collect();
            assert_eq!(pieces, expected, "{text}");
        }
    }

    #[test]
    fn when_format_with_placeholders_then_returns_the_argument_each_refers_to() {
        let named = |name: &str| Reference::Named(name.to_string());
        let cases = [
            ("{}{}", vec![Reference::At(0), Reference::At(1)]),
            ("{1}{}", vec![Reference::At(1), Reference::At(0)]),
            (
                "{a}{}{type }",
                vec![named("a"), Reference::At(0), named("type")],
            ),
            ("{ }{12:}", vec![Reference::At(0), Reference::At(12)]),
        ];
        for (text, expected) in cases {
            let source = format!("\"{text}\"");
            let tokens = lex(&source);
            let (pieces, _) = format(Input::new(&tokens)).unwrap();
            let expected = expected.into_iter().map(|argument| {
                Piece::Placeholder(Placeholder {
                    line: 1,
                    argument,
                    form: PlaceholderForm::Supported {
                        presentation: Presentation::Display,
                        padding: None,
                        precision: None,
                    },
                })
            });
            let expected: Vec<Piece> = expected.collect();
            assert_eq!(pieces, expected, "{text}");
        }
    }

    #[test]
    fn when_format_with_width_then_returns_its_padding() {
        let named = || Width::Argument(Reference::Named("a".to_string()));
        let first = || Width::Argument(Reference::At(0));
        let (left, center, right) = (Alignment::Left, Alignment::Center, Alignment::Right);
        let cases = [
            ("5", ' ', None, false, Width::Literal(5)),
            ("<5", ' ', Some(left), false, Width::Literal(5)),
            ("^5 ", ' ', Some(center), false, Width::Literal(5)),
            ("値>65535", '値', Some(right), false, Width::Literal(65535)),
            ("}<5", '}', Some(left), false, Width::Literal(5)),
            ("<<5", '<', Some(left), false, Width::Literal(5)),
            ("0<5", '0', Some(left), false, Width::Literal(5)),
            ("05", ' ', None, true, Width::Literal(5)),
            ("*^010", '*', Some(center), true, Width::Literal(10)),
            ("a$", ' ', None, false, named()),
            ("0a$", ' ', None, true, named()),
            (">a$", ' ', Some(right), false, named()),
            ("0$", ' ', None, false, first()),
            ("00$", ' ', None, true, first()),
            ("12$", ' ', None, false, Width::Argument(Reference::At(12))),
        ];
        for (text, fill, alignment, has_zeros, width) in cases {
            let source = format!("\"{{:{text}}}\"");
            let tokens = lex(&source);
            let (pieces, _) = format(Input::new(&tokens)).unwrap();
            let expected = [Piece::Placeholder(Placeholder {
                line: 1,
                argument: Reference::At(0),
                form: PlaceholderForm::Supported {
                    presentation: Presentation::Display,
                    padding: Some(Padding {
                        fill,
                        alignment,
                        has_zeros,
                        width,
                    }),
                    precision: None,
                },
            })];
            assert_eq!(pieces, expected, "{text}");
        }
    }

    #[test]
    fn when_format_with_precision_then_returns_it_beside_the_padding() {
        let cases = [
            (".2", None, 2),
            (".0 ", None, 0),
            ("8.3", Some((None, false)), 3),
            ("08.12", Some((None, true)), 12),
            ("<8.1", Some((Some(Alignment::Left), false)), 1),
            (">.1", None, 1),
        ];
        for (text, padding, precision) in cases {
            let source = format!("\"{{:{text}}}\"");
            let tokens = lex(&source);
            let (pieces, _) = format(Input::new(&tokens)).unwrap();
            let padding = padding.map(|(alignment, has_zeros)| Padding {
                fill: ' ',
                alignment,
                has_zeros,
                width: Width::Literal(8),
            });
            let expected = [Piece::Placeholder(Placeholder {
                line: 1,
                argument: Reference::At(0),
                form: PlaceholderForm::Supported {
                    presentation: Presentation::Display,
                    padding,
                    precision: Some(precision),
                },
            })];
            assert_eq!(pieces, expected, "{text}");
        }
    }

    #[test]
    fn when_format_with_question_mark_then_returns_debug_with_its_flags() {
        let (line, indented) = (Layout::Line, Layout::Indented);
        let zeros = (None, true, 5);
        let cases = [
            ("?", line, false, None, None),
            ("? ", line, false, None, None),
            ("#?", indented, false, None, None),
            ("+?", line, true, None, None),
            ("<?", line, false, None, None),
            ("5?", line, false, Some((None, false, 5)), None),
            (".3?", line, false, None, Some(3)),
            ("+#05.0?", indented, true, Some(zeros), Some(0)),
            (
                "*^+12?",
                line,
                true,
                Some((Some(Alignment::Center), false, 12)),
                None,
            ),
        ];
        for (text, layout, has_sign, padding, precision) in cases {
            let source = format!("\"{{:{text}}}\"");
            let tokens = lex(&source);
            let (pieces, _) = format(Input::new(&tokens)).unwrap();
            let padding = padding.map(|(alignment, has_zeros, width)| Padding {
                fill: if alignment.is_some() { '*' } else { ' ' },
                alignment,
                has_zeros,
                width: Width::Literal(width),
            });
            let expected = [Piece::Placeholder(Placeholder {
                line: 1,
                argument: Reference::At(0),
                form: PlaceholderForm::Supported {
                    presentation: Presentation::Debug { layout, has_sign },
                    padding,
                    precision,
                },
            })];
            assert_eq!(pieces, expected, "{text}");
        }
    }

    #[test]
    fn when_format_with_alignment_without_width_then_returns_a_plain_placeholder() {
        for text in [">", "*^", "0", " "] {
            let source = format!("\"{{:{text}}}\"");
            let tokens = lex(&source);
            let (pieces, _) = format(Input::new(&tokens)).unwrap();
            let is_plain = matches!(
                &pieces[..],
                [Piece::Placeholder(Placeholder {
                    form: PlaceholderForm::Supported {
                        presentation: Presentation::Display,
                        padding: None,
                        precision: None,
                    },
                    ..
                })]
            );
            assert!(is_plain, "{text}: {pieces:?}");
        }
    }

    #[test]
    fn when_format_with_other_options_then_returns_them_as_written() {
        let cases = [
            ("x?", "x?"),
            ("#X?", "#X?"),
            ("-?", "-?"),
            ("5x", "x"),
            ("#010b", "#b"),
            (">+5", "+"),
            ("#", "#"),
            ("+#", "+#"),
            (".", "."),
            (".?", ".?"),
            (".3x", ".3x"),
            (".05", ".05"),
            ("5.2$", ".2$"),
            ("+.2", "+.2"),
            (".*?", ".*?"),
            ("w$.p$", ".p$"),
            (".*", ".*"),
            ("e ", "e"),
        ];
        for (text, option) in cases {
            let source = format!("\"\n{{:{text}}}\"");
            let tokens = lex(&source);
            let (pieces, _) = format(Input::new(&tokens)).unwrap();
            let expected = [
                Piece::Text("\n".to_string()),
                Piece::Placeholder(Placeholder {
                    line: 2,
                    argument: Reference::At(0),
                    form: PlaceholderForm::Unsupported(option.to_string()),
                }),
            ];
            assert_eq!(pieces, expected, "{text}");
        }
    }

    #[test]
    fn when_format_with_wrong_braces_then_returns_what_is_there_instead_of_the_right_one() {
        let end = "end of format string";
        let cases = [
            (r#""{""#, 1, end),
            (r#""}""#, 1, end),
            (r#""{a""#, 1, end),
            (r#""a}""#, 1, end),
            (r#""{:<5""#, 1, end),
            (r#""{ a}""#, 1, "a"),
            (r#""{a b}""#, 1, "b"),
            (r#""{-1}""#, 1, "-"),
            (r#""{{}b""#, 1, "b"),
            (r#""{70000}""#, 1, "70000"),
            ("\"one\ntwo {a}\nthree {a b}\"", 3, "b"),
            ("r\"one\n\\{a b}\"", 2, "b"),
            ("\"one \\\n  two \\\n  {a b}\"", 3, "b"),
            ("\"one\n}\ntwo\"", 2, "end of line"),
            ("\"one {a\n\"", 2, end),
            ("\"one {a \\\n\n  \"", 3, end),
        ];
        for (source, line, found) in cases {
            let tokens = lex(source);
            let found = found.to_string();
            let expected = "}";
            let reason = Reason::Syntax { found, expected };
            assert_eq!(
                format(Input::new(&tokens)).map(|(pieces, _)| pieces),
                Err(Failure::Inside(Error { line, reason })),
                "{source}"
            );
        }
    }

    #[test]
    fn when_format_with_name_that_go_does_not_allow_then_returns_what_go_allows_there() {
        let cases = [
            ("{😀}", "😀"),
            ("{a😀}", "a😀"),
            ("{:😀$}", "😀"),
            ("{:>😀$}", "😀"),
            ("{:0😀$}", "😀"),
        ];
        for (text, found) in cases {
            let source = format!("\"{text}\"");
            let tokens = lex(&source);
            let reason = Reason::Syntax {
                found: found.to_string(),
                expected: "a name of letters and digits that Go allows",
            };
            let expected = Err(Failure::Inside(Error { line: 1, reason }));
            let found = format(Input::new(&tokens)).map(|(pieces, _)| pieces);
            assert_eq!(found, expected, "{text}");
        }
    }

    #[test]
    fn when_format_with_other_character_where_no_name_fits_then_returns_the_brace_it_expects() {
        let cases = [
            ("{a 😀}", "😀"),
            ("{0😀}", "😀"),
            ("}😀", "😀"),
            ("}。{}", "。"),
        ];
        for (text, found) in cases {
            let source = format!("\"{text}\"");
            let tokens = lex(&source);
            let reason = Reason::Syntax {
                found: found.to_string(),
                expected: "}",
            };
            let expected = Err(Failure::Inside(Error { line: 1, reason }));
            let found = format(Input::new(&tokens)).map(|(pieces, _)| pieces);
            assert_eq!(found, expected, "{text}");
        }
    }

    #[test]
    fn when_format_with_other_character_outside_names_then_returns_it_as_written() {
        let placeholder = |form| {
            Piece::Placeholder(Placeholder {
                line: 1,
                argument: Reference::At(0),
                form,
            })
        };
        let text = |text: &str| Piece::Text(text.to_string());
        let plain = PlaceholderForm::Supported {
            presentation: Presentation::Display,
            padding: None,
            precision: None,
        };
        let filled = PlaceholderForm::Supported {
            presentation: Presentation::Display,
            padding: Some(Padding {
                fill: '😀',
                alignment: Some(Alignment::Center),
                has_zeros: false,
                width: Width::Literal(5),
            }),
            precision: None,
        };
        let option = PlaceholderForm::Unsupported("😀".to_string());
        let cases = [
            ("a 😀。", vec![text("a 😀。")]),
            ("{}😀", vec![placeholder(plain), text("😀")]),
            ("{:😀^5}", vec![placeholder(filled)]),
            ("{:5😀}", vec![placeholder(option)]),
        ];
        for (text, expected) in cases {
            let source = format!("\"{text}\"");
            let tokens = lex(&source);
            let (pieces, _) = format(Input::new(&tokens)).unwrap();
            assert_eq!(pieces, expected, "{text}");
        }
    }
}
