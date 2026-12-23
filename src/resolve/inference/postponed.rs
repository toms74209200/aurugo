use crate::error::{Error, Reason};
use crate::primitive::{Ability, Arithmetic, Derived, Integer};
use crate::program::Type;
use crate::resolve::inference::methods::Sought;
use crate::resolve::inference::{Inference, Obligation};
use crate::resolve::unknowns::{Inferred, Value, Within};

pub(super) enum Postponed {
    Key(Sought),
    Comparison(Comparison),
    Calculation(Calculation),
    Borrow { line: usize, operand: Inferred },
}

#[derive(Clone, Copy)]
pub(super) enum Compared {
    Equality,
    Ordering,
}

pub(super) struct Comparison {
    pub(super) line: usize,
    pub(super) line_of_right: usize,
    pub(super) by: Compared,
    pub(super) left: Inferred,
    pub(super) right: Inferred,
}

pub(super) struct Calculation {
    pub(super) line: usize,
    pub(super) line_of_right: usize,
    pub(super) written: &'static str,
    pub(super) operator: Arithmetic,
    pub(super) left: Inferred,
    pub(super) right: Inferred,
    pub(super) ty: Inferred,
}

pub(super) struct Assumed {
    pub(super) line: usize,
    pub(super) found: Inferred,
    pub(super) expected: Type,
    pub(super) construct: &'static str,
    pub(super) name: &'static str,
}

