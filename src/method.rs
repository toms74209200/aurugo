#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Method<Alone, With, WithTwo, A> {
    Alone(Alone),
    With(With, A),
    WithTwo(WithTwo, [A; 2]),
}

impl<Alone, With, WithTwo, A> Method<Alone, With, WithTwo, A> {
    pub(crate) fn given<B>(self, arguments: &[B]) -> Option<Method<Alone, With, WithTwo, (A, &B)>> {
        match (self, arguments) {
            (Method::Alone(method), []) => Some(Method::Alone(method)),
            (Method::With(method, parameter), [argument]) => {
                Some(Method::With(method, (parameter, argument)))
            }
            (Method::WithTwo(method, [first, second]), [one, other]) => {
                Some(Method::WithTwo(method, [(first, one), (second, other)]))
            }
            _ => None,
        }
    }

    pub(crate) fn arguments(&self) -> &[A] {
        match self {
            Method::Alone(_) => &[],
            Method::With(_, argument) => std::slice::from_ref(argument),
            Method::WithTwo(_, arguments) => arguments,
        }
    }

    pub(crate) fn map<B>(self, mut change: impl FnMut(A) -> B) -> Method<Alone, With, WithTwo, B> {
        match self {
            Method::Alone(method) => Method::Alone(method),
            Method::With(method, argument) => Method::With(method, change(argument)),
            Method::WithTwo(method, arguments) => Method::WithTwo(method, arguments.map(change)),
        }
    }
}

impl<Alone: Copy, With: Copy, WithTwo: Copy, A> Method<Alone, With, WithTwo, A> {
    pub(crate) fn borrowed(&self) -> Method<Alone, With, WithTwo, &A> {
        match self {
            Method::Alone(method) => Method::Alone(*method),
            Method::With(method, argument) => Method::With(*method, argument),
            Method::WithTwo(method, arguments) => Method::WithTwo(*method, arguments.each_ref()),
        }
    }
}

impl<Alone, With, WithTwo, A, E> Method<Alone, With, WithTwo, Result<A, E>> {
    pub(crate) fn transposed(self) -> Result<Method<Alone, With, WithTwo, A>, E> {
        Ok(match self {
            Method::Alone(method) => Method::Alone(method),
            Method::With(method, argument) => Method::With(method, argument?),
            Method::WithTwo(method, [first, second]) => Method::WithTwo(method, [first?, second?]),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Named<A> = Method<char, char, char, A>;

    #[test]
    fn when_given_with_arguments_then_returns_each_with_its_parameter_only_for_their_number() {
        let alone: Named<u8> = Method::Alone('m');
        let with: Named<u8> = Method::With('m', 1);
        let with_two: Named<u8> = Method::WithTwo('m', [1, 2]);
        let cases = [
            (alone, "", Some(Method::Alone('m'))),
            (alone, "a", None),
            (with, "", None),
            (with, "a", Some(Method::With('m', (1, &'a')))),
            (with, "ab", None),
            (with_two, "a", None),
            (
                with_two,
                "ab",
                Some(Method::WithTwo('m', [(1, &'a'), (2, &'b')])),
            ),
            (with_two, "abc", None),
        ];
        for (method, arguments, expected) in cases {
            let given: Vec<char> = arguments.chars().collect();
            assert_eq!(method.given(&given), expected, "{method:?} {arguments}");
        }
    }

    #[test]
    fn when_arguments_with_each_form_then_returns_them_in_order() {
        let cases: [(Named<u8>, &[u8]); 3] = [
            (Method::Alone('m'), &[]),
            (Method::With('m', 1), &[1]),
            (Method::WithTwo('m', [1, 2]), &[1, 2]),
        ];
        for (method, expected) in cases {
            assert_eq!(method.arguments(), expected, "{method:?}");
        }
    }

    #[test]
    fn when_borrowed_with_each_form_then_returns_references_to_its_arguments() {
        let cases: [(Named<u8>, Named<&u8>); 3] = [
            (Method::Alone('m'), Method::Alone('m')),
            (Method::With('m', 1), Method::With('m', &1)),
            (Method::WithTwo('m', [1, 2]), Method::WithTwo('m', [&1, &2])),
        ];
        for (method, expected) in cases {
            assert_eq!(method.borrowed(), expected, "{method:?}");
        }
    }

    #[test]
    fn when_transposed_with_results_then_returns_the_method_or_the_first_error() {
        let alone: Named<Result<u8, char>> = Method::Alone('m');
        let with_two = |first, second| Method::WithTwo('m', [first, second]);
        let cases = [
            (alone, Ok(Method::Alone('m'))),
            (Method::With('m', Ok(1)), Ok(Method::With('m', 1))),
            (Method::With('m', Err('a')), Err('a')),
            (with_two(Ok(1), Ok(2)), Ok(Method::WithTwo('m', [1, 2]))),
            (with_two(Ok(1), Err('b')), Err('b')),
            (with_two(Err('a'), Err('b')), Err('a')),
        ];
        for (method, expected) in cases {
            assert_eq!(method.transposed(), expected, "{method:?}");
        }
    }
}
