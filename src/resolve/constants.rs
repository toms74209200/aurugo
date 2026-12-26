use std::collections::HashMap;

use crate::decimal::Decimal;
use crate::error::{Error, Reason};
use crate::floats::FloatConstant;
use crate::integers::IntegerConstant;
use crate::modules::ModuleId;
use crate::names::ExportedName;
use crate::primitive::{
    Arithmetic, Bitwise, Direction, Division, Equality, Extreme, Integer, Logical, Operator,
    Ordering, Units,
};
use crate::program::{
    Constant, Expr, Function, Held, Kind, NamedConstant, Number, PassedFunctions, Type,
};
use crate::resolve::inference::{Itself, Resolved, Written, function};
use crate::resolve::{Header, Items, Own, Signature, Types, WrittenImplementation, ty};
use crate::syntax::{self, Name};

#[derive(Clone, PartialEq)]
pub(super) struct DeclaredConstant {
    pub(super) name: ExportedName,
    pub(super) ty: Type,
}

pub(super) struct WrittenConstant<'a> {
    pub(super) module: ModuleId,
    pub(super) own: Option<Own<'a>>,
    pub(super) source: &'a syntax::Constant,
}

impl<'a> WrittenConstant<'a> {
    pub(super) fn free(module: ModuleId, source: &'a syntax::Constant) -> Self {
        WrittenConstant {
            module,
            own: None,
            source,
        }
    }

    pub(super) fn of_type(
        implementation: &'a WrittenImplementation<'a>,
    ) -> impl Iterator<Item = Self> {
        let WrittenImplementation {
            module, source, of, ..
        } = implementation;
        let arguments = match of.parameters.is_empty() {
            true => &of.arguments[..],
            false => &[],
        };
        let own = Some(Own {
            ty: of.ty,
            arguments,
        });
        let module = *module;
        let constants = source.constants.iter();
        constants.map(move |source| WrittenConstant {
            module,
            own,
            source,
        })
    }

    pub(super) fn declared(&self, types: Types<'_>) -> Result<DeclaredConstant, Error> {
        let types = Types {
            own: self.own,
            ..types.at(self.module)
        };
        let name = ExportedName::of_constant(&self.source.name.text);
        let of = self.own.map(|own| {
            let definition = types.definitions[own.ty.0].1;
            ExportedName::from(definition.name.text.as_str())
        });
        let name = match of {
            None => name,
            Some(of) => of.before(&name),
        };
        DeclaredConstant::new(types, name, self.source)
    }
}

pub(super) struct Discriminant<'a> {
    pub(super) name: &'a ExportedName,
    of: Integer,
    last: Option<&'a ExportedName>,
    written: Option<Function>,
}

impl Discriminant<'_> {
    pub(super) fn initializer(&self) -> Initializer<'_> {
        match &self.written {
            Some(written) => Initializer::Written(written),
            None => Initializer::After {
                last: self.last,
                of: self.of,
            },
        }
    }
}

type WrittenUnits<'a> = Units<(&'a Name, ExportedName), Option<&'a syntax::Expr>>;

pub(super) fn discriminants<'a>(
    items: &Items<'_>,
    module: ModuleId,
    units: &'a WrittenUnits<'_>,
) -> Result<Vec<Discriminant<'a>>, Error> {
    let written = match units {
        Units::InOrder(names) => {
            let names = names.iter();
            names.map(|name| (name, None)).collect()
        }
        Units::Numbered(_, units) => {
            let units = units.iter();
            units
                .map(|(name, written)| (name, *written))
                .collect::<Vec<_>>()
        }
    };
    let of = match units {
        Units::InOrder(_) => Integer::Isize,
        Units::Numbered(of, _) => *of,
    };
    let names = written.iter().map(|((_, name), _)| name);
    let lasts = std::iter::once(None).chain(names.map(Some));
    let written = written.iter().zip(lasts);
    let discriminants = written.map(|(&((source, name), value), last)| {
        let values = Values::default();
        let declared = DeclaredConstant {
            name: name.clone(),
            ty: Type::Integer(of),
        };
        let written = value.map(|value| {
            let written = Written::value(module.into(), &values, source, value);
            declared.initialized(items, Itself::Nothing, written)
        });
        let written = written.transpose()?.map(|written| written.initializer);
        Ok(Discriminant {
            name,
            of,
            last,
            written,
        })
    });
    discriminants.collect()
}

pub(super) struct Initialized {
    line: usize,
    ty: Type,
    initializer: Function,
    pub(super) held: Vec<(Held, usize)>,
    inside: Vec<(NamedConstant, usize)>,
}

impl Initialized {
    pub(super) fn initializer(&self) -> (&ExportedName, Initializer<'_>) {
        let initializer = Initializer::Written(&self.initializer);
        (&self.initializer.name, initializer)
    }

