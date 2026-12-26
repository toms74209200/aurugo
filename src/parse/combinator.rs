use std::convert::identity;
use std::ops::ControlFlow;

use crate::error::Error;
use crate::parse::lexer::Token;

const TALLEST_TREE: usize = 1024;

#[derive(Clone, Copy)]
pub(crate) struct Input<'a> {
    pub(crate) tokens: &'a [Token<'a>],
    nesting: usize,
    height: usize,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Failure {
    Declined(Unexpected),
    Refused(Unexpected),
    Inside(Error),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Unexpected {
    pub(crate) unread: usize,
    pub(crate) expected: &'static str,
}

pub(crate) type Parsed<'a, T> = Result<(T, Input<'a>), Failure>;

pub(crate) trait Parser<'a, T>: Fn(Input<'a>) -> Parsed<'a, T> {}

impl<'a, T, P> Parser<'a, T> for P where P: Fn(Input<'a>) -> Parsed<'a, T> {}

impl Failure {
    fn since(self, start: Input<'_>) -> Self {
        match self {
            Failure::Declined(unexpected) if unexpected.unread < start.tokens.len() => {
                Failure::Refused(unexpected)
            }
            settled => settled,
        }
    }
}

impl<'a> Input<'a> {
    pub(crate) fn new(tokens: &'a [Token<'a>]) -> Self {
        Input {
            tokens,
            nesting: 0,
            height: 0,
        }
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

pub(crate) fn checked<'a, T>(parser: impl Parser<'a, Result<T, Error>>) -> impl Parser<'a, T> {
    move |input| {
        let (checked, rest) = parser(input)?;
        let value = checked.map_err(Failure::Inside)?;
        Ok((value, rest))
    }
}

pub(crate) fn refused<'a, A, T>(
    expected: &'static str,
    parser: impl Parser<'a, A>,
) -> impl Parser<'a, T> {
    move |input: Input<'a>| {
        parser(input)?;
        let unread = input.tokens.len();
        Err(Failure::Refused(Unexpected { unread, expected }))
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
sequence_of!(0: P0 -> A a, 1: P1 -> B b, 2: P2 -> C c, 3: P3 -> D d);
sequence_of!(0: P0 -> A a, 1: P1 -> B b, 2: P2 -> C c, 3: P3 -> D d, 4: P4 -> E e);
sequence_of!(0: P0 -> A a, 1: P1 -> B b, 2: P2 -> C c, 3: P3 -> D d, 4: P4 -> E e, 5: P5 -> F f);

pub(crate) fn sequence<'a, V, T>(
    parts: impl Sequence<'a, V>,
    build: impl Fn(V) -> T,
) -> impl Parser<'a, T> {
    move |input| {
        let parsed = parts.parse(input);
        let (values, rest) = parsed.map_err(|failure| failure.since(input))?;
        Ok((build(values), rest))
    }
}

pub(crate) fn dependent<'a, A, B>(
    first: impl Parser<'a, A>,
    next: impl Fn(&A, Input<'a>) -> Parsed<'a, B>,
) -> impl Parser<'a, (A, B)> {
    continued(first, move |first| {
        let (value, after) = first?;
        let (more, rest) = next(&value, after)?;
        Ok(((value, more), rest))
    })
}

pub(crate) fn continued<'a, A, B>(
    first: impl Parser<'a, A>,
    next: impl Fn(Parsed<'a, A>) -> Parsed<'a, B>,
) -> impl Parser<'a, B> {
    move |input: Input<'a>| {
        let parsed = next(first(Input { height: 0, ..input }));
        let (whole, rest) = parsed.map_err(|failure| failure.since(input))?;
        let height = input.height.max(rest.height);
        Ok((whole, Input { height, ..rest }))
    }
}

