use crate::collections::{Reading, reading};
use crate::go;
use crate::lower::conditions::is_place;
use crate::lower::matching::{joined, within};
use crate::lower::messages::without_references;
use crate::lower::{Form, Lifted, Lowering};
use crate::primitive::{Limit, Logical, Range};
use crate::program::{Expr, Kind, Type};

fn can_stay(end: &Expr<Type>) -> bool {
    match &end.kind {
        Kind::Integer { .. }
        | Kind::IntegerConstant { .. }
        | Kind::Float(_)
        | Kind::FloatConstant { .. }
        | Kind::Character(_)
        | Kind::Byte(_)
        | Kind::Unit(_)
        | Kind::Constant(_) => true,
        Kind::Cast(operand) => can_stay(operand),
        Kind::Negative(operand) => matches!(end.ty, Type::Float(_)) && can_stay(operand),
        Kind::Arithmetic { left, right, .. } => {
            matches!(end.ty, Type::Float(_)) && can_stay(left) && can_stay(right)
        }
        Kind::Read {
            receiver,
            method: Reading::Alone(reading::Alone::Len),
        } => is_place(receiver) && !matches!(without_references(&receiver.ty), Type::HashMap(..)),
        _ => is_place(end),
    }
}

pub(super) fn form_of_within(ends: [&Expr<Type>; 2], value: &Expr<Type>) -> Form {
    match ends.into_iter().all(can_stay) && is_place(value) {
        true => Form::Expression,
        false => Form::ExpressionAfterStatements,
    }
}

impl Lowering<'_, '_> {
    pub(super) fn within(
        &mut self,
        [start, end]: [&Expr<Type>; 2],
        limit: Limit,
        value: &Expr<Type>,
    ) -> Lifted {
        let value = match &value.kind {
            Kind::Borrow(value) => value,
            _ => value,
        };
        let operands = [
            ("start", start, can_stay(start)),
            ("end", end, can_stay(end)),
            ("value", value, is_place(value)),
        ];
        let lifted = operands.map(|(name, source, stays)| {
            let lifted = match stays {
                true => self.value(source),
                false => {
                    let (name, before) = self.variable(name, source);
                    let value = go::Expr::Local(name);
                    Lifted { before, value }
                }
            };
            (name, &source.ty, lifted, self.changes.now())
        });
        let [start, end, value] = lifted.map(|(name, ty, lifted, read_at)| {
            if !self.changes.reach(read_at, &lifted.value) {
                return lifted;
            }
            let (name, before) = self.stored(name, ty, lifted);
            let value = go::Expr::Local(name);
            Lifted { before, value }
        });
        let range = Range::To {
            start: Some(start.value),
            limit,
            end: end.value,
        };
        let compared = joined(Logical::And, within(&value.value, range));
        let before = [start.before, end.before, value.before].into_iter();
        Lifted {
            before: before.flatten().collect(),
            value: compared,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_within_with_operands_that_can_stay_then_returns_one_comparison() {
        let cases = [
            ("(1..=9).contains(&x)", "(x >= 1 && x <= 9)"),
            ("!(1..=9).contains(&x)", "!(x >= 1 && x <= 9)"),
            ("(1..5).contains(&x) == c", "(x >= 1 && x < 5) == c"),
            ("(LOW..s.a).contains(r)", "(r >= Low && r < s.A)"),
            ("(*r..=*m).contains(&s.a)", "(s.A >= r && s.A <= *m)"),
            (
                "(i32::MIN..-1).contains(m)",
                "(*m >= math.MinInt32 && *m < -1)",
            ),
            ("(b'a'..=b'z').contains(&y)", "(y >= 'a' && y <= 'z')"),
            ("('a'..'z').contains(&k)", "(k >= 'a' && k < 'z')"),
            ("(0..v.len()).contains(&n)", "(n >= 0 && n < uint(len(v)))"),
            (
                "(t.len()..=9).contains(&n)",
                "(n >= uint(len(t)) && n <= 9)",
            ),
            ("(0..x as usize).contains(&n)", "(n >= 0 && n < uint(x))"),
            ("(U::A as u8..9).contains(&y)", "(y >= uint8(UA) && y < 9)"),
            (
                "(-0.5..f64::INFINITY).contains(&f)",
                "(f >= -0.5 && f < math.Inf(1))",
            ),
            ("(-f..=f + 0.5).contains(&f)", "(f >= -f && f <= f+0.5)"),
        ];
        for (value, expected) in cases {
            let source = format!(
                "const LOW: i32 = 3; struct S {{ a: i32 }} enum U {{ A = 2, B = 5 }}
                fn f(c: bool, x: i32, r: &i32, m: &mut i32, s: &S, y: u8, k: char, f: f64, n: usize, v: &[u8], t: &str) -> bool {{
                    c && {value}
                }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn c && {expected}");
            assert!(file.lines().any(|line| line == expected), "{value}: {file}");
        }
    }

    #[test]
    fn when_within_with_operands_that_act_then_returns_each_before_in_order() {
        let cases = [
            (
                "return (g(1)..=g(5)).contains(&g(x));",
                "var start int32 = G(1)
                var end int32 = G(5)
                var value int32 = G(x)
                return value >= start && value <= end",
            ),
            (
                "return (x..x + 2).contains(&v[0]);",
                "var end int32 = add(x, 2)
                var value int32 = v[0]
                return value >= x && value < end",
            ),
            (
                "return (0..m.len()).contains(&2);",
                "var end uint = uint(len(m))
                var value uint = 2
                return value >= 0 && value < end",
            ),
            (
                "return (0.1..0.2).contains(&0.15);",
                "var value float64 = 0.15
                return value >= 0.1 && value < 0.2",
            ),
            (
                "return (x..x).contains(&next(&mut x));",
                "var start int32 = x
                var end int32 = x
                var value int32 = Next(&x)
                return value >= start && value < end",
            ),
            (
                "return (0..{ x += 1; x }).contains(&x);",
                "var end int32
                {
                x = add(x, 1)
                end = x
                }
                return x >= 0 && x < end",
            ),
            (
                "return c && (1..5).contains(&g(x));",
                "if c {
                var value int32 = G(x)
                return value >= 1 && value < 5
                } else {
                return false
                }",
            ),
            (
                "while (1..5).contains(&next(&mut x)) {} return c;",
                "for {
                var value int32 = Next(&x)
                if !(value >= 1 && value < 5) {
                break
                }
                }
                return c",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap;
                fn g(a: i32) -> i32 {{ a }} fn next(a: &mut i32) -> i32 {{ *a += 1; *a }}
                fn f(c: bool, mut x: i32, v: &[i32], m: &HashMap<u8, u8>) -> bool {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }
}
