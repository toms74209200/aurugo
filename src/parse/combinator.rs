use crate::parse::input::Input;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Failure<'a> {
    pub(crate) at: Input<'a>,
    pub(crate) expected: &'static str,
}

pub(crate) type Parsed<'a, T> = Result<(T, Input<'a>), Failure<'a>>;

pub(crate) trait Parser<'a, T>: Fn(Input<'a>) -> Parsed<'a, T> {}

impl<'a, T, P> Parser<'a, T> for P where P: Fn(Input<'a>) -> Parsed<'a, T> {}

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
    move |input| match first(input) {
        Err(failure) if failure.at == input => second(input),
        parsed => parsed,
    }
}

pub(crate) fn expecting<'a, T>(
    expected: &'static str,
    parser: impl Parser<'a, T>,
) -> impl Parser<'a, T> {
    move |input| match parser(input) {
        Err(failure) if failure.at == input => Err(Failure {
            at: input,
            expected,
        }),
        parsed => parsed,
    }
}

pub(crate) fn optional<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, Option<T>> {
    move |input| match parser(input) {
        Ok((value, rest)) => Ok((Some(value), rest)),
        Err(failure) if failure.at == input => Ok((None, input)),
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
                Err(failure) if failure.at == rest => return Ok((values, rest)),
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
    use crate::parse::token::symbol;

    #[test]
    fn when_either_with_alternatives_then_returns_first_that_starts() {
        let parser = either(symbol("a"), after(symbol("b"), symbol("c")));
        let cases = [
            ("a", Ok("")),
            ("b c", Ok("")),
            ("b d", Err(("d", "c"))),
            ("d", Err(("d", "b"))),
        ];
        for (text, expected) in cases {
            let parsed = parser(Input::new(text));
            let seen = parsed
                .map(|(_, rest)| rest.text())
                .map_err(|failure| (failure.at.text(), failure.expected));
            assert_eq!(seen, expected, "{text}");
        }
    }

    #[test]
    fn when_expecting_with_failure_then_returns_name_only_at_start() {
        let parser = expecting("pair", both(symbol("a"), symbol("b")));
        let expected = |text| {
            parser(Input::new(text))
                .map_err(|failure| failure.expected)
                .err()
        };
        assert_eq!(expected("c"), Some("pair"));
        assert_eq!(expected("a c"), Some("b"));
        assert_eq!(expected("a b"), None);
    }

    #[test]
    fn when_repeating_with_partial_match_then_returns_failure_inside_it() {
        let input = Input::new("a b a c");
        let failure = |parsed: Option<Failure<'static>>| parsed.map(|failure| failure.at.text());
        let pair = || both(symbol("a"), symbol("b"));
        assert_eq!(failure(many(pair())(input).err()), Some("c"));
        assert_eq!(
            failure(optional(pair())(Input::new("a c")).err()),
            Some("c")
        );
        assert_eq!(
            failure(separated(pair(), symbol(","))(Input::new("a c")).err()),
            Some("c")
        );
        let separator = both(symbol(","), symbol(";"));
        assert_eq!(
            failure(separated(symbol("a"), separator)(Input::new("a,a")).err()),
            Some("a")
        );
    }

    #[test]
    fn when_separated_with_lists_then_returns_values_with_trailing_separator() {
        let cases = [("", 0, ""), ("a", 1, ""), ("a, a,", 2, ""), ("a a", 1, "a")];
        for (text, count, left) in cases {
            let parsed = separated(symbol("a"), symbol(","))(Input::new(text));
            let seen = parsed.map(|(values, rest)| (values.len(), rest.text()));
            assert_eq!(seen, Ok((count, left)), "{text}");
        }
    }

    #[test]
    fn when_chain_with_operators_then_returns_left_associated_value() {
        let digit = || map(symbol("1"), |()| "1".to_string());
        let parser = chain(digit(), symbol("-"), |left, (), right| {
            format!("({left}-{right})")
        });
        let seen = |text| {
            parser(Input::new(text))
                .map(|(value, _)| value)
                .map_err(|f| f.at.text())
        };
        assert_eq!(seen("1 - 1 - 1"), Ok("((1-1)-1)".to_string()));
        assert_eq!(seen("- 1"), Err("- 1"));
        assert_eq!(seen("1 - x"), Err("x"));
    }
}
