use crate::go;
use crate::integers::{Alone, Count, IntegerConstant, IntegerMethod, With, WithTwo};
use crate::lower::{Lifted, Lowering, converted, type_argument};
use crate::names::{HelperName, Package};
use crate::primitive::{Arithmetic, Division, Integer, Operator, Ordering, Sign};
use crate::program::{Expr, Type};

pub(super) fn typed(of: Integer, operands: [go::Expr; 2]) -> [go::Expr; 2] {
    let ty = type_argument(&go::Type::Integer(of), &operands);
    let [first, second] = operands;
    match ty {
        Some(ty) => [converted(first, ty), second],
        None => [first, second],
    }
}

impl Lowering<'_, '_> {
    pub(super) fn constant_of_integer(
        &mut self,
        constant: IntegerConstant,
        of: Integer,
    ) -> go::Expr {
        let (package, named) = match (constant, of) {
            (IntegerConstant::Extreme(extreme), _) => match go::Limit::new(extreme, of) {
                Some(limit) => (Package::Math, go::NamedNumber::Limit(limit)),
                None => {
                    return go::Expr::Integer {
                        sign: Sign::Positive,
                        magnitude: 0,
                    };
                }
            },
            (IntegerConstant::Bits, Integer::Isize | Integer::Usize) => {
                (Package::Bits, go::NamedNumber::UintSize)
            }
            (IntegerConstant::Bits, _) => {
                return go::Expr::Integer {
                    sign: Sign::Positive,
                    magnitude: of.width(),
                };
            }
        };
        self.support.packages.insert(package);
        go::Expr::Named(named)
    }

    pub(super) fn method_of_integer(
        &mut self,
        of: Integer,
        receiver: &Expr<Type>,
        method: &IntegerMethod<Box<Expr<Type>>>,
    ) -> Lifted {
        match method {
            IntegerMethod::Alone(method) => {
                let Lifted { before, value } = self.value(receiver);
                let value = self.alone(of, *method, value);
                Lifted { before, value }
            }
            IntegerMethod::With(method, argument) => {
                let (before, operands) = self.pair(receiver, argument);
                let value = self.with(of, *method, operands);
                Lifted { before, value }
            }
            IntegerMethod::WithTwo(WithTwo::Clamp, [lowest, highest]) => {
                let (before, arguments) = self.operands([receiver, lowest, highest]);
                let type_argument = type_argument(&go::Type::Integer(of), &arguments);
                let value = self.helped(HelperName::Clamp, type_argument, arguments);
                Lifted { before, value }
            }
        }
    }

    fn alone(&mut self, of: Integer, method: Alone, value: go::Expr) -> go::Expr {
        let itself = go::Type::Integer(of);
        let zero = go::Expr::Integer {
            sign: Sign::Positive,
            magnitude: 0,
        };
        match method {
            Alone::Abs => {
                self.support.helpers.insert(HelperName::Neg);
                let type_argument = type_argument(&itself, std::slice::from_ref(&value));
                self.helped(HelperName::Abs, type_argument, vec![value])
            }
            Alone::Signum => {
                self.support.packages.insert(Package::Cmp);
                let compared = go::Expr::Call {
                    callee: go::Callee::Compare,
                    arguments: vec![converted(value, itself.clone()), zero],
                };
                go::Expr::Call {
                    callee: go::Callee::Conversion(itself),
                    arguments: vec![compared],
                }
            }
            Alone::Is(sign) => go::Expr::Binary {
                operator: Operator::Ordering(match sign {
                    Sign::Positive => Ordering::Greater,
                    Sign::Negative => Ordering::Less,
                }),
                left: Box::new(value),
                right: Box::new(zero),
            },
            Alone::Count(count) => self.counted_bits(of, count, value),
        }
    }

    fn counted_bits(&mut self, of: Integer, count: Count, value: go::Expr) -> go::Expr {
        self.support.packages.insert(Package::Bits);
        let unsigned = of.unsigned();
        let value = match of == unsigned {
            true => converted(value, go::Type::Integer(unsigned)),
            false => self.cast(value, &Type::Integer(of), &Type::Integer(unsigned)),
        };
        let (function, value) = match count {
            Count::Ones => (go::BitsFunction::OnesCount, value),
            Count::Zeros => (
                go::BitsFunction::OnesCount,
                go::Expr::Complement(Box::new(value)),
            ),
            Count::LeadingZeros => (go::BitsFunction::LeadingZeros, value),
            Count::TrailingZeros => (go::BitsFunction::TrailingZeros, value),
        };
        let counted = go::Expr::Call {
            callee: go::Callee::Bits(function, of),
            arguments: vec![value],
        };
        go::Expr::Call {
            callee: go::Callee::Conversion(go::Type::Integer(Integer::U32)),
            arguments: vec![counted],
        }
    }

