use crate::primitive::{Division, Extreme, Sign};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum IntegerConstant {
    Extreme(Extreme),
    Bits,
}

impl IntegerConstant {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "MIN" => Some(IntegerConstant::Extreme(Extreme::Min)),
            "MAX" => Some(IntegerConstant::Extreme(Extreme::Max)),
            "BITS" => Some(IntegerConstant::Bits),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum IntegerMethod<A> {
    Alone(Alone),
    With(With, A),
    Clamp { lowest: A, highest: A },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Alone {
    Abs,
    Signum,
    Is(Sign),
    Count(Count),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Count {
    Ones,
    Zeros,
    LeadingZeros,
    TrailingZeros,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum With {
    Extreme(Extreme),
    Pow,
    AbsDiff,
    Euclid(Division),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Parameter {
    Itself,
    U32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Returned {
    Itself,
    Unsigned,
    U32,
    Bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Declared {
    Ord(IntegerMethod<Parameter>),
    EveryInteger(IntegerMethod<Parameter>, Returned),
    SignedIntegers(IntegerMethod<Parameter>, Returned),
}

impl Declared {
    pub(crate) fn named(name: &str) -> Option<Self> {
        use Declared::{EveryInteger, Ord, SignedIntegers};
        let is = |sign| IntegerMethod::Alone(Alone::Is(sign));
        let count = |counted| IntegerMethod::Alone(Alone::Count(counted));
        let with_itself = |method| IntegerMethod::With(method, Parameter::Itself);
        let extreme = |extreme| with_itself(With::Extreme(extreme));
        let euclid = |division| with_itself(With::Euclid(division));
        let [abs, signum] = [Alone::Abs, Alone::Signum].map(IntegerMethod::Alone);
        let pow = IntegerMethod::With(With::Pow, Parameter::U32);
        let [lowest, highest] = [Parameter::Itself; 2];
        Some(match name {
            "min" => Ord(extreme(Extreme::Min)),
            "max" => Ord(extreme(Extreme::Max)),
            "clamp" => Ord(IntegerMethod::Clamp { lowest, highest }),
            "pow" => EveryInteger(pow, Returned::Itself),
            "abs_diff" => EveryInteger(with_itself(With::AbsDiff), Returned::Unsigned),
            "div_euclid" => EveryInteger(euclid(Division::Quotient), Returned::Itself),
            "rem_euclid" => EveryInteger(euclid(Division::Remainder), Returned::Itself),
            "count_ones" => EveryInteger(count(Count::Ones), Returned::U32),
            "count_zeros" => EveryInteger(count(Count::Zeros), Returned::U32),
            "leading_zeros" => EveryInteger(count(Count::LeadingZeros), Returned::U32),
            "trailing_zeros" => EveryInteger(count(Count::TrailingZeros), Returned::U32),
            "abs" => SignedIntegers(abs, Returned::Itself),
            "signum" => SignedIntegers(signum, Returned::Itself),
            "is_positive" => SignedIntegers(is(Sign::Positive), Returned::Bool),
            "is_negative" => SignedIntegers(is(Sign::Negative), Returned::Bool),
            _ => return None,
        })
    }
}

impl<A> IntegerMethod<A> {
    pub(crate) fn given<B>(self, arguments: &[B]) -> Option<IntegerMethod<(A, &B)>> {
        match (self, arguments) {
            (IntegerMethod::Alone(method), []) => Some(IntegerMethod::Alone(method)),
            (IntegerMethod::With(method, parameter), [argument]) => {
                Some(IntegerMethod::With(method, (parameter, argument)))
            }
            (IntegerMethod::Clamp { lowest, highest }, [first, second]) => {
                Some(IntegerMethod::Clamp {
                    lowest: (lowest, first),
                    highest: (highest, second),
                })
            }
            _ => None,
        }
    }

    pub(crate) fn arguments(&self) -> Vec<&A> {
        match self {
            IntegerMethod::Alone(_) => Vec::new(),
            IntegerMethod::With(_, argument) => vec![argument],
            IntegerMethod::Clamp { lowest, highest } => vec![lowest, highest],
        }
    }

    pub(crate) fn map<B>(self, mut change: impl FnMut(A) -> B) -> IntegerMethod<B> {
        match self {
            IntegerMethod::Alone(method) => IntegerMethod::Alone(method),
            IntegerMethod::With(method, argument) => IntegerMethod::With(method, change(argument)),
            IntegerMethod::Clamp { lowest, highest } => IntegerMethod::Clamp {
                lowest: change(lowest),
                highest: change(highest),
            },
        }
    }
}

impl<A, E> IntegerMethod<Result<A, E>> {
    pub(crate) fn transposed(self) -> Result<IntegerMethod<A>, E> {
        Ok(match self {
            IntegerMethod::Alone(method) => IntegerMethod::Alone(method),
            IntegerMethod::With(method, argument) => IntegerMethod::With(method, argument?),
            IntegerMethod::Clamp { lowest, highest } => IntegerMethod::Clamp {
                lowest: lowest?,
                highest: highest?,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_constant_named_with_each_name_then_returns_only_those_of_the_integers() {
        let cases = [
            ("MIN", Some(IntegerConstant::Extreme(Extreme::Min))),
            ("MAX", Some(IntegerConstant::Extreme(Extreme::Max))),
            ("BITS", Some(IntegerConstant::Bits)),
            ("max", None),
        ];
        for (name, expected) in cases {
            assert_eq!(IntegerConstant::named(name), expected, "{name}");
        }
    }

    #[test]
    fn when_given_with_arguments_then_returns_each_with_its_parameter_only_for_their_number() {
        let [lowest, highest] = [Parameter::Itself, Parameter::U32];
        let alone = IntegerMethod::Alone(Alone::Abs);
        let with = IntegerMethod::With(With::Pow, Parameter::U32);
        let clamp = IntegerMethod::Clamp { lowest, highest };
        let clamped = IntegerMethod::Clamp {
            lowest: (Parameter::Itself, &'a'),
            highest: (Parameter::U32, &'b'),
        };
        let cases = [
            (alone, "", Some(IntegerMethod::Alone(Alone::Abs))),
            (alone, "a", None),
            (with, "", None),
            (
                with,
                "a",
                Some(IntegerMethod::With(With::Pow, (Parameter::U32, &'a'))),
            ),
            (with, "ab", None),
            (clamp, "a", None),
            (clamp, "ab", Some(clamped)),
            (clamp, "abc", None),
        ];
        for (method, arguments, expected) in cases {
            let given: Vec<char> = arguments.chars().collect();
            assert_eq!(method.given(&given), expected, "{method:?} {arguments}");
        }
    }

    #[test]
    fn when_arguments_with_each_form_then_returns_them_in_order() {
        let cases = [
            (IntegerMethod::Alone(Alone::Abs), vec![]),
            (IntegerMethod::With(With::Pow, 1), vec![&1]),
            (
                IntegerMethod::Clamp {
                    lowest: 1,
                    highest: 2,
                },
                vec![&1, &2],
            ),
        ];
        for (method, expected) in cases {
            assert_eq!(method.arguments(), expected);
        }
    }

    #[test]
    fn when_transposed_with_results_then_returns_the_method_or_the_first_error() {
        let clamp = |lowest, highest| IntegerMethod::Clamp { lowest, highest };
        let with = |argument| IntegerMethod::With(With::Pow, argument);
        let cases = [
            (
                IntegerMethod::Alone(Alone::Abs),
                Ok(IntegerMethod::Alone(Alone::Abs)),
            ),
            (with(Ok(1)), Ok(IntegerMethod::With(With::Pow, 1))),
            (with(Err('a')), Err('a')),
            (
                clamp(Ok(1), Ok(2)),
                Ok(IntegerMethod::Clamp {
                    lowest: 1,
                    highest: 2,
                }),
            ),
            (clamp(Ok(1), Err('b')), Err('b')),
            (clamp(Err('a'), Err('b')), Err('a')),
        ];
        for (method, expected) in cases {
            assert_eq!(method.transposed(), expected);
        }
    }
}
