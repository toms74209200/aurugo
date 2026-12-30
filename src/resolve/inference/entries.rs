use crate::at_least_one::AtLeastOne;
use crate::collections::{Reading, reading};
use crate::error::{Error, Reason};
use crate::program::{
    Access, Expr, Kind, Lent, Let, Listed, LocalId, LoopForm, Parts, Place, Root, Statement, Step,
};
use crate::resolve::inference::matching::{Matched, Whole, in_order};
use crate::resolve::inference::references::{OpenPlace, out_of_map};
use crate::resolve::inference::statements::{Evaluated, OpenStatement};
use crate::resolve::inference::unsettled::Unsettled;
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Slot, Unknown, Value};
use crate::resolve::written_tuple;
use crate::syntax;

#[derive(Clone, Copy)]
enum Item {
    Entry,
    Value,
}

#[derive(Clone, Copy)]
enum LentBy {
    IterMut,
    IntoIter,
    ValuesMut,
}

pub(super) struct Lending<'s> {
    of: &'s syntax::Expr,
    method: &'s syntax::Segment,
    by: LentBy,
}

impl<'s> Lending<'s> {
    pub(super) fn new(source: &'s syntax::Expr) -> Option<Self> {
        let syntax::Kind::Method {
            receiver: of,
            method,
            arguments,
        } = &source.kind
        else {
            return None;
        };
        let by = match (method.name.text.as_str(), method.arguments.as_slice()) {
            ("iter_mut", []) => LentBy::IterMut,
            ("into_iter", []) => LentBy::IntoIter,
            ("values_mut", []) => LentBy::ValuesMut,
            _ => return None,
        };
        arguments.is_empty().then_some(Lending { of, method, by })
    }
}

pub(super) struct LentMap {
    map: OpenExpr,
    entry: [Slot; 2],
    item: Item,
}

pub(super) enum Over {
    Map(LentMap),
    Items(OpenExpr),
}

pub(super) struct Turns {
    pub(super) before: Option<OpenStatement>,
    pub(super) form: LoopForm<Inferred, Unknown>,
    pub(super) taken_apart: Vec<OpenStatement>,
}

impl Turns {
    pub(super) fn of(form: LoopForm<Inferred, Unknown>, taken_apart: Vec<OpenStatement>) -> Self {
        Turns {
            before: None,
            form,
            taken_apart,
        }
    }
}

fn is_fixed(pattern: &syntax::Pattern) -> bool {
    match &pattern.form {
        syntax::PatternForm::Binding(_) => true,
        syntax::PatternForm::Reference(inside) => is_fixed(inside),
        _ => false,
    }
}

