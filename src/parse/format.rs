use crate::parse::combinator::{Input, Parsed, either, many, map, optional, sequence, token};
use crate::parse::lexer::{Kind, lex_format};
use crate::parse::token::{end, line, name, symbol};
use crate::primitive::{Alignment, Padding, Width};
use crate::syntax::{Piece, Placeholder, PlaceholderForm, Reference};

pub(crate) fn format(input: Input<'_>) -> Parsed<'_, Vec<Piece>> {
    let format = token("a format string", |token| match &token.kind {
        Kind::Text(text) => {
            let tokens = lex_format(token.line, text);
            let pieces = pieces(Input::new(&tokens));
            pieces.ok().map(|(pieces, _)| pieces)
        }
        _ => None,
    });
    format(input)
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
        (symbol("{"), either((brace("{"), placeholder))),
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
        form: form.unwrap_or(PlaceholderForm::Plain),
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
    let parts = (optional(alignment), count, many(no_brace));
    let form = sequence(parts, |(alignment, (has_zeros, count), more)| {
        let (width, option) = match count {
            None => (None, String::new()),
            Some(Count::Width(width)) => (Some(width), String::new()),
            Some(Count::Option(option)) => (None, option),
        };
        let option = option + &more.concat();
        let (alignment, fill) = alignment.unzip();
        match (option.trim(), width) {
            ("", None) => PlaceholderForm::Plain,
            ("", Some(width)) => PlaceholderForm::Padded(Padding {
                fill: fill.unwrap_or(' '),
                alignment,
                has_zeros,
                width,
            }),
            (option, _) => PlaceholderForm::Unsupported(option.to_string()),
        }
    });
    form(input)
}

#[cfg(test)]
mod tests {
    use super::*;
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
                    form: PlaceholderForm::Plain,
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
                form: PlaceholderForm::Padded(Padding {
                    fill,
                    alignment,
                    has_zeros,
                    width,
                }),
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
                    form: PlaceholderForm::Plain,
                    ..
                })]
            );
            assert!(is_plain, "{text}: {pieces:?}");
        }
    }

    #[test]
    fn when_format_with_other_options_then_returns_them_as_written() {
        let cases = [
            ("?", "?"),
            ("#?", "#?"),
            ("x?", "x?"),
            ("5x", "x"),
            ("#010b", "#010b"),
            (">+5", "+5"),
            (".3", ".3"),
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
    fn when_format_with_braces_that_rust_refuses_then_returns_none() {
        let cases = [
            "{", "}", "{a", "a}", "{ a}", "{a b}", "{:<5", "{-1}", "{{}", "{70000}",
        ];
        for text in cases {
            let source = format!("\"{text}\"");
            let tokens = lex(&source);
            assert!(format(Input::new(&tokens)).is_err(), "{text}");
        }
    }
}