    pub(super) fn with(self, values: &Values<'_>) -> impl Iterator<Item = (NamedConstant, usize)> {
        let value = values.get(&self.initializer.name).cloned();
        let itself = NamedConstant {
            ty: self.ty,
            initializer: self.initializer,
            value,
        };
        self.inside.into_iter().chain([(itself, self.line)])
    }
}

impl DeclaredConstant {
    pub(super) fn new(
        types: Types<'_>,
        name: ExportedName,
        written: &syntax::Constant,
    ) -> Result<Self, Error> {
        let ty = ty(types, &written.ty)?;
        if ty == Type::Unit {
            let construct = "constant of type";
            let line = written.ty.line();
            let name = "()".to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        Ok(DeclaredConstant { name, ty })
    }

    pub(super) fn initialized(
        &self,
        items: &Items<'_>,
        itself: Itself<'_>,
        written: Written<'_>,
    ) -> Result<Initialized, Error> {
        let header = Header {
            module: written.scope.module,
            name: self.name.clone(),
            parameters: Vec::new(),
            signature: Signature {
                parameters: Vec::new(),
                result: Some(self.ty.clone()),
            },
        };
        let Resolved {
            line,
            build,
            held,
            constants,
            ..
        } = function(items, itself, &header, written)?;
        Ok(Initialized {
            line,
            ty: self.ty.clone(),
            initializer: build(PassedFunctions::new()),
            held,
            inside: constants,
        })
    }
}

#[derive(Default)]
pub(super) struct Values<'a> {
    outside: Option<&'a Values<'a>>,
    known: HashMap<ExportedName, Constant>,
}

