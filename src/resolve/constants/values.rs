use std::collections::HashMap;

use crate::decimal::Decimal;
use crate::floats::FloatConstant;
use crate::integers::IntegerConstant;
use crate::names::ExportedName;
use crate::primitive::{
    Arithmetic, Bitwise, Direction, Division, Equality, Extreme, Integer, Logical, Operator,
    Ordering,
};
use crate::program::{Constant, Expr, Function, Kind, Number, Type};

#[derive(Default)]
pub(in crate::resolve) struct Values<'a> {
    outside: Option<&'a Values<'a>>,
    known: HashMap<ExportedName, Constant>,
}

impl<'a> Values<'a> {
    pub(in crate::resolve) fn of(
        outside: &'a Values<'a>,
        initializers: Vec<(&ExportedName, Initializer<'_, &Function>)>,
    ) -> Self {
        let mut values = Values {
            outside: Some(outside),
            known: HashMap::new(),
        };
        values.evaluate(initializers);
        values
    }

    pub(in crate::resolve) fn get(&self, name: &ExportedName) -> Option<&Constant> {
        let outside = || self.outside.and_then(|outside| outside.get(name));
        self.known.get(name).or_else(outside)
    }

    pub(in crate::resolve) fn evaluate(
        &mut self,
        initializers: Vec<(&ExportedName, Initializer<'_, &Function>)>,
    ) {
        let names: Vec<&ExportedName> = initializers.iter().map(|(name, _)| *name).collect();
        let mut evaluation = Evaluation {
            values: self,
            initializers: initializers.into_iter().collect(),
        };
        for name in names {
            evaluation.named(name);
        }
    }
}

pub(in crate::resolve) enum Initializer<'a, Written> {
    Written(Written),
    After {
        last: Option<&'a ExportedName>,
        of: Integer,
    },
}

impl<Written> Initializer<'_, Written> {
    pub(in crate::resolve) fn as_ref(&self) -> Initializer<'_, &Written> {
        match self {
            Initializer::Written(written) => Initializer::Written(written),
            Initializer::After { last, of } => Initializer::After {
                last: *last,
                of: *of,
            },
        }
    }
}

struct Evaluation<'e, 'a, 'v> {
    values: &'e mut Values<'v>,
    initializers: HashMap<&'a ExportedName, Initializer<'a, &'a Function>>,
}

fn integer(ty: &Type) -> Option<Integer> {
    match ty {
        Type::Integer(of) => Some(*of),
        _ => None,
    }
}

fn number(of: Integer, number: i128) -> Option<Constant> {
    let is_held = of.numbers().contains(&number);
    is_held.then(|| Constant::Integer(Number::from(number)))
}

fn wrapped(of: Integer, number: i128) -> i128 {
    let count = 1 << of.width();
    let unsigned = number.rem_euclid(count);
    match unsigned > *of.numbers().end() {
        true => unsigned - count,
        false => unsigned,
    }
}

fn calculated(operator: Arithmetic, of: Integer, left: i128, right: i128) -> Option<i128> {
    match operator {
        Arithmetic::Add => left.checked_add(right),
        Arithmetic::Subtract => left.checked_sub(right),
        Arithmetic::Multiply => left.checked_mul(right),
        Arithmetic::Divide(Division::Quotient) => left.checked_div(right),
        Arithmetic::Divide(Division::Remainder) => left.checked_rem(right),
        Arithmetic::Bitwise(Bitwise::And) => Some(left & right),
        Arithmetic::Bitwise(Bitwise::Or) => Some(left | right),
        Arithmetic::Bitwise(Bitwise::ExclusiveOr) => Some(left ^ right),
        Arithmetic::Shift(direction) => {
            let count = u32::try_from(right).ok()?;
            let is_shorter = u128::from(count) < of.width();
            is_shorter.then(|| match direction {
                Direction::Left => wrapped(of, left << count),
                Direction::Right => left >> count,
            })
        }
    }
}

fn compared(left: &Constant, right: &Constant) -> Option<std::cmp::Ordering> {
    match (left, right) {
        (Constant::Bool(left), Constant::Bool(right)) => Some(left.cmp(right)),
        (Constant::Integer(left), Constant::Integer(right)) => Some(left.cmp(right)),
        (Constant::Character(left), Constant::Character(right)) => Some(left.cmp(right)),
        _ => None,
    }
}

impl Values<'_> {
    pub(in crate::resolve) fn known<T, I>(&self, kind: &Kind<T, I>) -> Option<Constant> {
        match kind {
            Kind::Constant(name) => self.get(name).cloned(),
            Kind::IntegerConstant { constant, of } => {
                let numbers = of.numbers();
                Some(Constant::Integer(Number::from(match constant {
                    IntegerConstant::Extreme(Extreme::Min) => *numbers.start(),
                    IntegerConstant::Extreme(Extreme::Max) => *numbers.end(),
                    IntegerConstant::Bits => i128::try_from(of.width()).ok()?,
                })))
            }
            Kind::FloatConstant { constant, .. } => match constant {
                FloatConstant::Math(constant) => {
                    Some(Constant::Float(Decimal::from(constant.number())))
                }
                FloatConstant::Number(number) => Some(Constant::Float(Decimal::from(*number))),
                FloatConstant::NotANumber
                | FloatConstant::Infinity(_)
                | FloatConstant::Largest(_) => None,
            },
            Kind::Character(value) => Some(Constant::Character(*value)),
            Kind::Unit(name) => Some(Constant::Unit(name.clone())),
            _ => None,
        }
    }
}

