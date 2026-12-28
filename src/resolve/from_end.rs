use crate::program::InTurn;
use crate::resolve::at_end::{AtEnd, AtEndOfAny, Passed};
use crate::resolve::unknowns::Way;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum FromEnd<B> {
    Never,
    Asked(B),
}

impl<B> FromEnd<B> {
    pub(crate) fn as_ref(&self) -> FromEnd<&B> {
        match self {
            FromEnd::Never => FromEnd::Never,
            FromEnd::Asked(back) => FromEnd::Asked(back),
        }
    }

    pub(crate) fn map<C>(self, step: impl FnOnce(B) -> C) -> FromEnd<C> {
        match self {
            FromEnd::Never => FromEnd::Never,
            FromEnd::Asked(back) => FromEnd::Asked(step(back)),
        }
    }

    pub(crate) fn and<C>(self, other: FromEnd<C>) -> FromEnd<(B, C)> {
        match (self, other) {
            (FromEnd::Asked(back), FromEnd::Asked(other)) => FromEnd::Asked((back, other)),
            (FromEnd::Never, _) | (_, FromEnd::Never) => FromEnd::Never,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Order {
    FromStart,
    FromEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum FromBothEnds {
    Alike,
    Unequal,
}

impl FromBothEnds {
    fn unequal_if(is_unequal: bool) -> Self {
        match is_unequal {
            true => FromBothEnds::Unequal,
            false => FromBothEnds::Alike,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Follows {
    pub(crate) at_end: AtEndOfAny,
    pub(crate) from_both_ends: FromBothEnds,
}

impl Follows {
    pub(crate) fn or(&self, other: &Self) -> Self {
        Follows {
            at_end: self.at_end.or(&other.at_end),
            from_both_ends: self.from_both_ends.max(other.from_both_ends),
        }
    }

    pub(crate) fn each(self, step: impl Fn(AtEnd) -> AtEnd) -> Self {
        Follows {
            at_end: self.at_end.each(step),
            ..self
        }
    }

    pub(crate) fn unequal_when_empty(self, from_start: &AtEndOfAny) -> Self {
        let is_heard = [from_start, &self.at_end].map(|end| end.any(AtEnd::is_heard_when_empty));
        Follows {
            from_both_ends: (self.from_both_ends)
                .max(FromBothEnds::unequal_if(is_heard.contains(&true))),
            ..self
        }
    }

    pub(crate) fn taken(self, from_start: &AtEndOfAny, count: Passed) -> Self {
        let after_end = self.after_end();
        let taken = self.unequal_when_empty(from_start);
        Follows {
            from_both_ends: taken.from_both_ends.max(after_end),
            at_end: taken.at_end.each(|at_end| at_end.taken_from_end(count)),
        }
    }

    pub(crate) fn spaced(self) -> Self {
        let after_end = self.after_end();
        Follows {
            from_both_ends: self.from_both_ends.max(after_end),
            at_end: self.at_end.each(AtEnd::spaced_from_end),
        }
    }

    pub(crate) fn zipped(self, right: Self, way: Way) -> Self {
        Follows {
            at_end: (self.at_end).with(&right.at_end, |left, right| {
                left.zipped_from_end(right, way)
            }),
            from_both_ends: self.from_both_ends.max(right.from_both_ends),
        }
    }

    pub(crate) fn chained(self, second: Self, second_from_start: &AtEndOfAny) -> Self {
        let second = second.unequal_when_empty(second_from_start);
        Follows {
            from_both_ends: self.of_both(&second),
            at_end: second.at_end.with(&self.at_end, AtEnd::chained_from_end),
        }
    }

    pub(crate) fn flattened(self, in_turn: InTurn, inner: Self) -> Self {
        let is_heard = self.at_end.any(AtEnd::is_heard_after_end);
        let of_both = self.of_both(&inner);
        Follows {
            from_both_ends: of_both.max(FromBothEnds::unequal_if(is_heard)),
            at_end: self.at_end.with(&inner.at_end, |source, inner| {
                source.flattened(in_turn, inner)
            }),
        }
    }

    fn of_both(&self, other: &Self) -> FromBothEnds {
        let after_end = self.after_end().max(other.after_end());
        let of_both = self.from_both_ends.max(other.from_both_ends);
        of_both.max(after_end)
    }

    fn after_end(&self) -> FromBothEnds {
        FromBothEnds::unequal_if(self.at_end.any(|at_end| !at_end.is_alike_after_end()))
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_asked_with_adapters_before_rev_then_returns_what_follows_for_the_end_it_starts_from() {
        let cases = [
            ("FLAT.rev()", true),
            ("v.iter().chain(FLAT)", false),
            ("v.iter().chain(FLAT).rev()", true),
            ("v.iter().chain(FLAT).rev().rev()", false),
            ("FLAT.chain(v)", true),
            ("FLAT.chain(v).rev()", false),
            ("FLAT.chain(v).rev().rev()", true),
            ("FLAT.map(|x| x).rev()", false),
            ("FLAT.rev().map(|x| x)", false),
            ("FLAT.chain(v).rev().chain(FLAT)", false),
            ("FLAT.chain(v).rev().chain(FLAT).rev()", true),
        ];
        for (iterator, is_refused) in cases {
            let iterator = iterator.replace("FLAT", "v.iter().flat_map(g)");
            let source = format!(
                "fn g(x: &u8) -> Vec<&u8> {{ vec![x] }}
                fn f(v: &[u8], n: usize) {{ {iterator}.take(n).chain(v).nth(1); }}"
            );
            let construct =
                "take that may give no values over a skip, take, flat_map or flatten before";
            let name = "nth".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = is_refused.then_some(Error { line: 2, reason });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{iterator}");
        }
    }

    #[test]
    fn when_resolve_with_asks_from_the_end_that_rust_answers_otherwise_then_returns_error_with_its_line()
     {
        let cases = [
            (
                "take or skip that may give no values and is asked by number from its end by",
                "rev",
                vec![
                    "S.take(0).take(1)\n.rev();",
                    "S.take(n).take(1)\n.rev();",
                    "S.take(n).enumerate().take(1)\n.rev();",
                    "S.take(n).skip(1).take(1)\n.rev();",
                    "S.zip(v).take(1).take(1)\n.rev();",
                    "S.take(n).take(1).zip(v)\n.rev();",
                    "v.iter().zip(S.take(n).take(1))\n.rev();",
                    "S.take(n).take(1).chain(v)\n.rev();",
                    "v.iter().chain(S.take(n).take(1))\n.rev();",
                    "v.iter().flat_map(|x| S.take(n).take(1))\n.rev();",
                ],
            ),
            (
                "take or skip that may give no values and is asked by number from its end by",
                "nth",
                vec![
                    "S.take(n).rev()\n.nth(0);",
                    "S.take(n).rev()\n.nth(1);",
                    "S.take(0).rev()\n.nth(0);",
                    "S.take(0).rev()\n.nth(1);",
                    "S.take(n).rev().chain(v)\n.nth(1);",
                    "S.take(n).enumerate().rev()\n.nth(1);",
                    "S.take(n).skip(1).rev()\n.nth(0);",
                    "S.take(n).skip(1).rev()\n.nth(1);",
                    "S.zip(v).take(2).rev()\n.nth(1);",
                    "S.step_by(2).take(2).rev()\n.nth(1);",
                    "S.rev().zip(v).rev().take(2).rev()\n.nth(1);",
                    "S.zip(v).rev().take(2).rev()\n.nth(1);",
                    "S.take(n).chain(v).rev()\n.nth(0);",
                    "v.iter().chain(S.take(n)).rev()\n.nth(0);",
                    "v.iter().chain(S.take(n)).rev()\n.nth(1);",
                    "v.iter().chain(S.take(2).skip(1)).rev()\n.nth(1);",
                    "v.iter().flat_map(|x| S.take(n)).rev()\n.nth(1);",
                    "v.iter().zip(S).take(2).rev()\n.nth(1);",
                    "let mut i = if n > 1 { S.take(3) } else { S.take(0) }; i\n.rev().nth(1);",
                    "let mut i = if n > 1 { S.take(0) } else { S.take(3) }.rev(); i\n.nth(1);",
                    "let mut i = if n > 1 { S.take(2) } else { S.take(3) }.rev(); i\n.nth(1);",
                    "let i = if n > 1 { S.take(0) } else { S.take(3) }; i\n.rev().nth(1);",
                ],
            ),
            (
                "take or skip that may give no values and is asked by number from its end by",
                "skip",
                vec![
                    "S.take(n).rev()\n.skip(1).next();",
                    "let mut i = S.take(1).rev(); i.next(); i\n.skip(2).next();",
                    "let mut i = if n > 1 { S.take(2) } else { S.take(3) }.rev(); i.next(); i\n.skip(1).next();",
                ],
            ),
            (
                "take from the end over a reversed zip or step_by that is asked at its end by",
                "count",
                vec![
                    "S.zip(v).rev().take(2).rev()\n.count();",
                    "S.step_by(2).rev().take(2).rev()\n.count();",
                    "S.zip(v).rev().take(2).rev().take(2)\n.count();",
                ],
            ),
            (
                "take from the end over a reversed zip or step_by that is asked at its end by",
                "next_back",
                vec![
                    "S.zip(v).rev().take(2).filter(|x| true)\n.next_back();",
                    "S.zip(v).rev().take(n).filter_map(|x| v.first())\n.next_back();",
                    "S.zip(v).rev().take(2).filter(|x| true).map(|x| x)\n.next_back();",
                    "(0..n).inspect(|x| {}).zip(0..2).rev().take(1).filter(|x| true)\n.next_back();",
                ],
            ),
            (
                "take from the end over a reversed zip or step_by that is asked at its end by",
                "last",
                vec!["S.zip(v).rev().take(2).rev()\n.last();"],
            ),
            (
                "take from the end over a reversed zip or step_by that is asked at its end by",
                "fold",
                vec!["S.zip(v).rev().take(2).rev()\n.fold(0, |a, b| a);"],
            ),
            (
                "zip or map_while that is asked at its end twice by",
                "rev",
                vec!["v.iter().zip(v).chain(S.zip(v).rev())\n.rev();"],
            ),
            (
                "take or skip that may give no values and is asked by number from its end by",
                "count",
                vec![
                    "S.take(n).rev().take(2)\n.count();",
                    "let mut i = S.take(1).rev(); i.next(); i\n.take(2).count();",
                ],
            ),
            (
                "closure before a skip or zip inside a zip before",
                "rev",
                vec![
                    "v.iter().map(|x| x).zip(v).zip(v)\n.rev();",
                    "v.iter().zip(v.iter().map(|x| x)).zip(v)\n.rev();",
                    "v.iter().zip(v.iter().map(|x| x).skip(1))\n.rev();",
                    "v.iter().zip(v.iter().map(|x| x)).enumerate().map(|x| x).zip(v)\n.rev();",
                    "v.iter().zip(v.iter().zip(v.iter().map(|x| x))).filter(|x| true)\n.rev();",
                    "v.iter().map(|x| x).skip(1).zip(v)\n.rev();",
                    "v.iter().zip(v.iter().map(|x| x).skip(1)).inspect(|x| {}).zip(v)\n.rev();",
                    "v.iter().zip(v.iter().zip(v.iter().map(|x| x).skip(1)).inspect(|x| {}))\n.rev();",
                ],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "rev",
                vec![
                    "let mut i = S.zip(v).take(3); i.next(); i\n.rev();",
                    "let mut i = S.zip(v).rev().flat_map(|x| v); i.by_ref()\n.rev();",
                    "let mut i = S.zip(v).take(3); for x in &mut i {} i\n.rev();",
                    "let mut i = S.zip(v).take(3); (&mut i)\n.rev();",
                    "let mut i = S.take(3).step_by(2); (&mut i)\n.rev();",
                    "let mut i = S.zip(v).take(3).enumerate().step_by(2); (&mut i)\n.rev();",
                    "let mut i = S.zip(v).take(3).rev(); i.next(); i\n.rev();",
                    "let mut i = S.zip(v).take(3).rev().rev(); i.by_ref()\n.rev();",
                    "let mut i = v.iter().chain(S.skip(1)); i.by_ref()\n.rev();",
                    "let mut i = v.iter().chain(S.zip(v).map(|x| x.1)); i.by_ref()\n.rev();",
                    "let mut i = S.take(n).chain(v); i.by_ref()\n.rev();",
                    "let mut i = S.take(2).chain(v); i.by_ref()\n.rev();",
                    "let mut i = v.iter().flat_map(|x| S.take(n)); i.by_ref()\n.rev();",
                    "let mut i = S.skip(1).take(3); i.by_ref()\n.rev();",
                    "let mut i = S.zip(v).skip(1).take(3); i.by_ref()\n.rev();",
                    "let mut i = S.take(2).take(3); i.by_ref()\n.rev();",
                    "let mut i = S.zip(v).take(3).zip(v); i.by_ref()\n.rev();",
                    "let mut i = v.iter().zip(S.zip(v).take(3)); i.by_ref()\n.rev();",
                    "let mut i = S.zip(v).take(3); if n > 1 { i = S.zip(v).take(4); } i.next(); i\n.rev();",
                    "let mut i = std::env::args().inspect(|x| {}).skip(1).flat_map(|x| vec![1]); i.by_ref()\n.rev();",
                    "let mut i = S.take(0).chain(v); i.by_ref()\n.rev();",
                    "let mut i = v.iter().chain(v.iter().chain(S.skip(1))); i.by_ref()\n.rev();",
                    "let mut i = v.iter().chain(S.skip(1).chain(v)); i.by_ref()\n.rev();",
                    "let mut i = v.iter().chain(v.iter().flat_map(|x| S.skip(1))); i.by_ref()\n.rev();",
                    "let mut i = v.iter().chain(S.skip(1).flat_map(|x| v)); i.by_ref()\n.rev();",
                    "let mut i = S.skip(1).rev().take(3); i.by_ref()\n.rev();",
                    "let mut i = S.zip(v).take(3).filter(|x| true).inspect(|x| {}); i.by_ref()\n.rev();",
                ],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "next_back",
                vec![
                    "let mut i = S.zip(v).take(3); i.next(); i\n.next_back();",
                    "let mut i = v.iter().chain(S.skip(1)); i.nth(1); i\n.next_back();",
                    "let mut i = v.iter().chain(S.skip(1)); i.any(|x| true); i\n.next_back();",
                    "let mut i = S.zip(v).take(3); i.by_ref()\n.next_back();",
                    "let mut i = S.zip(v).take(3); (&mut i)\n.next_back();",
                    "let mut i = S.zip(v).take(3); let a = &mut i; a\n.next_back();",
                    "let mut i = S.zip(v).take(3); if n > 1 { i.next(); } i\n.next_back();",
                    "let mut i = S.zip(v).take(3); while i.next().is_some() {} i\n.next_back();",
                    "let mut i = S.zip(v).take(3).rev(); i.next(); i\n.next_back();",
                ],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "nth_back",
                vec![
                    "let mut i = v.iter().chain(S.skip(1)); i.next(); i\n.nth_back(1);",
                    "let mut i = v.iter().chain(S.skip(1)); i.by_ref()\n.nth_back(0);",
                ],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "rfind",
                vec![
                    "let mut i = v.iter().chain(S.skip(1)); i.next(); i\n.rfind(|x| true);",
                    "let mut i = v.iter().chain(S.skip(1)); i.by_ref()\n.rfind(|x| true);",
                ],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "rposition",
                vec![
                    "let mut i = S.skip(1).take(3); i.next(); i\n.rposition(|x| true);",
                    "let mut i = S.skip(1).take(3); i.by_ref()\n.rposition(|x| true);",
                ],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "rfold",
                vec![
                    "let mut i = v.iter().chain(S.skip(1)); i.next(); i\n.rfold(0, |a, x| a);",
                    "let mut i = v.iter().chain(S.skip(1)); i.by_ref()\n.rfold(0, |a, x| a);",
                ],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "next",
                vec![
                    "let mut i = S.zip(v).take(3); i.next_back(); i\n.next();",
                    "let mut i = v.iter().chain(S.skip(1)); i.nth_back(1); i\n.next();",
                    "let mut i = v.iter().chain(S.skip(1)); i.rfind(|x| true); i\n.next();",
                    "let mut i = S.skip(1).take(3); i.rposition(|x| true); i\n.next();",
                    "let mut i = S.zip(v).take(3); loop { i.next_back(); i\n.next(); }",
                    "let mut i = S.zip(v).take(3); if n > 1 { i.next_back(); } i\n.next();",
                    "let mut i = S.zip(v).take(3); while i.next_back().is_some() {} i\n.next();",
                    "let mut i = S.zip(v).take(3); let mut g = || { i.next_back(); }; g(); i\n.next();",
                    "let mut i = S.zip(v).take(3).rev(); i.next_back(); i\n.next();",
                ],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "nth",
                vec!["let mut i = v.iter().chain(S.skip(1)); i.next_back(); i\n.nth(1);"],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "position",
                vec![
                    "let mut i = v.iter().chain(S.skip(1)); i.next_back(); i\n.position(|x| true);",
                ],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "map",
                vec!["let mut i = S.zip(v).take(3); i.next_back(); i\n.map(|x| x);"],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "for",
                vec!["let mut i = S.zip(v).take(3); i.next_back(); for x in\ni {}"],
            ),
            (
                "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
                "extend",
                vec![
                    "let mut i = S.zip(v).take(3); let mut w = Vec::new(); i.next_back(); w\n.extend(i);",
                ],
            ),
            (
                "take or skip that may give no values and is asked by number from its end by",
                "nth_back",
                vec![
                    "S.take(n)\n.nth_back(0);",
                    "S.take(n)\n.nth_back(1);",
                    "S.take(0)\n.nth_back(0);",
                    "S.zip(v).take(2)\n.nth_back(1);",
                    "S.take(n).step_by(1)\n.nth_back(0);",
                    "let mut i = S.take(n); i\n.nth_back(1);",
                ],
            ),
            (
                "take or skip that may give no values and is asked by number from its end by",
                "step_by",
                vec!["S.take(1).rev()\n.step_by(2);"],
            ),
            (
                "take or skip that may give no values and is asked by number from its end by",
                "next_back",
                vec![
                    "S.take(n).take(1)\n.next_back();",
                    "S.take(n).step_by(2)\n.next_back();",
                    "S.zip(v).take(2).step_by(2)\n.next_back();",
                ],
            ),
            (
                "take or skip that may give no values and is asked by number from its end by",
                "rfind",
                vec!["S.take(n).take(1)\n.rfind(|x| true);"],
            ),
            (
                "take or skip that may give no values and is asked by number from its end by",
                "rposition",
                vec!["S.take(n).take(1)\n.rposition(|x| true);"],
            ),
            (
                "take or skip that may give no values and is asked by number from its end by",
                "rfold",
                vec!["S.take(n).take(1)\n.rfold(0, |a, x| a);"],
            ),
            (
                "closure before a skip or zip inside a zip before",
                "next_back",
                vec![
                    "v.iter().map(|x| x).zip(v).zip(v)\n.next_back();",
                    "let mut i = v.iter().map(|x| x).skip(1).zip(v); i\n.next_back();",
                ],
            ),
            (
                "closure before a skip or zip inside a zip before",
                "nth_back",
                vec![
                    "v.iter().map(|x| x).zip(v).zip(v)\n.nth_back(0);",
                    "let mut i = v.iter().map(|x| x).skip(1).zip(v); i\n.nth_back(0);",
                ],
            ),
            (
                "closure before a skip or zip inside a zip before",
                "rfind",
                vec![
                    "v.iter().map(|x| x).zip(v).zip(v)\n.rfind(|x| true);",
                    "let mut i = v.iter().map(|x| x).skip(1).zip(v); i\n.rfind(|x| true);",
                ],
            ),
            (
                "closure before a skip or zip inside a zip before",
                "rposition",
                vec![
                    "v.iter().map(|x| x).zip(v).zip(v)\n.rposition(|x| true);",
                    "let mut i = v.iter().map(|x| x).skip(1).zip(v); i\n.rposition(|x| true);",
                ],
            ),
            (
                "closure before a skip or zip inside a zip before",
                "rfold",
                vec![
                    "v.iter().map(|x| x).zip(v).zip(v)\n.rfold(0, |a, x| a);",
                    "let mut i = v.iter().map(|x| x).skip(1).zip(v); i\n.rfold(0, |a, x| a);",
                ],
            ),
        ];
        for (construct, name, asks) in cases {
            for asks in asks {
                let asks = asks.replace("S", "v.iter().inspect(|x| {})");
                let source = format!("fn f(v: &Vec<u8>, c: Vec<Vec<u8>>, n: usize) {{ {asks} }}");

                let name = name.to_string();
                let expected = Error {
                    line: 2,
                    reason: Reason::Meaning { construct, name },
                };
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), Some(expected), "{asks}");
            }
        }
    }

    #[test]
    fn when_resolve_with_asks_from_the_end_that_rust_answers_alike_then_returns_program() {
        let cases = [
            "S.enumerate().rev().nth(n);",
            "S.zip(S).rev().nth(n);",
            "S.step_by(2).rev().nth(n);",
            "S.step_by(2).take(2).rev().next();",
            "S.step_by(2).rev().rev().take(2).count();",
            "v.iter().step_by(2).rev().take(2).rev().count();",
            "S.take(2).step_by(2).rev();",
            "S.take(2).step_by(1).rev().nth(2);",
            "let mut i = S.step_by(2).flat_map(|x| vec![x]); i.by_ref().rev();",
            "let mut i = v.iter().take(3).step_by(2); i.by_ref().rev();",
            "S.zip(S).rev().skip(n).count();",
            "S.zip(S).rev().skip(1).take(n).count();",
            "S.skip(n).rev().nth(n);",
            "S.skip(n).rev().chain(S.skip(1)).nth(0);",
            "S.skip(n).take(2).rev().next();",
            "v.iter().skip(n).take(n).rev().skip(n).take(n).count();",
            "v.iter().take(n).take(n).rev();",
            "v.iter().zip(v).take(n).take(n).rev();",
            "S.take(1).take(1).rev();",
            "S.take(n).map(|x| x).take(1).rev();",
            "S.take(n).zip(v).take(1).rev();",
            "S.skip(1).take(1).rev();",
            "S.skip(n).take(1).take(1).rev();",
            "S.take(n).rev().next();",
            "S.take(n).rev().count();",
            "S.take(n).rev().last();",
            "S.take(n).rev().skip(0).next();",
            "S.take(2).rev().nth(0);",
            "S.take(2).rev().nth(1);",
            "S.take(2).rev().nth(n);",
            "S.take(1).rev().nth(n);",
            "S.take(2).rev().skip(2).chain(v).nth(1);",
            "S.take(2).rev().chain(v).nth(1);",
            "S.take(2).rev().chain(v).nth(0);",
            "v.iter().take(n).rev().nth(n);",
            "S.take(n).map(|x| x).rev().nth(1);",
            "S.take(n).zip(v).rev().nth(1);",
            "v.iter().take(n).zip(S).rev().nth(1);",
            "S.zip(v).take(2).rev().nth(0);",
            "S.zip(v).take(2).rev().last();",
            "S.zip(v).take(2).rev().take(1).count();",
            "v.iter().zip(v).take(2).rev().nth(1);",
            "S.skip(1).take(2).rev().nth(1);",
            "S.zip(v).rev().take(2).rev().next();",
            "S.zip(v).rev().take(2).next_back();",
            "S.zip(v).rev().take(2).filter(|x| true).count();",
            "S.zip(v).rev().filter(|x| true).next_back();",
            "S.zip(v).take(2).filter(|x| true).next_back();",
            "v.iter().zip(v).rev().take(2).filter(|x| true).next_back();",
            "S.take(n).filter(|x| true).next_back();",
            "v.iter().zip(v).rev().take(2).rev().count();",
            "S.zip(v).rev().chain(S.zip(v)).rev().next();",
            "v.iter().zip(v).chain(S.zip(v)).rev();",
            "S.zip(v).rev().chain(v.iter().zip(v)).rev();",
            "v.iter().zip(S).chain(v.iter().zip(S).rev()).rev();",
            "v.iter().zip(v).chain(v.iter().zip(v).rev()).rev();",
            "v.iter().chain(S.skip(1)).rev();",
            "v.iter().chain(S.take(n)).rev();",
            "v.iter().chain(S.take(2)).rev().nth(1);",
            "v.iter().map(|x| v).take(n).flatten().rev().nth(1);",
            "S.skip(1).flat_map(|x| v).rev().nth(1);",
            "S.zip(v).flat_map(|x| v).rev().nth(1);",
            "S.zip(v).rev().flat_map(|x| v).rev().nth(1);",
            "v.iter().flat_map(|x| S.take(2)).rev().nth(1);",
            "v.iter().flat_map(|x| S.take(n)).rev().count();",
            "S.take(n).filter(|x| true).rev().nth(1);",
            "S.take(n).rev().rev().nth(1);",
            "S.skip(1).zip(v).rev();",
            "v.iter().zip(v).zip(v.iter().map(|x| x)).rev();",
            "v.iter().zip(v.iter().map(|x| x)).rev();",
            "v.iter().map(|x| x).skip(1).inspect(|x| {}).zip(v).rev();",
            "v.iter().map(|x| x).enumerate().zip(v).rev();",
            "v.iter().zip(v).map(|x| x).zip(v).rev();",
            "v.iter().zip(v.iter().map(|x| x)).inspect(|x| {}).zip(v).rev();",
            "v.iter().zip(v.iter().map(|x| x)).filter(|x| true).rev();",
            "c.iter().cloned().skip(1).zip(v).rev();",
            "c.iter().zip(c.iter().cloned().skip(1)).rev();",
            "c.iter().zip(c.iter().skip(1)).rev();",
            "v.iter().cloned().skip(1).zip(v).rev();",
            "v.iter().zip(v.iter().cloned().skip(1)).rev();",
            "S.zip(v).skip(1).take(2).rev().nth(1);",
            "S.zip(v).rev().skip(1).take(2).rev().count();",
            "v.iter().map(|x| x).zip(v).take(2).rev().nth(1);",
            "v.iter().rev().zip(v.iter().zip(v.iter().map(|x| x)).inspect(|x| {}).rev()).next();",
            "let mut i = S.skip(1).chain(v); i.by_ref().rev();",
            "let mut i = S.zip(v).map(|x| x.1).chain(v); i.by_ref().rev();",
            "let mut i = S.zip(v).flat_map(|x| v); i.by_ref().rev();",
            "let mut i = S.skip(1).flat_map(|x| v); i.by_ref().rev();",
            "let mut i = S.take(n).flat_map(|x| v); i.by_ref().rev();",
            "let mut i = v.iter().flat_map(|x| S.zip(v)); i.by_ref().rev();",
            "let mut i = v.iter().flat_map(|x| S.skip(1)); i.by_ref().rev();",
            "let mut i = S.map(|x| v).skip(1).flatten(); i.by_ref().rev();",
            "let mut i = v.iter().flat_map(|x| S); i.by_ref().rev();",
            "let mut i = v.iter().flat_map(|x| S.enumerate()); i.by_ref().rev();",
            "let mut i = S.take(3); i.by_ref().rev();",
            "let mut i = S.skip(3); i.by_ref().rev();",
            "let mut i = S.enumerate(); i.by_ref().rev();",
            "let mut i = S.zip(v); i.by_ref().rev();",
            "let mut i = S.zip(v).enumerate().skip(1).map(|x| x); i.by_ref().rev();",
            "let mut i = S.enumerate().take(3); i.by_ref().rev();",
            "let mut i = v.iter().zip(v).take(3); i.next(); i.rev();",
            "let mut i = v.iter().skip(1).take(3).chain(v); i.next(); i.rev();",
            "let i = S.zip(v).take(3); i.rev();",
            "let mut i = v.iter().take(1).rev(); i.next(); i.skip(2).next();",
            "let mut i = std::env::args().inspect(|x| {}).flat_map(|x| vec![1]); i.by_ref().rev();",
            "let mut i = std::env::args().zip(v).flat_map(|x| vec![1]); i.by_ref().rev();",
            "let mut i = std::env::args().map(|x| 1).chain(S.map(|x| 1)); i.by_ref().rev();",
            "let mut i = std::env::args().inspect(|x| {}).zip(v).rev().flat_map(|x| vec![1]); i.by_ref().rev();",
            "S.zip(v).take(3).next_back();",
            "S.zip(v).take(3).nth_back(0);",
            "S.zip(v).take(3).rfind(|x| true);",
            "S.zip(v).take(3).rposition(|x| true);",
            "S.zip(v).take(3).rfold(0, |a, x| a);",
            "S.take(2).nth_back(n);",
            "S.zip(v).skip(1).rposition(|x| true);",
            "let mut i = S.zip(v).take(3); i.next_back(); i.next_back();",
            "let mut i = S.zip(v).take(3); while i.next_back().is_some() {}",
            "let mut i = v.iter().chain(S.skip(1)); i.next_back(); i.nth_back(0); i.rfind(|x| true);",
            "let mut i = S.zip(v).take(3); i.rposition(|x| true); i.rfold(0, |a, x| a);",
            "let mut i = v.iter().zip(v).take(3); if n > 1 { i.next(); } else { i.next_back(); }",
            "let mut i = S.zip(v); while i.next().is_some() && i.next_back().is_some() {}",
            "let mut i = v.iter().zip(v).take(3); i.next(); i.next_back(); i.by_ref().next_back();",
            "let mut i = v.iter(); let a = &mut i; a.next_back(); a.nth_back(1); i.rfold(0, |a, x| a);",
            "let mut i = v.iter(); let mut w: Vec<u8> = Vec::new(); i.next_back(); w.extend(i);",
        ];
        for asks in cases {
            let asks = asks.replace("S", "v.iter().inspect(|x| {})");
            let source = format!("fn f(v: &Vec<u8>, c: Vec<Vec<u8>>, n: usize) {{ {asks} }}");
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), None, "{asks}");
        }
    }
}