impl Inference<'_> {
    pub(super) fn settled(&mut self, postponed: Postponed) -> Result<(), Error> {
        match postponed {
            Postponed::Key(sought) => self.found_by(&sought),
            Postponed::Comparison(comparison) => self.comparison(comparison),
            Postponed::Calculation(calculation) => self.calculation(calculation),
            Postponed::Borrow { line, operand } => match self.unknowns.behind(operand) {
                (0, _) => Ok(()),
                _ => Err(Error {
                    line,
                    reason: Reason::Meaning {
                        construct: "operator on a reference",
                        name: "&".to_string(),
                    },
                }),
            },
        }
    }

    pub(super) fn confirmed(&mut self, assumed: Assumed) -> Result<(), Error> {
        let Assumed {
            line,
            found,
            expected,
            construct,
            name,
        } = assumed;
        let fits = self
            .unknowns
            .fits(found, &expected, &|open| open == Integer::I32);
        let expected = self.unknowns.declared(line, &expected, Within::Function);
        match (fits, self.unknowns.equate(found, expected)) {
            (true, Ok(())) => Ok(()),
            _ => {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Err(Error { line, reason })
            }
        }
    }

    fn calculation(&mut self, calculation: Calculation) -> Result<(), Error> {
        let Calculation {
            line,
            line_of_right,
            written,
            operator,
            left,
            right,
            ty,
        } = calculation;
        if let Some(number) = self.number(line, written, (operator, left))? {
            self.same(line, number, ty)?;
        }
        let (_, right) = self.unknowns.behind(right);
        self.same(line_of_right, Inferred::Value(right), ty)
    }

    pub(super) fn comparison(&mut self, comparison: Comparison) -> Result<(), Error> {
        let Comparison {
            line,
            line_of_right,
            by,
            left,
            right,
        } = comparison;
        match (by, [left, right].map(|ty| self.unknowns.behind(ty))) {
            (
                Compared::Equality,
                [(of_str, Value::Str), (of_string, Value::String)]
                | [(of_string, Value::String), (of_str, Value::Str)],
            ) if of_str == of_string || of_str == of_string + 1 => {}
            (
                Compared::Equality,
                [
                    (of_slice, Value::Slice(first)),
                    (of_vec, Value::Vec(second)),
                ]
                | [
                    (of_vec, Value::Vec(first)),
                    (of_slice, Value::Slice(second)),
                ],
            ) if of_slice == of_vec || of_slice == of_vec + 1 => {
                let [first, second] =
                    [first, second].map(|slot| Inferred::Value(Value::Open(slot)));
                self.coerce(line_of_right, second, first)?;
            }
            _ => self.coerce(line_of_right, right, left)?,
        }
        let (_, compared) = self.unknowns.behind(left);
        let refused = match (by, compared) {
            (Compared::Equality, _) => {
                self.obligations.push(Obligation {
                    line,
                    derived: Derived::Equality,
                    ty: Inferred::Value(compared),
                });
                return Ok(());
            }
            (Compared::Ordering, Value::Parameter(id)) if self.ability(id) < Ability::Ordered => {
                self.parameters[id.0].name.written()
            }
            (
                Compared::Ordering,
                Value::Integer(_)
                | Value::OpenInteger(_)
                | Value::Str
                | Value::String
                | Value::Parameter(_)
                | Value::Open(_),
            ) => return Ok(()),
            (Compared::Ordering, Value::Bool) => "bool",
            (Compared::Ordering, Value::Defined(id, _)) => {
                &self.items.declarations[id.0].rust_name.text
            }
            (Compared::Ordering, Value::Option(_)) => "Option",
            (Compared::Ordering, Value::Result(..)) => "Result",
            (Compared::Ordering, Value::Vec(_)) => "Vec",
            (Compared::Ordering, Value::Slice(_)) => "&[_]",
            (Compared::Ordering, Value::HashMap(..) | Value::Object(_)) => {
                let reason = Reason::Types;
                return Err(Error { line, reason });
            }
        };
        let name = refused.to_string();
        let construct = "ordering of";
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::primitive::Integer;
    use crate::program::Type;
    use crate::resolve::resolve;

    #[test]
    fn when_settled_with_type_set_by_a_later_statement_then_returns_program() {
        let cases = [
            ("b + 1", "n"),
            ("b + n", "&n"),
            ("1 + b", "&n"),
            ("b + b", "n"),
            ("{ let mut d = b; d += 1; d }", "n"),
            ("b < n", "n"),
            ("b < b", "s"),
            ("b == s", "t"),
            ("s != b", "t"),
            ("b == b", "t"),
            ("b == w", "vec![n]"),
            ("w == b", "vec![n]"),
            ("&b", "n"),
            ("&b == &n", "n"),
            ("*&b", "n"),
        ];
        for (value, later) in cases {
            let source = format!(
                "fn f(n: u8, s: &str, t: String, w: &[u8]) {{ let mut a = None;
                match a {{ Some(b) => {{ let c = {value}; }}, None => {{}} }} a = Some({later}); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{value} with {later}: {program:?}");
        }
    }

    #[test]
    fn when_calculation_with_reference_set_later_then_returns_a_value() {
        for value in ["b + 1", "1 + b", "b + b"] {
            let source = format!(
                "fn f(n: u8) {{ let mut a = None;
                match a {{ Some(b) => {{ let c = {value}; }}, None => {{}} }} a = Some(&n); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[0].locals.iter();
            let found = locals.find(|local| local.name == "c").unwrap();
            assert_eq!(found.ty, Type::Integer(Integer::U8), "{value}");
        }
    }

    #[test]
    fn when_settled_with_operator_that_the_later_type_lacks_then_returns_its_line() {
        let refused = |construct, name: &str| {
            let name = name.to_string();
            Reason::Meaning { construct, name }
        };
        let cases = [
            ("b + s", "t", refused("operator on a string", "+")),
            ("b - s", "t", Reason::Types),
            ("b + 1", "true", Reason::Types),
            ("n + b", "true", Reason::Types),
            ("b + p", "p", refused("calculation with", "T")),
            ("b < b", "true", refused("ordering of", "bool")),
            ("b == s", "true", Reason::Types),
            ("&b", "&n", refused("operator on a reference", "&")),
        ];
        for (value, later, reason) in cases {
            let source = format!(
                "fn f<T>(n: u8, s: &str, t: String, p: T) {{ let mut a = None; match a {{ Some(b) => {{ let c =\n{value}; }}, None => {{}} }}\na = Some({later}); }}"
            );
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(Error { line: 2, reason }),
                "{value} with {later}"
            );
        }
    }
}
