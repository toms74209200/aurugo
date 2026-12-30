use std::collections::HashSet;
use std::ops::ControlFlow;

use crate::program::LocalId;
use crate::resolve::unknowns::Inferred;
use crate::syntax::Capturing;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Point(usize);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Held {
    Local(LocalId),
    BehindReference(Inferred),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Event {
    Read { line: usize, of: Held },
    Copied { line: usize, of: Held },
    NewValue { of: LocalId },
}

#[derive(Clone, Copy)]
pub(crate) struct Left(());

#[derive(Default)]
struct Reached {
    before: Vec<Point>,
    event: Option<Event>,
}

pub(crate) struct Part {
    first: Point,
    last: Point,
}

pub(crate) struct AroundClosure {
    start: Point,
    after: Point,
    end: Point,
}

pub(crate) struct Flow {
    points: Vec<Reached>,
    now: Point,
    end: Point,
}

impl Default for Flow {
    fn default() -> Self {
        Flow {
            points: vec![Reached::default(), Reached::default()],
            now: Point(0),
            end: Point(1),
        }
    }
}

impl Flow {
    pub(crate) fn point(&mut self) -> Point {
        self.points.push(Reached::default());
        Point(self.points.len() - 1)
    }

    pub(crate) fn may_go_to(&mut self, point: Point) {
        self.points[point.0].before.push(self.now);
    }

    pub(crate) fn goes_on_at(&mut self, point: Point) {
        self.now = point;
    }

    pub(crate) fn goes_to(&mut self, point: Point) {
        self.may_go_to(point);
        self.goes_on_at(point);
    }

    pub(crate) fn leaves_to(&mut self, point: Point) -> Left {
        self.may_go_to(point);
        self.stops()
    }

    pub(crate) fn stops(&mut self) -> Left {
        self.now = self.point();
        Left(())
    }

    pub(crate) fn returns(&mut self) -> Left {
        self.leaves_to(self.end)
    }

    pub(crate) fn may_return(&mut self) {
        self.may_go_to(self.end);
    }

    pub(crate) fn enters_closure(&mut self) -> AroundClosure {
        let [start, after, end] = [(); 3].map(|()| self.point());
        self.may_go_to(after);
        self.goes_to(start);
        let end = std::mem::replace(&mut self.end, end);
        AroundClosure { start, after, end }
    }

    pub(crate) fn leaves_closure(
        &mut self,
        capturing: Capturing,
        AroundClosure { start, after, end }: AroundClosure,
    ) {
        let end = std::mem::replace(&mut self.end, end);
        self.goes_to(end);
        self.may_go_to(start);
        match capturing {
            Capturing::AsUsed => self.goes_to(after),
            Capturing::ByMove => self.goes_on_at(after),
        }
    }

    pub(crate) fn takes(&mut self, event: Event) {
        let point = self.point();
        self.points[point.0].event = Some(event);
        self.goes_to(point);
    }

    pub(crate) fn begins_apart(&mut self) -> (Point, Part) {
        let first = self.point();
        let before = std::mem::replace(&mut self.now, first);
        (before, Part { first, last: first })
    }

    pub(crate) fn ends_apart(&mut self, (before, part): (Point, Part)) -> Part {
        let last = std::mem::replace(&mut self.now, before);
        Part { last, ..part }
    }

    pub(crate) fn goes_through(&mut self, Part { first, last }: Part) {
        self.may_go_to(first);
        self.goes_on_at(last);
    }

    pub(crate) fn used_after_a_copy<S: PartialEq>(
        &self,
        state: impl Fn(Held) -> Option<S>,
        replaced: impl Fn(LocalId) -> Vec<S>,
    ) -> Option<(usize, Held)> {
        let states = self.points.iter().map(|Reached { event, .. }| match event {
            Some(Event::Read { of, .. } | Event::Copied { of, .. }) => {
                state(*of).into_iter().collect()
            }
            Some(Event::NewValue { of }) => replaced(*of),
            None => Vec::new(),
        });
        let states: Vec<Vec<S>> = states.collect();
        let mut points = self.points.iter().zip(&states);
        points.find_map(|(Reached { before, event }, state)| {
            let (line, of) = match (*event)? {
                Event::Read { line, of } | Event::Copied { line, of } => (line, of),
                Event::NewValue { .. } => return None,
            };
            let not_copied = self.not_copied((state.first()?, &states), before, HashSet::new());
            not_copied.is_break().then_some((line, of))
        })
    }

    fn not_copied<S: PartialEq>(
        &self,
        (sought, states): (&S, &[Vec<S>]),
        before: &[Point],
        seen: HashSet<Point>,
    ) -> ControlFlow<(), HashSet<Point>> {
        before.iter().try_fold(seen, |mut seen, point| {
            if !seen.insert(*point) {
                return ControlFlow::Continue(seen);
            }
            let Reached { before, event } = &self.points[point.0];
            let is_sought = states[point.0].contains(sought);
            match event {
                Some(Event::Copied { .. }) if is_sought => ControlFlow::Break(()),
                Some(Event::NewValue { .. }) if is_sought => ControlFlow::Continue(seen),
                Some(Event::Read { .. } | Event::Copied { .. } | Event::NewValue { .. }) | None => {
                    self.not_copied((sought, states), before, seen)
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_resolve_with_copy_of_closure_then_returns_error_only_if_a_later_use_can_follow_it() {
        let cases = [
            ("let a = own;", None),
            ("t(own);\nown();", Some("own")),
            ("t(own);\nt(own);", Some("own")),
            ("if c { t(own); } else { t(own); }", None),
            ("if c { t(own); }\nown();", Some("own")),
            ("if c { t(own); return; } own();", None),
            ("if c { t(own); panic!(); } own();", None),
            ("if c { t(own); std::process::exit(1); } own();", None),
            (
                "if c { t(own); std::process::ExitCode::SUCCESS.exit_process(); } own();",
                None,
            ),
            ("if c && t(own) == 1 {} else {\nown(); }", Some("own")),
            ("if t(own) == 1 && c {\n} else { own(); }", Some("own")),
            ("let b = c && t(own) == 1;\nown();", Some("own")),
            (
                "let a = own; let b = c && { own = a; true };\nown();",
                Some("own"),
            ),
            ("match n { 0 => t(own), 1 => t(own), _ => own() };", None),
            ("match n { 0 => t(own), _ => 1 };\nown();", Some("own")),
            (
                "match n { 0 if t(own) == 1 => 1,\n_ => own() };",
                Some("own"),
            ),
            (
                "match n { 0 if t(own) == 1 =>\nown(), _ => 1 };",
                Some("own"),
            ),
            (
                "match n {\n0 | 0 if t(own) == 1 => {}, _ => {} }",
                Some("own"),
            ),
            ("match n { 0 | 1 if t(own) == 1 => {}, _ => {} }", None),
            (
                "let b = matches!(n, 1 if t(own) == 1);\nown();",
                Some("own"),
            ),
            ("let Some(b) = o else { t(own); return; }; own();", None),
            (
                "let Some(b) = r(own) else { return; };\nown();",
                Some("own"),
            ),
            ("loop {\nt(own); }", Some("own")),
            ("loop { t(own); break; }", None),
            ("loop { if c { t(own); break; } own(); }", None),
            ("loop { if c { t(own); break; } }\nown();", Some("own")),
            ("loop {\nif c { t(own); continue; } own(); }", Some("own")),
            (
                "'a: loop { loop { if c { t(own); break 'a; } own(); } }",
                None,
            ),
            (
                "'a: loop { loop {\nif c { t(own); continue 'a; } } }",
                Some("own"),
            ),
            ("loop { let a = own; own = a; }", None),
            (
                "loop {\nlet a = own; if c { own = a; } own(); }",
                Some("own"),
            ),
            ("while c { t(own); return; } own();", None),
            ("while t(own) == 1 { return; }\nown();", Some("own")),
            ("while c {\nt(own); }", Some("own")),
            ("for a in 0..n { t(own); return; } own();", None),
            ("for a in 0..n {\nt(own); }", Some("own")),
            ("for a in v {\nt(own); }", Some("own")),
            ("for a in v { let b = move || { n += 1; n }; t(b); }", None),
            ("let a = ||\nt(own);", Some("own")),
            ("let a = || { if c { return; }\nt(own); };", Some("own")),
            ("let a = move || own(); t(a);", None),
            ("let a = move || own(); a();\nown();", Some("own")),
            (
                "let mut a = |o: Option<u8>| -> Option<u8> {\nlet b = own; o?; own = b; o };",
                Some("own"),
            ),
            (
                "let mut a = |o: Result<u8, u8>| -> Result<u8, u8> {\nlet b = own; w[o? as usize] = 1; own = b; o };",
                Some("own"),
            ),
            (
                "let mut a = |o: Option<u8>| -> Option<u8> { o?; let b = own; own = b; o };",
                None,
            ),
            (
                "let mut a = || { let b = own; let d = |o: Option<u8>| -> Option<u8> { o?; o }; own = b; };",
                None,
            ),
            (
                "let mut a = |o: Option<u8>| -> Option<u8> { let mut d = move || { n += 1; n }; let b = d; o?;\nd(); o };",
                Some("d"),
            ),
            (
                "let mut a = |o: Option<u8>| -> Option<u8> {\nlet b = own; if c { return o; } own = b; o };",
                Some("own"),
            ),
            ("let a = own; own(); own = a; own();", Some("own")),
            ("let a = own; a(); own = a; own();", None),
            ("let a = &own; let mut b = *a; b(); b();", None),
            ("let a = &own; let mut b = *a; b();\nown();", Some("own")),
            ("let a = &own; let b = *a;\nlet d = *a;", Some("a")),
            (
                "let a = vec![&own]; let b = *a[0];\nlet d = *a[0];",
                Some("closure"),
            ),
            ("let &b = &own;", None),
            (
                "for a in v { let d = move || { n += 1; n }; let b = &d; t(*b); }",
                None,
            ),
            (
                "for a in v { let d = move || { n += 1; n }; let b = vec![&d]; t(*b[0]); }",
                None,
            ),
            (
                "let a = vec![&own]; for b in v {\nlet d = *a[0]; t(d); }",
                Some("closure"),
            ),
            (
                "let a = vec![&own]; for b in v {\nlet d = *a[0]; let e = &d; t(*e); }",
                Some("closure"),
            ),
            (
                "let a = &move || { n += 1; n }; let b = vec![a]; for d in v {\nlet e = *b[0]; t(e); }",
                Some("closure"),
            ),
            (
                "let a = vec![&own]; \nfor &b in a { t(b); }",
                Some("closure"),
            ),
            (
                "let a = move || { s.push(1); s.len() }; let b = || t(a); b();",
                None,
            ),
            ("let a = 1;\nw[own()] = t(own);", Some("own")),
            ("let a = 1;\n(w[own()], n) = (t(own), 1);", Some("own")),
            ("(w[t(own)], n) = (own(), 1);", None),
            ("let a = 1;\nw[own()] += t(own);", Some("own")),
            ("w[t(own)] += own();", None),
            ("z[own()] += &u(t(own));", None),
            ("let a = 1;\nz[t(own)] += &u(own());", Some("own")),
            ("w[t(own)] = own();", None),
            ("h.values_mut().for_each(|_| {\nt(own); });", Some("own")),
            (
                "t(own); h.values_mut().for_each(|a| *a = 1);\nown();",
                Some("own"),
            ),
            (
                "h.values_mut().for_each(|_| {\nif c { t(own); return; } own(); });",
                Some("own"),
            ),
        ];
        for (body, refused) in cases {
            let source = format!(
                "fn t(mut a: impl FnMut() -> usize) -> usize {{ a() }} fn r(a: impl FnMut() -> usize) -> Option<u8> {{ None }} fn u(a: usize) -> String {{ a.to_string() }}
                fn f(c: bool, mut n: usize, o: Option<u8>, v: Vec<u8>, mut w: Vec<usize>, mut s: Vec<u8>, mut z: Vec<String>, mut h: std::collections::HashMap<u8, u8>) {{ let mut own = move || {{ n += 1; n }}; {body} }}"
            );
            let line = 2 + body.lines().count() - 1;
            let expected = refused.map(|name: &str| Error {
                line,
                reason: Reason::Meaning {
                    construct: "copy of a closure that changes what it captured",
                    name: name.to_string(),
                },
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_used_after_a_copy_with_closure_then_returns_whether_the_use_can_follow_the_body() {
        let local = LocalId(RandomState::new().hash_one("local") as usize);
        let of = Held::Local(local);
        let line = RandomState::new().hash_one("line") as usize;
        let cases = [
            (Capturing::AsUsed, Some((line, of))),
            (Capturing::ByMove, None),
        ];
        for (capturing, expected) in cases {
            let mut flow = Flow::default();
            let around = flow.enters_closure();
            flow.takes(Event::NewValue { of: local });
            flow.takes(Event::Copied { line, of });
            flow.returns();
            flow.leaves_closure(capturing, around);
            flow.takes(Event::Read { line, of });

            let found = flow.used_after_a_copy(Some, |local| vec![Held::Local(local)]);

            assert_eq!(found, expected, "{capturing:?}");
        }
    }
}
