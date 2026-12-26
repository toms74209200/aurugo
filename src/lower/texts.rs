use crate::go;
use crate::lower::Lowering;
use crate::names::{HelperName, Package};
use crate::primitive::{Equality, Integer, Operator};
use crate::texts::{Alone, Trimmed, With};

impl Lowering<'_, '_> {
    pub(super) fn read_text_alone(&mut self, method: Alone, value: go::Expr) -> go::Expr {
        match method {
            Alone::Itself => value,
            Alone::IsEmpty => go::Expr::Binary {
                operator: Operator::Equality(Equality::Equal),
                left: Box::new(value),
                right: Box::new(go::Expr::Text(String::new())),
            },
            Alone::Bytes => {
                let byte = go::Type::Integer(Integer::U8);
                go::Expr::Call {
                    callee: go::Callee::Conversion(go::Type::Slice(Box::new(byte))),
                    arguments: vec![value],
                }
            }
            Alone::Trimmed(Trimmed::BothEnds) => {
                self.of_strings(go::StringsFunction::TrimSpace, vec![value])
            }
            Alone::Trimmed(Trimmed::Start) => {
                self.without_spaces(go::StringsFunction::TrimLeftFunc, value)
            }
            Alone::Trimmed(Trimmed::End) => {
                self.without_spaces(go::StringsFunction::TrimRightFunc, value)
            }
        }
    }

    fn without_spaces(&mut self, trim: go::StringsFunction, value: go::Expr) -> go::Expr {
        let is_space = go::UnicodeFunction::IsSpace;
        self.support.packages.insert(is_space.package());
        self.of_strings(trim, vec![value, go::Expr::Unicode(is_space)])
    }

    pub(super) fn read_text_with(
        &mut self,
        method: With,
        text: go::Expr,
        argument: go::Expr,
    ) -> go::Expr {
        match method {
            With::IsCharBoundary => {
                self.helped(HelperName::IsCharBoundary, None, vec![text, argument])
            }
            With::Repeated => self.repeated(text, argument),
        }
    }

    fn repeated(&mut self, text: go::Expr, count: go::Expr) -> go::Expr {
        let may_be_empty = !matches!(&text, go::Expr::Text(text) if !text.is_empty());
        let count = match count {
            go::Expr::Integer { magnitude, .. }
                if magnitude <= Integer::Isize.largest_on_every_platform() =>
            {
                count
            }
            count if may_be_empty || count.is_constant() => {
                return self.helped(HelperName::RepeatText, None, vec![text, count]);
            }
            count => go::Expr::Call {
                callee: go::Callee::Conversion(go::Type::Integer(Integer::Isize)),
                arguments: vec![count],
            },
        };
        self.of_strings(go::StringsFunction::Repeat, vec![text, count])
    }

    pub(super) fn of_strings(
        &mut self,
        function: go::StringsFunction,
        arguments: Vec<go::Expr>,
    ) -> go::Expr {
        self.support.packages.insert(Package::Strings);
        let callee = go::Callee::Strings(function);
        go::Expr::Call { callee, arguments }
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
    fn when_read_text_with_each_method_then_returns_the_expression_of_go() {
        let cases = [
            ("String", "t.to_owned()", "t"),
            ("&str", "s.as_str()", "s"),
            ("&str", "m.as_str()", "*m"),
            ("&[u8]", "t.as_bytes()", "[]uint8(t)"),
            ("u8", "t.as_bytes()[i]", "[]uint8(t)[i]"),
            ("Vec<u8>", "m.to_owned().into_bytes()", "[]uint8(*m)"),
            (
                "usize",
                "\"ab\".as_bytes().len()",
                "uint(len([]uint8(\"ab\")))",
            ),
            ("Vec<u8>", "b.to_owned()", "slices.Clone(b)"),
            ("&str", "t.trim()", "strings.TrimSpace(t)"),
            (
                "&str",
                "m.trim_start()",
                "strings.TrimLeftFunc(*m, unicode.IsSpace)",
            ),
            (
                "&str",
                "t[i..].trim_end()",
                "strings.TrimRightFunc(textFrom(t, i), unicode.IsSpace)",
            ),
            ("bool", "t.is_char_boundary(i)", "isCharBoundary(t, i)"),
            (
                "bool",
                "t.is_char_boundary(usize::MAX)",
                "isCharBoundary(t, math.MaxUint)",
            ),
            ("String", "t.repeat(2)", "strings.Repeat(t, 2)"),
            ("String", "\"\".repeat(2)", "strings.Repeat(\"\", 2)"),
            ("String", "\"-\".repeat(i)", "strings.Repeat(\"-\", int(i))"),
            ("String", "\"-\".repeat(N)", "repeatText(\"-\", N)"),
            (
                "String",
                "\"-\".repeat(usize::MAX)",
                "repeatText(\"-\", math.MaxUint)",
            ),
            (
                "String",
                "\"-\".repeat(2_147_483_648)",
                "repeatText(\"-\", 2147483648)",
            ),
            ("String", "\"\".repeat(i)", "repeatText(\"\", i)"),
            ("String", "t.repeat(i)", "repeatText(t, i)"),
        ];
        for (ty, value, expected) in cases {
            let ty = ty.replace('&', "&'a ");
            let source = format!(
                "const N: usize = 3; fn f<'a>(s: &'a String, m: &'a mut String, t: &'a str, b: &'a [u8], i: usize) -> {ty} {{ {value} }}"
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
