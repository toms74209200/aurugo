use crate::error::{Error, Reason};
use crate::parsed::IntErrorKind;
use crate::primitive::{Ability, Arithmetic, Derived};
use crate::program::{Total, Type};
use crate::resolve::inference::fitting::{Fit, OpenNumbers};
use crate::resolve::inference::iterators::Unasked;
use crate::resolve::inference::methods::Sought;
use crate::resolve::inference::{Inference, Obligation};
use crate::resolve::unknowns::{Inferred, Slot, Value, Within};

pub(super) enum Postponed {
    Key(Sought),
    Comparison(Comparison),
    Ordering { line: usize, ty: Inferred },
    Calculation(Calculation),
    Borrow { line: usize, operand: Inferred },
    Shown { line: usize, ty: Inferred },
    Precise { line: usize, ty: Inferred },
    Total(Total, Gathered),
    Collected(Gathered),
    Extended(Extended),
    PartOfText { line: usize, item: Inferred },
}

pub(super) struct Extended {
    pub(super) line: usize,
    pub(super) given: Vec<(Inferred, Slot)>,
}

#[derive(Clone, Copy)]
enum Given {
    ByValue,
    ByReference,
}

pub(super) struct Gathered {
    pub(super) line: usize,
    pub(super) item: Inferred,
    pub(super) into: Inferred,
    pub(super) by: Gathering,
}

pub(super) enum Gathering {
    Chain(Box<Unasked>),
    UntilStopped,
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
    pub(super) fn asked(&mut self, postponed: Postponed) -> Result<(), Error> {
        if self.is_waiting(&postponed) {
            self.postponed.push(postponed);
            return Ok(());
        }
        match postponed {
            Postponed::Key(sought) => self.found_by(&sought),
            Postponed::Comparison(comparison) => self.comparison(comparison),
            Postponed::Ordering { line, ty } => self.ordering(line, ty),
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
            Postponed::Shown { line, ty } => match self.unknowns.steps(ty).value {
                Value::Bool
                | Value::Integer(_)
                | Value::OpenInteger(_)
                | Value::Float(_)
                | Value::OpenFloat(_)
                | Value::Char
                | Value::ParseError(_)
                | Value::Str
                | Value::String => Ok(()),
                _ => {
                    let reason = Reason::Types;
                    Err(Error { line, reason })
                }
            },
            Postponed::Precise { line, ty } => {
                let name = match self.unknowns.steps(ty).value {
                    Value::Bool => "bool",
                    Value::Char => "char",
                    _ => return Ok(()),
                };
                let construct = "precision for";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Err(Error { line, reason })
            }
            Postponed::Total(total, gathered) => self.total(total, gathered),
            Postponed::Collected(gathered) => self.collected(gathered),
            Postponed::Extended(extended) => self.extended(&extended),
            Postponed::PartOfText { line, item } => self.asks_for_text(line, item).map(|_| ()),
        }
    }

    fn is_waiting(&self, postponed: &Postponed) -> bool {
        let is_open = |ty| matches!(self.unknowns.behind(ty), (_, Value::Open(_)));
        match postponed {
            Postponed::Key(sought) => is_open(sought.expected),
            Postponed::Comparison(Comparison {
                by, left, right, ..
            }) => match (by, [*left, *right].map(|ty| self.unknowns.behind(ty))) {
                (_, [(_, Value::Open(_)), (_, Value::Open(_)) | (1.., _)])
                | (Compared::Equality, [(1.., _), (0, Value::Open(_))]) => true,
                (
                    Compared::Equality,
                    [(_, Value::Open(_)), (_, known)] | [(_, known), (_, Value::Open(_))],
                ) => {
                    matches!(
                        known,
                        Value::Str | Value::String | Value::Vec(_) | Value::Slice(_)
                    )
                }
                _ => false,
            },
            Postponed::Calculation(Calculation { left, right, .. }) => {
                match [*left, *right].map(|ty| self.unknowns.behind(ty).1) {
                    [Value::String | Value::HashSet(_), _]
                    | [Value::Open(_), Value::HashSet(_)] => false,
                    [left, right] => {
                        matches!(left, Value::Open(_)) || matches!(right, Value::Open(_))
                    }
                }
            }
            Postponed::Borrow { operand, .. } => is_open(*operand),
            Postponed::PartOfText { item, .. } => is_open(*item),
            Postponed::Ordering { ty, .. } => is_open(*ty),
            Postponed::Shown { ty, .. } | Postponed::Precise { ty, .. } => {
                matches!(self.unknowns.steps(*ty).value, Value::Open(_))
            }
            Postponed::Total(_, Gathered { item, into, .. }) => is_open(*item) || is_open(*into),
            Postponed::Collected(Gathered { item, into, .. }) => {
                match self.unknowns.behind(*into) {
                    (_, Value::String) => is_open(*item),
                    (_, into) => matches!(into, Value::Open(_)),
                }
            }
            Postponed::Extended(Extended { given, .. }) => self.given_parts(given).is_none(),
        }
    }

