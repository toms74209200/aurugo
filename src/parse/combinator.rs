use std::convert::identity;

use crate::parse::lexer::Token;

const DEEPEST_NESTING: usize = 128;
const LONGEST_CHAIN: usize = 256;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Input<'a> {
    pub(crate) tokens: &'a [Token<'a>],
    nesting: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Failure {
    Declined(Unexpected),
    Refused(Unexpected),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Unexpected {
    pub(crate) unread: usize,
    pub(crate) expected: &'static str,
}

pub(crate) type Parsed<'a, T> = Result<(T, Input<'a>), Failure>;

pub(crate) trait Parser<'a, T>: Fn(Input<'a>) -> Parsed<'a, T> {}

impl<'a, T, P> Parser<'a, T> for P where P: Fn(Input<'a>) -> Parsed<'a, T> {}

impl<'a> Input<'a> {
    pub(crate) fn new(tokens: &'a [Token<'a>]) -> Self {
        Input { tokens, nesting: 0 }
    }
}

pub(crate) fn token<'a, T>(
    expected: &'static str,
    read: impl Fn(&Token<'a>) -> Option<T>,
) -> impl Parser<'a, T> {
    move |input: Input<'a>| {
        let taken = input.tokens.split_first();
        match taken.and_then(|(first, tokens)| Some((read(first)?, tokens))) {
            Some((value, tokens)) => Ok((value, Input { tokens, ..input })),
            None => Err(Failure::Declined(Unexpected {
                unread: input.tokens.len(),
                expected,
            })),
        }
    }
}

pub(crate) trait Sequence<'a, Values> {
    fn parse(&self, input: Input<'a>) -> Parsed<'a, Values>;
}

macro_rules! sequence_of {
    ($($index:tt: $parser:ident -> $type:ident $value:ident),+) => {
        impl<'a, $($parser, $type),+> Sequence<'a, ($($type,)+)> for ($($parser,)+)
        where
            $($parser: Parser<'a, $type>),+
        {
            fn parse(&self, input: Input<'a>) -> Parsed<'a, ($($type,)+)> {
                $(let ($value, input) = (self.$index)(input)?;)+
                Ok((($($value,)+), input))
            }
        }
    };
}

sequence_of!(0: P0 -> A a, 1: P1 -> B b);
sequence_of!(0: P0 -> A a, 1: P1 -> B b, 2: P2 -> C c);
sequence_of!(0: P0 -> A a, 1: P1 -> B b, 2: P2 -> C c, 3: P3 -> D d, 4: P4 -> E e);
sequence_of!(0: P0 -> A a, 1: P1 -> B b, 2: P2 -> C c, 3: P3 -> D d, 4: P4 -> E e, 5: P5 -> F f);
sequence_of!(0: P0 -> A a, 1: P1 -> B b, 2: P2 -> C c, 3: P3 -> D d, 4: P4 -> E e, 5: P5 -> F f, 6: P6 -> G g);

pub(crate) fn sequence<'a, V, T>(
    parts: impl Sequence<'a, V>,
    build: impl Fn(V) -> T,
) -> impl Parser<'a, T> {
    move |input| {
        let (values, rest) = parts.parse(input).map_err(|failure| match failure {
            Failure::Declined(unexpected) if unexpected.unread < input.tokens.len() => {
                Failure::Refused(unexpected)
            }
            settled => settled,
        })?;
        Ok((build(values), rest))
    }
}

pub(crate) trait Alternatives<'a, T> {
    fn parse(&self, input: Input<'a>) -> Parsed<'a, T>;
}

macro_rules! alternatives_of {
    ($($index:tt: $parser:ident),+) => {
        impl<'a, T, First, $($parser),+> Alternatives<'a, T> for (First, $($parser),+)
        where
            First: Parser<'a, T>,
            $($parser: Parser<'a, T>),+
        {
            fn parse(&self, input: Input<'a>) -> Parsed<'a, T> {
                let parsed = (self.0)(input);
                $(let parsed = match parsed {
                    Err(Failure::Declined(_)) => (self.$index)(input),
                    settled => settled,
                };)+
                parsed
            }
        }
    };
}

alternatives_of!(1: P1);
alternatives_of!(1: P1, 2: P2);
alternatives_of!(1: P1, 2: P2, 3: P3, 4: P4, 5: P5);

pub(crate) fn either<'a, T>(alternatives: impl Alternatives<'a, T>) -> impl Parser<'a, T> {
    move |input| alternatives.parse(input)
}

pub(crate) fn map<'a, A, B>(
    parser: impl Parser<'a, A>,
    build: impl Fn(A) -> B,
) -> impl Parser<'a, B> {
    move |input| {
        let (value, rest) = parser(input)?;
        Ok((build(value), rest))
    }
}

