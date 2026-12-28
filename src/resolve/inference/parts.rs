use crate::collections::{Reading, reading};
use crate::error::{Error, Reason};
use crate::primitive::{Cut, Extent, Integer, PartOf, Range, RangeKind, Sign};
use crate::program::{Block, Constructed, Control, Expr, Kind, LocalId, Lookup, Reached, Root};
use crate::resolve::inference::statements::{End, Evaluated, OpenStatement};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Origin, Slot, Value};
use crate::syntax;

type OpenCut = Cut<Box<OpenExpr>>;

#[derive(Clone, Copy)]
pub(super) enum Searched {
    Elements(Slot),
    Text,
}

fn inwards(place: &OpenExpr) -> impl Iterator<Item = &OpenExpr> {
    std::iter::successors(Some(place), |part| part.reached().through())
}

fn root_of(place: &OpenExpr) -> Option<(&OpenExpr, LocalId)> {
    inwards(place).find_map(|part| match part.reached() {
        Reached::Local(local) => Some((part, local)),
        Reached::Within(_) | Reached::InElement(_) | Reached::InPart(_) | Reached::Value => None,
    })
}

pub(super) fn after(statements: Vec<OpenStatement>, value: OpenExpr) -> OpenExpr {
    if statements.is_empty() {
        return value;
    }
    let ty = value.ty;
    let value = Some(Box::new(value));
    let kind = Kind::Control(Control::Block(Block { statements, value }));
    Expr { ty, kind }
}

