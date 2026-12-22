use crate::parse::lexer::Token;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Input<'a> {
    pub(crate) tokens: &'a [Token<'a>],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Failure {
    pub(crate) unread: usize,
    pub(crate) expected: &'static str,
}

pub(crate) type Parsed<'a, T> = Result<(T, Input<'a>), Failure>;

pub(crate) trait Parser<'a, T>: Fn(Input<'a>) -> Parsed<'a, T> {}

impl<'a, T, P> Parser<'a, T> for P where P: Fn(Input<'a>) -> Parsed<'a, T> {}

impl<'a> Input<'a> {
    pub(crate) fn new(tokens: &'a [Token<'a>]) -> Self {
        Input { tokens }
    }
}

pub(crate) fn token<'a, T>(
    expected: &'static str,
    read: impl Fn(&Token<'a>) -> Option<T>,
) -> impl Parser<'a, T> {
    move |input: Input<'a>| {
        let taken = input.tokens.split_first();
        match taken.and_then(|(first, tokens)| Some((read(first)?, tokens))) {
            Some((value, tokens)) => Ok((value, Input { tokens })),
            None => Err(Failure {
                unread: input.tokens.len(),
                expected,
            }),
        }
    }
}

pub(crate) fn map<'a, A, B>(
    parser: impl Parser<'a, A>,
    convert: impl Fn(A) -> B,
) -> impl Parser<'a, B> {
    move |input| {
        let (value, rest) = parser(input)?;
        Ok((convert(value), rest))
    }
}

pub(crate) fn both<'a, A, B>(
    first: impl Parser<'a, A>,
    second: impl Parser<'a, B>,
) -> impl Parser<'a, (A, B)> {
    move |input| {
        let (a, rest) = first(input)?;
        let (b, rest) = second(rest)?;
        Ok(((a, b), rest))
    }
}

pub(crate) fn after<'a, A, B>(
    skipped: impl Parser<'a, A>,
    kept: impl Parser<'a, B>,
) -> impl Parser<'a, B> {
    map(both(skipped, kept), |(_, value)| value)
}

pub(crate) fn before<'a, A, B>(
    kept: impl Parser<'a, A>,
    skipped: impl Parser<'a, B>,
) -> impl Parser<'a, A> {
    map(both(kept, skipped), |(value, _)| value)
}

pub(crate) fn either<'a, T>(
    first: impl Parser<'a, T>,
    second: impl Parser<'a, T>,
) -> impl Parser<'a, T> {
    move |input: Input<'a>| match first(input) {
        Err(failure) if failure.unread == input.tokens.len() => second(input),
        parsed => parsed,
    }
}

pub(crate) fn expecting<'a, T>(
    expected: &'static str,
    parser: impl Parser<'a, T>,
) -> impl Parser<'a, T> {
    move |input: Input<'a>| match parser(input) {
        Err(failure) if failure.unread == input.tokens.len() => Err(Failure {
            unread: input.tokens.len(),
            expected,
        }),
        parsed => parsed,
    }
}

pub(crate) fn optional<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, Option<T>> {
    move |input: Input<'a>| match parser(input) {
        Ok((value, rest)) => Ok((Some(value), rest)),
        Err(failure) if failure.unread == input.tokens.len() => Ok((None, input)),
        Err(failure) => Err(failure),
    }
}

pub(crate) fn many<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, Vec<T>> {
    move |input| {
        let mut values = Vec::new();
        let mut rest = input;
        loop {
            match parser(rest) {
                Ok((value, next)) => {
                    values.push(value);
                    rest = next;
                }
                Err(failure) if failure.unread == rest.tokens.len() => return Ok((values, rest)),
                Err(failure) => return Err(failure),
            }
        }
    }
}