    fn with(&mut self, of: Integer, method: With, operands: [go::Expr; 2]) -> go::Expr {
        let itself = go::Type::Integer(of);
        let (helper, type_argument, operands) = match method {
            With::Extreme(extreme) => {
                return go::Expr::Call {
                    callee: go::Callee::Extreme(extreme),
                    arguments: typed(of, operands).into(),
                };
            }
            With::Euclid(division) if !of.is_signed() => {
                let operator = Arithmetic::Divide(division);
                return self.calculation(operator, &Type::Integer(of), operands);
            }
            With::Euclid(division) => {
                let (helper, by) = match division {
                    Division::Quotient => (HelperName::DivEuclid, HelperName::Div),
                    Division::Remainder => (HelperName::RemEuclid, HelperName::Rem),
                };
                self.support.helpers.insert(by);
                (helper, type_argument(&itself, &operands), operands)
            }
            With::Pow => {
                let type_argument = type_argument(&itself, &operands[..1]);
                (HelperName::Pow, type_argument, operands)
            }
            With::AbsDiff => {
                let unsigned = go::Type::Integer(of.unsigned());
                (HelperName::AbsDiff, Some(unsigned), typed(of, operands))
            }
        };
        self.helped(helper, type_argument, operands.into())
    }
}

#[cfg(test)]
mod tests {
    use crate::go;
    use crate::lower::{Support, function, lower};
    use crate::modules::ModuleId;
    use crate::names::{HelperName, Package, PackageName};
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::collections::BTreeSet;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_method_of_integer_with_each_method_then_returns_the_operation_of_go() {
        let cases = [
            ("i8", "a.min(b)", "min(a, b)"),
            ("i8", "i8::max(a, 3)", "max(a, 3)"),
            ("i8", "3.min(a)", "min(3, a)"),
            ("i8", "5.max(3)", "max(int8(5), 3)"),
            ("isize", "5.max(3)", "max(5, 3)"),
            ("bool", "5.max(3) == 5", "max(int32(5), 3) == 5"),
            ("i8", "a.clamp(1, b)", "clamp(a, 1, b)"),
            ("i8", "5.clamp(1, 3)", "clamp[int8](5, 1, 3)"),
            ("i8", "a.pow(n)", "pow(a, n)"),
            ("i8", "2i8.pow(n)", "pow[int8](2, n)"),
            ("u8", "c.abs_diff(1)", "absDiff[uint8](c, 1)"),
            ("u8", "a.abs_diff(b)", "absDiff[uint8](a, b)"),
            ("u8", "5i8.abs_diff(-3)", "absDiff[uint8](int8(5), -3)"),
            ("i8", "a.div_euclid(b)", "divEuclid(a, b)"),
            ("i8", "5i8.rem_euclid(-3)", "remEuclid[int8](5, -3)"),
            ("u8", "c.div_euclid(3)", "c / 3"),
            ("u8", "c.rem_euclid(c)", "rem(c, c)"),
            ("i8", "a.abs()", "abs(a)"),
            ("i8", "(-5i8).abs()", "abs[int8](-5)"),
            ("i8", "a.signum()", "int8(cmp.Compare(a, 0))"),
            ("i8", "5i8.signum()", "int8(cmp.Compare(int8(5), 0))"),
            ("bool", "a.is_positive()", "a > 0"),
            ("bool", "!a.is_negative()", "!(a < 0)"),
            ("u32", "a.count_ones()", "uint32(bits.OnesCount8(uint8(a)))"),
            ("u32", "c.count_zeros()", "uint32(bits.OnesCount8(^c))"),
            (
                "u32",
                "5u16.leading_zeros()",
                "uint32(bits.LeadingZeros16(uint16(5)))",
            ),
            (
                "u32",
                "n.trailing_zeros()",
                "uint32(bits.TrailingZeros32(n))",
            ),
            (
                "u32",
                "(-5i64).count_ones()",
                "uint32(bits.OnesCount64(uint64(itself[int64](-5))))",
            ),
            (
                "u32",
                "5isize.count_ones()",
                "uint32(bits.OnesCount(uint(5)))",
            ),
            (
                "u32",
                "5usize.leading_zeros()",
                "uint32(bits.LeadingZeros(uint(5)))",
            ),
        ];
        for (ty, value, expected) in cases {
            let source = format!("fn f(a: i8, b: i8, c: u8, n: u32) -> {ty} {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{value}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_method_of_integer_with_change_in_an_argument_then_returns_values_stored_before() {
        let cases = [
            ("a.min({ a = 2; 1 })", "min(value2, value)"),
            (
                "a.clamp({ a = 2; 1 }, { a = 3; 4 })",
                "clamp(value3, value, value2)",
            ),
            ("(if a > 1 { 2 } else { a }).abs()", "abs(value)"),
        ];
        for (value, expected) in cases {
            let source = format!("fn f(mut a: i8) -> i8 {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [.., go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{value}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_constant_of_integer_with_each_place_then_returns_what_go_accepts_there() {
        let cases = [
            ("u8", "u8::MAX", "math.MaxUint8"),
            ("u8", "u8::MIN", "0"),
            ("i64", "i64::MIN", "math.MinInt64"),
            ("usize", "usize::MAX", "math.MaxUint"),
            ("u32", "u16::BITS", "16"),
            ("u32", "isize::BITS", "bits.UintSize"),
            ("u8", "u8::MAX + 1", "add[uint8](math.MaxUint8, 1)"),
            ("u32", "u32::BITS - 1", "sub[uint32](32, 1)"),
            ("u32", "usize::BITS - 1", "sub[uint32](bits.UintSize, 1)"),
            ("u8", "!u8::MAX", "^uint8(math.MaxUint8)"),
            ("i8", "u8::MAX as i8", "int8(itself[uint8](math.MaxUint8))"),
            ("u8", "i8::MIN as u8", "uint8(itself[int8](math.MinInt8))"),
            ("u16", "u8::MAX as u16", "uint16(math.MaxUint8)"),
            (
                "u64",
                "usize::MAX as u64",
                "uint64(itself[uint](math.MaxUint))",
            ),
            (
                "u8",
                "usize::BITS as u8",
                "uint8(itself[uint32](bits.UintSize))",
            ),
            ("u8", "5u8.min(3) as u8", "uint8(itself(min(uint8(5), 3)))"),
            ("u8", "a << u32::MAX", "shl(a, uint32(math.MaxUint32))"),
            ("u8", "a << usize::BITS", "shl(a, bits.UintSize)"),
            ("u8", "v[usize::MAX]", "v[itself[uint](math.MaxUint)]"),
            ("u8", "v[5.min(3)]", "v[itself(min(uint(5), 3))]"),
            ("u8", "v[n.min(3)]", "v[min(n, 3)]"),
            ("bool", "a == u8::MAX", "a == math.MaxUint8"),
        ];
        for (ty, value, expected) in cases {
            let source = format!("fn f(a: u8, n: usize, v: &[u8]) -> {ty} {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{value}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_method_of_integer_with_each_method_then_returns_the_helpers_and_packages_it_needs() {
        let cases = [
            ("a.min(1);", vec![], vec![]),
            ("a.clamp(1, 2);", vec![HelperName::Clamp], vec![]),
            ("a.abs();", vec![HelperName::Neg, HelperName::Abs], vec![]),
            ("a.pow(2);", vec![HelperName::Pow], vec![]),
            ("a.abs_diff(2);", vec![HelperName::AbsDiff], vec![]),
            (
                "a.div_euclid(2);",
                vec![HelperName::Div, HelperName::DivEuclid],
                vec![],
            ),
            (
                "a.rem_euclid(2);",
                vec![HelperName::Rem, HelperName::RemEuclid],
                vec![],
            ),
            ("a.signum();", vec![], vec![Package::Cmp]),
            ("a.count_ones();", vec![], vec![Package::Bits]),
            ("let b = u8::MAX;", vec![], vec![Package::Math]),
            ("let b = u8::MIN;", vec![], vec![]),
            ("let b = usize::BITS;", vec![], vec![Package::Bits]),
            ("let b = u8::BITS;", vec![], vec![]),
        ];
        for (body, helpers, packages) in cases {
            let source = format!("fn f(a: i8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut support = Support::default();
            function(&mut support, &program.functions[0]);
            assert_eq!(support.helpers, BTreeSet::from_iter(helpers), "{body}");
            assert_eq!(support.packages, BTreeSet::from_iter(packages), "{body}");
        }
    }

    #[test]
    fn when_lower_with_integers_inside_of_other_forms_then_returns_statements_of_go() {
        let cases = [
            (
                "a > 1 && a.min({ a = 2; 1 }) > 0",
                "\tif a > 1 {\n\t\tvar value2 int8 = a\n",
            ),
            (
                "match i8::MAX { 1 => true, _ => false }",
                "\tvar value int8 = math.MaxInt8\n\tswitch value {\n",
            ),
        ];
        for (value, expected) in cases {
            let source = format!("fn f(mut a: i8) -> bool {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{file}");
        }
    }
}