impl Inference<'_> {
    fn map_lent(&self, ty: Inferred) -> Option<[Slot; 2]> {
        match self.unknowns.found(ty) {
            Inferred::MutableReference(map) => {
                match self.unknowns.found(Inferred::Value(Value::Open(map))) {
                    Inferred::Value(Value::HashMap(key, value)) => Some([key, value]),
                    _ => None,
                }
            }
            Inferred::Reference(_) | Inferred::Value(_) => None,
        }
    }

    pub(super) fn in_turn(&mut self, source: &syntax::Expr) -> Result<Over, Error> {
        let line = source.line;
        let items = match Lending::new(source) {
            Some(lending) => match self.lent_in_turn(line, lending)? {
                Over::Items(items) => self.started(line, items)?,
                map @ Over::Map(_) => return Ok(map),
            },
            None => self.source(source)?,
        };
        Ok(match self.map_lent(items.ty) {
            Some(entry) => Over::Map(LentMap {
                map: items,
                entry,
                item: Item::Entry,
            }),
            None => Over::Items(items),
        })
    }

    pub(super) fn each_changed(
        &mut self,
        method: &syntax::Segment,
        map: LentMap,
        arguments: &[syntax::Expr],
    ) -> Result<Evaluated, Error> {
        let line = method.name.line;
        if let [argument] = arguments
            && let syntax::Kind::Closure(syntax::Closure {
                capturing: syntax::Capturing::AsUsed,
                parameters,
                result: None,
                body,
            }) = &argument.kind
            && let [syntax::ClosureParameter { pattern, ty: None }] = &parameters[..]
        {
            return self.for_each(line, map, (pattern, body));
        }
        let construct = "argument other than a plain closure for each value of a HashMap in";
        let name = method.name.text.clone();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    pub(super) fn lent_in_turn(
        &mut self,
        line: usize,
        Lending { of, method, by }: Lending<'_>,
    ) -> Result<Over, Error> {
        let read_before = self.reads.len();
        let of = self.receiver(of)?;
        let entry = self.in_map(&of);
        let (item, entry) = match by {
            LentBy::IterMut => (Item::Entry, entry),
            LentBy::ValuesMut => (Item::Value, entry),
            LentBy::IntoIter => {
                let steps = self.unknowns.steps(of.expr().ty);
                let innermost = steps.layers.last();
                let is_lent = matches!(innermost, Some(Inferred::MutableReference(_)));
                (Item::Entry, entry.filter(|_| is_lent))
            }
        };
        let Some(entry) = entry else {
            let called = self.method_on((of, read_before), method, &[], None)?;
            return Ok(Over::Items(self.value_of(line, called)?));
        };
        let map = match (self.map_lent(of.expr().ty), &of.expr().kind) {
            (Some(_), kind) if !matches!(kind, Kind::Local(_)) => of.itself(),
            _ => {
                let of = self.innermost(of.itself());
                let lent = self.on(line, of, |inference, of| {
                    let written = (line, method.name.text.as_str());
                    Ok(inference.borrow(written, of)?.into())
                })?;
                self.value_of(line, lent)?
            }
        };
        Ok(Over::Map(LentMap { map, entry, item }))
    }

    fn path(&self, place: &OpenPlace) -> Option<OpenExpr> {
        let local = place.root.local();
        let root = self.behind(Unsettled::local(local, self.locals[local.0].1));
        let mut steps = place.steps.iter();
        steps.try_fold(root, |receiver, step| match step {
            Step::Field(field, ty) => {
                let receiver = Box::new(receiver);
                let field = field.clone();
                let kind = Kind::Field { receiver, field };
                Some(Expr { ty: *ty, kind })
            }
            Step::Element(_) | Step::Part(_) | Step::Unboxed(_) | Step::Value { .. } => None,
        })
    }

    fn key_of_turn(
        &mut self,
        ty: Inferred,
        pattern: Option<AtLeastOne<&syntax::Pattern>>,
        outside: usize,
    ) -> Result<(LocalId, Option<OpenStatement>), Error> {
        let hidden = |inference: &mut Self| {
            let key = LocalId(inference.locals.len());
            inference.locals.push(("key".to_string(), ty));
            key
        };
        let Some(alternatives) = pattern else {
            return Ok((hidden(self), None));
        };
        let pattern = self.pattern(&alternatives, Matched::new(ty), outside)?;
        Ok(match pattern.whole() {
            Whole::Named(key) if is_fixed(alternatives.first) => (key, None),
            Whole::Unnamed => (hidden(self), None),
            Whole::Named(_) | Whole::TakenApart => {
                let key = hidden(self);
                let kind = Kind::Local(key);
                (key, Some(self.bound(pattern, Expr { ty, kind })))
            }
        })
    }

    pub(super) fn turns(
        &mut self,
        line: usize,
        LentMap { map, entry, item }: LentMap,
        pattern: AtLeastOne<&syntax::Pattern>,
    ) -> Result<Turns, Error> {
        let outside = self.visible.len();
        let AtLeastOne { first, more } = &pattern;
        let [key_pattern, value_pattern] = match (item, &first.form) {
            (Item::Value, _) => [None, Some(pattern)],
            (Item::Entry, syntax::PatternForm::Tuple(parts)) if more.is_empty() => {
                let written = in_order(first.line, &written_tuple(2), &[0, 1], parts)?;
                [0, 1].map(|position| {
                    let mut written = written.iter();
                    let part = written.find(|(declared, _)| **declared == position)?;
                    Some(part.1.borrowed())
                })
            }
            (Item::Entry, syntax::PatternForm::Wildcard) => [None, None],
            (Item::Entry, _) => return Err(out_of_map(first.line)),
        };
        let (before, place, map) = self.kept_in_place(map);
        let [key, value] = entry;
        let of_key = Inferred::Reference(key);
        let value = Inferred::Value(Value::Open(value));
        let (key, key_apart) = self.key_of_turn(of_key, key_pattern, outside)?;
        let value_apart = match value_pattern {
            None => None,
            Some(pattern) => {
                let value = self.value_of_turn((line, place), (key, of_key), value);
                let ty = value.ty;
                let (value, matched) = self.subject(line, value.into(), ty)?;
                let pattern = self.pattern(&pattern, matched, outside)?;
                match pattern.whole() {
                    Whole::Unnamed => None,
                    Whole::Named(_) | Whole::TakenApart => {
                        self.reads.push(key);
                        let value = self.opened_by(line, value, &pattern.bindings())?;
                        Some(self.bound(pattern, value))
                    }
                }
            }
        };
        let method = Reading::Alone(reading::Alone::Members);
        let receiver = Box::new(map);
        let keys = self.listed(line, of_key, Kind::Read { receiver, method });
        Ok(Turns {
            before,
            form: LoopForm::Each {
                parts: Parts::Listed(Listed::Element(Some(key))),
                items: Box::new(keys),
            },
            taken_apart: key_apart.into_iter().chain(value_apart).collect(),
        })
    }

    fn value_of_turn(
        &mut self,
        (line, place): (usize, OpenPlace),
        (key, of_key): (LocalId, Inferred),
        ty: Inferred,
    ) -> OpenExpr {
        let value = Step::Value {
            key: Box::new(Expr {
                ty: of_key,
                kind: Kind::Local(key),
            }),
            access: Access::Present,
            ty,
        };
        let root = place.root;
        let steps = place.steps.into_iter().chain([value]).collect();
        Expr {
            ty: Inferred::MutableReference(self.unknowns.mutable_reference(line, ty)),
            kind: Kind::MutableBorrow(Lent::Place(Place { root, steps })),
        }
    }

    fn kept_in_place(&mut self, map: OpenExpr) -> (Option<OpenStatement>, OpenPlace, OpenExpr) {
        let Expr { ty, kind } = map;
        let (before, local) = match kind {
            Kind::MutableBorrow(Lent::Place(place)) if let Some(map) = self.path(&place) => {
                return (None, place, map);
            }
            kind => {
                let local = self.hidden(ty);
                let init = Some(Expr { ty, kind });
                (Statement::Let(Let { local, init }), local)
            }
        };
        self.reads.push(local);
        let place = Place {
            root: Root::Behind(local),
            steps: Vec::new(),
        };
        (
            Some(before),
            place,
            self.behind(Unsettled::local(local, ty)),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_turns_with_values_that_stay_in_their_turn_then_returns_program() {
        let cases = [
            "for c in m.values_mut() { *c += 1; }",
            "for (b, c) in m.iter_mut() { *c += *b; }",
            "for (b, c) in &mut m { *c += *b; }",
            "for (b, c) in r { *c += *b; }",
            "for (b, c) in r.into_iter() { *c += *b; }",
            "for c in r.values_mut() { *c += 1; } r.insert(1, 2);",
            "for (&b, &mut c) in m.iter_mut() { let d: (u8, u8) = (b, c); }",
            "for (b, c) in m.iter_mut() { let d: &u8 = b; let e: &mut u8 = c; }",
            "for (.., c) in m.iter_mut() { *c = 1; }",
            "for (b, ..) in m.iter_mut() { let d: &u8 = b; }",
            "for _ in m.iter_mut() {}",
            "for _ in r.values_mut() { r = o; break; }",
            "for c in k(r).values_mut() { r = o; *c = 1; break; }",
            "for S { n, .. } in s.values_mut() { *n = 1; }",
            "for (_, S { h, .. }) in &mut s { for c in h.values_mut() { *c = 1; } }",
            "for c in w[0].values_mut() { *c = 1; }",
            "for c in Box::new(m).values_mut() { *c = 1; }",
            "for c in m.clone().values_mut() { *c = 1; }",
            "for c in s.get_mut(&1).unwrap().h.values_mut() { *c = 1; }",
            "for c in (match s.get_mut(&1) { Some(d) => &mut d.h, None => return 1 }).values_mut() { *c = 1; }",
            "for c in v.iter_mut() { *c += 1; }",
            "for c in v.into_iter() { let d: u8 = c; }",
            "for c in (0..3).into_iter() { let d: u8 = c; }",
            "for c in t.values_mut() { let d: u8 = c; }",
            "for c in s.entry(1).or_insert(S { n: 1, h: m }).h.values_mut() { *c = 1; }",
            "m.values_mut().for_each(|c| *c += 1);",
            "r.iter_mut().for_each(|(b, c)| *c += *b);",
            "r.into_iter().for_each(|(b, c)| { if *b > 1 { return; } *c += *b });",
            "v.iter_mut().for_each(|c| *c += 1);",
            "v.into_iter().for_each(|c| { let d: u8 = c; });",
        ];
        for body in cases {
            let source = format!(
                "use std::collections::HashMap; struct S {{ n: u8, h: HashMap<u8, u8> }} fn k(m: &mut HashMap<u8, u8>) -> &mut HashMap<u8, u8> {{ m }}
                struct T; impl T {{ fn values_mut(&self) -> std::ops::Range<u8> {{ 0..3 }} }}
                fn f<'a>(mut m: HashMap<u8, u8>, mut r: &'a mut HashMap<u8, u8>, o: &'a mut HashMap<u8, u8>, mut s: HashMap<u8, S>, mut w: Vec<HashMap<u8, u8>>, mut v: Vec<u8>, t: T) -> u8 {{ {body} 0 }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{body}: {program:?}");
        }
    }

    #[test]
    fn when_turns_with_value_that_leaves_its_turn_then_returns_construct_with_its_line() {
        let leaves =
            "reference to a value of a HashMap that is returned, stored or the value of a branch";
        let replaced = "new reference while a value of a HashMap behind the old one is in use for";
        let chain = "method of a HashMap";
        let argument = "argument other than a plain closure for each value of a HashMap in";
        let cases = [
            ("for c in r.values_mut() {\nb = c; }", leaves, "&mut"),
            ("for (_, c) in r {\nreturn c; }", leaves, "&mut"),
            ("for\nc in r.iter_mut() {}", leaves, "&mut"),
            ("for\nc @ _ in r.iter_mut() {}", leaves, "&mut"),
            (
                "for c in r.values_mut() { *c = 1;\nr = o; break; }",
                replaced,
                "r",
            ),
            (
                "for c in\nr.values_mut().enumerate() {}",
                chain,
                "values_mut",
            ),
            ("for c in\nr.into_iter().skip(1) {}", chain, "into_iter"),
            ("r.values_mut().for_each(|c| {\nb = c; });", leaves, "&mut"),
            ("r.values_mut()\n.for_each(g);", argument, "for_each"),
            (
                "loop { r.values_mut().for_each(|c| {\nbreak; }); }",
                "place of",
                "break",
            ),
            (
                "'b: loop { r.values_mut().for_each(|c| {\ncontinue 'b; }); }",
                "label",
                "'b",
            ),
            (
                "r.values_mut()\n.for_each(move |c| *c = 1);",
                argument,
                "for_each",
            ),
            (
                "r.values_mut()\n.for_each(|c: &mut u8| *c = 1);",
                argument,
                "for_each",
            ),
            (
                "r.values_mut()\n.for_each(|c| -> () { *c = 1; });",
                argument,
                "for_each",
            ),
            (
                "for\n(a, c, d) in r.iter_mut() {}",
                "number of fields for",
                "(_, _)",
            ),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "use std::collections::HashMap; fn g(c: &mut u8) {{ *c = 1; }}
                fn f<'a>(mut r: &'a mut HashMap<u8, u8>, o: &'a mut HashMap<u8, u8>, mut b: &'a mut u8) -> &'a mut u8 {{ {body} b }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 3, reason }), "{body}");
        }
    }
}
