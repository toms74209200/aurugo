use crate::error::{Error, Reason};
use crate::library::{END, START};
use crate::names::ExportedName;
use crate::primitive::{Cut, Limit, RangeKind};
use crate::program::{Counted, Expr, Kind, Storage, StoredField};
use crate::resolve::at_end::AtEnd;
use crate::resolve::from_end::FromEnd;
use crate::resolve::inference::postponed::{Postponed, WithinEnds};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unending::{Start, Unending};
use crate::resolve::unknowns::{Asking, Inferred, Origin, Unknown, Value, Way};
use crate::syntax;

pub(super) fn end_of_range(kind: RangeKind, field: &str) -> Option<&'static str> {
    match (kind, field) {
        (RangeKind::From | RangeKind::Excluded, "start") => Some(START),
        (RangeKind::Excluded, "end") => Some(END),
        _ => None,
    }
}

pub(super) fn field_of_range(range: OpenExpr, field: &str, ty: Inferred) -> OpenExpr {
    let kind = Kind::Field {
        receiver: Box::new(range),
        field: StoredField {
            name: ExportedName::from(field),
            storage: Storage::Direct,
        },
    };
    Expr { ty, kind }
}

impl Inference<'_> {
    fn counted_by(
        &mut self,
        line: usize,
        ty: Inferred,
        operator: String,
    ) -> Result<Counted<Unknown>, Error> {
        let construct = match self.unknowns.behind(ty) {
            (0, Value::Integer(integer)) => {
                return Ok(Counted::Integers(self.unknowns.integer(Some(integer))));
            }
            (0, Value::OpenInteger(of)) => return Ok(Counted::Integers(of)),
            (0, Value::Char) => return Ok(Counted::Chars),
            (_, Value::Open(_)) => "range without a known type",
            _ => "range without integers or chars",
        };
        let name = operator;
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    pub(super) fn range_value(
        &mut self,
        line: usize,
        cut: &Cut<Box<syntax::Expr>>,
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let kind = cut.kind();
        let expected = expected.and_then(|ty| match self.unknowns.found(ty) {
            Inferred::Value(Value::Range(found, end)) if found == kind => {
                Some(Inferred::Value(Value::Open(end)))
            }
            _ => None,
        });
        let (Cut::From(start) | Cut::Between([start, _], _)) = cut;
        let start = match expected {
            Some(ty) => self.typed(start, ty)?,
            None => self.expr(start, None)?,
        };
        let ty = self.unknowns.range(line, kind, start.ty);
        let cut = match cut {
            Cut::From(_) => Cut::From(start),
            Cut::Between([_, end], limit) => {
                let end = self.typed(end, start.ty)?;
                Cut::Between([start, end], *limit)
            }
        };
        let kind = Kind::Range(cut.map(Box::new));
        Ok(Expr { ty, kind })
    }

    pub(super) fn counted(
        &mut self,
        (start, limit, end): (&syntax::Expr, Limit, &syntax::Expr),
    ) -> Result<(Counted<Unknown>, [OpenExpr; 2]), Error> {
        let (first, last) = (self.expr(start, None)?, self.expr(end, None)?);
        self.coerce(end.line, last.ty, first.ty)?;
        let of = self.counted_by(start.line, first.ty, limit.to_string())?;
        Ok((of, [first, last]))
    }

    pub(super) fn within(
        &mut self,
        cut: &Cut<Box<syntax::Expr>>,
        value: &syntax::Expr,
    ) -> Result<OpenExpr, Error> {
        let operator = cut.operator();
        let (Cut::From(start) | Cut::Between([start, _], _)) = cut;
        let first = self.expr(start, None)?;
        let ty = first.ty;
        let cut = match cut {
            Cut::From(_) => Cut::From(first),
            Cut::Between([_, end], limit) => Cut::Between([first, self.typed(end, ty)?], *limit),
        };
        let line = start.line;
        self.asked(Postponed::Within(WithinEnds { line, operator, ty }))?;
        let sought = self.unknowns.reference(value.line, ty);
        let value = self.typed(value, sought)?;
        let kind = Kind::Within {
            cut: cut.map(Box::new),
            value: Box::new(value),
        };
        let ty = Inferred::Value(Value::Bool);
        Ok(Expr { ty, kind })
    }

    pub(super) fn source(&mut self, source: &syntax::Expr) -> Result<OpenExpr, Error> {
        let syntax::Kind::Range(cut) = &source.kind else {
            return self.expr(source, None);
        };
        let line = source.line;
        let (of, cut, asking) = match cut {
            Cut::From(start) => {
                let first = self.expr(start, None)?;
                let of = self.counted_by(start.line, first.ty, cut.operator())?;
                let origin = Origin { line, of: ".." };
                let ty = self.unknowns.slot(origin, Some(first.ty));
                let asking = Asking {
                    from_end: FromEnd::Never,
                    unending: Unending::from(Start::of(&first.kind, ty)),
                    ..Asking::from(Way::Ranged).each_end(AtEnd::mapped)
                };
                (of, Cut::From(first), asking)
            }
            Cut::Between([start, end], limit) => {
                let (of, ends) = self.counted((start, *limit, end))?;
                let way = match (of, limit) {
                    (Counted::Integers(_), Limit::Excluded) => Way::ByIndex,
                    (Counted::Integers(_), Limit::Included) | (Counted::Chars, _) => Way::Ranged,
                };
                (of, Cut::Between(ends, *limit), way.into())
            }
        };
        let (Cut::From(start) | Cut::Between([start, _], _)) = &cut;
        let ty = self.unknowns.iterator(line, start.ty, &[], asking);
        let cut = cut.map(Box::new);
        let kind = Kind::Counted { of, cut };
        Ok(Expr { ty, kind })
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::primitive::RangeKind;
    use crate::program::Type;
    use crate::resolve::{Integer, resolve};

    #[test]
    fn when_range_value_with_ends_then_returns_them_with_one_type() {
        let (byte, int, long) = (Integer::U8, Integer::I32, Integer::U64);
        let cases = [
            ("let b = 0..3;", RangeKind::Excluded, int),
            ("let b = 0..=3;", RangeKind::Included, int),
            ("let b = 0..;", RangeKind::From, int),
            ("let b = 0..a;", RangeKind::Excluded, byte),
            ("let b = a..=9;", RangeKind::Included, byte),
            ("let b = 0..3; g(b.start);", RangeKind::Excluded, long),
            ("let b = 0..3; g(b.end);", RangeKind::Excluded, long),
            ("let b = 0..; g(b.start);", RangeKind::From, long),
            ("let b = 0..3; b == (0..n);", RangeKind::Excluded, long),
            (
                "let b: RangeInclusive<u64> = 0..=3;",
                RangeKind::Included,
                long,
            ),
            ("let b: Range<_> = 0..n;", RangeKind::Excluded, long),
            (
                "let c: Range<_> = 0..3; let b = c; h(b);",
                RangeKind::Excluded,
                long,
            ),
            (
                "let c = |c, d| c..d; let b = c(0, n);",
                RangeKind::Excluded,
                long,
            ),
        ];
        for (body, kind, end) in cases {
            let source = format!(
                "use std::ops::{{Range, RangeInclusive}}; fn g(a: u64) {{}} fn h(a: Range<u64>) {{}}
                fn f(a: u8, n: u64) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[2].locals.iter();
            let found = locals.find(|local| local.name == "b").unwrap();
            let expected = Type::Range(kind, Rc::new(Type::Integer(end)));
            assert_eq!(found.ty, expected, "{body}");
        }
    }

    #[test]
    fn when_range_value_with_each_type_then_returns_error_except_for_numbers_and_chars() {
        let cases = [
            ("u8", None),
            ("f32", None),
            ("char", None),
            ("bool", Some("Range")),
            ("&u8", Some("Range")),
            ("String", Some("Range")),
            ("(u8, u8)", Some("Range")),
            ("Range<u8>", Some("Range")),
            ("T", Some("Range")),
        ];
        for (ty, name) in cases {
            for source in [
                format!("fn f<T>(a: {ty}, b: {ty}) {{ let c =\na..b; }}"),
                format!("fn f<T>(a:\nRange<{ty}>) {{}}"),
            ] {
                let source = format!("use std::ops::Range; {source}");
                let expected = name.map(|name| {
                    let (construct, name) = ("type argument of", name.to_string());
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 2, reason }
                });
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), expected, "{source}");
            }
        }
    }

    #[test]
    fn when_range_value_with_what_it_does_not_have_then_returns_its_line() {
        let field = "field of a range";
        let cases = [
            ("let a = 0..=1;\na.start;", field, "start"),
            ("let a = 0..=1;\na.end;", field, "end"),
            ("let a = 0..;\na.end;", field, "end"),
            ("let a = 0..1;\na.0;", field, "0"),
            (
                "let a = 0..1;\na.into_inner();",
                "method of a range",
                "into_inner",
            ),
            ("let a = 0..1;\n!a;", "", ""),
            ("let a: Range<u8> =\n0..=1;", "", ""),
            ("let a: Range<u8> = 0..\n'b';", "", ""),
        ];
        for (body, construct, name) in cases {
            let source = format!("use std::ops::Range; fn f() {{ {body} }}");
            let name = name.to_string();
            let reason = match construct {
                "" => Reason::Types,
                construct => Reason::Meaning { construct, name },
            };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 2, reason }), "{body}");
        }
    }

    #[test]
    fn when_counted_with_other_types_then_returns_error_with_the_line_of_the_start() {
        let without_a_type = "range without a known type";
        let of_others = "range without integers or chars";
        let cases = [
            ("for i in\ntrue..true {}", of_others, ".."),
            ("for i in\nb..=b {}", of_others, "..="),
            ("for i in\n0.5..a {}", of_others, ".."),
            ("for i in\n&'a'..&'b' {}", of_others, ".."),
            ("(\n0.5..=a).count();", of_others, "..="),
            ("|c, d| { for i in\nc..d {} };", without_a_type, ".."),
            ("|c, d| { (\nc..=d).count(); };", without_a_type, "..="),
            ("(\n0.5..).next();", of_others, ".."),
            ("for i in\nb.. {}", of_others, ".."),
            ("|c| { (\nc..).next(); };", without_a_type, ".."),
        ];
        for (body, construct, name) in cases {
            let source = format!("fn f(a: f64, b: &u8) {{ {body} }}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_within_with_literals_then_returns_operands_of_one_type() {
        let cases = [
            ("(1..5).contains(&{ let b = 3; g(b); b })", Integer::U64),
            ("(1..n).contains(&{ let b = 3; b })", Integer::U64),
            ("({ let b = 3; b }..=5).contains(&a)", Integer::U8),
            ("(1..={ let b = 3; b }).contains(&a)", Integer::U8),
            ("({ let b = 3; b }..5).contains(v)", Integer::I16),
            ("(1..{ let b = 3; b }).contains(&w[0])", Integer::I8),
            ("(1..5).contains(&{ let b = 3; b })", Integer::I32),
            ("(n..).contains(&{ let b = 3; b })", Integer::U64),
            ("({ let b = 3; b }..).contains(&a)", Integer::U8),
            (
                "{ let h = |b, x| (b..5).contains(x); h(1, &n) }",
                Integer::U64,
            ),
            (
                "{ let h = |b, c, x| (b..c).contains(&x); h(1, n, 2) }",
                Integer::U64,
            ),
        ];
        for (value, expected) in cases {
            let source = format!(
                "fn g(a: u64) {{}} fn f(a: u8, n: u64, v: &mut i16, w: &[i8]) -> bool {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[1].locals.iter();
            let found = locals.find(|local| local.name == "b").unwrap();
            assert_eq!(found.ty, Type::Integer(expected), "{value}");
        }
    }

    #[test]
    fn when_within_with_other_types_then_returns_error_with_the_line_of_the_start() {
        let of_others = "range without numbers or chars";
        for (value, name) in [
            ("(\nfalse..=c).contains(&c)", "..="),
            ("(\n\"a\"..s).contains(&s)", ".."),
            ("(\n&1..&5).contains(&b)", ".."),
            ("(\nfalse..).contains(&c)", ".."),
            ("(\n(1, 2)..(3, 4)).contains(&(2, 2))", ".."),
            ("(\nt..=t).contains(&t)", "..="),
            ("{ let g = |x| (\nx..x).contains(&x); g(c) }", ".."),
        ] {
            let source = format!(
                "fn f<T: Copy + PartialOrd>(c: bool, s: &str, b: &u8, t: T) -> bool {{ {value} }}"
            );
            let (construct, name) = (of_others, name.to_string());
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 2, reason }), "{value}");
        }
    }

    #[test]
    fn when_within_with_written_type_then_returns_error_with_the_line_of_the_method() {
        let source = "fn f(a: u8) -> bool { (1..5)\n.contains::<u8>(&a) }";
        let construct = "type arguments of the method";
        let name = "contains".to_string();
        let reason = Reason::Meaning { construct, name };
        let found = resolve(&parse(0, source).unwrap().items.into());
        assert_eq!(found.err(), Some(Error { line: 2, reason }));
    }

    #[test]
    fn when_source_with_ends_then_returns_items_of_their_type() {
        let (byte, int, long) = (Integer::U8, Integer::I32, Integer::U64);
        let cases = [
            ("let b = (0..a).next().unwrap();", byte),
            ("let b = (a..9).next().unwrap();", byte),
            ("let b = (a..).next().unwrap();", byte),
            ("let b = (0..).next().unwrap();", int),
            ("let b = (0..).next().unwrap(); g(b);", long),
            ("let b = 0; for x in b.. { g(x); }", long),
            ("for x in 0.. { let b = x; g(b); }", long),
            ("let b = 1; for (x, _) in (b..).zip(v) { g(x); }", long),
            ("let b = (0..=9).next().unwrap();", int),
            ("let b = (0..9).rev().next().unwrap(); g(b);", long),
            ("let c = 1; let b = (0..c).max().unwrap(); g(b);", long),
            ("let b: u64 = (0..=9).sum();", long),
            ("let b = (0..9).map(|x| x).last().unwrap(); g(b);", long),
            ("let b = (0..9).into_iter().last().unwrap(); g(b);", long),
            (
                "let c = if d { (0..3).rev() } else { (0..n).rev() }; let b = c.last().unwrap();",
                long,
            ),
            (
                "let c = if d { (0..3).rev() } else { (0..4).rev() }; let b = c.last().unwrap(); g(b);",
                long,
            ),
            (
                "let c = if d { (0..=n).rev() } else { (0..=4).rev() }; let b = c.last().unwrap();",
                long,
            ),
            (
                "let mut c = vec![]; c.extend(0..3); c.extend(0..=n); let b = c[0];",
                long,
            ),
            (
                "let c = 0; for (_, x) in v.iter().zip(c..9) { g(x); } let b = c;",
                long,
            ),
            (
                "let c = 0; for x in v.iter().copied().chain(c..9) {} let b = c;",
                byte,
            ),
        ];
        for (body, expected) in cases {
            let source =
                format!("fn g(a: u64) {{}} fn f(a: u8, n: u64, d: bool, v: &[u8]) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[1].locals.iter();
            let found = locals.find(|local| local.name == "b").unwrap();
            assert_eq!(found.ty, Type::Integer(expected), "{body}");
        }
    }

    #[test]
    fn when_source_with_integers_before_their_end_then_returns_what_a_zip_asks_by_index() {
        for ty in [
            "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize",
        ] {
            for range in ["(a..b)", "(a..b).skip(1)", "(0..b).map(|x| x)"] {
                let source = format!(
                    "fn f(v: &[u8], a: {ty}, b: {ty}) {{ v.iter().map(|x| x).zip({range}); }}"
                );
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), None, "{range} of {ty}");
            }
        }
    }

    #[test]
    fn when_source_with_no_end_then_returns_error_only_for_closures_that_a_zip_leaves_out() {
        let on_the_left = "closure on the left side of a zip over";
        for (left, is_refused) in [
            ("v.iter().map(|x| x)", false),
            ("v.iter().map(|x| x).skip(1)", true),
            ("v.iter().skip(1).map(|x| x)", false),
            ("(a..).map(|x| x)", false),
        ] {
            for right in ["(1..)", "(a..).map(|x| x)", "('b'..)"] {
                let source = format!("fn f(v: &[u8], a: u8) {{ {left}\n.zip({right}); }}");
                let expected = is_refused.then(|| {
                    let (construct, name) = (on_the_left, "range".to_string());
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 2, reason }
                });
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), expected, "{left} {right}");
            }
        }
    }

    #[test]
    fn when_source_with_other_ranges_then_returns_error_where_a_zip_asks_in_steps() {
        let on_the_left = "closure on the left side of a zip over";
        let cases = [
            ("u8", "a..=b", "range"),
            ("i8", "0..=b", "range"),
            ("u16", "(a..=b).map(|x| x)", "range"),
            ("i32", "a..=b", "range"),
            ("u64", "a..=b", "range"),
            ("u64", "(a..).zip(a..b)", "range"),
            ("usize", "a..=9", "range"),
            ("char", "a..=b", "range"),
            ("char", "a..b", "range"),
            ("char", "'a'..'c'", "range"),
            ("u8", "(a..b).rev()", "rev"),
            ("u8", "(a..b).chain(a..b)", "chain"),
            ("u8", "(a..b).take(2)", "take"),
        ];
        for (ty, range, name) in cases {
            let source = format!(
                "fn f(v: &[u8], a: {ty}, b: {ty}) {{ v.iter().map(|x| x)\n.zip({range}); }}"
            );
            let (construct, name) = (on_the_left, name.to_string());
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 2, reason }), "{range}");
        }
    }

    #[test]
    fn when_source_with_what_chains_do_not_do_then_returns_its_name_with_its_line() {
        for (range, method) in [
            ("(0..=a)", "is_empty()"),
            ("(0..a)", "len()"),
            ("(0..a)", "clone()"),
            ("(0..a)", "step_by(2)"),
        ] {
            let source = format!("fn f(a: u8) {{ {range}\n.{method}; }}");
            let construct = "method of a range";
            let name = method.split('(').next().unwrap().to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 2, reason }), "{method}");
        }
    }
}