    fn given_parts(&self, parts: &[(Inferred, Slot)]) -> Option<Given> {
        parts.iter().find_map(|(item, into)| {
            let into = Inferred::Value(Value::Open(*into));
            match [*item, into].map(|ty| self.unknowns.behind(ty)) {
                [(_, Value::Open(_)), _] => None,
                [(0, _), _]
                | [
                    (
                        1,
                        Value::Str
                        | Value::String
                        | Value::Slice(_)
                        | Value::Vec(_)
                        | Value::HashMap(..)
                        | Value::HashSet(_)
                        | Value::Box(_),
                    ),
                    _,
                ] => Some(Given::ByValue),
                [_, (_, Value::Open(_))] => None,
                [(of_item, _), (of_into, _)] if of_item > of_into => Some(Given::ByReference),
                _ => Some(Given::ByValue),
            }
        })
    }

    fn extended(&mut self, Extended { line, given }: &Extended) -> Result<(), Error> {
        let is_lent = matches!(self.given_parts(given), Some(Given::ByReference));
        given.iter().try_for_each(|(item, into)| {
            let taken = match is_lent {
                true => Inferred::Reference(*into),
                false => Inferred::Value(Value::Open(*into)),
            };
            self.same(*line, *item, taken)
        })
    }

    pub(super) fn settled(&mut self) -> Result<(), Error> {
        let waiting = std::mem::take(&mut self.postponed);
        let count = waiting.len();
        for postponed in waiting {
            self.asked(postponed)?;
        }
        if self.postponed.len() < count {
            return self.settled();
        }
        Ok(())
    }

    pub(super) fn left_open(&self) -> Option<Error> {
        self.postponed.iter().find_map(|postponed| match postponed {
            Postponed::Calculation(Calculation { line, written, .. }) => Some(Error {
                line: *line,
                reason: Reason::Meaning {
                    construct: "operator on a value without a known type",
                    name: written.to_string(),
                },
            }),
            Postponed::Key(_)
            | Postponed::Comparison(_)
            | Postponed::Ordering { .. }
            | Postponed::Borrow { .. }
            | Postponed::Shown { .. }
            | Postponed::Precise { .. }
            | Postponed::Total(..)
            | Postponed::Collected(_)
            | Postponed::Extended(_)
            | Postponed::PartOfText { .. } => None,
        })
    }

