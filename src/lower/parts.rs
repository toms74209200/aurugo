use std::iter::once;

use crate::go;
use crate::lower::{Lifted, Lowering};
use crate::names::HelperName;
use crate::primitive::{Cut, Limit, PartOf};
use crate::program::{Expr, Type};

pub(super) fn elements_between(limit: Limit) -> HelperName {
    match limit {
        Limit::Excluded => HelperName::SliceOf,
        Limit::Included => HelperName::SliceThrough,
    }
}

impl Lowering<'_, '_> {
    pub(super) fn part(
        &mut self,
        of: PartOf,
        receiver: &Expr<Type>,
        cut: &Cut<Box<Expr<Type>>>,
    ) -> Lifted {
        let helper = match (of, cut) {
            (PartOf::Elements, Cut::From(start)) => {
                let (before, [value, start]) = self.pair(receiver, start);
                let lifted = Lifted { before, value };
                let lifted = match start.has_effect() {
                    true => self.before_call(lifted),
                    false => lifted,
                };
                let (before, receiver) = (lifted.before, lifted.value);
                let value = go::Expr::Rest {
                    receiver: Box::new(receiver),
                    start: Box::new(self.index(start)),
                };
                return Lifted { before, value };
            }
            (PartOf::Elements, Cut::Between(_, limit)) => elements_between(*limit),
            (PartOf::Text, Cut::From(_)) => HelperName::TextFrom,
            (PartOf::Text, Cut::Between(_, Limit::Excluded)) => HelperName::TextOf,
            (PartOf::Text, Cut::Between(_, Limit::Included)) => HelperName::TextThrough,
        };
        let ends = cut.ends().iter().map(|end| &**end);
        let (before, arguments) = self.operands(once(receiver).chain(ends));
        let value = self.helped(helper, None, arguments);
        Lifted { before, value }
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::{Shared, lower};
    use crate::modules::ModuleId;
    use crate::names::{HelperName, PackageName};
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_part_with_text_then_returns_the_expression_of_go() {
        let cases = [
            ("&s[..]", "s"),
            ("&s[a..]", "textFrom(s, a)"),
            ("&s[..b]", "textOf(s, 0, b)"),
            ("&s[a..b]", "textOf(s, a, b)"),
            ("&s[..=b]", "textThrough(s, 0, b)"),
            ("&s[a..=b]", "textThrough(s, a, b)"),
            ("&s[usize::MAX..]", "textFrom(s, math.MaxUint)"),
            ("&t[1..][..2]", "textOf(textFrom(t, 1), 0, 2)"),
            ("&m[1..]", "textFrom(*m, 1)"),
            ("&\"ab\"[1..]", "textFrom(\"ab\", 1)"),
            ("&s[a..g(b)]", "textOf(s, a, G(b))"),
            ("&w[a][g(b)..]", "textFrom(elementAt(w, a), G(b))"),
            ("h(&s[a..], g(b))", "H(textFrom(s, a), G(b))"),
        ];
        for (value, expected) in cases {
            let source = format!(
                "fn g(a: usize) -> usize {{ a }} fn h(a: &str, b: usize) -> &str {{ a }}
                fn f<'a>(s: &'a String, t: &'a str, m: &'a mut String, w: &'a [String], a: usize, b: usize) -> &'a str {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn {expected}");
            assert!(file.lines().any(|line| line == expected), "{value}: {file}");
        }
    }

    #[test]
    fn when_part_with_change_then_returns_its_statements_in_order() {
        let cases = [
            ("v[..].reverse();", "slices.Reverse(v)"),
            ("v[a..].reverse();", "slices.Reverse(v[a:])"),
            (
                "v[1..=a].swap(0, a);",
                "swapElements(sliceThrough(v, 1, a), 0, a)",
            ),
            (
                "v[usize::MAX..][0] = 1;",
                "v[itself[uint](math.MaxUint):][0] = 1",
            ),
            ("v[..a][0] = 1;", "sliceOf(v, 0, a)[0] = 1"),
            ("w[..1][0].pop();", "popLast(&sliceOf(w, 0, 1)[0])"),
            (
                "let b = &mut w[..1][0]; b.push(1);",
                "var b *[]uint = &sliceOf(w, 0, 1)[0]
                *b = append(*b, 1)",
            ),
            (
                "h(v[a], &mut w[..{ a += 1; a }][0]);",
                "var value uint = v[a]
                var value2 uint
                {
                a = add(a, 1)
                value2 = a
                }
                H(value, &sliceOf(w, 0, value2)[0])",
            ),
            ("w[1..][a].push(7);", "w[1:][a] = append(w[1:][a], 7)"),
            (
                "w[1..][a].push(g(7));",
                "_ = w[1:]
                _ = w[1:][a]
                w[1:][a] = append(w[1:][a], G(7))",
            ),
            (
                "w[..g(1)][0].push(7);",
                "var index uint = G(1)
                sliceOf(w, 0, index)[0] = append(sliceOf(w, 0, index)[0], 7)",
            ),
            (
                "w[g(1)..][0].push(7);",
                "var index uint = G(1)
                w[index:][0] = append(w[index:][0], 7)",
            ),
            ("v[g(1)..].reverse();", "slices.Reverse(v[G(1):])"),
            (
                "v[g(1)..g(2)].swap(g(3), g(4));",
                "var index uint = G(1)
                var index2 uint = G(2)
                _ = sliceOf(v, index, index2)
                swapElements(sliceOf(v, index, index2), G(3), G(4))",
            ),
            (
                "v[v[0]..g(2)].reverse();",
                "var index uint = v[0]
                slices.Reverse(sliceOf(v, index, G(2)))",
            ),
            (
                "v[a..{ a += 1; a }].reverse();",
                "var value2 uint = a
                var value uint
                {
                a = add(a, 1)
                value = a
                }
                slices.Reverse(sliceOf(v, value2, value))",
            ),
            (
                "w[a][g(1)..].reverse();",
                "_ = w[a]
                slices.Reverse(w[a][G(1):])",
            ),
            (
                "w[a][v[0]..].reverse();",
                "_ = w[a]
                slices.Reverse(w[a][v[0]:])",
            ),
            (
                "w[a][g(1)..2].reverse();",
                "_ = w[a]
                slices.Reverse(sliceOf(w[a], G(1), 2))",
            ),
            (
                "h(v[a..].len(), { g(1); &mut w[0] });",
                "var value uint = uint(len(v[a:]))
                var value2 *[]uint
                {
                G(1)
                value2 = &w[0]
                }
                H(value, value2)",
            ),
            (
                "w[a].push(v[1..].len());",
                "_ = w[a]
                w[a] = append(w[a], uint(len(v[1:])))",
            ),
            (
                "v[v[1..].len()] = g(1);",
                "var value uint = G(1)
                v[uint(len(v[1:]))] = value",
            ),
            (
                "v[..2][0] = g(1);",
                "var value uint = G(1)
                sliceOf(v, 0, 2)[0] = value",
            ),
            (
                "v[1..][0] = v[a];",
                "var value uint = v[a]
                v[1:][0] = value",
            ),
            (
                "v[1..][0] += g(1);",
                "var value uint = G(1)
                v[1:][0] = add(v[1:][0], value)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn g(a: usize) -> usize {{ a }} fn h(a: usize, b: &mut Vec<usize>) {{}}
                fn f(mut v: Vec<usize>, mut w: Vec<Vec<usize>>, mut a: usize) {{ {body} }}"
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

    #[test]
    fn when_part_with_mutable_borrow_then_returns_the_slice_itself() {
        let cases = [
            ("h(&mut v, 1);", "H(v, 1)"),
            ("h(m, 1);", "H(*m, 1)"),
            ("h(&mut *m, 1);", "H(*m, 1)"),
            ("h(b, 1);", "H(**b, 1)"),
            ("h(&mut w[a], 1);", "H(w[a], 1)"),
            ("h(s, 1);", "H(s, 1)"),
            ("h(&mut *s, 1);", "H(s, 1)"),
            ("h(&mut v[..], 1);", "H(v, 1)"),
            ("h(&mut v[a..], 1);", "H(v[a:], 1)"),
            ("h(&mut m[..a], 1);", "H(sliceOf(*m, 0, a), 1)"),
            (
                "h(&mut s[a..][..=1], 1);",
                "H(sliceThrough(s[a:], 0, 1), 1)",
            ),
            ("h(&mut vec![a], 1);", "H([]uint{a}, 1)"),
            ("h(&mut v[a..], g(1));", "H(sliceFrom(v, a), G(1))"),
            ("h(&mut w[a], g(1));", "H(elementAt(w, a), G(1))"),
            (
                "h(k(m), g(1));",
                "var value *[]uint = K(m)
                H(*value, G(1))",
            ),
            (
                "h(&mut v[g(1)..g(2)], g(3));",
                "var index uint = G(1)
                H(sliceOf(v, index, G(2)), G(3))",
            ),
            (
                "h(&mut v, { a = 2; a });",
                "var value uint
                {
                a = 2
                value = a
                }
                H(v, value)",
            ),
            (
                "h(&mut w[a], { a = 2; a });",
                "var value []uint = w[a]
                var value2 uint
                {
                a = 2
                value2 = a
                }
                H(value, value2)",
            ),
            (
                "e(s[0], c(s));",
                "var value uint = s[0]
                var value2 uint = C(s)
                E(value, value2)",
            ),
            (
                "let b: &mut [usize] = m; b[0] = 1; b.reverse();",
                "var b2 []uint = *m
                b2[0] = 1
                slices.Reverse(b2)",
            ),
            (
                "let ref mut b = m[..]; b[0] += 1;",
                "var b2 []uint = *m
                b2[0] = add(b2[0], 1)",
            ),
            (
                "match v[a..] { ref mut b => { a = 0; b.swap(0, a); } }",
                "var b2 []uint = v[a:]
                a = 0
                swapElements(b2, 0, a)",
            ),
            (
                "while s.len() > 1 { s[0] = 1; s = &mut s[1..]; }",
                "for uint(len(s)) > 1 {
                s[0] = 1
                s = s[1:]
                }",
            ),
            (
                "let b = &mut s[a]; *b = 1;",
                "var b2 *uint = &s[a]
                *b2 = 1",
            ),
            (
                "h(if a > 1 { m } else { &mut v }, 1);",
                "var value []uint
                if a > 1 {
                value = *m
                } else {
                value = v
                }
                H(value, 1)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn g(a: usize) -> usize {{ a }} fn h(a: &mut [usize], b: usize) {{}} fn k(a: &mut Vec<usize>) -> &mut Vec<usize> {{ a }}
                fn c(a: &mut [usize]) -> usize {{ a[0] }} fn e(a: usize, b: usize) {{}}
                fn f<'a>(mut v: Vec<usize>, m: &'a mut Vec<usize>, b: &'a mut Box<Vec<usize>>, mut w: Vec<Vec<usize>>, mut s: &'a mut [usize], mut a: usize) {{ {body} }}"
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

    #[test]
    fn when_part_with_change_then_returns_the_helper_it_needs() {
        let cases = [
            ("v[1..2].reverse();", HelperName::SliceOf),
            ("v[..=2].reverse();", HelperName::SliceThrough),
            ("v[..2][0] = 1;", HelperName::SliceOf),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(mut v: Vec<u8>) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let shared = lower(&package, &program).shared;
            assert!(shared.contains(&Shared::Helper(expected)), "{body}");
        }
    }

    #[test]
    fn when_part_with_each_range_then_returns_the_expression_of_go() {
        let cases = [
            ("&v[..]", "v"),
            ("&v[a..]", "v[a:]"),
            ("&v[a + 1..]", "v[add(a, 1):]"),
            ("&v[..b]", "sliceOf(v, 0, b)"),
            ("&v[a..b]", "sliceOf(v, a, b)"),
            ("&v[..=b]", "sliceThrough(v, 0, b)"),
            ("&v[a..=b]", "sliceThrough(v, a, b)"),
            ("&v[usize::MAX..]", "v[itself[uint](math.MaxUint):]"),
            ("&v[..usize::MAX]", "sliceOf(v, 0, math.MaxUint)"),
            ("&v[1..][..2]", "sliceOf(v[1:], 0, 2)"),
            ("&v[..2][1..]", "sliceOf(v, 0, 2)[1:]"),
            ("&m[1..]", "(*m)[1:]"),
            ("&w[a][b..]", "w[a][b:]"),
            ("&w[a..][b]", "w[a:][b]"),
            ("&v[a..g(b)]", "sliceOf(v, a, G(b))"),
            ("&w[a][g(b)..]", "elementAt(w, a)[G(b):]"),
            ("&w[a..][0][g(b)..]", "elementAt(w[a:], 0)[G(b):]"),
            ("h(&v[a..], g(b))", "H(sliceFrom(v, a), G(b))"),
            ("h(&v[a..b], g(b))", "H(sliceOf(v, a, b), G(b))"),
            (
                "h(&w[b], v[a..].len())",
                "H(elementAt(w, b), uint(len(v[a:])))",
            ),
            (
                "h(v, w[a].len() + v[a..].len())",
                "H(v, add(uint(len(elementAt(w, a))), uint(len(v[a:]))))",
            ),
            ("&w[a][w[b].len()..]", "elementAt(w, a)[uint(len(w[b])):]"),
            ("&v[(a..b)]", "sliceOf(v, a, b)"),
            ("&v[r]", "sliceOf(v, r.Start, r.End)"),
            ("&v[r.clone()]", "sliceOf(v, r.Start, r.End)"),
            ("&v[i]", "sliceThrough(v, i.Start, i.End)"),
            ("&v[s]", "v[s.Start:]"),
            ("&m[r]", "sliceOf(*m, r.Start, r.End)"),
        ];
        for (value, expected) in cases {
            let source = format!(
                "fn g(a: usize) -> usize {{ a }} fn h(a: &[u8], b: usize) -> &[u8] {{ a }}
                fn f<'a>(v: &'a Vec<u8>, m: &'a mut Vec<u8>, w: &'a [Vec<u8>], a: usize, b: usize,
                    r: std::ops::Range<usize>, i: std::ops::RangeInclusive<usize>, s: std::ops::RangeFrom<usize>) -> &'a [u8] {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn {expected}");
            assert!(file.lines().any(|line| line == expected), "{value}: {file}");
        }
    }

    #[test]
    fn when_part_with_get_then_returns_the_helper_that_looks_for_it() {
        let cases = [
            ("v.get(..)", "Some(v)"),
            ("v.get(a..)", "getSliceFrom(v, a)"),
            ("v.get(..b)", "getSliceOf(v, 0, b)"),
            ("v.get(a..b)", "getSliceOf(v, a, b)"),
            ("v.get(..=b)", "getSliceThrough(v, 0, b)"),
            ("v.get(a..=b)", "getSliceThrough(v, a, b)"),
            (
                "v.get(a..=usize::MAX)",
                "getSliceThrough(v, a, math.MaxUint)",
            ),
            ("m.get(..)", "Some(*m)"),
            ("m.get(1..)", "getSliceFrom(*m, 1)"),
            ("w[a].get(g(b)..)", "getSliceFrom(elementAt(w, a), G(b))"),
            ("v.get(r)", "getSliceOf(v, r.Start, r.End)"),
            ("v.get(r.clone())", "getSliceOf(v, r.Start, r.End)"),
            ("v.get(i)", "getSliceThrough(v, i.Start, i.End)"),
            ("v.get(s)", "getSliceFrom(v, s.Start)"),
            ("t.as_bytes().get(..b)", "getSliceOf([]uint8(t), 0, b)"),
        ];
        let of_text = [
            ("t.get(..)", "Some(t)"),
            ("t.get(a..)", "getTextFrom(t, a)"),
            ("t.get(..b)", "getTextOf(t, 0, b)"),
            ("t.get(a..b)", "getTextOf(t, a, b)"),
            ("t.get(..=b)", "getTextThrough(t, 0, b)"),
            ("t.get(a..=b)", "getTextThrough(t, a, b)"),
            ("t.get(r)", "getTextOf(t, r.Start, r.End)"),
            ("t.get(i)", "getTextThrough(t, i.Start, i.End)"),
            ("t.get(s)", "getTextFrom(t, s.Start)"),
        ];
        let cases = cases.map(|case| ("[u8]", case));
        let of_text = of_text.map(|case| ("str", case));
        for (ty, (value, expected)) in cases.into_iter().chain(of_text) {
            let source = format!(
                "fn g(a: usize) -> usize {{ a }}
                fn f<'a>(v: &'a [u8], m: &'a mut Vec<u8>, w: &'a [Vec<u8>], t: &'a str, a: usize, b: usize,
                    r: std::ops::Range<usize>, i: std::ops::RangeInclusive<usize>, s: std::ops::RangeFrom<usize>) -> Option<&'a {ty}> {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn {expected}");
            assert!(file.lines().any(|line| line == expected), "{value}: {file}");
        }
    }

    #[test]
    fn when_part_with_get_of_each_range_then_returns_every_helper_it_calls() {
        let cases = [
            (
                "v.get(1..);",
                HelperName::GetSliceFrom,
                HelperName::GetSliceOf,
            ),
            (
                "v.get(..=1);",
                HelperName::GetSliceThrough,
                HelperName::GetSliceOf,
            ),
            (
                "t.get(1..);",
                HelperName::GetTextFrom,
                HelperName::GetTextOf,
            ),
            (
                "t.get(..=1);",
                HelperName::GetTextThrough,
                HelperName::GetTextOf,
            ),
            (
                "t.get(..1);",
                HelperName::GetTextOf,
                HelperName::IsCharBoundary,
            ),
        ];
        for (body, helper, inside) in cases {
            let source = format!("fn f(v: &[u8], t: &str) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let shared = lower(&package, &program).shared;
            for name in [helper, inside] {
                assert!(shared.contains(&Shared::Helper(name)), "{body} {name:?}");
            }
        }
    }

    #[test]
    fn when_part_with_a_range_that_is_no_path_then_returns_it_stored_after_the_receiver() {
        let cases = [
            (
                "&v[g()]",
                "{
                var value Range[uint] = G()
                b = sliceOf(v, value.Start, value.End)
                }",
            ),
            (
                "&w[0][g()]",
                "{
                var value []uint8 = w[0]
                var value2 Range[uint] = G()
                b = sliceOf(value, value2.Start, value2.End)
                }",
            ),
            (
                "&t[g()]",
                "{
                var value Range[uint] = G()
                b = textOf(t, value.Start, value.End)
                }",
            ),
            (
                "&v[1..][g()]",
                "{
                var value []uint8 = v[1:]
                var value2 Range[uint] = G()
                b = sliceOf(value, value2.Start, value2.End)
                }",
            ),
            (
                "&p.t[p.next()]",
                "{
                var value string = p.T
                var value2 Range[uint] = p.Next()
                b = textOf(value, value2.Start, value2.End)
                }",
            ),
            (
                "v.get(g())",
                "{
                var value Range[uint] = G()
                b = getSliceOf(v, value.Start, value.End)
                }",
            ),
            (
                "p.t.get(p.next())",
                "{
                var value string = p.T
                var value2 Range[uint] = p.Next()
                b = getTextOf(value, value2.Start, value2.End)
                }",
            ),
        ];
        for (value, expected) in cases {
            let source = format!(
                "struct P<'a> {{ t: &'a str }} impl P<'_> {{ fn next(&mut self) -> std::ops::Range<usize> {{ 0..1 }} }}
                fn g() -> std::ops::Range<usize> {{ 0..1 }}
                fn f(v: &[u8], w: &[Vec<u8>], t: &str, p: &mut P) {{ let b = {value}; b; }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| *line != "\t{");
            let found: Vec<&str> = lines
                .take(expected.lines().count())
                .map(str::trim)
                .collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{file}");
        }
    }
}
