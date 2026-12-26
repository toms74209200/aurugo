use crate::method::Method;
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

pub(crate) type IntegerMethod<A> = Method<Alone, With, WithTwo, A>;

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
pub(crate) enum WithTwo {
    Clamp,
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
        let clamp = IntegerMethod::WithTwo(WithTwo::Clamp, [Parameter::Itself; 2]);
        Some(match name {
            "min" => Ord(extreme(Extreme::Min)),
            "max" => Ord(extreme(Extreme::Max)),
            "clamp" => Ord(clamp),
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
}