    pub(super) fn confirmed(&mut self, assumed: Assumed) -> Result<(), Error> {
        let Assumed {
            line,
            found,
            expected,
            construct,
            name,
        } = assumed;
        let fit = self.converts(found, &expected, &OpenNumbers::FitTheFallback);
        let expected = self.unknowns.declared(line, &expected, Within::Function);
        match (fit, self.unknowns.equate(found, expected)) {
            (Fit::Open | Fit::Yes, Ok(())) => Ok(()),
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
        if self.is_mutable(right) {
            let construct = "mutable reference on the right of";
            let name = written.to_string();
            let reason = Reason::Meaning { construct, name };
            let line = line_of_right;
            return Err(Error { line, reason });
        }
        let sides = [left, right].map(|ty| self.unknowns.behind(ty).1);
        if let [Value::Open(_), set @ Value::HashSet(_)] = sides {
            let set = self.unknowns.reference(line, Inferred::Value(set));
            self.same(line, left, set)?;
        }
        let left_side = self.left_side(line, (operator, left))?;
        self.same(line, Inferred::Value(left_side), ty)?;
        let [_, operand] = sides;
        match (operator, left_side, operand) {
            (_, Value::String, _) => {
                let text = self
                    .unknowns
                    .reference(line_of_right, Inferred::Value(Value::Str));
                self.coerce(line_of_right, right, text)
            }
            (_, Value::HashSet(_), _) => {
                let set = self.unknowns.reference(line_of_right, ty);
                self.same(line_of_right, right, set)
            }
            (Arithmetic::Shift(_), _, Value::Integer(_) | Value::OpenInteger(_)) => Ok(()),
            (Arithmetic::Shift(_), ..) => {
                let line = line_of_right;
                let reason = Reason::Types;
                Err(Error { line, reason })
            }
            _ => self.same(line_of_right, Inferred::Value(operand), ty),
        }
    }

    fn comparison(&mut self, comparison: Comparison) -> Result<(), Error> {
        let Comparison {
            line,
            line_of_right,
            by,
            left,
            right,
        } = comparison;
        if let Inferred::Value(Value::Open(_)) = self.unknowns.found(right) {
            self.same(line_of_right, right, left)?;
        }
        let [left, right] = [left, right].map(|ty| self.unknowns.read(line, ty));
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
        match by {
            Compared::Equality => {
                let (_, compared) = self.unknowns.behind(left);
                self.obligations.push(Obligation {
                    line,
                    derived: Derived::Equality,
                    ty: Inferred::Value(compared),
                });
                Ok(())
            }
            Compared::Ordering => self.asked(Postponed::Ordering { line, ty: left }),
        }
    }

    fn ordering(&mut self, line: usize, ty: Inferred) -> Result<(), Error> {
        let (_, compared) = self.unknowns.behind(ty);
        let is_lent = |ty: &Inferred| self.is_mutable(*ty);
        let refused = match compared {
            Value::Tuple(parts) if parts.types().iter().any(is_lent) => "&mut",
            Value::Parameter(id) if self.ability(id) < Ability::Ordered => {
                self.parameters[id.0].name.written()
            }
            Value::Integer(_)
            | Value::OpenInteger(_)
            | Value::Float(_)
            | Value::OpenFloat(_)
            | Value::Char
            | Value::Str
            | Value::String
            | Value::Parameter(_)
            | Value::Open(_) => return Ok(()),
            Value::Bool => "bool",
            Value::ExitCode => "ExitCode",
            Value::ParseError(error) => error.name(),
            Value::IntErrorKind => IntErrorKind::NAME,
            Value::Defined(id, _) => &self.items.declarations[id.0].rust_name.text,
            Value::Box(_) => "Box",
            Value::Option(_) => "Option",
            Value::Result(..) => "Result",
            Value::Vec(_) => "Vec",
            Value::Unit => "()",
            Value::Tuple(parts) => {
                let mut parts = parts.types().into_iter();
                return parts.try_for_each(|ty| self.asked(Postponed::Ordering { line, ty }));
            }
            Value::Slice(_) => "[_]",
            Value::HashMap(..)
            | Value::HashSet(_)
            | Value::Object(_)
            | Value::Function(..)
            | Value::Iterator(..)
            | Value::Range(..) => {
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
    use std::rc::Rc;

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
            ("b & n", "&n"),
            ("b | false", "true"),
            ("true ^ b", "true"),
            ("b << n", "1i64"),
            ("n >> b", "&1i64"),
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
            ("b + s", "t"),
            ("b + &t", "t"),
            ("{ let mut d = b; d += s; d }", "t"),
            ("*&b", "n"),
            ("format!(\"{b}\")", "n"),
            ("format!(\"{b}\")", "s"),
            ("format!(\"{b}\")", "&t"),
            ("format!(\"{b}\")", "Box::new(n)"),
            ("b == b", "Box::new(s)"),
            ("{ let d = Box::new(b); format!(\"{d}\") }", "n"),
            ("format!(\"{b}\")", "true"),
            ("format!(\"{:b$}\", s)", "s.len()"),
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
    fn when_extended_with_references_to_what_is_never_copied_then_returns_their_type() {
        let cases = [
            ("&'a str", true),
            ("&'a String", true),
            ("&'a [u8]", true),
            ("&'a Vec<u8>", true),
            ("&'a HashMap<u8, u8>", true),
            ("&'a HashSet<u8>", true),
            ("&'a Box<u8>", true),
            ("&'a u8", false),
            ("&'a Option<u8>", false),
        ];
        for (item, is_known) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn f<'a>(v: Vec<{item}>) {{ let mut a = Vec::new(); a.extend(v); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_known, "{item}: {program:?}");
        }
    }

    #[test]
    fn when_calculation_with_sets_then_returns_a_new_set_only_for_references_to_one_type() {
        let cases = [
            ("let c: HashSet<u8> = &a | r;", true),
            ("let c: HashSet<u8> = r & &a;", true),
            ("let c: HashSet<u8> = &a - &*m;", true),
            ("let c: HashSet<u8> = r ^ r;", true),
            ("let c: usize = (r - r).len();", true),
            ("let c: bool = &a | r == a;", true),
            ("let c: &HashSet<u8> = r - r;", false),
            ("let c: HashSet<u8> = &a | &t;", false),
            ("&a | a;", false),
            ("&a | m;", true),
            ("a | &a;", false),
            ("m | &a;", false),
            ("a |= &a;", false),
            ("r + r;", false),
            ("r * r;", false),
            ("r % r;", false),
            ("r << r;", false),
            ("r | 1;", false),
            ("let c = HashSet::new(); let d: HashSet<u8> = &c | r;", true),
            ("let c = HashSet::new(); let d: HashSet<u8> = r | &c;", true),
            ("(r | &(0..1).collect()).len();", true),
            ("(&(0..1).collect() | r).len();", true),
            ("&(0..1).collect() + r;", false),
            (
                "let c = |d, e| { let g: HashSet<u8> = d | e; g }; c(r, r);",
                true,
            ),
        ];
        for (body, is_valid) in cases {
            let source = format!(
                "use std::collections::HashSet; fn f(mut a: HashSet<u8>, r: &HashSet<u8>, m: &mut HashSet<u8>, t: HashSet<char>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_valid, "{body}: {program:?}");
        }
    }

    #[test]
    fn when_calculation_with_an_owned_or_changed_set_then_returns_its_name_with_its_line() {
        let cases = ["a |\nr;", "m |\nr;", "r +\nr;", "a -=\nr;"];
        for statement in cases {
            let source = format!(
                "use std::collections::HashSet; fn f(mut a: HashSet<u8>, r: &HashSet<u8>, m: &mut HashSet<u8>) {{\n{statement} }}"
            );
            let construct = "calculation with";
            let name = "HashSet".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{statement}");
        }
    }

    #[test]
    fn when_calculation_with_a_mutable_reference_on_the_right_then_returns_its_line() {
        let cases = [
            ("1 +\nn;", "+"),
            ("1.5 -\nx;", "-"),
            ("true |\nc;", "|"),
            ("1 <<\nn;", "<<"),
            ("let mut a = 1; a %=\nn;", "%="),
            ("p *\nq;", "*"),
            ("let f = |a, b| a +\nb; f(t, m);", "+"),
            (
                "let f = |a, b| { let c: HashSet<u8> = a &\nb; c }; f(r, h);",
                "&",
            ),
        ];
        for (body, operator) in cases {
            let source = format!(
                "use std::collections::HashSet; use std::ops::Mul; fn f<T: Mul<Output = T>>(p: T, q: &mut T, n: &mut i32, x: &mut f64, c: &mut bool, t: String, m: &mut String, r: &HashSet<u8>, h: &mut HashSet<u8>) {{ {body} }}"
            );
            let reason = Reason::Meaning {
                construct: "mutable reference on the right of",
                name: operator.to_string(),
            };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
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
    fn when_calculation_with_shift_then_returns_the_type_of_the_left_side() {
        let cases = [
            ("n << 1u8", Integer::I64),
            ("&n >> &1u8", Integer::I64),
            ("1 << n", Integer::I32),
            ("b << n", Integer::U16),
            ("n >> b", Integer::I64),
        ];
        for (value, expected) in cases {
            let source = format!(
                "fn f(n: i64) {{ let mut a = None;
                match a {{ Some(b) => {{ let c = {value}; }}, None => {{}} }} a = Some(1u16); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[0].locals.iter();
            let found = locals.find(|local| local.name == "c").unwrap();
            assert_eq!(found.ty, Type::Integer(expected), "{value}");
        }
    }

    #[test]
    fn when_calculation_with_string_on_the_left_then_returns_a_string() {
        let cases = [
            ("b + s", "t.clone()"),
            ("b + &t", "t.clone()"),
            ("t + b", "s"),
            ("t + s + b", "s"),
        ];
        for (value, later) in cases {
            let source = format!(
                "fn f(s: &str, t: String) {{ let mut a = None;
                match a {{ Some(b) => {{ let c = {value}; }}, None => {{}} }} a = Some({later}); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[0].locals.iter();
            let found = locals.find(|local| local.name == "c").unwrap();
            assert_eq!(found.ty, Type::String, "{value}");
        }
    }

    #[test]
    fn when_calculation_with_string_and_a_value_that_nothing_sets_then_returns_text_for_it() {
        let source = "fn f(t: String) -> usize { match None { Some(b) => { let c = t + b; b.len() }, None => 0 } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let mut locals = program.functions[0].locals.iter();
        let found = locals.find(|local| local.name == "b").unwrap();
        assert_eq!(found.ty, Type::Reference(Rc::new(Type::Str)));
    }

    #[test]
    fn when_settled_with_left_set_by_another_calculation_then_returns_its_type_in_any_order() {
        let uses = [
            "match a { Some(b) => { let c = b + 1; }, None => {} }",
            "match d { Some(e) => { a = Some(e + e); }, None => {} }",
            "d = Some(n);",
        ];
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let uses = order.map(|index| uses[index]).join(" ");
            let source = format!("fn f(n: i64) {{ let mut a = None; let mut d = None; {uses} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[0].locals.iter();
            let found = locals.find(|local| local.name == "c").unwrap();
            assert_eq!(found.ty, Type::Integer(Integer::I64), "{uses}");
        }
    }

    #[test]
    fn when_settled_with_left_set_by_a_conversion_of_the_default_then_returns_its_type() {
        let source = "enum E { A } impl From<Result<i32, u8>> for E { fn from(r: Result<i32, u8>) -> Self { E::A } }
            impl From<Result<u8, u8>> for E { fn from(r: Result<u8, u8>) -> Self { E::A } }
            fn f() { let r = Ok(1); match r { Ok(_) => {} Err(b) => { let c = b + b; } } E::from(r); }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let mut locals = program
            .functions
            .iter()
            .flat_map(|function| &function.locals);
        let found = locals.find(|local| local.name == "c").unwrap();
        assert_eq!(found.ty, Type::Integer(Integer::U8));
    }

    #[test]
    fn when_calculation_with_operand_that_nothing_sets_then_returns_its_operator_with_its_line() {
        let cases = [
            ("let c = b + 1;", "+"),
            ("let c = b - 1;", "-"),
            ("let c = b * 1;", "*"),
            ("let c = b / 1;", "/"),
            ("let c = b % 1;", "%"),
            ("let c = b & 1;", "&"),
            ("let c = b | true;", "|"),
            ("let c = n ^ b;", "^"),
            ("let c = b << 1;", "<<"),
            ("let c = n >> b;", ">>"),
            ("let mut c = b; c >>= 1;", ">>="),
            ("let c = n + b;", "+"),
            ("let mut c = b; c += 1;", "+="),
        ];
        for (statement, operator) in cases {
            let source = format!(
                "fn f(n: u8) {{ match None {{ Some(b) => {{\n{statement} }}, None => {{}} }} }}"
            );
            let reason = Reason::Meaning {
                construct: "operator on a value without a known type",
                name: operator.to_string(),
            };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(Error { line: 2, reason }),
                "{statement}"
            );
        }
    }

    #[test]
    fn when_comparison_with_a_side_that_nothing_sets_then_returns_program_only_for_one_type() {
        let cases = [
            ("w < b", true),
            ("n == b", true),
            ("w == b", false),
            ("b == t", false),
            ("b == v", false),
            ("b < b", false),
        ];
        for (value, is_set) in cases {
            let source = format!(
                "fn f(n: u8, w: &str, t: String, v: Vec<u8>) {{ match None {{ Some(b) => {{ let c = {value}; }}, None => {{}} }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_set, "{value}: {program:?}");
        }
    }

    #[test]
    fn when_settled_with_operator_that_the_later_type_lacks_then_returns_its_line() {
        let refused = |construct, name: &str| {
            let name = name.to_string();
            Reason::Meaning { construct, name }
        };
        let cases = [
            ("b + 1", "t", Reason::Types),
            ("b - s", "t", Reason::Types),
            ("b + 1", "true", Reason::Types),
            ("n + b", "true", Reason::Types),
            ("b + p", "p", refused("calculation with", "T")),
            ("b & p", "p", refused("calculation with", "T")),
            ("b & 1", "true", Reason::Types),
            ("b << 1", "true", Reason::Types),
            ("b + b", "'a'", Reason::Types),
            ("b + 1", "1.5", Reason::Types),
            ("n + b", "1.5", Reason::Types),
            ("b & b", "1.5", Reason::Types),
            ("b << 1", "1.5", Reason::Types),
            ("n << b", "true", Reason::Types),
            ("b >> 1", "p", refused("calculation with", "T")),
            ("b | b", "h.clone()", refused("calculation with", "HashSet")),
            ("b + &h", "&h", refused("calculation with", "HashSet")),
            ("&h << b", "&h", refused("calculation with", "HashSet")),
            ("b < b", "true", refused("ordering of", "bool")),
            ("(1, b) < (1, b)", "true", refused("ordering of", "bool")),
            ("((b,),) >= ((b,),)", "p", refused("ordering of", "T")),
            ("b < b", "()", refused("ordering of", "()")),
            ("b < b", "(1..2)", Reason::Types),
            ("b < b", "Box::new(n)", refused("ordering of", "Box")),
            ("b == s", "true", Reason::Types),
            ("format!(\"{b}\")", "Box::new(p)", Reason::Types),
            (
                "format!(\"{b:.2}\")",
                "Box::new(true)",
                refused("precision for", "bool"),
            ),
            ("&b", "&n", refused("operator on a reference", "&")),
            ("format!(\"{b}\")", "p", Reason::Types),
            (
                "format!(\"{b:.2}\")",
                "true",
                refused("precision for", "bool"),
            ),
            (
                "format!(\"{b:.2}\")",
                "'a'",
                refused("precision for", "char"),
            ),
        ];
        for (value, later, reason) in cases {
            let source = format!(
                "fn f<T>(n: u8, s: &str, t: String, p: T, h: std::collections::HashSet<u8>) {{ let mut a = None; match a {{ Some(b) => {{ let c =\n{value}; }}, None => {{}} }}\na = Some({later}); }}"
            );
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(Error { line: 2, reason }),
                "{value} with {later}"
            );
        }
    }
}
