use std::collections::BTreeSet;

use crate::primitive::{Integer, Sign};
use crate::program::{Kind, Type};
use crate::resolve::unknowns::{Inferred, Slot, Solution, Value, Way};

const LOW: u128 = 1 << 62;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Start {
    Low(Slot),
    Anywhere,
}

impl Start {
    pub(crate) fn of<T, I>(start: &Kind<T, I>, ty: Slot) -> Self {
        match start {
            Kind::Integer {
                sign: Sign::Negative,
                ..
            }
            | Kind::Integer {
                magnitude: ..=LOW, ..
            } => Start::Low(ty),
            _ => Start::Anywhere,
        }
    }

    pub(crate) fn reaches_the_largest(self, solution: &Solution) -> bool {
        let Start::Low(ty) = self else {
            return true;
        };
        let ty = solution.ty(Inferred::Value(Value::Open(ty)));
        !matches!(
            ty,
            Type::Integer(Integer::I64 | Integer::U64 | Integer::Isize | Integer::Usize)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Ends {
    AtSomePoint,
    Never,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Unending {
    asked: BTreeSet<Start>,
    asked_at_end: BTreeSet<Start>,
    asked_less: BTreeSet<Start>,
    ends: Ends,
}

impl Unending {
    pub(crate) const NOTHING: Self = Unending {
        asked: BTreeSet::new(),
        asked_at_end: BTreeSet::new(),
        asked_less: BTreeSet::new(),
        ends: Ends::AtSomePoint,
    };

    pub(crate) fn from(start: Start) -> Self {
        Unending {
            asked: BTreeSet::from([start]),
            ends: Ends::Never,
            ..Unending::NOTHING
        }
    }

    pub(crate) fn ends(&self) -> Ends {
        self.ends
    }

    pub(crate) fn has_starts(&self) -> bool {
        !self.asked.is_empty()
    }

    pub(crate) fn asked_less(&self) -> &BTreeSet<Start> {
        &self.asked_less
    }

    pub(crate) fn or(&self, other: &Self) -> Self {
        Unending {
            asked: &self.asked | &other.asked,
            asked_at_end: &self.asked_at_end | &other.asked_at_end,
            asked_less: &self.asked_less | &other.asked_less,
            ends: self.ends,
        }
    }

    pub(crate) fn searched(self) -> Self {
        let ends = Ends::AtSomePoint;
        Unending { ends, ..self }
    }

    pub(crate) fn lent(self) -> Self {
        let asked_less = BTreeSet::new();
        Unending { asked_less, ..self }
    }

    pub(crate) fn cut_short(self) -> Self {
        self.searched().lent()
    }

    pub(crate) fn chained(&self, second: &Self) -> Self {
        let ends = match (self.ends, second.ends) {
            (Ends::Never, _) | (_, Ends::Never) => Ends::Never,
            (Ends::AtSomePoint, Ends::AtSomePoint) => Ends::AtSomePoint,
        };
        Unending {
            ends,
            ..self.or(second)
        }
    }

    pub(crate) fn zipped(&self, right: &Self, way: Way) -> Self {
        let ends = match (self.ends, right.ends) {
            (Ends::AtSomePoint, _) | (_, Ends::AtSomePoint) => Ends::AtSomePoint,
            (Ends::Never, Ends::Never) => Ends::Never,
        };
        let asked_at_end = match right.ends {
            Ends::Never => self.asked_at_end.clone(),
            Ends::AtSomePoint => &self.asked | &right.asked_at_end,
        };
        let asked_less = match way {
            Way::Stepped => BTreeSet::new(),
            Way::Borrowed
            | Way::Reversed
            | Way::Taken
            | Way::Chained
            | Way::Spaced
            | Way::Ranged
            | Way::Owned
            | Way::ByIndex => asked_at_end.clone(),
        };
        Unending {
            asked: &self.asked | &right.asked,
            asked_at_end,
            asked_less,
            ends,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_resolve_with_zip_of_a_range_without_an_end_then_returns_error_if_rust_asks_it_once_less()
     {
        let asked_less = "range without an end in a zip that is asked one time less by";
        for (chain, name) in [
            ("R.zip(v)\n.map(|x| x.0).sum::<u8>();", Some("sum")),
            ("R.zip(v)\n.map(|x| x.0).product::<u8>();", Some("product")),
            ("R.zip(v)\n.count();", Some("count")),
            ("R.zip(v)\n.last();", Some("last")),
            ("R.zip(v)\n.map(|x| x.0).min();", Some("min")),
            ("R.zip(v)\n.map(|x| x.0).max();", Some("max")),
            ("R.zip(v)\n.min_by_key(|x| x.0);", Some("min_by_key")),
            ("R.zip(v)\n.max_by_key(|x| x.0);", Some("max_by_key")),
            ("R.zip(v)\n.fold(0, |y, x| y);", Some("fold")),
            ("R.zip(v)\n.for_each(|x| {});", Some("for_each")),
            ("R.zip(v)\n.collect::<Vec<_>>();", Some("collect")),
            (
                "R.zip(v)\n.map(|x| 'a').collect::<String>();",
                Some("collect"),
            ),
            (
                "R.zip(v)\n.map(|x| x.0.to_string()).collect::<String>();",
                Some("collect"),
            ),
            (
                "R.zip(v).filter(|x| true)\n.map(|x| 'a').collect::<String>();",
                Some("collect"),
            ),
            ("R.zip(v)\n.collect::<HashMap<_, _>>();", Some("collect")),
            ("R.zip(v)\n.collect::<HashSet<_>>();", Some("collect")),
            (
                "R.zip(v).map(|x| Some(x)).collect::<Option<HashSet<_>>>();",
                None,
            ),
            ("w.extend(\nR.zip(v).map(|x| x.0));", Some("extend")),
            ("s.extend(\nR.zip(v).map(|x| x.0));", Some("extend")),
            ("t.extend(\nR.zip(v).map(|x| 'a'));", Some("extend")),
            (
                "t.extend(\nR.zip(v).filter(|x| true).map(|x| 'a'));",
                Some("extend"),
            ),
            ("R.zip(v).map(|x| Some(x.0)).sum::<Option<u8>>();", None),
            ("R.zip(v).map(|x| Some(x.0)).product::<Option<u8>>();", None),
            (
                "R.zip(v).map(|x| Some(x)).collect::<Option<Vec<_>>>();",
                None,
            ),
            ("R.zip(v).map(|x| Some(())).collect::<Option<()>>();", None),
            (
                "R.zip(v).map(|x| Some('a')).collect::<Option<String>>();",
                None,
            ),
            ("for x in R.zip(v) {}", None),
            ("R.step_by(2).zip(v)\n.count();", None),
            ("R.zip(v).step_by(2)\n.count();", None),
            ("R.zip(v).next();", None),
            ("R.zip(v).nth(1);", None),
            ("R.zip(v).any(|x| true);", None),
            ("R.zip(v).all(|x| true);", None),
            ("R.zip(v).find(|x| true);", None),
            ("R.zip(v).find_map(|x| Some(x));", None),
            ("R.zip(v).position(|x| true);", None),
        ] {
            let chain = chain.replace('R', "(a..)");
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn f(a: u8, v: &[u8], w: &mut Vec<u8>, t: &mut String, s: &mut HashSet<u8>) {{ {chain} }}"
            );
            let expected = name.map(|name| {
                let (construct, name) = (asked_less, name.to_string());
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}");
        }
    }

    #[test]
    fn when_resolve_with_adapters_around_a_zip_then_returns_error_if_rust_asks_a_range_once_less() {
        let asked_less = "range without an end in a zip that is asked one time less by";
        for (chain, refused) in [
            ("Z", ["count", "collect"].as_slice()),
            ("v.iter().zip(R)", &[]),
            ("v.iter().map(|x| x).zip(R)", &[]),
            ("R.zip(s.chars())", &[]),
            ("R.filter(|x| true).zip(v)", &[]),
            ("R.take_while(|x| true).zip(v)", &[]),
            ("R.map_while(|x| Some(x)).zip(v)", &[]),
            ("R.skip(2).zip(v)", &[]),
            ("R.take(5)", &[]),
            ("Z.filter(|x| true)", &["count"]),
            ("Z.filter_map(|x| Some(x))", &["count"]),
            ("Z.skip_while(|x| false)", &["count"]),
            ("Z.inspect(|x| {})", &["count"]),
            ("Z.skip(1)", &["count"]),
            ("Z.take_while(|x| true)", &[]),
            ("Z.map_while(|x| Some(x))", &[]),
            ("Z.take(4)", &[]),
            ("Z.enumerate()", &["count", "collect"]),
            ("Z.map(|x| x)", &["count", "collect"]),
            (
                "Z.map(|x| x.0).chain(v.iter().copied())",
                &["count", "collect"],
            ),
            (
                "v.iter().copied().chain(Z.map(|x| x.0))",
                &["count", "collect"],
            ),
            ("v.iter().flat_map(move |x| Z)", &["count"]),
            ("Z.flat_map(|x| vec![x])", &["count"]),
            ("Z.zip(v)", &["count", "collect"]),
            ("v.iter().zip(Z)", &["count", "collect"]),
            ("Z.zip(R)", &["count", "collect"]),
            ("v.iter().zip(R.zip(R))", &[]),
            ("R.zip(v.iter().zip(R))", &["count", "collect"]),
            ("R.zip(v.iter().rev())", &["count", "collect"]),
            ("R.zip(v.iter().by_ref())", &["count", "collect"]),
            ("R.take(5).zip(v)", &["count", "collect"]),
            ("v.iter().copied().chain(R).zip(v)", &["count", "collect"]),
            ("Z.take(9).zip(v)", &["count", "collect"]),
            ("v.iter().zip(Z.take(9))", &["count", "collect"]),
            ("v.iter().zip(R).zip(v)", &["count", "collect"]),
            (
                "v.iter().zip(v.iter().copied().chain(Z.map(|x| x.0)))",
                &["count", "collect"],
            ),
            ("v.iter().zip(Z.map(|x| x.0).chain(R))", &[]),
            (
                "v.iter().zip(Z.map(|x| x.0).chain(v.iter().copied()))",
                &["count", "collect"],
            ),
            (
                "R.take(2).chain(v.iter().copied()).zip(v)",
                &["count", "collect"],
            ),
        ] {
            let chain = chain.replace('Z', "R.zip(v)").replace('R', "(a..)");
            for consumer in ["count", "collect"] {
                let ask = match consumer {
                    "collect" => "collect::<Vec<_>>()",
                    _ => "count()",
                };
                let source = format!("fn f(a: u8, v: &[u8], s: &str) {{ {chain}\n.{ask}; }}");
                let expected = refused.contains(&consumer).then(|| {
                    let (construct, name) = (asked_less, consumer.to_string());
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 2, reason }
                });
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), expected, "{chain} {consumer}");
            }
        }
    }

    #[test]
    fn when_resolve_with_range_that_is_asked_at_the_end_of_a_zip_then_returns_error_if_twice() {
        for (chain, is_refused) in [
            ("(a..).zip(v)", true),
            ("(a..).take(3).zip(v)", true),
            ("v.iter().zip((a..).zip(v))", true),
            ("v.iter().zip(a..)", false),
            ("v.iter().map(|x| x).zip(a..)", false),
        ] {
            let source =
                format!("fn f(a: u8, v: &[u8]) {{ {chain}.flat_map(|x| vec![x])\n.nth(0); }}");
            let expected = is_refused.then(|| {
                let construct = "zip or map_while that is asked at its end twice by";
                let name = "nth".to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}");
        }
    }

    #[test]
    fn when_resolve_with_literal_start_then_returns_program_only_if_its_type_has_64_bits() {
        let asked_less = "range without an end in a zip that is asked one time less by";
        for (start, is_refused) in [
            ("1u64", false),
            ("1usize", false),
            ("1i64", false),
            ("1isize", false),
            ("-1i64", false),
            ("4611686018427387904u64", false),
            ("4611686018427387905u64", true),
            ("1u32", true),
            ("1i32", true),
            ("1i8", true),
            ("1", true),
            ("'a'", true),
            ("n", true),
            ("{ g(); 1u64 }", true),
            ("u64::MIN", true),
        ] {
            let source =
                format!("fn g() {{}} fn f(n: u64, v: &[u8]) {{ ({start}..).zip(v)\n.count(); }}");
            let expected = is_refused.then(|| {
                let (construct, name) = (asked_less, "count".to_string());
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{start}");
        }
    }

    #[test]
    fn when_resolve_with_type_that_is_settled_later_then_returns_what_follows_from_it() {
        for (argument, is_refused) in [("u32", true), ("u64", false)] {
            let source = format!(
                "fn g(a: Vec<({argument}, &u8)>) {{}}
                fn f(v: &[u8]) {{ let b = (1..).zip(v).collect(); g(b); }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.is_err(), is_refused, "{argument}");
        }
    }

    #[test]
    fn when_resolve_with_iterator_from_several_places_then_returns_error_if_any_asks_once_less() {
        let asked_less = "range without an end in a zip that is asked one time less by";
        for (body, is_refused) in [
            ("let i = if c { GOOD } else { BAD };\ni.count();", true),
            ("let i = if c { BAD } else { GOOD };\ni.count();", true),
            ("let i = match n { 0 => GOOD, _ => BAD };\ni.count();", true),
            ("let mut i = GOOD; if c { i = BAD; }\ni.count();", true),
            ("let mut i = BAD; if c { i = GOOD; }\ni.count();", true),
            (
                "let mut i = GOOD; loop { let j = i; i = BAD;\nj.count(); }",
                true,
            ),
            (
                "let mut i = GOOD; let mut j = GOOD; loop { let k = i; i = j; j = BAD;\nk.count(); }",
                true,
            ),
            ("let i = if c { GOOD } else { GOOD };\ni.count();", false),
            ("let mut i = GOOD; if c { i = BAD; }\ni.next();", false),
            ("let mut i = BAD;\ni.by_ref().count();", false),
        ] {
            let body = body.replace("GOOD", "(1u64..).zip(v)");
            let body = body.replace("BAD", "(n..).zip(v)");
            let source = format!("fn f(n: u64, c: bool, v: &[u8]) {{ {body} }}");
            let expected = is_refused.then(|| {
                let (construct, name) = (asked_less, "count".to_string());
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_values_that_never_end_then_returns_error_where_they_are_kept() {
        for (chain, is_refused) in [
            ("R", true),
            ("R.map(|x| x)", true),
            ("R.map(|x| x).by_ref().map(|x| x)", true),
            ("R.enumerate()", true),
            ("R.inspect(|x| {})", true),
            ("R.skip(1)", true),
            ("R.zip(R)", true),
            ("R.chain(R)", true),
            ("R.chain(v.iter().copied())", true),
            ("v.iter().copied().chain(R)", true),
            ("v.iter().flat_map(|x| R.map(|y| y))", true),
            ("(if v.len() > 1 { R.skip(1) } else { R.skip(2) })", true),
            ("R.take(3)", false),
            ("R.take_while(|x| *x < 9)", false),
            ("R.map_while(|x| Some(x))", false),
            ("R.filter(|x| true)", false),
            ("R.filter_map(|x| Some(x))", false),
            ("R.skip_while(|x| true)", false),
            ("R.flat_map(|x| vec![x])", false),
            ("R.zip(v)", false),
            ("v.iter().zip(R)", false),
        ] {
            let chain = chain.replace('R', "(0u64..)");
            let stopped = chain.clone() + ".map(|x| Some(x)).collect::<Option<Vec<_>>>();";
            let source = format!("fn f(v: &[u64]) {{ {stopped} }}");
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), None, "{stopped}");
            for (body, name) in [
                (format!("{chain}\n.collect::<Vec<_>>();"), "collect"),
                (
                    format!("{chain}\n.map(|x| 'a').collect::<String>();"),
                    "collect",
                ),
                (
                    format!("let mut w = vec![]; w.extend(\n{chain});"),
                    "extend",
                ),
                (
                    format!("let mut t = String::new(); t.extend(\n{chain}.map(|x| 'a'));"),
                    "extend",
                ),
            ] {
                let source = format!("fn f(v: &[u64]) {{ {body} }}");
                let expected = is_refused.then(|| {
                    let construct = "range without an end before";
                    let name = name.to_string();
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 2, reason }
                });
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), expected, "{body}");
            }
        }
    }

    #[test]
    fn when_resolve_with_branches_of_which_rust_asks_one_from_its_end_then_returns_error() {
        let source = "fn f(c: bool, a: u8) {
            let b = if c { (a..).filter(|x| true) } else { (a..=9).filter(|x| true) };
        }";
        let found = resolve(&parse(0, source).unwrap().items.into());
        let reason = Reason::Types;
        assert_eq!(found.err(), Some(Error { line: 2, reason }));
    }

    #[test]
    fn when_resolve_with_ranges_without_an_end_from_their_end_then_returns_error() {
        for body in [
            "(a..)\n.rev();",
            "(a..)\n.next_back();",
            "v.iter().zip(a..)\n.rev();",
            "for b in (a..)\n.rev() {}",
        ] {
            let source = format!("fn f(a: u8, v: &[u8]) {{ {body} }}");
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let reason = Reason::Types;
            assert_eq!(found.err(), Some(Error { line: 2, reason }), "{body}");
        }
    }
}