pub(crate) fn unless_break<'a, A, B>(
    first: impl Parser<'a, ControlFlow<B, A>>,
    next: impl Fn(Parsed<'a, A>) -> Parsed<'a, B>,
) -> impl Parser<'a, B> {
    continued(first, move |first| match first? {
        (ControlFlow::Continue(value), after) => next(Ok((value, after))),
        (ControlFlow::Break(whole), rest) => Ok((whole, rest)),
    })
}

pub(crate) fn followed<'a, A, B, T>(
    first: Parsed<'a, A>,
    next: impl Parser<'a, B>,
    build: impl Fn((A, B)) -> T,
) -> Parsed<'a, T> {
    let (value, after) = first?;
    let (more, rest) = next(after)?;
    Ok((build((value, more)), rest))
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
alternatives_of!(1: P1, 2: P2, 3: P3);
alternatives_of!(1: P1, 2: P2, 3: P3, 4: P4);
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

pub(crate) fn ahead<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, ()> {
    move |input: Input<'a>| {
        parser(input)?;
        Ok(((), input))
    }
}

fn repeat<'a, T>(
    parser: impl Parser<'a, T>,
    goes_on: impl Fn(&T) -> bool,
) -> impl Parser<'a, Vec<T>> {
    let step = map(optional(parser), move |value| match value {
        Some(value) if goes_on(&value) => ControlFlow::Continue(value),
        last => ControlFlow::Break(last),
    });
    map(until_break(step), |(values, last)| {
        values.into_iter().chain(last).collect()
    })
}

pub(crate) fn many<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, Vec<T>> {
    repeat(parser, |_| true)
}

pub(crate) fn until_break<'a, T, B>(
    parser: impl Parser<'a, ControlFlow<B, T>>,
) -> impl Parser<'a, (Vec<T>, B)> {
    move |input: Input<'a>| {
        let start = (Vec::new(), input);
        let ended =
            (0..=input.tokens.len()).try_fold(start, |(mut values, input), _| {
                match parser(input) {
                    Ok((ControlFlow::Continue(value), rest)) => {
                        values.push(value);
                        ControlFlow::Continue((values, rest))
                    }
                    Ok((ControlFlow::Break(last), rest)) => {
                        ControlFlow::Break(Ok(((values, last), rest)))
                    }
                    Err(failure) => ControlFlow::Break(Err(failure)),
                }
            });
        match ended {
            ControlFlow::Break(parsed) => parsed,
            ControlFlow::Continue((_, rest)) => Err(Failure::Refused(Unexpected {
                unread: rest.tokens.len(),
                expected: "a step that reads a token",
            })),
        }
    }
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

pub(crate) fn chain<'a, T, S, Steps: IntoIterator<Item = S>>(
    first: impl Parser<'a, T>,
    steps: impl Parser<'a, Steps>,
    join: impl Fn(T, S) -> T,
) -> impl Parser<'a, T> {
    continued(first, move |first| extended(first, &steps, &join))
}

pub(crate) fn extended<'a, T, S, Steps: IntoIterator<Item = S>>(
    first: Parsed<'a, T>,
    steps: impl Parser<'a, Steps>,
    join: impl Fn(T, S) -> T,
) -> Parsed<'a, T> {
    let (first, input) = first?;
    let (steps, after) = steps(input)?;
    let steps: Vec<S> = steps.into_iter().collect();
    let height = after.height + steps.len();
    if input.nesting + height > TALLEST_TREE {
        return Err(Failure::Refused(Unexpected {
            unread: input.tokens.len(),
            expected: "a shorter expression",
        }));
    }
    let whole = steps.into_iter().fold(first, join);
    Ok((whole, Input { height, ..after }))
}