impl Inference<'_> {
    pub(super) fn part(
        &mut self,
        line: usize,
        receiver: &syntax::Expr,
        extent: &Extent<Box<syntax::Expr>>,
    ) -> Result<OpenExpr, Error> {
        let receiver = self.receiver(receiver)?;
        let receiver = self.innermost(receiver.itself());
        let (_, value) = self.unknowns.behind(receiver.ty);
        let Some((of, ty)) = self.unsized_in(Inferred::Value(value)) else {
            let reason = Reason::Types;
            return Err(Error { line, reason });
        };
        let kind = match extent {
            Extent::Whole => receiver.kind,
            Extent::Within(range) => {
                let changes_before = self.changes.len();
                let cut = self.cut(range)?;
                self.still_reached(line, &receiver, changes_before)?;
                let receiver = Box::new(receiver);
                Kind::Part { of, receiver, cut }
            }
        };
        Ok(Expr { ty, kind })
    }

    pub(super) fn at(
        &mut self,
        line: usize,
        (receiver, value): (OpenExpr, Value),
        (written, index): (&syntax::Expr, &syntax::Expr),
    ) -> Result<OpenExpr, Error> {
        let Some((of, ty)) = self.unsized_in(Inferred::Value(value)) else {
            let reason = Reason::Types;
            return Err(Error { line, reason });
        };
        let line = index.line;
        let usize = Inferred::Value(Value::USIZE);
        let changes_before = self.changes.len();
        let sought = self.expr(index, Some(usize))?;
        self.still_reached(line, &receiver, changes_before)?;
        let (0, Value::Range(kind, end)) = self.unknowns.behind(sought.ty) else {
            let (Value::Vec(element) | Value::Slice(element)) = value else {
                let reason = Reason::Types;
                return Err(Error { line, reason });
            };
            self.coerce(line, sought.ty, usize)?;
            if let Value::Slice(_) = value {
                self.elements_kept(line, &receiver, changes_before)?;
            }
            let is_taken_first = receiver.is_inside_a_local() && !written.is_inside_a_local();
            let (statements, receiver) = match self.changes[changes_before..] {
                [_, ..] if is_taken_first => {
                    let ty = receiver.ty;
                    let (stored, kind) = self.stored(receiver);
                    (vec![stored], Expr { ty, kind })
                }
                [..] => (Vec::new(), receiver),
            };
            let kind = Kind::Lookup {
                lookup: Lookup::Element,
                receiver: Box::new(receiver),
                sought: Box::new(sought),
            };
            let ty = Inferred::Value(Value::Open(element));
            return Ok(after(statements, Expr { ty, kind }));
        };
        let range = (sought, (kind, end));
        let (statements, receiver, cut) = self.cut_by(line, (receiver, changes_before), range)?;
        let receiver = Box::new(receiver);
        let kind = Kind::Part { of, receiver, cut };
        Ok(after(statements, Expr { ty, kind }))
    }

    fn cut_by(
        &mut self,
        line: usize,
        (receiver, changes_before): (OpenExpr, usize),
        (range, (kind, end)): (OpenExpr, (RangeKind, Slot)),
    ) -> Result<(Vec<OpenStatement>, OpenExpr, OpenCut), Error> {
        let usize = Inferred::Value(Value::USIZE);
        self.coerce(line, Inferred::Value(Value::Open(end)), usize)?;
        let (before, cut) = self.ends_of(range, (kind, end));
        let Some(before) = before else {
            return Ok((Vec::new(), receiver, cut));
        };
        if let (true, []) = (
            receiver.is_inside_a_local(),
            &self.changes[changes_before..],
        ) {
            return Ok((vec![before], receiver, cut));
        }
        let ty = receiver.ty;
        let (stored, kind) = self.stored(receiver);
        Ok((vec![stored, before], Expr { ty, kind }, cut))
    }

    pub(super) fn found_at(
        &mut self,
        line: usize,
        (receiver, searched): (OpenExpr, Searched),
        sought: &syntax::Expr,
    ) -> Result<Evaluated, Error> {
        let (of, part) = match searched {
            Searched::Elements(element) => (PartOf::Elements, Value::Slice(element)),
            Searched::Text => (PartOf::Text, Value::Str),
        };
        let part = Inferred::Value(part);
        let found = |inference: &mut Self, inside, kind| {
            let origin = Origin { line, of: "Option" };
            let inside = inference.unknowns.slot(origin, Some(inside));
            let ty = Inferred::Value(Value::Option(inside));
            Expr { ty, kind }
        };
        let changes_before = self.changes.len();
        let (statements, receiver, cut) = match &sought.kind {
            syntax::Kind::Range(Extent::Whole) => {
                let ty = self.unknowns.reference(line, part);
                let kind = receiver.kind;
                let whole = Box::new(Expr { ty, kind });
                let kind = Kind::Constructed(Constructed::Some(whole));
                return Ok(found(self, ty, kind).into());
            }
            syntax::Kind::Range(Extent::Within(range)) => (Vec::new(), receiver, self.cut(range)?),
            _ => {
                let line = sought.line;
                let sought = self.expr(sought, None)?;
                match (self.unknowns.behind(sought.ty), searched) {
                    ((0, Value::Range(kind, end)), _) => {
                        let range = (sought, (kind, end));
                        self.cut_by(line, (receiver, changes_before), range)?
                    }
                    (_, Searched::Elements(element)) => {
                        self.coerce(line, sought.ty, Inferred::Value(Value::USIZE))?;
                        let receiver = Box::new(receiver);
                        let method = Reading::With(reading::With::Element, Box::new(sought));
                        let kind = Kind::Read { receiver, method };
                        let element = Inferred::Reference(element);
                        return Ok(found(self, element, kind).into());
                    }
                    ((_, Value::Open(_)), Searched::Text) => {
                        let construct = "argument without a known type for";
                        let name = "get".to_string();
                        let reason = Reason::Meaning { construct, name };
                        return Err(Error { line, reason });
                    }
                    (_, Searched::Text) => {
                        let reason = Reason::Types;
                        return Err(Error { line, reason });
                    }
                }
            }
        };
        let method = match cut {
            Cut::From(start) => Reading::With(reading::With::PartFrom(of), start),
            Cut::Between(ends, limit) => Reading::WithTwo(reading::WithTwo::Part(of, limit), ends),
        };
        let receiver = Box::new(receiver);
        let ty = self.unknowns.reference(line, part);
        let end = End::Value(found(self, ty, Kind::Read { receiver, method }));
        Ok(Evaluated { statements, end })
    }

    fn still_reached(
        &self,
        line: usize,
        receiver: &OpenExpr,
        changes_before: usize,
    ) -> Result<(), Error> {
        let Some((root, local)) = root_of(receiver) else {
            return Ok(());
        };
        let changes = &self.changes[changes_before..];
        if !(self.is_mutable(root.ty) && changes.contains(&Root::Itself(local))) {
            return Ok(());
        }
        let construct = "index that replaces the reference";
        let name = self.locals[local.0].0.clone();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    fn elements_kept(
        &self,
        line: usize,
        receiver: &OpenExpr,
        changes_before: usize,
    ) -> Result<(), Error> {
        let Some((_, local)) = root_of(receiver) else {
            return Ok(());
        };
        let is_lent = inwards(receiver).any(|part| match part.reached() {
            Reached::InElement(of) => {
                !matches!(self.unknowns.found(of.ty), Inferred::Reference(_))
                    && matches!(self.unknowns.behind(of.ty), (_, Value::Slice(_)))
            }
            Reached::Local(_) | Reached::Within(_) | Reached::InPart(_) | Reached::Value => false,
        });
        let changes = &self.changes[changes_before..];
        if !(is_lent && changes.contains(&Root::Behind(local))) {
            return Ok(());
        }
        let construct = "index that changes the elements behind";
        let name = self.locals[local.0].0.clone();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    pub(super) fn unsized_in(&self, ty: Inferred) -> Option<(PartOf, Inferred)> {
        let (of, value) = match self.unknowns.found(ty) {
            Inferred::Reference(to) => {
                match self.unknowns.found(Inferred::Value(Value::Open(to))) {
                    Inferred::Value(slice @ Value::Slice(_)) => (PartOf::Elements, slice),
                    Inferred::Value(Value::Str) => (PartOf::Text, Value::Str),
                    _ => return None,
                }
            }
            Inferred::Value(Value::Vec(element) | Value::Slice(element)) => {
                (PartOf::Elements, Value::Slice(element))
            }
            Inferred::Value(Value::Str | Value::String) => (PartOf::Text, Value::Str),
            _ => return None,
        };
        Some((of, Inferred::Value(value)))
    }

    fn cut(&mut self, range: &Range<Box<syntax::Expr>>) -> Result<OpenCut, Error> {
        let usize = Inferred::Value(Value::USIZE);
        Ok(match range.try_map(|end| self.typed(end, usize))? {
            Range::From(start) => Cut::From(Box::new(start)),
            Range::To { start, limit, end } => {
                let start = start.unwrap_or_else(|| Expr {
                    ty: usize,
                    kind: Kind::Integer {
                        ty: self.unknowns.integer(Some(Integer::Usize)),
                        sign: Sign::Positive,
                        magnitude: 0,
                    },
                });
                Cut::Between([start, end].map(Box::new), limit)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::program::Type;
    use crate::resolve::{Integer, resolve};

    #[test]
    fn when_part_with_each_receiver_then_returns_a_slice_of_its_elements() {
        let cases = [
            "&v[..]",
            "&v[1..]",
            "&v[..n]",
            "&v[n..=2]",
            "&m[1..]",
            "&(*m)[..]",
            "&b[1..]",
            "&r[0][..=1]",
            "match r.first() { Some(q) => &q[..=1], None => s }",
            "&s[1..]",
            "&s[1..][..][..2]",
            "&t.v[n - 1..n + 1]",
            "&t.w[0][n..]",
            "&t.w[1..][0]",
            "if n > 1 { &v[1..] } else { s }",
            "if n > 1 { v } else { &v[1..] }",
            "match n { 0 => &v[..], _ => &v[..1] }",
            "&v[w.len()..]",
            "{ let i = 0; let j = i; let k: usize = i; &v[j..] }",
        ];
        for value in cases {
            for (element, is_resolved) in [("u8", true), ("bool", false)] {
                let source = format!(
                    "struct T {{ v: Vec<u8>, w: Vec<Vec<u8>> }}
                    fn f<'a>(v: &'a Vec<u8>, m: &'a mut Vec<u8>, b: &'a Box<Vec<u8>>, r: &'a [&'a Vec<u8>], s: &'a [u8], t: &'a T, w: &[bool], n: usize) -> &'a [{element}] {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(
                    program.is_ok(),
                    is_resolved,
                    "{value} of {element}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_part_with_text_then_returns_a_text() {
        let cases = [
            "&s[..]",
            "&s[1..]",
            "&s[n..=2]",
            "&t[..n]",
            "&(*t)[..n]",
            "&m[1..]",
            "&b[1..]",
            "&(**b)[1..]",
            "&w[0][1..][..][..2]",
            "&\"ab\"[1..]",
            "match w.first() { Some(q) => &(**q)[..=1], None => s }",
            "if n > 1 { s } else { &t[1..] }",
        ];
        for value in cases {
            for (ty, is_resolved) in [("str", true), ("[u8]", false)] {
                let source = format!(
                    "fn f<'a>(s: &'a String, t: &'a str, m: &'a mut String, b: &'a Box<String>, w: &'a [&'a str], n: usize) -> &'a {ty} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(program.is_ok(), is_resolved, "{value} as {ty}: {program:?}");
            }
        }
    }

    #[test]
    fn when_unsized_in_with_dereferenced_value_then_returns_a_reference_to_it() {
        let cases = [
            ("&*s", "&str"),
            ("&**t", "&str"),
            ("&***b", "&str"),
            ("&**b", "&String"),
            ("&*t", "&String"),
            ("&**m", "&str"),
            ("&*u", "&str"),
            ("&**v", "&[u8]"),
            ("&*v", "&Vec<u8>"),
            ("&*w", "&[u8]"),
            ("&**n", "&u8"),
        ];
        for (value, expected) in cases {
            for ty in ["&str", "&String", "&[u8]", "&Vec<u8>", "&u8"] {
                let written = ty.replace('&', "&'a ");
                let source = format!(
                    "fn f<'a>(s: String, t: &'a String, b: &'a Box<String>, m: &'a mut String, u: &'a str, v: &'a Vec<u8>, w: &'a [u8], n: &'a Box<u8>) -> {written} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                let is_coerced = [("&String", "&str"), ("&Vec<u8>", "&[u8]")];
                let is_resolved = ty == expected || is_coerced.contains(&(expected, ty));
                assert_eq!(program.is_ok(), is_resolved, "{value} as {ty}: {program:?}");
            }
        }
    }

    #[test]
    fn when_part_with_mutable_borrow_then_returns_a_slice_that_can_be_changed() {
        let cases = [
            "&mut v[..]",
            "&mut v[1..]",
            "&mut v[1..][..2]",
            "&mut *v",
            "&mut **m",
            "&mut m[..n]",
            "&mut **b",
            "&mut b[1..]",
            "&mut w[0][1..]",
            "&mut w[1..][0]",
            "&mut s[..]",
            "&mut s[1..]",
            "&mut *s",
            "&mut vec![1][..]",
            "{ let ref mut a = v[..]; a }",
            "{ let ref mut a = v[1..]; a }",
            "{ let ref mut a = m[..]; a }",
            "{ let ref mut a = s[..]; a }",
            "{ let ref mut a = *s; a }",
            "match v[..] { ref mut a => a }",
            "match m[1..] { ref mut a => a }",
        ];
        for value in cases {
            for (element, is_resolved) in [("u8", true), ("bool", false)] {
                let source = format!(
                    "fn f<'a>(mut v: Vec<u8>, m: &'a mut Vec<u8>, b: &'a mut Box<Vec<u8>>, mut w: Vec<Vec<u8>>, s: &'a mut [u8], n: usize) {{ let a: &mut [{element}] = {value}; }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(
                    program.is_ok(),
                    is_resolved,
                    "{value} of {element}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_part_with_mutable_borrow_of_a_text_then_returns_its_line() {
        let cases = [
            "&mut s[1..];",
            "&mut s[..];",
            "&mut *s;",
            "&mut m[..];",
            "&mut **m;",
            "&mut \"a\"[..];",
            "let ref mut a = s[1..];",
            "let ref mut a = s[..];",
            "let ref mut a = m[..];",
            "match s[1..] { ref mut a => {} }",
            "match s[..] { ref mut a => {} }",
            "match m[..] { ref mut a => {} }",
        ];
        for body in cases {
            let source = format!("fn f(mut s: String, m: &mut String) {{\n{body} }}");
            let construct = "mutable reference to";
            let name = "str".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_part_with_change_then_returns_whether_its_receiver_can_be_changed() {
        let cases = [
            ("v[1..].reverse();", None),
            ("v[..][..=1].swap(0, 1);", None),
            ("v[1..][0] = 1;", None),
            ("w[..1][0].push(1);", None),
            ("&mut w[..1][0];", None),
            ("g(&mut w)[1..].reverse();", None),
            (
                "v.clone()[1..].reverse();",
                Some(("target of the method", "reverse")),
            ),
            (
                "v.clone()[..].reverse();",
                Some(("target of the method", "reverse")),
            ),
            (
                "v.clone()[1..][0] = 1;",
                Some(("target of the operator", "=")),
            ),
            ("v[1..].push(1);", Some(("method of a slice", "push"))),
            ("let r = 0..1; v[r].reverse();", None),
            ("let r = 0..1; v[r.clone()].reverse();", None),
            ("let r = 1..; v[r][0] = 1;", None),
            (
                "v[h()].reverse();",
                Some(("target of the method", "reverse")),
            ),
        ];
        for (body, refused) in cases {
            let source = format!(
                "fn h() -> std::ops::Range<usize> {{ 0..1 }} fn g(a: &mut Vec<Vec<u8>>) -> &mut Vec<Vec<u8>> {{ a }}
                fn f(mut v: Vec<u8>, mut w: Vec<Vec<u8>>) {{\n{body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            let expected = refused.map(|(construct, name)| {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 3, reason }
            });
            assert_eq!(program.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_at_with_a_range_then_returns_a_part_with_ends_of_the_type_of_an_index() {
        let cases = [
            ("let r = 0..1; let b = &v[r];", "r"),
            ("let r = 0..=1; let b = &v[r];", "r"),
            ("let r = 1..; let b = &v[r];", "r"),
            ("let r = 1..; let b = &t[r];", "r"),
            ("let r = 0..1; let b = t[r].len();", "r"),
            ("let r = 0..1; let b = &v[(r)];", "r"),
            ("let r = 0; let b = v[r];", "r"),
        ];
        let usize = Rc::new(Type::Integer(Integer::Usize));
        for (body, name) in cases {
            let source = format!("fn f(v: &[u8], t: &str) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[0].locals.iter();
            let found = locals.find(|local| local.name == name).unwrap();
            let end = match &found.ty {
                Type::Range(_, end) => end,
                _ => &Rc::new(found.ty.clone()),
            };
            assert_eq!(*end, usize, "{body}");
        }
    }

    #[test]
    fn when_at_with_an_index_that_replaces_a_reference_then_returns_its_line_if_it_is_mutable() {
        let replaced = Some("index that replaces the reference");
        let cases = [
            ("m[\n{ m = o; 0 }] = 1;", replaced),
            ("\nm[{ m = o; 0 }..][0] = 1;", replaced),
            ("m[\n{ m = o; 0..1 }][0] = 1;", replaced),
            ("m[..][\n{ m = o; 0 }] = 1;", replaced),
            ("m[1..][\n{ m = o; 0 }] = 1;", replaced),
            ("(*m)[\n{ m = o; 0 }] = 1;", replaced),
            ("n.v[\n{ n = p; 0 }] = 1;", replaced),
            ("n.b[0][\n{ n = p; 0 }] = 1;", replaced),
            ("n.b[\n{ m = o; 0 }][0] = 1;", None),
            ("m[\n{ n.v[0] = 1; 0 }] = 1;", None),
            ("r[\n{ r = &n.v; 0 }];", None),
        ];
        for (body, construct) in cases {
            let source = format!(
                "struct T {{ v: Vec<u8>, b: Box<Vec<Vec<u8>>> }}
                fn f<'a>(mut m: &'a mut Vec<u8>, o: &'a mut Vec<u8>, mut n: &'a mut T, p: &'a mut T, mut r: &'a Vec<u8>) {{ {body} }}"
            );
            let expected = construct.map(|construct| {
                let name = body.trim_start_matches(['\n', '(', '*']);
                let name = name[..1].to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 3, reason }
            });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_at_with_an_index_that_changes_an_element_it_goes_through_then_returns_its_line() {
        let changed = Some("index that changes the elements behind");
        let cases = [
            ("m[0].s[\n{ m[0].s = o; 0 }];", changed),
            ("m[0].b.s[\n{ m[1].s = o; 0 }];", changed),
            ("m[0].s[\ncut(m)];", changed),
            ("m[0].s[\n{ n[0].s = o; 0 }];", None),
            ("m[0].s[\n{ m[0].s = o; 0 }..];", None),
            ("m[0].s.get(\n{ m[0].s = o; 0 });", None),
            ("w[0][\n{ n[0].s = o; 0 }];", None),
            ("t.w[0][\n{ t.s = o; 0 }];", None),
            ("t.r[0].s[\n{ t.s = o; 0 }];", None),
            ("m[0].v[\n{ m[0].v = v; 0 }];", None),
        ];
        for (body, construct) in cases {
            let source = format!(
                "struct T<'a> {{ s: &'a [u8], b: Box<S<'a>>, w: &'a [&'a [u8]], v: &'a Vec<u8>, r: Vec<S<'a>> }} struct S<'a> {{ s: &'a [u8] }} fn cut(m: &mut [T]) -> usize {{ m[0].s = m[1].s; 0 }}
                fn f<'a>(m: &mut [T<'a>], n: &mut [T<'a>], o: &'a [u8], w: &'a [&'a [u8]], t: &mut T<'a>, v: &'a Vec<u8>) {{ {body} }}"
            );
            let expected = construct.map(|construct| {
                let name = "m".to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 3, reason }
            });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_found_at_with_each_receiver_then_returns_an_option_of_its_part() {
        let bytes = "Option<&'a [u8]>";
        let text = "Option<&'a str>";
        let cases = [
            ("v.get(..)", bytes),
            ("v.get(1..)", bytes),
            ("v.get(..n)", bytes),
            ("v.get(..=n)", bytes),
            ("v.get(1..n)", bytes),
            ("v.get(1..=n)", bytes),
            ("s.get(1..)", bytes),
            ("b.get(..1)", bytes),
            ("w[0].get(..1)", bytes),
            ("w.get(..1)", "Option<&'a [Vec<u8>]>"),
            ("v.get(r)", bytes),
            ("v.get(p.r.clone())", bytes),
            ("v.get(g())", bytes),
            ("w[0].get(g())", bytes),
            ("p.v.get(p.r.clone())", bytes),
            ("t.as_bytes().get(1..n)", bytes),
            ("t.get(..)", text),
            ("t.get(1..)", text),
            ("t.get(..=n)", text),
            ("(*t).get(1..n)", text),
            ("p.t.get(1..n)", text),
            ("p.t.get(r)", text),
            ("t.get(g())", text),
            ("\"ab\".get(..n)", text),
            ("v.get(n)", "Option<&'a u8>"),
            ("{ let i = 0; v.get(i) }", "Option<&'a u8>"),
            ("{ let i = 0..; v.get(i) }", bytes),
        ];
        for (value, ty) in cases {
            for (ty, is_resolved) in [(ty, true), ("Option<&'a bool>", false)] {
                let source = format!(
                    "use std::ops::Range; struct P {{ t: String, v: Vec<u8>, r: Range<usize> }} fn g() -> Range<usize> {{ 0..1 }}
                    fn f<'a>(v: &'a Vec<u8>, s: &'a [u8], b: &'a Box<Vec<u8>>, w: &'a [Vec<u8>], t: &'a str, p: &'a P, r: Range<usize>, n: usize) -> {ty} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(program.is_ok(), is_resolved, "{value} as {ty}: {program:?}");
            }
        }
    }

    #[test]
    fn when_found_at_with_a_range_then_returns_its_ends_with_the_type_of_an_index() {
        let cases = [
            "let r = 0..1; v.get(r);",
            "let r = 0..=1; t.get(r);",
            "let r = 1..; v.get(r.clone());",
            "let r = 1; v.get(r..);",
            "let r = 1; t.get(..=r);",
            "let r = 1; v.get(r);",
        ];
        let usize = Rc::new(Type::Integer(Integer::Usize));
        for body in cases {
            let source = format!("fn f(v: &[u8], t: &str) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[0].locals.iter();
            let found = locals.find(|local| local.name == "r").unwrap();
            let end = match &found.ty {
                Type::Range(_, end) => end,
                _ => &Rc::new(found.ty.clone()),
            };
            assert_eq!(*end, usize, "{body}");
        }
    }

    #[test]
    fn when_found_at_with_other_argument_then_returns_its_line() {
        let cases = [
            ("v.get(\n0..1u8);", None),
            ("v.get(\ntrue..false);", None),
            ("v.get(..=\n1u8);", None),
            ("let r = 0..1u8; v.get(\nr);", None),
            ("v.get(\n1u8);", None),
            ("v.get(\n&(0..1));", None),
            ("t.get(\n1);", None),
            ("t.get(\n&(0..1));", None),
            (
                "let g = |r| t.get(\nr);",
                Some("argument without a known type for"),
            ),
        ];
        for (body, construct) in cases {
            let source = format!("fn f(v: &[u8], t: &str) {{ {body} }}");
            let name = "get".to_string();
            let reason = construct.map_or(Reason::Types, |construct| Reason::Meaning {
                construct,
                name,
            });
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_part_with_wrong_type_then_returns_its_line() {
        let cases = [
            "&v[\ntrue..];",
            "&v[..\n1u8];",
            "&v[0..=\n&n];",
            "\n&n[1..];",
            "\n&m[..];",
            "\n&m[1..];",
            "let a: &[bool] =\n&v[..];",
            "let a: Vec<u8> =\nv[..];",
            "v == v[..\n1.5];",
            "let r = 0..1u8; &v[\nr];",
            "&v[\n(0..1u8)];",
            "v[\ntrue];",
            "t[\n1];",
            "\nn[1];",
            "let r = 0..1; &\nn[r];",
        ];
        for body in cases {
            let source = format!(
                "use std::collections::HashMap; fn f(v: Vec<u8>, m: HashMap<u8, u8>, n: usize, t: &str) {{ {body} }}"
            );
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }
}