impl<'a> Values<'a> {
    pub(super) fn of(
        outside: &'a Values<'a>,
        initializers: Vec<(&ExportedName, Initializer<'_>)>,
    ) -> Self {
        let mut values = Values {
            outside: Some(outside),
            known: HashMap::new(),
        };
        values.evaluate(initializers);
        values
    }

    pub(super) fn get(&self, name: &ExportedName) -> Option<&Constant> {
        let outside = || self.outside.and_then(|outside| outside.get(name));
        self.known.get(name).or_else(outside)
    }

    pub(super) fn evaluate(&mut self, initializers: Vec<(&ExportedName, Initializer<'_>)>) {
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

pub(super) enum Initializer<'a> {
    Written(&'a Function),
    After {
        last: Option<&'a ExportedName>,
        of: Integer,
    },
}

struct Evaluation<'e, 'a, 'v> {
    values: &'e mut Values<'v>,
    initializers: HashMap<&'a ExportedName, Initializer<'a>>,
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
    pub(super) fn known<T, I>(&self, kind: &Kind<T, I>) -> Option<Constant> {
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
    use crate::error::Error;
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::primitive::Units;
    use crate::program::{Constant, Content, Number};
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

    #[test]
    fn when_resolve_with_constants_then_returns_a_name_for_each_place() {
        let cases = [
            ("const MAX_SIZE: u8 = 1;", vec!["MaxSize"]),
            ("static MAX_SIZE: u8 = 1;", vec!["MaxSize"]),
            ("impl S { const MAX_SIZE: u8 = 1; }", vec!["SMaxSize"]),
            ("fn f_g() { const A: u8 = 1; }", vec!["FGA"]),
            (
                "fn f() { const A: u8 = { const B: u8 = 1; B }; }",
                vec!["FAB", "FA"],
            ),
            ("const A: u8 = { const B: u8 = 1; B };", vec!["AB", "A"]),
            ("impl S { fn g(&self) { const A: u8 = 1; } }", vec!["SGA"]),
            ("impl S { fn g() { static A: u8 = 1; } }", vec!["SGA"]),
            (
                "impl From<u8> for S { fn from(a: u8) -> S { const B: S = S; B } }",
                vec!["SFromU8B"],
            ),
            (
                "trait T { fn t(&self) { const A: u8 = 1; } } impl T for S {}",
                vec!["STA"],
            ),
        ];
        for (items, expected) in cases {
            let source = format!("struct S; {items}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let names = program.constants.iter();
            let names = names.map(|constant| constant.initializer.name.to_string());
            assert_eq!(names.collect::<Vec<_>>(), expected, "{items}");
        }
    }

    #[test]
    fn when_resolve_with_constant_in_a_block_then_returns_the_innermost_one() {
        let cases = [
            ("A", 1),
            ("{ const A: i32 = 2; A }", 2),
            ("{ const A: i32 = B + 1; const B: i32 = 2; A }", 3),
            ("{ const B: i32 = A + 1; { const C: i32 = B + 1; C } }", 3),
            ("{ let b = 5; { const B: i32 = 2; B } }", 2),
            (
                "{ let b = 5; { const B: i32 = 2; const C: i32 = B; C } }",
                2,
            ),
        ];
        for (value, expected) in cases {
            let source = format!("const A: i32 = 1; fn f() -> i32 {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = Constant::Integer(Number::from(expected));
            let used = format!("{:?}", program.functions[0].body);
            let mut constants = program.constants.iter().rev();
            let used = constants.find(|constant| {
                used.contains(&format!("Constant({:?})", constant.initializer.name))
            });
            assert_eq!(used.unwrap().value, Some(expected), "{value}");
        }
    }

    #[test]
    fn when_resolve_with_discriminants_then_returns_their_numbers() {
        let cases = [
            ("enum E { A = 1 << 1, B, C = 2 + 3 }", vec![2, 3, 5]),
            ("enum E { A = (1), B = -1, C }", vec![1, -1, 0]),
            ("enum E { A, B = isize::MAX }", vec![0, isize::MAX as i128]),
            ("enum E { A = N, B = N * 2 }", vec![4, 8]),
            ("enum E { A = F::C as isize, B }", vec![9, 10]),
            (
                "#[repr(u8)] enum E { A = b'a', B, C = u8::MAX }",
                vec![97, 98, 255],
            ),
            ("#[repr(i8)] enum E { A = i8::MIN, B }", vec![-128, -127]),
        ];
        for (item, expected) in cases {
            let source = format!("{item} const N: isize = 4; enum F {{ B = 8, C }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let content = &program.definitions[0].content;
            let is_expected = matches!(content, Content::Units(Units::Numbered(_, units))
                if units.iter().map(|(_, number)| *number).eq(expected));
            assert!(is_expected, "{item}: {content:?}");
        }
    }

    #[test]
    fn when_resolve_with_unsupported_constant_then_returns_it_with_its_line() {
        let cases = [
            ("const A:\n() = ();", "constant of type", "()"),
            ("impl S { const A:\n() = (); }", "constant of type", "()"),
            ("fn f() { const A:\n() = (); }", "constant of type", "()"),
            ("impl<T> W<T> { const A:\nOption<T> = None; }", "type", "T"),
            (
                "impl<T> W<T> { const A:\nOption<Self> = None; }",
                "number of type arguments for",
                "Self",
            ),
            (
                "impl<T> W<T> { const A: u8 =\nSelf::b(); const fn b() -> u8 { 1 } }",
                "number of type arguments for",
                "Self",
            ),
            (
                "enum E {\nA = b(), B } const fn b() -> isize { 1 }",
                "discriminant of",
                "A",
            ),
            ("#[repr(u8)] enum E { A = 255,\nB }", "discriminant of", "B"),
            (
                "const B: u8 = 1; fn\nb() {}",
                "second item named in Go",
                "B",
            ),
            (
                "fn f() { { const A: u8 = 1; } {\nconst A: u8 = 1; } }",
                "second item named in Go",
                "FA",
            ),
        ];
        for (items, construct, name) in cases {
            let source = format!("struct S; struct W<T> {{ v: T }} {items}");
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let error = found.unwrap_err();
            assert_eq!(error.line, 2, "{items}");
            let text = error.reason.to_string();
            assert!(
                text.contains(&format!("{construct} `{name}`")),
                "{items}: {text}"
            );
        }
    }

    #[test]
    fn when_resolve_with_variant_named_like_a_constant_then_returns_the_variant() {
        let source = "enum E { MAX } impl E { const MAX: u8 = 1; } fn f() -> E { E::MAX }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let body = format!("{:?}", program.functions[0].body);
        assert!(body.contains("Unit(ExportedName(\"EMAX\"))"), "{body}");
    }

    #[test]
    fn when_resolve_with_constant_of_an_instance_then_returns_itself_with_the_arguments() {
        let source = "struct W<T> { v: T } impl W<u8> { const A: Self = W { v: 1 }; }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let ty = format!("{:?}", program.constants[0].ty);
        assert!(ty.contains("Integer(U8)"), "{ty}");
    }

    #[test]
    fn when_resolve_with_constant_that_holds_a_trait_object_then_returns_its_holder() {
        let cases = [
            "const A: &dyn T = &S::B(1);",
            "fn f() { const A: &dyn T = &S::B(1); }",
            "impl S { const A: &dyn T = &S::B(1); }",
        ];
        for constant in cases {
            let source = format!(
                "trait T {{ fn t(&self); }} enum S {{ B(u8) }} impl T for S {{ fn t(&self) {{}} }} {constant}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.holders.len(), 1, "{constant}");
        }
    }

    #[test]
    fn when_resolve_with_constant_of_generic_type_then_returns_it_for_every_instance() {
        let cases = ["W { v: 1 }.a()", "W::<bool>::A", "W::<u8>::A"];
        for value in cases {
            let source = format!(
                "struct W<T> {{ v: T }} impl<T> W<T> {{ const A: u8 = 1; fn a(&self) -> u8 {{ Self::A }} }}
                fn f() -> u8 {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            let expected: Result<usize, Error> = Ok(1);
            let found = program.map(|program| program.constants.len());
            assert_eq!(found, expected, "{value}");
        }
    }
}