pub(crate) fn expecting<'a, T>(
    expected: &'static str,
    parser: impl Parser<'a, T>,
) -> impl Parser<'a, T> {
    move |input: Input<'a>| match parser(input) {
        Err(Failure::Declined(Unexpected { unread, .. })) => {
            Err(Failure::Declined(Unexpected { unread, expected }))
        }
        parsed => parsed,
    }
}

pub(crate) fn optional<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, Option<T>> {
    move |input: Input<'a>| match parser(input) {
        Ok((value, rest)) => Ok((Some(value), rest)),
        Err(Failure::Declined(_)) => Ok((None, input)),
        Err(refused) => Err(refused),
    }
}

fn repeat<'a, T>(
    parser: impl Parser<'a, T>,
    goes_on: impl Fn(&T) -> bool,
) -> impl Parser<'a, Vec<T>> {
    let next = optional(parser);
    move |input| {
        let steps = std::iter::successors(Some(next(input)), |step| match step {
            Ok((Some(value), rest)) if goes_on(value) => Some(next(*rest)),
            _ => None,
        });
        let steps = steps.collect::<Result<Vec<_>, Failure>>()?;
        let rest = steps.last().map_or(input, |(_, rest)| *rest);
        let values = steps.into_iter().filter_map(|(value, _)| value).collect();
        Ok((values, rest))
    }
}

pub(crate) fn many<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, Vec<T>> {
    repeat(parser, |_| true)
}

pub(crate) fn separated<'a, T>(
    parser: impl Parser<'a, T>,
    separator: impl Parser<'a, ()>,
) -> impl Parser<'a, Vec<T>> {
    let item = sequence((parser, optional(separator)), identity);
    let items = repeat(item, |(_, separator)| separator.is_some());
    map(items, |items| {
        items.into_iter().map(|(value, _)| value).collect()
    })
}

pub(crate) fn chain<'a, T, S>(
    first: impl Parser<'a, T>,
    step: impl Parser<'a, S>,
    join: impl Fn(T, S) -> T,
) -> impl Parser<'a, T> {
    let steps = many(step);
    move |input| {
        let (first, rest) = first(input)?;
        let (steps, after) = steps(rest)?;
        if steps.len() > LONGEST_CHAIN {
            return Err(Failure::Refused(Unexpected {
                unread: rest.tokens.len(),
                expected: "a shorter expression",
            }));
        }
        Ok((steps.into_iter().fold(first, &join), after))
    }
}