pub(crate) fn separated<'a, T, S>(
    parser: impl Parser<'a, T>,
    separator: impl Parser<'a, S>,
) -> impl Parser<'a, Vec<T>> {
    move |input| {
        let mut values = Vec::new();
        let mut rest = input;
        while let (Some(value), next) = optional(&parser)(rest)? {
            values.push(value);
            let (separated, next) = optional(&separator)(next)?;
            rest = next;
            if separated.is_none() {
                break;
            }
        }
        Ok((values, rest))
    }
}

pub(crate) fn chain<'a, T, O>(
    operand: impl Parser<'a, T>,
    operator: impl Parser<'a, O>,
    join: impl Fn(T, O, T) -> T,
) -> impl Parser<'a, T> {
    move |input| {
        let (first, rest) = operand(input)?;
        let (others, rest) = many(both(&operator, &operand))(rest)?;
        let joined = others
            .into_iter()
            .fold(first, |left, (operator, right)| join(left, operator, right));
        Ok((joined, rest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::lexer::lex;
    use crate::parse::token::symbol;

    #[test]
    fn when_either_with_alternatives_then_returns_first_that_starts() {
        let cases = [
            ("(", Ok(0)),
            ("{ }", Ok(0)),
            ("{ ;", Err((1, "}"))),
            (";", Err((1, "{"))),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let parser = either(symbol("("), after(symbol("{"), symbol("}")));
            let seen = parser(Input::new(&tokens))
                .map(|(_, rest)| rest.tokens.len())
                .map_err(|failure| (failure.unread, failure.expected));
            assert_eq!(seen, expected, "{source}");
        }
    }

    #[test]
    fn when_expecting_with_failure_then_returns_name_only_at_start() {
        for (source, expected) in [("(", Some("braces")), ("{ (", Some("}")), ("{ }", None)] {
            let tokens = lex(source);
            let parser = expecting("braces", both(symbol("{"), symbol("}")));
            let failure = parser(Input::new(&tokens)).err();
            assert_eq!(
                failure.map(|failure| failure.expected),
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn when_repeating_with_partial_match_then_returns_failure_inside_it() {
        let pair = || both(symbol("("), symbol(")"));
        let tokens = lex("( ) ( ;");
        let unread = |failure: Option<Failure>| failure.map(|failure| failure.unread);
        let input = Input::new(&tokens);
        let start = Input::new(&tokens[2..]);
        assert_eq!(unread(many(pair())(input).err()), Some(1));
        assert_eq!(unread(optional(pair())(start).err()), Some(1));
        assert_eq!(unread(separated(pair(), symbol(","))(start).err()), Some(1));
        assert_eq!(unread(separated(symbol("("), pair())(start).err()), None);
        let separator = both(symbol(")"), symbol(";"));
        assert_eq!(
            unread(separated(symbol("("), separator)(input).err()),
            Some(2)
        );
    }

    #[test]
    fn when_separated_with_lists_then_returns_values_with_trailing_separator() {
        for (source, count, unread) in [("", 0, 0), ("(", 1, 0), ("(, (,", 2, 0), ("( (", 1, 1)] {
            let tokens = lex(source);
            let parsed = separated(symbol("("), symbol(","))(Input::new(&tokens));
            let seen = parsed.map(|(values, rest)| (values.len(), rest.tokens.len()));
            assert_eq!(seen, Ok((count, unread)), "{source}");
        }
    }

    #[test]
    fn when_chain_with_operators_then_returns_left_associated_value() {
        let cases = [
            ("= - = - =", Ok("((1-1)-1)")),
            ("- =", Err(2)),
            ("= - ;", Err(1)),
        ];
        for (source, expected) in cases {
            let tokens = lex(source);
            let digit = || map(symbol("="), |()| "1".to_string());
            let parser = chain(digit(), symbol("-"), |left, (), right| {
                format!("({left}-{right})")
            });
            let seen = parser(Input::new(&tokens));
            let seen = seen
                .map(|(value, _)| value)
                .map_err(|failure| failure.unread);
            assert_eq!(seen, expected.map(str::to_string), "{source}");
        }
    }
}
