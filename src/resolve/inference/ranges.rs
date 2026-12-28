use crate::error::{Error, Reason};
use crate::library::{END, START};
use crate::method::Method;
use crate::names::ExportedName;
use crate::primitive::{Cut, Limit, Operator, Ordering, RangeKind};
use crate::program::{
    ConsumerAlone, Counted, Expr, Kind, Leaves, Let, Statement, Storage, StoredField,
};
use crate::resolve::at_end::AtEnd;
use crate::resolve::from_end::FromEnd;
use crate::resolve::inference::iterators::consumed;
use crate::resolve::inference::references::is_temporary;
use crate::resolve::inference::statements::{End, Evaluated, OpenStatement};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unending::{Start, Unending};
use crate::resolve::unknowns::{Asking, Inferred, Slot, Unknown, Value, Way};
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

#[derive(Clone, Copy)]
pub(super) enum MethodOfRange {
    Clone,
    ToOwned,
    Contains,
    IsEmpty,
    Len,
    Start,
    End,
}

impl MethodOfRange {
    const ALL: [Self; 7] = [
        MethodOfRange::Clone,
        MethodOfRange::ToOwned,
        MethodOfRange::Contains,
        MethodOfRange::IsEmpty,
        MethodOfRange::Len,
        MethodOfRange::Start,
        MethodOfRange::End,
    ];

    fn name(self) -> &'static str {
        match self {
            MethodOfRange::Clone => "clone",
            MethodOfRange::ToOwned => "to_owned",
            MethodOfRange::Contains => "contains",
            MethodOfRange::IsEmpty => "is_empty",
            MethodOfRange::Len => "len",
            MethodOfRange::Start => "start",
            MethodOfRange::End => "end",
        }
    }

    pub(super) fn named(name: &str) -> Option<Self> {
        let mut methods = MethodOfRange::ALL.into_iter();
        methods.find(|method| method.name() == name)
    }
}

pub(super) fn again(place: &OpenExpr) -> Option<OpenExpr> {
    let kind = match &place.kind {
        Kind::Local(local) => Kind::Local(*local),
        Kind::Field { receiver, field } => Kind::Field {
            receiver: Box::new(again(receiver)?),
            field: field.clone(),
        },
        Kind::Dereference(operand) => Kind::Dereference(Box::new(again(operand)?)),
        Kind::Unboxed(operand) => Kind::Unboxed(Box::new(again(operand)?)),
        _ => return None,
    };
    let ty = place.ty;
    Some(Expr { ty, kind })
}

pub(super) enum Kept {
    Nowhere,
    InPlace,
    Behind,
}

pub(super) fn taken_whole(
    (line, name): (usize, &str),
    kept: Kept,
    evaluated: Evaluated,
) -> Result<Evaluated, Error> {
    let leaves = match (evaluated.statements.as_slice(), &evaluated.end) {
        (
            [],
            End::Value(Expr {
                kind: Kind::Adapted { .. } | Kind::Counted { .. } | Kind::Ranged(..),
                ..
            }),
        ) => Leaves::Nothing,
        (
            [],
            End::Value(Expr {
                kind: Kind::Consumed { consumer, .. },
                ..
            }),
        )
        | (
            [
                Statement::Evaluate(Expr {
                    kind: Kind::Consumed { consumer, .. },
                    ..
                }),
            ],
            _,
        ) => consumer.leaves(),
        _ => Leaves::Rest,
    };
    let construct = match (kept, leaves) {
        (Kept::Nowhere, _) | (Kept::InPlace, Leaves::Nothing) => return Ok(evaluated),
        (Kept::InPlace | Kept::Behind, Leaves::Rest) => return Err(asked_in_place(line, name)),
        (Kept::Behind, Leaves::Nothing) => "method of a reference or a Box",
    };
    let name = name.to_string();
    let reason = Reason::Meaning { construct, name };
    Err(Error { line, reason })
}