pub(crate) fn nested<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, T> {
    move |input: Input<'a>| {
        if input.nesting == DEEPEST_NESTING {
            return Err(Failure::Refused(Unexpected {
                unread: input.tokens.len(),
                expected: "less nesting",
            }));
        }
        let inside = Input {
            nesting: input.nesting + 1,
            ..input
        };
        let (value, rest) = parser(inside)?;
        let outside = Input {
            nesting: input.nesting,
            ..rest
        };
        Ok((value, outside))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::lexer::lex;
    use crate::parse::token::symbol;

    #[test]
    fn when_token_with_reader_then_returns_value_or_declines() {
        let cases = [("a ;", Ok(("a", 1))), ("", Err(0)), ("; a", Err(2))];
        for (source, expected) in cases {
            let tokens = lex(source);
            let name = token("a name", |token| match token.kind {
                crate::parse::lexer::Kind::Name(name) => Some(name),
                _ => None,
            });
            let parsed = name(Input::new(&tokens)).map(|(name, rest)| (name, rest.tokens.len()));
            let expected = expected.map_err(|unread| {
                Failure::Declined(Unexpected {
                    unread,
                    expected: "a name",
                })
            });
            assert_eq!(parsed, expected, "{source}");
        }
    }

    #[test]
    fn when_sequence_with_failure_then_returns_refused_only_after_the_first_token() {
        let cases = [
            ("( ) ;", Ok(1)),
            (
                "; )",
                Err(Failure::Declined(Unexpected {
                    unread: 2,
                    expected: "(",
                })),
            ),
            (
                "( ;",
                Err(Failure::Refused(Unexpected {
                    unread: 1,
                    expected: ")",
                })),
            ),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let pair = sequence((symbol("("), symbol(")")), identity);
            let unread = pair(Input::new(&tokens)).map(|(_, rest)| rest.tokens.len());
            assert_eq!(unread, expected, "{source}");
        }
    }

    #[test]
    fn when_either_with_alternatives_then_returns_first_that_does_not_decline() {
        let cases = [
            ("( )", Ok("parentheses")),
            ("{", Ok("brace")),
            (
                "( {",
                Err(Failure::Refused(Unexpected {
                    unread: 1,
                    expected: ")",
                })),
            ),
            (
                ";",
                Err(Failure::Declined(Unexpected {
                    unread: 1,
                    expected: "{",
                })),
            ),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let parser = either((
                sequence((symbol("("), symbol(")")), |_| "parentheses"),
                map(symbol("{"), |()| "brace"),
            ));
            let value = parser(Input::new(&tokens)).map(|(value, _)| value);
            assert_eq!(value, expected, "{source}");
        }
    }

    #[test]
    fn when_expecting_with_failure_then_returns_name_only_if_declined() {
        let cases = [
            ("{ }", Ok(())),
            (
                "(",
                Err(Failure::Declined(Unexpected {
                    unread: 1,
                    expected: "braces",
                })),
            ),
            (
                "{ (",
                Err(Failure::Refused(Unexpected {
                    unread: 1,
                    expected: "}",
                })),
            ),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let braces = expecting("braces", sequence((symbol("{"), symbol("}")), |_| ()));
            let value = braces(Input::new(&tokens)).map(|(value, _)| value);
            assert_eq!(value, expected, "{source}");
        }
    }

    #[test]
    fn when_optional_with_failure_then_returns_none_only_if_declined() {
        let cases = [
            ("( )", Ok((Some(()), 0))),
            (";", Ok((None, 1))),
            (
                "( ;",
                Err(Failure::Refused(Unexpected {
                    unread: 1,
                    expected: ")",
                })),
            ),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let pair = optional(sequence((symbol("("), symbol(")")), |_| ()));
            let parsed = pair(Input::new(&tokens)).map(|(value, rest)| (value, rest.tokens.len()));
            assert_eq!(parsed, expected, "{source}");
        }
    }

    #[test]
    fn when_many_with_steps_then_returns_values_until_one_declines() {
        let cases = [
            ("", Ok((0, 0))),
            ("() () ;", Ok((2, 1))),
            (
                "() ( ;",
                Err(Failure::Refused(Unexpected {
                    unread: 1,
                    expected: ")",
                })),
            ),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let pairs = many(sequence((symbol("("), symbol(")")), |_| ()));
            let parsed = pairs(Input::new(&tokens));
            let parsed = parsed.map(|(values, rest)| (values.len(), rest.tokens.len()));
            assert_eq!(parsed, expected, "{source}");
        }
    }

    #[test]
    fn when_separated_with_lists_then_returns_values_with_trailing_separator() {
        for (source, count, unread) in [("", 0, 0), ("(", 1, 0), ("(, (,", 2, 0), ("( (", 1, 1)] {
            let tokens = lex(source);
            let list = separated(symbol("("), symbol(","));
            let parsed = list(Input::new(&tokens));
            let parsed = parsed.map(|(values, rest)| (values.len(), rest.tokens.len()));
            assert_eq!(parsed, Ok((count, unread)), "{source}");
        }
    }

    #[test]
    fn when_chain_with_steps_then_returns_value_joined_from_the_left() {
        let tokens = lex("= - = - = ;");
        let digit = || map(symbol("="), |()| "1".to_string());
        let step = sequence((symbol("-"), digit()), |(_, right)| right);
        let parser = chain(digit(), step, |left, right| format!("({left}-{right})"));
        let parsed = parser(Input::new(&tokens)).map(|(value, rest)| (value, rest.tokens.len()));
        assert_eq!(parsed, Ok(("((1-1)-1)".to_string(), 1)));
    }

    #[test]
    fn when_chain_with_steps_at_the_limit_then_returns_whether_there_are_more() {
        let refused = Failure::Refused(Unexpected {
            unread: LONGEST_CHAIN + 1,
            expected: "a shorter expression",
        });
        let cases = [
            (LONGEST_CHAIN, Ok(LONGEST_CHAIN)),
            (LONGEST_CHAIN + 1, Err(refused)),
        ];
        for (steps, expected) in cases {
            let source = format!("={}", "-".repeat(steps));
            let tokens = lex(&source);
            let count = chain(map(symbol("="), |()| 0), symbol("-"), |count, ()| count + 1);
            let value = count(Input::new(&tokens)).map(|(value, _)| value);
            assert_eq!(value, expected, "{steps}");
        }
    }

    #[test]
    fn when_nested_with_depth_at_the_limit_then_returns_whether_it_is_deeper() {
        let refused = Failure::Refused(Unexpected {
            unread: 1,
            expected: "less nesting",
        });
        let cases = [
            (0, Ok(0)),
            (DEEPEST_NESTING - 1, Ok(DEEPEST_NESTING - 1)),
            (DEEPEST_NESTING, Err(refused)),
        ];
        for (nesting, expected) in cases {
            let tokens = lex("=");
            let input = Input {
                tokens: &tokens,
                nesting,
            };
            let after = nested(symbol("="))(input).map(|((), rest)| rest.nesting);
            assert_eq!(after, expected, "{nesting}");
        }
    }
}
