use std::ops::RangeInclusive;

use crate::at_least_one::AtLeastOne;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Integer {
    I8,
    I16,
    I32,
    I64,
    Isize,
    U8,
    U16,
    U32,
    U64,
    Usize,
}

impl Integer {
    pub(crate) const FALLBACK: Self = Integer::I32;

    pub(crate) fn width(self) -> u128 {
        match self {
            Integer::I8 | Integer::U8 => 8,
            Integer::I16 | Integer::U16 => 16,
            Integer::I32 | Integer::U32 => 32,
            Integer::I64 | Integer::U64 | Integer::Isize | Integer::Usize => 64,
        }
    }

    pub(crate) fn largest_on_every_platform(self) -> u128 {
        let bits = match self {
            Integer::I8 => 7,
            Integer::U8 => 8,
            Integer::I16 => 15,
            Integer::U16 => 16,
            Integer::I32 | Integer::Isize => 31,
            Integer::U32 | Integer::Usize => 32,
            Integer::I64 => 63,
            Integer::U64 => 64,
        };
        (1 << bits) - 1
    }

    pub(crate) fn is_signed(self) -> bool {
        match self {
            Integer::I8 | Integer::I16 | Integer::I32 | Integer::I64 | Integer::Isize => true,
            Integer::U8 | Integer::U16 | Integer::U32 | Integer::U64 | Integer::Usize => false,
        }
    }

    pub(crate) fn unsigned(self) -> Self {
        match self {
            Integer::I8 | Integer::U8 => Integer::U8,
            Integer::I16 | Integer::U16 => Integer::U16,
            Integer::I32 | Integer::U32 => Integer::U32,
            Integer::I64 | Integer::U64 => Integer::U64,
            Integer::Isize | Integer::Usize => Integer::Usize,
        }
    }

    pub(crate) fn numbers(self) -> RangeInclusive<i128> {
        let count = 1 << self.width();
        let start = match self.is_signed() {
            true => -count / 2,
            false => 0,
        };
        start..=start + count - 1
    }

    pub(crate) fn holds(self, sign: Sign, magnitude: u128) -> bool {
        let largest = self.largest_on_every_platform();
        match sign {
            Sign::Positive => magnitude <= largest,
            Sign::Negative => self.is_signed() && magnitude <= largest + 1,
        }
    }