impl Evaluation<'_, '_, '_> {
    fn named(&mut self, name: &ExportedName) -> Option<Constant> {
        if let Some(value) = self.values.get(name) {
            return Some(value.clone());
        }
        let value = match self.initializers.remove(name)? {
            Initializer::Written(function) => self.value(function.body.value.as_ref()?)?,
            Initializer::After { last: None, .. } => Constant::Integer(Number::from(0)),
            Initializer::After {
                last: Some(last),
                of,
            } => {
                let last = self.named(last)?.number()?;
                number(of, last + 1)?
            }
        };
        self.values.known.insert(name.clone(), value.clone());
        Some(value)
    }

    fn value(&mut self, source: &Expr<Type>) -> Option<Constant> {
        match &source.kind {
            Kind::Bool(value) => Some(Constant::Bool(*value)),
            Kind::Integer {
                sign, magnitude, ..
            } => {
                let written = Number::Digits {
                    sign: *sign,
                    magnitude: *magnitude,
                };
                number(integer(&source.ty)?, written.signed()?)
            }
            Kind::Float(value) => Some(Constant::Float(value.clone())),
            Kind::Byte(value) => Some(Constant::Integer(Number::Byte(*value))),
            Kind::Text(value) => Some(Constant::Text(value.clone())),
            Kind::Unit(name) => Some(Constant::Unit(name.clone())),
            Kind::Constant(name) => self.named(name),
            Kind::Not(operand) => match self.value(operand)? {
                Constant::Bool(value) => Some(Constant::Bool(!value)),
                value => {
                    let of = integer(&source.ty)?;
                    number(of, wrapped(of, !value.number()?))
                }
            },
            Kind::Negative(operand) => match self.value(operand)? {
                Constant::Float(value) => value.below_zero().map(Constant::Float),
                value => number(integer(&source.ty)?, -value.number()?),
            },
            Kind::Cast(operand) => {
                let value = match self.value(operand)? {
                    Constant::Bool(value) => i128::from(value),
                    Constant::Character(value) => i128::from(u32::from(value)),
                    Constant::Unit(name) => self.named(&name)?.number()?,
                    value => value.number()?,
                };
                match &source.ty {
                    Type::Char => {
                        let value = u8::try_from(value).ok()?;
                        Some(Constant::Character(value.into()))
                    }
                    ty => {
                        let of = integer(ty)?;
                        number(of, wrapped(of, value))
                    }
                }
            }
            Kind::Arithmetic {
                operator,
                left,
                right,
            } => match (self.value(left)?, self.value(right)?) {
                (Constant::Bool(left), Constant::Bool(right)) => {
                    let result = calculated(*operator, Integer::U8, left.into(), right.into())?;
                    Some(Constant::Bool(result == 1))
                }
                (left, right) => {
                    let of = integer(&source.ty)?;
                    let result = calculated(*operator, of, left.number()?, right.number()?)?;
                    number(of, result)
                }
            },
            Kind::Binary {
                operator,
                left,
                right,
            } => {
                let (left, right) = (self.value(left)?, self.value(right)?);
                let compared = || compared(&left, &right);
                Some(Constant::Bool(match operator {
                    Operator::Logical(Logical::And) => {
                        [left, right] == [Constant::Bool(true), Constant::Bool(true)]
                    }
                    Operator::Logical(Logical::Or) => [left, right].contains(&Constant::Bool(true)),
                    Operator::Equality(Equality::Equal) => compared()?.is_eq(),
                    Operator::Equality(Equality::NotEqual) => compared()?.is_ne(),
                    Operator::Ordering(Ordering::Less) => compared()?.is_lt(),
                    Operator::Ordering(Ordering::LessEqual) => compared()?.is_le(),
                    Operator::Ordering(Ordering::Greater) => compared()?.is_gt(),
                    Operator::Ordering(Ordering::GreaterEqual) => compared()?.is_ge(),
                }))
            }
            kind => self.values.known(kind),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::program::{Constant, Number};
    use crate::resolve::resolve;
    use crate::sources::{Refusal, load};
    use std::path::Path;

    #[test]
    fn when_resolve_with_constant_then_returns_its_value() {
        let integer = |value| Constant::Integer(Number::from(value));
        let float = |text: &str| Constant::Float(text.try_into().unwrap());
        let cases = [
            ("bool", "true", Constant::Bool(true)),
            ("bool", "!true", Constant::Bool(false)),
            ("bool", "1 == 1", Constant::Bool(true)),
            ("bool", "1 != 1", Constant::Bool(false)),
            ("bool", "'a' < 'b'", Constant::Bool(true)),
            ("bool", "'b' < 'b'", Constant::Bool(false)),
            ("bool", "true == false", Constant::Bool(false)),
            ("bool", "1 + 1 <= 2", Constant::Bool(true)),
            ("bool", "2 > 1", Constant::Bool(true)),
            ("bool", "1 > 1", Constant::Bool(false)),
            ("bool", "1 >= 1", Constant::Bool(true)),
            ("bool", "1 >= 2", Constant::Bool(false)),
            ("bool", "true && false", Constant::Bool(false)),
            ("bool", "true && true", Constant::Bool(true)),
            ("bool", "true || false", Constant::Bool(true)),
            ("bool", "false || true", Constant::Bool(true)),
            ("bool", "false || false", Constant::Bool(false)),
            ("bool", "true & false", Constant::Bool(false)),
            ("bool", "true | false", Constant::Bool(true)),
            ("bool", "true ^ true", Constant::Bool(false)),
            ("i8", "-5", integer(-5)),
            ("i32", "-BEFORE", integer(-3)),
            ("i8", "i8::MIN", integer(-128)),
            ("u64", "u64::MAX", integer(u64::MAX.into())),
            ("u32", "i16::BITS", integer(16)),
            ("u8", "b'a'", integer(97)),
            ("i32", "2 + 3", integer(5)),
            ("i32", "2 - 3", integer(-1)),
            ("i32", "2 * 3", integer(6)),
            ("i32", "-7 / 2", integer(-3)),
            ("i32", "-7 % 2", integer(-1)),
            ("i32", "6 & 3", integer(2)),
            ("i32", "6 | 3", integer(7)),
            ("i32", "6 ^ 3", integer(5)),
            ("u8", "!1", integer(254)),
            ("i8", "!1", integer(-2)),
            ("i32", "1 << 4", integer(16)),
            ("u8", "0xff << 4", integer(0xf0)),
            ("i8", "1 << 7", integer(-128)),
            ("i32", "-16 >> 2", integer(-4)),
            ("u8", "1000i32 as u8", integer(232)),
            ("u8", "255i32 as u8", integer(255)),
            ("i8", "200u8 as i8", integer(-56)),
            ("u8", "true as u8", integer(1)),
            ("u32", "'a' as u32", integer(97)),
            ("char", "97u8 as char", Constant::Character('a')),
            ("char", "'a'", Constant::Character('a')),
            ("char", "char::MAX", Constant::Character(char::MAX)),
            ("f64", "1.5", float("1.5")),
            ("f64", "-1.5", float("-1.5")),
            ("f64", "E", Constant::Float(std::f64::consts::E.into())),
            (
                "f32",
                "f32::EPSILON",
                Constant::Float(f64::from(f32::EPSILON).into()),
            ),
            ("&str", "\"a\"", Constant::Text("a".to_string())),
            ("M", "M::A", Constant::Unit(ExportedName::from("MA"))),
            ("i32", "M::B as i32", integer(7)),
            ("i32", "M::C as i32", integer(8)),
            ("i32", "BEFORE", integer(3)),
            ("i32", "AFTER * 2", integer(8)),
            ("i32", "S::OF_TYPE", integer(6)),
            ("i32", "a::INSIDE", integer(3)),
            ("i32", "{ 1 }", integer(1)),
            ("i32", "{ let _a = 1; 2 }", integer(2)),
        ];
        for (ty, value, expected) in cases {
            let source = format!(
                "use std::f64::consts::E; const BEFORE: i32 = 3; const TESTED: {ty} = {value};
                const AFTER: i32 = BEFORE + 1; enum M {{ A, B = 7, C }}
                struct S; impl S {{ const OF_TYPE: i32 = Self::HALF * 2; const HALF: i32 = 3; }}
                mod a {{ pub const INSIDE: i32 = super::BEFORE; }}"
            );
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            let program = resolve(&modules).unwrap();
            let mut constants = program.constants.iter();
            let name = ExportedName::from("Tested");
            let tested = constants.find(|constant| constant.initializer.name == name);
            assert_eq!(tested.unwrap().value, Some(expected), "{ty}: {value}");
        }
    }

    #[test]
    fn when_resolve_with_constant_that_only_go_calculates_then_returns_it_without_a_value() {
        let cases = [
            ("f64", "1.5 + 1.0"),
            ("f64", "-0.0"),
            ("f64", "f64::MAX"),
            ("f64", "f64::NAN"),
            ("f64", "f64::INFINITY"),
            ("f64", "1 as f64"),
            ("i32", "1.5 as i32"),
            ("bool", "1.5 < 2.0"),
            ("bool", "\"a\" == \"b\""),
            ("bool", "true && 1.5 < 2.0"),
            ("i32", "{ let a = 1; a }"),
            ("i32", "g(1)"),
            ("i32", "g(1) + 1"),
            ("u32", "1u32.count_ones()"),
            ("Option<i32>", "Some(1)"),
            ("S", "S { a: 1 }"),
        ];
        for (ty, value) in cases {
            let source = format!(
                "struct S {{ a: i32 }} const fn g(a: i32) -> i32 {{ a }} const A: {ty} = {value};"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.constants[0].value, None, "{ty}: {value}");
        }
    }
}