pub(super) fn without_numbers(line: usize, kind: RangeKind) -> Error {
    let construct = "range without numbers or chars";
    let name = kind.operator().to_string();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

fn asked_in_place(line: usize, name: &str) -> Error {
    let construct = "range asked in place";
    let name = name.to_string();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

impl Inference<'_> {
    pub(super) fn counted_by(
        &mut self,
        line: usize,
        ty: Inferred,
        operator: &'static str,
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
        let name = operator.to_string();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    pub(super) fn range_value(
        &mut self,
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
        let line = start.line;
        let start = match expected {
            Some(ty) => self.typed(start, ty)?,
            None => self.expr(start, None)?,
        };
        let (
            0,
            Value::Integer(_)
            | Value::OpenInteger(_)
            | Value::Float(_)
            | Value::OpenFloat(_)
            | Value::Char
            | Value::Open(_),
        ) = self.unknowns.behind(start.ty)
        else {
            return Err(without_numbers(line, kind));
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
        let kind = match limit {
            Limit::Excluded => RangeKind::Excluded,
            Limit::Included => RangeKind::Included,
        };
        let of = self.counted_by(start.line, first.ty, kind.operator())?;
        Ok((of, [first, last]))
    }

    pub(super) fn ends_of(
        &mut self,
        range: OpenExpr,
        (kind, end): (RangeKind, Slot),
    ) -> (Option<OpenStatement>, Cut<Box<OpenExpr>>) {
        let ty = range.ty;
        let (kind, limit) = match (range.kind, kind) {
            (Kind::Range(cut), _) => return (None, cut),
            (kind, RangeKind::From) => {
                let end = Inferred::Value(Value::Open(end));
                let start = field_of_range(Expr { ty, kind }, START, end);
                return (None, Cut::From(Box::new(start)));
            }
            (kind, RangeKind::Excluded) => (kind, Limit::Excluded),
            (kind, RangeKind::Included) => (kind, Limit::Included),
        };
        let (before, ends) = self.both_ends(Expr { ty, kind }, end);
        (before, Cut::Between(ends, limit))
    }

    fn both_ends(
        &mut self,
        range: OpenExpr,
        end: Slot,
    ) -> (Option<OpenStatement>, [Box<OpenExpr>; 2]) {
        let ty = range.ty;
        let (before, ranges) = match (again(&range), range.kind) {
            (_, Kind::Range(Cut::Between(ends, _))) => return (None, ends),
            (_, Kind::Clone(copied)) => return self.both_ends(*copied, end),
            (Some(same), kind) => (None, [same, Expr { ty, kind }]),
            (None, kind) => {
                let local = self.hidden(ty);
                self.reads.push(local);
                let init = Some(Expr { ty, kind });
                let kinds = [Kind::Local(local), Kind::Local(local)];
                let before = Statement::Let(Let { local, init });
                (Some(before), kinds.map(|kind| Expr { ty, kind }))
            }
        };
        let [first, second] = ranges;
        let end = Inferred::Value(Value::Open(end));
        let ends = [(first, START), (second, END)];
        let ends = ends.map(|(range, field)| Box::new(field_of_range(range, field, end)));
        (before, ends)
    }

    pub(super) fn method_of_range(
        &mut self,
        (line, method): (usize, MethodOfRange),
        (range, (kind, end)): (OpenExpr, (RangeKind, Slot)),
        arguments: &[syntax::Expr],
    ) -> Result<Evaluated, Error> {
        let bool = Inferred::Value(Value::Bool);
        let open = Inferred::Value(Value::Open(end));
        let mut empty = |range, ordering| {
            let (before, [left, right]) = self.both_ends(range, end);
            let kind = Kind::Binary {
                operator: Operator::Ordering(ordering),
                left,
                right,
            };
            let kind = Kind::Not(Box::new(Expr { ty: bool, kind }));
            (before, Expr { ty: bool, kind })
        };
        let (before, value) = match (method, arguments, kind) {
            (MethodOfRange::Contains, [value], _) => {
                let (before, cut) = self.ends_of(range, (kind, end));
                let sought = self.unknowns.reference(value.line, open);
                let value = Box::new(self.typed(value, sought)?);
                let kind = Kind::Within { cut, value };
                (before, Expr { ty: bool, kind })
            }
            (MethodOfRange::IsEmpty, [], RangeKind::Excluded) => empty(range, Ordering::Less),
            (MethodOfRange::IsEmpty, [], RangeKind::Included) => empty(range, Ordering::LessEqual),
            (MethodOfRange::Len, [], RangeKind::Excluded | RangeKind::Included) => {
                let numbers = self.numbers_of(line, range, (kind, end))?;
                let kind = consumed(numbers, Method::Alone(ConsumerAlone::Len));
                let ty = Inferred::Value(Value::USIZE);
                (None, Expr { ty, kind })
            }
            (MethodOfRange::Start, [], RangeKind::Included) => {
                let start = field_of_range(range, START, open);
                (None, self.shared(line, start))
            }
            (MethodOfRange::End, [], RangeKind::Included) => {
                let end = field_of_range(range, END, open);
                (None, self.shared(line, end))
            }
            (
                MethodOfRange::Clone
                | MethodOfRange::ToOwned
                | MethodOfRange::Contains
                | MethodOfRange::IsEmpty
                | MethodOfRange::Len
                | MethodOfRange::Start
                | MethodOfRange::End,
                _,
                _,
            ) => {
                let construct = "method of a range";
                let name = method.name().to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
        };
        Ok(Evaluated {
            statements: before.into_iter().collect(),
            end: End::Value(value),
        })
    }

    pub(super) fn source(&mut self, source: &syntax::Expr) -> Result<OpenExpr, Error> {
        let line = match &source.kind {
            syntax::Kind::Range(Cut::From(start) | Cut::Between([start, _], _)) => start.line,
            _ => source.line,
        };
        let value = self.expr(source, None)?;
        match self.unknowns.behind(value.ty) {
            (0, Value::Range(kind, end)) => self.numbers_of(line, value, (kind, end)),
            (_, Value::Range(..)) if self.is_mutable(value.ty) => Err(asked_in_place(line, "&mut")),
            _ => Ok(value),
        }
    }

    fn numbers_of(
        &mut self,
        line: usize,
        range: OpenExpr,
        (kind, end): (RangeKind, Slot),
    ) -> Result<OpenExpr, Error> {
        let ty = Inferred::Value(Value::Open(end));
        let of = self.counted_by(line, ty, kind.operator())?;
        let way = |limit| match (of, limit) {
            (Counted::Integers(_), Limit::Excluded) => Way::ByIndex,
            (Counted::Integers(_), Limit::Included) | (Counted::Chars, _) => Way::Ranged,
        };
        let from = |start: Box<OpenExpr>| {
            let asking = Asking {
                from_end: FromEnd::Never,
                unending: Unending::from(Start::of(&start.kind, end)),
                ..Asking::from(Way::Ranged).each_end(AtEnd::mapped)
            };
            let cut = Cut::From(start);
            (Kind::Counted { of, cut }, asking)
        };
        let value = |limit, range| (Kind::Ranged(limit, Box::new(range)), way(limit).into());
        let written = range.ty;
        let (kind, asking) = match (range.kind, kind) {
            (Kind::Range(Cut::From(start)), _) => from(start),
            (Kind::Range(Cut::Between(ends, limit)), _) => {
                let cut = Cut::Between(ends, limit);
                (Kind::Counted { of, cut }, way(limit).into())
            }
            (kind, RangeKind::From) => {
                let range = Expr { ty: written, kind };
                from(Box::new(field_of_range(range, START, ty)))
            }
            (kind, RangeKind::Excluded) => value(Limit::Excluded, Expr { ty: written, kind }),
            (kind, RangeKind::Included) => value(Limit::Included, Expr { ty: written, kind }),
        };
        let ty = self.unknowns.iterator(line, ty, &[], asking);
        Ok(Expr { ty, kind })
    }

    pub(super) fn numbers_asked(
        &mut self,
        (line, name): (usize, &str),
        (range, layers): (OpenExpr, &[Inferred]),
        of: (RangeKind, Slot),
    ) -> Result<(Kept, OpenExpr), Error> {
        let mut references = layers.iter();
        if references.any(|layer| matches!(layer, Inferred::MutableReference(_))) {
            return Err(asked_in_place(line, name));
        }
        let kept = match layers {
            [] if is_temporary(&range) => Kept::Nowhere,
            [] => Kept::InPlace,
            [_, ..] => Kept::Behind,
        };
        Ok((kept, self.numbers_of(line, range, of)?))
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
            ("u8", false),
            ("f32", false),
            ("char", false),
            ("bool", true),
            ("&u8", true),
            ("String", true),
            ("(u8, u8)", true),
            ("Range<u8>", true),
            ("T", true),
        ];
        for (ty, is_refused) in cases {
            let of_value = ("range without numbers or chars", "..");
            let of_type = ("type argument of", "Range");
            for (source, (construct, name)) in [
                (
                    format!("fn f<T>(a: {ty}, b: {ty}) {{ let c =\na..b; }}"),
                    of_value,
                ),
                (format!("fn f<T>(a:\nRange<{ty}>) {{}}"), of_type),
                (
                    format!("fn f<T>() {{ let a: Option<\nRange<{ty}>> = None; }}"),
                    of_type,
                ),
            ] {
                let source = format!("use std::ops::Range; {source}");
                let expected = is_refused.then(|| {
                    let name = name.to_string();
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
            ("|c, d| { (\nc..=d)\n.count(); };", without_a_type, "..="),
            ("(\n0.5..).next();", of_others, ".."),
            ("for i in\nb.. {}", "range without numbers or chars", ".."),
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
    fn when_numbers_of_with_value_then_returns_the_way_of_the_range_that_made_it() {
        let on_the_left = "closure on the left side of a zip over";
        let cases = [
            ("Range", "u8", false),
            ("Range", "u64", false),
            ("Range", "char", true),
            ("RangeInclusive", "u8", true),
            ("RangeInclusive", "char", true),
            ("RangeFrom", "u8", false),
        ];
        let values = [
            "r",
            "s.r",
            "t.1",
            "g(r)",
            "r.clone()",
            "if d { r } else { s.r }",
        ];
        for (range, ty, is_refused) in cases {
            for value in values {
                let source = format!(
                    "use std::ops::{range}; struct S {{ r: {range}<{ty}> }}
                    fn g(r: {range}<{ty}>) -> {range}<{ty}> {{ r }}
                    fn f(v: &[u8], d: bool, r: {range}<{ty}>, s: S, t: (u8, {range}<{ty}>)) {{
                    v.iter().map(|x| x).zip({value}); }}"
                );
                let expected = is_refused.then(|| {
                    let (construct, name) = (on_the_left, "range".to_string());
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 4, reason }
                });
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), expected, "{value} of {range}<{ty}>");
            }
        }
    }

    #[test]
    fn when_numbers_of_with_value_without_an_end_then_returns_error_for_every_start() {
        let source = "fn f(v: &[u8]) { let r = 0u64..;\nr.zip(v).count(); }";
        let written = "fn f(v: &[u8]) {\n(0u64..).zip(v).count(); }";
        let construct = "range without an end in a zip that is asked one time less by";
        let name = "count".to_string();
        let reason = Reason::Meaning { construct, name };
        let refused = Some(Error { line: 2, reason });
        for (source, expected) in [(source, refused), (written, None)] {
            let found = resolve(&parse(0, source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{source}");
        }
    }

    #[test]
    fn when_numbers_asked_with_a_range_that_stays_then_returns_its_method_with_its_line() {
        let in_place = "range asked in place";
        let around = "method of a reference or a Box";
        let cases = [
            ("let mut r = 0..a;\nr.next();", in_place, "next"),
            ("let mut r = 0..a;\nr.next_back();", in_place, "next_back"),
            ("let mut r = 0..a;\nr.nth(1);", in_place, "nth"),
            ("let mut r = 0..a;\nr.nth_back(1);", in_place, "nth_back"),
            ("let mut r = 0..a;\nr.by_ref();", in_place, "by_ref"),
            ("let mut r = 0..a;\nr.any(|x| x == 1);", in_place, "any"),
            ("let mut r = 0..a;\nr.all(|x| x == 1);", in_place, "all"),
            ("let mut r = 0..a;\nr.find(|x| *x == 1);", in_place, "find"),
            (
                "let mut r = 0..a;\nr.find_map(|x| Some(x));",
                in_place,
                "find_map",
            ),
            (
                "let mut r = 0..a;\nr.position(|x| x == 1);",
                in_place,
                "position",
            ),
            (
                "let mut r = 0..a;\nr.rfind(|x| *x == 1);",
                in_place,
                "rfind",
            ),
            (
                "let mut r = 0..a;\nr.rposition(|x| x == 1);",
                in_place,
                "rposition",
            ),
            ("b.0\n.next();", in_place, "next"),
            ("c\n.next();", in_place, "next"),
            ("c\n.map(|x| x);", in_place, "map"),
            ("d\n.next();", in_place, "next"),
            ("d\n.count();", around, "count"),
            ("for i in\nc {}", in_place, "&mut"),
            ("let mut r = 0..a; for i in\n&mut r {}", in_place, "&mut"),
            ("(0..a).zip(\nc);", in_place, "&mut"),
            ("(0..a).chain(\nc);", in_place, "&mut"),
            ("let mut v = vec![a]; v.extend(\nc);", in_place, "&mut"),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "use std::ops::Range; fn f(a: u8, mut b: (Range<u8>, u8), c: &mut Range<u8>, mut d: Box<Range<u8>>) {{ {body} }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 2, reason }), "{body}");
        }
    }

    #[test]
    fn when_numbers_asked_with_a_range_that_nothing_keeps_then_returns_program() {
        for value in ["g(r)", "r.clone()", "(0..a)", "Some(r).unwrap()"] {
            for method in [
                "next()",
                "any(|x| x == 1)",
                "sum::<u8>()",
                "by_ref().next()",
            ] {
                let source = format!(
                    "use std::ops::Range; fn g(r: Range<u8>) -> Range<u8> {{ r }} fn f(a: u8, r: Range<u8>) {{ {value}.{method}; }}"
                );
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), None, "{value}.{method}");
            }
        }
    }

    #[test]
    fn when_taken_whole_with_each_method_that_takes_a_range_then_returns_program() {
        let methods = [
            "into_iter()",
            "rev()",
            "map(|x| x)",
            "flat_map(|x| 0..x)",
            "filter(|x| true)",
            "filter_map(|x| Some(x))",
            "skip_while(|x| true)",
            "take_while(|x| true)",
            "map_while(|x| Some(x))",
            "inspect(|x| {})",
            "enumerate()",
            "skip(1)",
            "take(1)",
            "zip(0..1)",
            "chain(0..1)",
            "count()",
            "last()",
            "min()",
            "max()",
            "sum::<u8>()",
            "product::<u8>()",
            "collect::<Vec<u8>>()",
            "min_by_key(|x| *x)",
            "max_by_key(|x| *x)",
            "fold(0, |x, y| x + y)",
            "rfold(0, |x, y| x + y)",
            "for_each(|x| {})",
        ];
        for method in methods {
            let source = format!(
                "use std::ops::Range; struct S {{ r: Range<u8> }} fn f(r: Range<u8>, s: S) {{ r.{method}; s.r.{method}; }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), None, "{method}");
        }
    }

    #[test]
    fn when_flattened_with_ranges_then_returns_error_except_for_integers_with_an_end() {
        let without_an_end = "ranges without an end in turn in";
        let of_chars = "ranges of chars in turn in";
        let cases = [
            ("(0..a)\n.flat_map(|x| x..a);", None),
            ("(0..a)\n.flat_map(|x| x..=a);", None),
            ("vec![0..a]\n.into_iter().flatten();", None),
            (
                "(0..a)\n.flat_map(|x| x..);",
                Some((without_an_end, "flat_map")),
            ),
            (
                "(0..a)\n.map(|x| x..).flatten();",
                Some((without_an_end, "flatten")),
            ),
            ("(b..c)\n.flat_map(|x| x..c);", Some((of_chars, "flat_map"))),
            (
                "(0..a)\n.flat_map(|x| 0.5..1.5);",
                Some(("range without integers or chars", "..")),
            ),
        ];
        for (body, refused) in cases {
            let source = format!("fn f(a: u8, b: char, c: char) {{ {body} }}");
            let expected = refused.map(|(construct, name)| {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_method_of_range_with_each_range_then_returns_a_value_of_its_type() {
        let (bool, usize) = (Type::Bool, Type::Integer(Integer::Usize));
        let byte = Type::Reference(Rc::new(Type::Integer(Integer::U8)));
        let range = Type::Range(RangeKind::Excluded, Rc::new(Type::Integer(Integer::U8)));
        let cases = [
            ("(0..a).clone()", &range),
            ("(0..a).to_owned()", &range),
            ("r.clone()", &range),
            ("r.to_owned()", &range),
            ("(0..a).len()", &usize),
            ("(0..=a).len()", &usize),
            ("r.len()", &usize),
            ("c.0.len()", &usize),
            ("d.len()", &usize),
            ("(0..a).is_empty()", &bool),
            ("r.is_empty()", &bool),
            ("d.is_empty()", &bool),
            ("i.contains(&0)", &bool),
            ("(a..).contains(&0)", &bool),
            ("i.start()", &byte),
            ("i.end()", &byte),
            ("(a..=4).end()", &byte),
        ];
        for (value, expected) in cases {
            let source = format!(
                "use std::ops::{{Range, RangeInclusive}};
                fn f(a: u8, r: &Range<u8>, i: RangeInclusive<u8>, c: (Range<u8>, u8), d: Box<RangeInclusive<u8>>) {{ let b = {value}; }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[0].locals.iter();
            let found = locals.find(|local| local.name == "b").unwrap();
            assert_eq!(found.ty, *expected, "{value}");
        }
    }

    #[test]
    fn when_source_with_what_chains_do_not_do_then_returns_its_name_with_its_line() {
        for (range, method) in [
            ("(0..)", "is_empty()"),
            ("(0..)", "len()"),
            ("(0..a)", "start()"),
            ("(0..)", "end()"),
            ("(0..a)", "into_inner()"),
            ("r", "len(1)"),
            ("r", "is_empty(1)"),
            ("r", "end()"),
            ("(0..a)", "step_by(2)"),
            ("r", "step_by(2)"),
            ("r", "clone(2)"),
        ] {
            let source = format!("fn f(a: u8, r: std::ops::Range<u8>) {{ {range}\n.{method}; }}");
            let construct = "method of a range";
            let name = method.split('(').next().unwrap().to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 2, reason }), "{method}");
        }
    }
}
