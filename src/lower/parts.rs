use std::iter::once;

use crate::go;
use crate::lower::{Lifted, Lowering};
use crate::names::HelperName;
use crate::primitive::Limit;
use crate::program::{Cut, Expr, PartOf, Type};

impl Lowering<'_, '_> {
    pub(super) fn part(
        &mut self,
        of: PartOf,
        receiver: &Expr<Type>,
        cut: &Cut<Box<Expr<Type>>>,
    ) -> Lifted {
        let helper = match (of, cut) {
            (PartOf::Elements, Cut::From(start)) => {
                let (before, [receiver, start]) = self.pair(receiver, start);
                let value = go::Expr::Rest {
                    receiver: Box::new(receiver),
                    start: Box::new(self.index(start)),
                };
                return Lifted { before, value };
            }
            (PartOf::Elements, Cut::Between(_, Limit::Excluded)) => HelperName::SliceOf,
            (PartOf::Elements, Cut::Between(_, Limit::Included)) => HelperName::SliceThrough,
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
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::PackageName;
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
        ];
        for (value, expected) in cases {
            let source = format!(
                "fn g(a: usize) -> usize {{ a }} fn h(a: &[u8], b: usize) -> &[u8] {{ a }}
                fn f<'a>(v: &'a Vec<u8>, m: &'a mut Vec<u8>, w: &'a [Vec<u8>], a: usize, b: usize) -> &'a [u8] {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn {expected}");
            assert!(file.lines().any(|line| line == expected), "{value}: {file}");
        }
    }
}