pub(crate) fn nested<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, T> {
    move |input: Input<'a>| {
        if input.nesting == TALLEST_TREE {
            return Err(Failure::Refused(Unexpected {
                unread: input.tokens.len(),
                expected: "less nesting",
            }));
        }
        let inside = Input {
            nesting: input.nesting + 1,
            height: 0,
            ..input
        };
        let (value, rest) = parser(inside)?;
        let outside = Input {
            nesting: input.nesting,
            height: input.height.max(rest.height + 1),
            ..rest
        };
        Ok((value, outside))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Reason;
    use crate::parse::lexer::lex;
    use crate::parse::token::symbol;

    #[test]
    fn when_token_with_reader_then_returns_value_or_declines() {
        let cases = [
            ("a ;", Ok(("a".to_string(), 1))),
            ("", Err(0)),
            ("; a", Err(2)),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let name = token("a name", |token| match &token.kind {
                crate::parse::lexer::Kind::Name(name) => Some(name.to_string()),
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
    fn when_checked_with_error_then_returns_it_past_every_alternative() {
        let error = || Error {
            line: 7,
            reason: Reason::Types,
        };
        let tokens = lex("( )");
        let inside = checked(map(symbol("("), |()| Err::<(), _>(error())));
        let parser = optional(sequence(
            (either((&inside, symbol("("))), symbol(")")),
            |_| (),
        ));
        let parsed = parser(Input::new(&tokens)).map(|(value, _)| value);
        assert_eq!(parsed, Err(Failure::Inside(error())));
    }

    #[test]
    fn when_refused_with_what_it_reads_then_returns_refused_before_it() {
        let cases = [
            (
                "( )",
                Failure::Refused(Unexpected {
                    unread: 2,
                    expected: "a bracket",
                }),
            ),
            (
                "{ )",
                Failure::Declined(Unexpected {
                    unread: 2,
                    expected: "(",
                }),
            ),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let parser = refused::<_, ()>("a bracket", symbol("("));
            let parsed = parser(Input::new(&tokens)).map(|(value, _)| value);
            assert_eq!(parsed, Err(expected), "{source}");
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
    fn when_dependent_with_first_value_then_returns_what_the_parser_made_of_it_reads() {
        let cases = [
            ("( ) ;", Ok(1)),
            ("[ ] ;", Ok(1)),
            (
                "; )",
                Err(Failure::Declined(Unexpected {
                    unread: 2,
                    expected: "[",
                })),
            ),
            (
                "( ]",
                Err(Failure::Refused(Unexpected {
                    unread: 1,
                    expected: ")",
                })),
            ),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let opening = |opening, closing| map(symbol(opening), move |()| closing);
            let opening = either((opening("(", ")"), opening("[", "]")));
            let pair = dependent(opening, |closing, input| symbol(closing)(input));
            let unread = pair(Input::new(&tokens)).map(|(_, rest)| rest.tokens.len());
            assert_eq!(unread, expected, "{source}");
        }
    }

    #[test]
    fn when_continued_with_taller_tree_before_it_then_returns_the_greater_height() {
        for (before, expected) in [(0, 3), (1, 3), (3, 3), (4, 4)] {
            let tokens = lex("(=)--");
            let input = Input {
                tokens: &tokens,
                nesting: 0,
                height: before,
            };
            let group = sequence((symbol("("), nested(symbol("=")), symbol(")")), |_| ());
            let parser = continued(group, |group| {
                extended(group, many(symbol("-")), |(), ()| ())
            });
            let after = parser(input).map(|((), rest)| rest.height);
            assert_eq!(after, Ok(expected), "{before}");
        }
    }

    #[test]
    fn when_continued_with_first_value_then_returns_what_the_rest_makes_of_it() {
        let cases = [
            ("( ) ;", Ok(("(".to_string(), 1))),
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
            let opening = map(symbol("("), |()| "(".to_string());
            let pair = continued(opening, |opening| {
                followed(opening, symbol(")"), |(opening, ())| opening)
            });
            let parsed = pair(Input::new(&tokens)).map(|(value, rest)| (value, rest.tokens.len()));
            assert_eq!(parsed, expected, "{source}");
        }
    }

    #[test]
    fn when_unless_break_with_first_value_then_returns_a_break_without_the_rest() {
        let cases = [
            ("( ) ;", Ok(("pair", 1))),
            ("[ ) ;", Ok(("whole", 2))),
            (
                "( ;",
                Err(Failure::Refused(Unexpected {
                    unread: 1,
                    expected: ")",
                })),
            ),
            (
                "; )",
                Err(Failure::Declined(Unexpected {
                    unread: 2,
                    expected: "[",
                })),
            ),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let first = either((
                map(symbol("("), |()| ControlFlow::Continue(())),
                map(symbol("["), |()| ControlFlow::Break("whole")),
            ));
            let parser = unless_break(first, |first| followed(first, symbol(")"), |_| "pair"));
            let parsed =
                parser(Input::new(&tokens)).map(|(value, rest)| (value, rest.tokens.len()));
            assert_eq!(parsed, expected, "{source}");
        }
    }

    #[test]
    fn when_followed_with_parsed_value_then_returns_it_with_what_the_parser_reads() {
        let failure = |expected| {
            Failure::Declined(Unexpected {
                unread: 1,
                expected,
            })
        };
        let cases = [
            (")", Ok("1"), Ok((("1", ()), 0))),
            ("(", Ok("1"), Err(failure(")"))),
            (")", Err(failure("a value")), Err(failure("a value"))),
        ];
        for (source, first, expected) in cases {
            let tokens = lex(source);
            let first = first.map(|value| (value, Input::new(&tokens)));
            let parsed = followed(first, symbol(")"), identity);
            let parsed = parsed.map(|(values, rest)| (values, rest.tokens.len()));
            assert_eq!(parsed, expected, "{source}");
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
    fn when_ahead_with_token_then_returns_without_reading_it() {
        for (source, is_ahead) in [("( ;", true), ("; (", false)] {
            let tokens = lex(source);
            let parsed = ahead(symbol("("))(Input::new(&tokens));
            let unread = parsed.ok().map(|(_, rest)| rest.tokens.len());
            assert_eq!(unread, is_ahead.then_some(2), "{source}");
        }
    }

    #[test]
    fn when_until_break_with_steps_then_returns_the_values_before_the_break() {
        let declined = Failure::Declined(Unexpected {
            unread: 1,
            expected: ")",
        });
        let cases = [
            (")", Ok((0, 0))),
            ("( ( ) (", Ok((2, 1))),
            ("( ;", Err(declined)),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let step = either((
                map(symbol("("), ControlFlow::Continue),
                map(symbol(")"), ControlFlow::Break),
            ));
            let parsed = until_break(step)(Input::new(&tokens));
            let parsed = parsed.map(|((values, ()), rest)| (values.len(), rest.tokens.len()));
            assert_eq!(parsed, expected, "{source}");
        }
    }

    #[test]
    fn when_until_break_with_step_that_reads_nothing_then_returns_refused() {
        let tokens = lex("( )");
        let step = map(ahead(symbol("(")), ControlFlow::<(), ()>::Continue);
        let expected = Failure::Refused(Unexpected {
            unread: 2,
            expected: "a step that reads a token",
        });
        let parsed = until_break(step)(Input::new(&tokens));
        assert_eq!(parsed.map(|(values, _)| values), Err(expected));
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
        let parser = chain(digit(), many(step), |left, right| {
            format!("({left}-{right})")
        });
        let parsed = parser(Input::new(&tokens)).map(|(value, rest)| (value, rest.tokens.len()));
        assert_eq!(parsed, Ok(("((1-1)-1)".to_string(), 1)));
    }

    #[test]
    fn when_chain_with_failure_then_returns_refused_only_after_the_first_token() {
        let cases = [
            ("= - ;", Ok(1)),
            (
                "- ;",
                Err(Failure::Declined(Unexpected {
                    unread: 2,
                    expected: "=",
                })),
            ),
            (
                "= ;",
                Err(Failure::Refused(Unexpected {
                    unread: 1,
                    expected: "-",
                })),
            ),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let step = map(symbol("-"), Some);
            let parsed = chain(symbol("="), step, |(), ()| ())(Input::new(&tokens));
            let unread = parsed.map(|(_, rest)| rest.tokens.len());
            assert_eq!(unread, expected, "{source}");
        }
    }

    #[test]
    fn when_chain_with_height_at_the_limit_then_returns_whether_it_is_taller() {
        let refused = |steps| {
            Err(Failure::Refused(Unexpected {
                unread: steps,
                expected: "a shorter expression",
            }))
        };
        let cases = [
            (0, "=", 0, Ok(0)),
            (0, "=", TALLEST_TREE, Ok(TALLEST_TREE)),
            (0, "=", TALLEST_TREE + 1, refused(TALLEST_TREE + 1)),
            (0, "(=)", TALLEST_TREE - 1, Ok(TALLEST_TREE)),
            (0, "(=)", TALLEST_TREE, refused(TALLEST_TREE)),
            (TALLEST_TREE - 2, "=", 2, Ok(2)),
            (TALLEST_TREE - 2, "=", 3, refused(3)),
            (TALLEST_TREE - 2, "(=)", 1, Ok(2)),
            (TALLEST_TREE - 2, "(=)", 2, refused(2)),
            (TALLEST_TREE, "=", 0, Ok(0)),
        ];
        for (nesting, first, steps, expected) in cases {
            let source = format!("{first}{}", "-".repeat(steps));
            let tokens = lex(&source);
            let input = Input {
                tokens: &tokens,
                nesting,
                height: 0,
            };
            let group = sequence((symbol("("), nested(symbol("=")), symbol(")")), |_| ());
            let operand = either((group, symbol("=")));
            let height = chain(operand, many(symbol("-")), |(), ()| ())(input);
            let height = height.map(|((), rest)| rest.height);
            assert_eq!(height, expected, "{nesting} {first} {steps}");
        }
    }

    #[test]
    fn when_chain_with_taller_tree_before_it_then_returns_the_greater_height() {
        for (before, expected) in [(1, 2), (2, 2), (3, 3)] {
            let tokens = lex("=--");
            let input = Input {
                tokens: &tokens,
                nesting: 0,
                height: before,
            };
            let parser = chain(symbol("="), many(symbol("-")), |(), ()| ());
            let after = parser(input).map(|((), rest)| rest.height);
            assert_eq!(after, Ok(expected), "{before}");
        }
    }

    #[test]
    fn when_nested_with_depth_at_the_limit_then_returns_whether_it_is_deeper() {
        let refused = Failure::Refused(Unexpected {
            unread: 1,
            expected: "less nesting",
        });
        for (nesting, expected) in [
            (0, Ok(())),
            (TALLEST_TREE - 1, Ok(())),
            (TALLEST_TREE, Err(refused)),
        ] {
            let tokens = lex("=");
            let input = Input {
                tokens: &tokens,
                nesting,
                height: 0,
            };
            let value = nested(symbol("="))(input).map(|(value, _)| value);
            assert_eq!(value, expected, "{nesting}");
        }
    }

    #[test]
    fn when_nested_with_nesting_around_it_then_returns_the_same_nesting_after_it() {
        for nesting in [0, 1, TALLEST_TREE - 1] {
            let tokens = lex("=");
            let input = Input {
                tokens: &tokens,
                nesting,
                height: 0,
            };
            let after = nested(symbol("="))(input).map(|((), rest)| rest.nesting);
            assert_eq!(after, Ok(nesting));
        }
    }

    #[test]
    fn when_nested_with_taller_tree_before_it_then_returns_the_greater_height() {
        for (before, expected) in [(0, 1), (1, 1), (2, 2)] {
            let tokens = lex("=");
            let input = Input {
                tokens: &tokens,
                nesting: 0,
                height: before,
            };
            let after = nested(symbol("="))(input).map(|((), rest)| rest.height);
            assert_eq!(after, Ok(expected), "{before}");
        }
    }
}