    pub(crate) fn goes_on_after(self, sign: Sign, magnitude: u128, counting: Counting) -> bool {
        let largest = self.largest_on_every_platform();
        match (counting, sign) {
            (Counting::Up, Sign::Positive) => magnitude < largest,
            (Counting::Up, Sign::Negative) => true,
            (Counting::Down, Sign::Positive) => self.is_signed() || magnitude > 0,
            (Counting::Down, Sign::Negative) => magnitude <= largest,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Float {
    F32,
    F64,
}

impl Float {
    pub(crate) const FALLBACK: Self = Float::F64;

    pub(crate) fn bits(self) -> Integer {
        match self {
            Float::F32 => Integer::U32,
            Float::F64 => Integer::U64,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Ability {
    #[default]
    Any,
    Comparable,
    Ordered,
    Calculated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Derived {
    Clone,
    Equality,
    Debug,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Limit {
    Excluded,
    Included,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Counting {
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Range<End> {
    From(End),
    To {
        start: Option<End>,
        limit: Limit,
        end: End,
    },
}

impl<A> Range<A> {
    pub(crate) fn ends(&self) -> impl Iterator<Item = &A> {
        let (first, last) = match self {
            Range::From(start) => (Some(start), None),
            Range::To { start, end, .. } => (start.as_ref(), Some(end)),
        };
        first.into_iter().chain(last)
    }

    pub(crate) fn borrowed(&self) -> Range<&A> {
        match self {
            Range::From(start) => Range::From(start),
            Range::To { start, limit, end } => Range::To {
                start: start.as_ref(),
                limit: *limit,
                end,
            },
        }
    }

    pub(crate) fn map<B>(self, mut change: impl FnMut(A) -> B) -> Range<B> {
        match self {
            Range::From(start) => Range::From(change(start)),
            Range::To { start, limit, end } => Range::To {
                start: start.map(&mut change),
                limit,
                end: change(end),
            },
        }
    }

    pub(crate) fn try_map<'a, B, E>(
        &'a self,
        mut end: impl FnMut(&'a A) -> Result<B, E>,
    ) -> Result<Range<B>, E> {
        Ok(match self {
            Range::From(start) => Range::From(end(start)?),
            Range::To {
                start,
                limit,
                end: last,
            } => Range::To {
                start: start.as_ref().map(&mut end).transpose()?,
                limit: *limit,
                end: end(last)?,
            },
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum RangeKind {
    Excluded,
    Included,
    From,
}

impl From<Limit> for RangeKind {
    fn from(limit: Limit) -> Self {
        match limit {
            Limit::Excluded => RangeKind::Excluded,
            Limit::Included => RangeKind::Included,
        }
    }
}

impl RangeKind {
    pub(crate) const ALL: [Self; 3] = [RangeKind::Excluded, RangeKind::Included, RangeKind::From];

    pub(crate) fn name(self) -> &'static str {
        match self {
            RangeKind::From => "RangeFrom",
            RangeKind::Excluded => "Range",
            RangeKind::Included => "RangeInclusive",
        }
    }

    pub(crate) fn operator(self) -> &'static str {
        match self {
            RangeKind::From | RangeKind::Excluded => "..",
            RangeKind::Included => "..=",
        }
    }

    pub(crate) fn named(name: &str) -> Option<Self> {
        RangeKind::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PartOf {
    Elements,
    Text,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Cut<End> {
    From(End),
    Between([End; 2], Limit),
}

impl<A> Cut<A> {
    pub(crate) fn ends(&self) -> &[A] {
        match self {
            Cut::From(start) => std::slice::from_ref(start),
            Cut::Between(ends, _) => ends,
        }
    }

    pub(crate) fn map<B>(self, mut change: impl FnMut(A) -> B) -> Cut<B> {
        match self {
            Cut::From(start) => Cut::From(change(start)),
            Cut::Between(ends, limit) => Cut::Between(ends.map(change), limit),
        }
    }

    pub(crate) fn kind(&self) -> RangeKind {
        match self {
            Cut::From(_) => RangeKind::From,
            Cut::Between(_, limit) => RangeKind::from(*limit),
        }
    }
}

impl<A> From<Cut<A>> for Range<A> {
    fn from(cut: Cut<A>) -> Self {
        match cut {
            Cut::From(start) => Range::From(start),
            Cut::Between([start, end], limit) => {
                let start = Some(start);
                Range::To { start, limit, end }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Extent<End> {
    Whole,
    Within(Range<End>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Operator {
    Logical(Logical),
    Equality(Equality),
    Ordering(Ordering),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Logical {
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Equality {
    Equal,
    NotEqual,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Ordering {
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Arithmetic {
    Add,
    Subtract,
    Multiply,
    Divide(Division),
    Bitwise(Bitwise),
    Shift(Direction),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Bitwise {
    And,
    Or,
    ExclusiveOr,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Direction {
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Units<N, D = i128> {
    InOrder(Vec<N>),
    Numbered(Integer, AtLeastOne<(N, D)>),
}

impl<N, D> Units<N, D> {
    pub(crate) fn names(&self) -> Vec<&N> {
        match self {
            Units::InOrder(names) => names.iter().collect(),
            Units::Numbered(_, units) => units.iter().map(|(name, _)| name).collect(),
        }
    }

    pub(crate) fn numbered<E>(self, number: impl Fn(&N) -> Result<i128, E>) -> Result<Units<N>, E> {
        Ok(match self {
            Units::InOrder(names) => Units::InOrder(names),
            Units::Numbered(of, units) => {
                let units = units.map(|(name, _)| {
                    let number = number(&name)?;
                    Ok((name, number))
                });
                Units::Numbered(of, units.transposed()?)
            }
        })
    }
}

impl<N> Units<N> {
    pub(crate) fn map<M>(self, change: impl Fn(N) -> M) -> Units<M> {
        match self {
            Units::InOrder(names) => Units::InOrder(names.into_iter().map(change).collect()),
            Units::Numbered(of, units) => {
                Units::Numbered(of, units.map(|(name, number)| (change(name), number)))
            }
        }
    }
}

impl<N: PartialEq> Units<N> {
    pub(crate) fn number(&self, name: &N) -> Option<i128> {
        match self {
            Units::InOrder(names) => {
                let mut numbered = (0..).zip(names);
                numbered.find_map(|(number, of)| (of == name).then_some(number))
            }
            Units::Numbered(_, units) => {
                let mut units = units.iter();
                units.find_map(|(of, number)| (of == name).then_some(*number))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Division {
    Quotient,
    Remainder,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Extreme {
    Min,
    Max,
}

impl Extreme {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "min" => Some(Extreme::Min),
            "max" => Some(Extreme::Max),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Sign {
    Positive,
    Negative,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Presentation {
    Display,
    Debug { layout: Layout, has_sign: bool },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Layout {
    Line,
    Indented,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Alignment {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Width<Argument> {
    Literal(u16),
    Argument(Argument),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Padding<Argument> {
    pub(crate) fill: char,
    pub(crate) alignment: Option<Alignment>,
    pub(crate) has_zeros: bool,
    pub(crate) width: Width<Argument>,
}

impl<A> Padding<A> {
    pub(crate) fn try_map<'a, B, E>(
        &'a self,
        argument: impl FnOnce(&'a A) -> Result<B, E>,
    ) -> Result<Padding<B>, E> {
        let width = match &self.width {
            Width::Literal(width) => Width::Literal(*width),
            Width::Argument(width) => Width::Argument(argument(width)?),
        };
        Ok(Padding {
            fill: self.fill,
            alignment: self.alignment,
            has_zeros: self.has_zeros,
            width,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stream {
    Output,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Ending {
    Open,
    Line,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_holds_with_number_then_returns_whether_the_type_has_it_on_every_platform() {
        let cases = [
            (Integer::U8, Sign::Positive, 255, true),
            (Integer::U8, Sign::Positive, 256, false),
            (Integer::U8, Sign::Negative, 1, false),
            (Integer::I8, Sign::Positive, 128, false),
            (Integer::I8, Sign::Negative, 128, true),
            (Integer::I8, Sign::Negative, 129, false),
            (Integer::Usize, Sign::Positive, u32::MAX.into(), true),
            (Integer::Usize, Sign::Positive, 1 << 32, false),
            (Integer::Isize, Sign::Negative, (1 << 31) + 1, false),
        ];
        for (integer, sign, magnitude, expected) in cases {
            let is_held = integer.holds(sign, magnitude);
            assert_eq!(is_held, expected, "{integer:?} {sign:?} {magnitude}");
        }
    }

    #[test]
    fn when_goes_on_after_with_number_then_returns_whether_every_platform_has_the_next_one() {
        let cases = [
            (Integer::U8, Sign::Positive, 254, [true, true]),
            (Integer::U8, Sign::Positive, 255, [false, true]),
            (Integer::U8, Sign::Positive, 1, [true, true]),
            (Integer::U8, Sign::Positive, 0, [true, false]),
            (Integer::I8, Sign::Positive, 127, [false, true]),
            (Integer::I8, Sign::Positive, 0, [true, true]),
            (Integer::I8, Sign::Negative, 127, [true, true]),
            (Integer::I8, Sign::Negative, 128, [true, false]),
            (
                Integer::Usize,
                Sign::Positive,
                u32::MAX.into(),
                [false, true],
            ),
            (Integer::Isize, Sign::Negative, 1 << 31, [true, false]),
        ];
        for (integer, sign, magnitude, expected) in cases {
            let goes_on = [Counting::Up, Counting::Down]
                .map(|counting| integer.goes_on_after(sign, magnitude, counting));
            assert_eq!(goes_on, expected, "{integer:?} {sign:?} {magnitude}");
        }
    }

    #[test]
    fn when_numbers_with_each_integer_then_returns_those_of_rust() {
        let cases = [
            (Integer::I8, i8::MIN.into()..=i8::MAX.into()),
            (Integer::U8, u8::MIN.into()..=u8::MAX.into()),
            (Integer::I16, i16::MIN.into()..=i16::MAX.into()),
            (Integer::U16, u16::MIN.into()..=u16::MAX.into()),
            (Integer::I32, i32::MIN.into()..=i32::MAX.into()),
            (Integer::U32, u32::MIN.into()..=u32::MAX.into()),
            (Integer::I64, i64::MIN.into()..=i64::MAX.into()),
            (Integer::U64, u64::MIN.into()..=u64::MAX.into()),
            (Integer::Isize, i64::MIN.into()..=i64::MAX.into()),
            (Integer::Usize, u64::MIN.into()..=u64::MAX.into()),
        ];
        for (integer, numbers) in cases {
            assert_eq!(integer.numbers(), numbers, "{integer:?}");
        }
    }

    #[test]
    fn when_number_with_units_then_returns_that_of_the_name_only() {
        let numbered = AtLeastOne {
            first: ("a", 7),
            more: vec![("b", -3)],
        };
        let cases = [
            (Units::InOrder(vec!["a", "b"]), "b", Some(1)),
            (Units::InOrder(vec!["a", "b"]), "c", None),
            (
                Units::Numbered(Integer::I8, numbered.clone()),
                "b",
                Some(-3),
            ),
            (Units::Numbered(Integer::I8, numbered), "c", None),
        ];
        for (units, name, expected) in cases {
            assert_eq!(units.number(&name), expected, "{units:?} {name}");
        }
    }

    #[test]
    fn when_width_with_each_integer_then_returns_the_bits_of_rust() {
        let cases = [
            (Integer::I8, i8::BITS),
            (Integer::U8, u8::BITS),
            (Integer::I16, i16::BITS),
            (Integer::U16, u16::BITS),
            (Integer::I32, i32::BITS),
            (Integer::U32, u32::BITS),
            (Integer::I64, i64::BITS),
            (Integer::U64, u64::BITS),
            (Integer::Isize, isize::BITS),
            (Integer::Usize, usize::BITS),
        ];
        for (integer, expected) in cases {
            assert_eq!(integer.width(), expected.into(), "{integer:?}");
        }
    }

    #[test]
    fn when_unsigned_with_each_integer_then_returns_the_one_of_the_same_width() {
        let cases = [
            (Integer::I8, Integer::U8),
            (Integer::U8, Integer::U8),
            (Integer::I16, Integer::U16),
            (Integer::U16, Integer::U16),
            (Integer::I32, Integer::U32),
            (Integer::U32, Integer::U32),
            (Integer::I64, Integer::U64),
            (Integer::U64, Integer::U64),
            (Integer::Isize, Integer::Usize),
            (Integer::Usize, Integer::Usize),
        ];
        for (integer, expected) in cases {
            assert_eq!(integer.unsigned(), expected, "{integer:?}");
        }
    }

    #[test]
    fn when_largest_with_each_integer_then_returns_a_value_that_go_can_hold() {
        let cases = [
            (Integer::I8, i8::MAX as u128),
            (Integer::U8, u8::MAX.into()),
            (Integer::I16, i16::MAX as u128),
            (Integer::U16, u16::MAX.into()),
            (Integer::I32, i32::MAX as u128),
            (Integer::U32, u32::MAX.into()),
            (Integer::I64, i64::MAX as u128),
            (Integer::U64, u64::MAX.into()),
            (Integer::Isize, i32::MAX as u128),
            (Integer::Usize, u32::MAX.into()),
        ];
        for (integer, expected) in cases {
            assert_eq!(integer.largest_on_every_platform(), expected, "{integer:?}");
        }
    }
}
