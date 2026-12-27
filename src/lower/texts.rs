use crate::chars::Case;
use crate::go;
use crate::lower::Lowering;
use crate::lower::chars::to_ascii;
use crate::names::{HelperName, Package};
use crate::primitive::{Equality, Integer, Operator};
use crate::texts::{Alone, By, Chars, End, Separator, Split, Trimmed, With};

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
            Alone::Chars => go::Expr::Call {
                callee: go::Callee::Conversion(go::Type::Slice(Box::new(go::Type::Rune))),
                arguments: vec![value],
            },
            Alone::Words => self.of_strings(go::StringsFunction::Fields, vec![value]),
            Alone::Lines => self.helped(HelperName::LinesOf, None, vec![value]),
            Alone::Trimmed(Trimmed::BothEnds) => {
                self.of_strings(go::StringsFunction::TrimSpace, vec![value])
            }
            Alone::Trimmed(Trimmed::Start) => {
                self.without_spaces(go::StringsFunction::TrimLeftFunc, value)
            }
            Alone::Trimmed(Trimmed::End) => {
                self.without_spaces(go::StringsFunction::TrimRightFunc, value)
            }
            Alone::IsAscii => self.helped(HelperName::IsAsciiText, None, vec![value]),
            Alone::ToAscii(case) => self.text_to_ascii(case, value),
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
            With::EqIgnoreAsciiCase => {
                let helper = HelperName::EqualTextsIgnoringAsciiCase;
                self.helped(helper, None, vec![text, argument])
            }
            With::Contains(by) => {
                let function = match by {
                    By::Text => go::StringsFunction::Contains,
                    By::Chars(Chars::AnyOf) => go::StringsFunction::ContainsAny,
                    By::Chars(Chars::Holding) => go::StringsFunction::ContainsFunc,
                };
                self.of_strings(function, vec![text, argument])
            }
            With::Position(end, by) => {
                let function = match (end, by) {
                    (End::Start, By::Text) => go::StringsFunction::Index,
                    (End::Start, By::Chars(Chars::AnyOf)) => go::StringsFunction::IndexAny,
                    (End::Start, By::Chars(Chars::Holding)) => go::StringsFunction::IndexFunc,
                    (End::End, By::Text) => go::StringsFunction::LastIndex,
                    (End::End, By::Chars(Chars::AnyOf)) => go::StringsFunction::LastIndexAny,
                    (End::End, By::Chars(Chars::Holding)) => go::StringsFunction::LastIndexFunc,
                };
                let index = self.of_strings(function, vec![text, argument]);
                self.helped(HelperName::FoundAt, None, vec![index])
            }
            With::HasAt(end, By::Text) => {
                let function = match end {
                    End::Start => go::StringsFunction::HasPrefix,
                    End::End => go::StringsFunction::HasSuffix,
                };
                self.of_strings(function, vec![text, argument])
            }
            With::HasAt(end, By::Chars(chars)) => {
                let helper = match end {
                    End::Start => HelperName::StartsWithFunc,
                    End::End => HelperName::EndsWithFunc,
                };
                let holds = self.as_function(chars, argument);
                self.helped(helper, None, vec![text, holds])
            }
            With::Stripped(end, By::Text) => {
                let function = match end {
                    End::Start => go::StringsFunction::CutPrefix,
                    End::End => go::StringsFunction::CutSuffix,
                };
                let cut = self.of_strings(function, vec![text, argument]);
                self.helped(HelperName::OptionOf, None, vec![cut])
            }
            With::Stripped(end, By::Chars(chars)) => {
                let helper = match end {
                    End::Start => HelperName::StripPrefixFunc,
                    End::End => HelperName::StripSuffixFunc,
                };
                let holds = self.as_function(chars, argument);
                self.helped(helper, None, vec![text, holds])
            }
            With::SplitOnce(end, By::Text) => {
                let helper = match end {
                    End::Start => HelperName::SplitOnce,
                    End::End => HelperName::RsplitOnce,
                };
                self.helped(helper, None, vec![text, argument])
            }
            With::SplitOnce(end, By::Chars(chars)) => {
                let helper = match end {
                    End::Start => HelperName::SplitOnceFunc,
                    End::End => HelperName::RsplitOnceFunc,
                };
                let holds = self.as_function(chars, argument);
                self.helped(helper, None, vec![text, holds])
            }
            With::TrimmedOf(Chars::AnyOf) => {
                self.of_strings(go::StringsFunction::Trim, vec![text, argument])
            }
            With::TrimmedOf(Chars::Holding) => {
                self.helped(HelperName::TrimFunc, None, vec![text, argument])
            }
            With::TrimmedAt(end, By::Text) => {
                let helper = match end {
                    End::Start => HelperName::TrimStartMatches,
                    End::End => HelperName::TrimEndMatches,
                };
                self.helped(helper, None, vec![text, argument])
            }
            With::TrimmedAt(end, By::Chars(chars)) => {
                let function = match (end, chars) {
                    (End::Start, Chars::AnyOf) => go::StringsFunction::TrimLeft,
                    (End::Start, Chars::Holding) => go::StringsFunction::TrimLeftFunc,
                    (End::End, Chars::AnyOf) => go::StringsFunction::TrimRight,
                    (End::End, Chars::Holding) => go::StringsFunction::TrimRightFunc,
                };
                self.of_strings(function, vec![text, argument])
            }
            With::Split(Split::At(separator)) => {
                let is_never_empty = match separator {
                    Separator::Character => true,
                    Separator::Text => {
                        matches!(&argument, go::Expr::Text(text) if !text.is_empty())
                    }
                };
                let arguments = vec![text, argument];
                match is_never_empty {
                    true => self.of_strings(go::StringsFunction::Split, arguments),
                    false => self.helped(HelperName::SplitText, None, arguments),
                }
            }
            With::Split(Split::By(chars)) => {
                let holds = self.as_function(chars, argument);
                self.helped(HelperName::SplitFunc, None, vec![text, holds])
            }
        }
    }

    pub(super) fn replaced_text(&mut self, by: By, operands: Vec<go::Expr>) -> go::Expr {
        match by {
            By::Text => self.of_strings(go::StringsFunction::ReplaceAll, operands),
            By::Chars(Chars::AnyOf) => self.helped(HelperName::ReplaceAny, None, operands),
            By::Chars(Chars::Holding) => self.helped(HelperName::ReplaceFunc, None, operands),
        }
    }

    fn as_function(&mut self, chars: Chars, argument: go::Expr) -> go::Expr {
        match chars {
            Chars::AnyOf => self.helped(HelperName::IsAnyOf, None, vec![argument]),
            Chars::Holding => argument,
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

    pub(super) fn text_to_ascii(&mut self, case: Case, text: go::Expr) -> go::Expr {
        let changed = to_ascii(case);
        self.support.helpers.insert(changed);
        let arguments = vec![go::Expr::Helper(changed), text];
        self.of_strings(go::StringsFunction::Map, arguments)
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
    use crate::library::Shared;
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::{HelperName, PackageName};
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
            (
                "u8",
                "\"ab\".as_bytes().len() as u8",
                "uint8(uint(len([]uint8(\"ab\"))))",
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
            (
                "String",
                "t.repeat(2_147_483_647)",
                "strings.Repeat(t, 2147483647)",
            ),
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
            ("bool", "t.is_ascii()", "isASCIIText(t)"),
            (
                "String",
                "t.to_ascii_uppercase()",
                "strings.Map(toASCIIUppercase, t)",
            ),
            (
                "String",
                "m.to_ascii_lowercase()",
                "strings.Map(toASCIILowercase, *m)",
            ),
            (
                "bool",
                "t.eq_ignore_ascii_case(s)",
                "equalTextsIgnoringASCIICase(t, s)",
            ),
            ("bool", "t.contains(s)", "strings.Contains(t, s)"),
            ("bool", "t.contains('x')", "strings.Contains(t, \"x\")"),
            ("bool", "t.contains(c)", "strings.Contains(t, string(c))"),
            ("bool", "t.contains(C)", "strings.Contains(t, string(C))"),
            ("bool", "t.contains(p)", "strings.ContainsAny(t, string(p))"),
            ("bool", "t.contains(h)", "strings.ContainsFunc(t, H)"),
            (
                "Option<usize>",
                "m.find(\"a\")",
                "foundAt(strings.Index(*m, \"a\"))",
            ),
            (
                "Option<usize>",
                "t.find(&p[i..])",
                "foundAt(strings.IndexAny(t, string(p[i:])))",
            ),
            (
                "Option<usize>",
                "t.find(|a| a == 'a')",
                "foundAt(strings.IndexFunc(t, func(a rune) bool { return a == 'a' }))",
            ),
            (
                "Option<usize>",
                "t.rfind('a')",
                "foundAt(strings.LastIndex(t, \"a\"))",
            ),
            (
                "Option<usize>",
                "t.rfind(p)",
                "foundAt(strings.LastIndexAny(t, string(p)))",
            ),
            (
                "Option<usize>",
                "t.rfind(h)",
                "foundAt(strings.LastIndexFunc(t, H))",
            ),
            ("bool", "t.starts_with(s)", "strings.HasPrefix(t, s)"),
            (
                "bool",
                "t.starts_with(p)",
                "startsWithFunc(t, isAnyOf(string(p)))",
            ),
            ("bool", "t.starts_with(h)", "startsWithFunc(t, H)"),
            ("bool", "t.ends_with(c)", "strings.HasSuffix(t, string(c))"),
            (
                "bool",
                "t.ends_with(p)",
                "endsWithFunc(t, isAnyOf(string(p)))",
            ),
            ("bool", "t.ends_with(h)", "endsWithFunc(t, H)"),
            (
                "Option<&str>",
                "t.strip_prefix(\"a\")",
                "optionOf(strings.CutPrefix(t, \"a\"))",
            ),
            (
                "Option<&str>",
                "t.strip_prefix(p)",
                "stripPrefixFunc(t, isAnyOf(string(p)))",
            ),
            (
                "Option<&str>",
                "t.strip_suffix(c)",
                "optionOf(strings.CutSuffix(t, string(c)))",
            ),
            ("Option<&str>", "t.strip_suffix(h)", "stripSuffixFunc(t, H)"),
            (
                "Option<(&str, &str)>",
                "t.split_once('=')",
                "splitOnce(t, \"=\")",
            ),
            (
                "Option<(&str, &str)>",
                "t.split_once(h)",
                "splitOnceFunc(t, H)",
            ),
            (
                "Option<(&str, &str)>",
                "t.rsplit_once(s)",
                "rsplitOnce(t, s)",
            ),
            (
                "Option<(&str, &str)>",
                "t.rsplit_once(p)",
                "rsplitOnceFunc(t, isAnyOf(string(p)))",
            ),
            (
                "String",
                "t.replace('a', s)",
                "strings.ReplaceAll(t, \"a\", s)",
            ),
            (
                "String",
                "t.replace(p, \"b\")",
                "replaceAny(t, string(p), \"b\")",
            ),
            ("String", "t.replace(h, \"b\")", "replaceFunc(t, H, \"b\")"),
            ("&str", "t.trim_matches('x')", "strings.Trim(t, \"x\")"),
            ("&str", "t.trim_matches(p)", "strings.Trim(t, string(p))"),
            ("&str", "t.trim_matches(h)", "trimFunc(t, H)"),
            ("&str", "t.trim_start_matches(s)", "trimStartMatches(t, s)"),
            (
                "&str",
                "t.trim_start_matches(c)",
                "strings.TrimLeft(t, string(c))",
            ),
            (
                "&str",
                "t.trim_start_matches(h)",
                "strings.TrimLeftFunc(t, H)",
            ),
            (
                "&str",
                "t.trim_end_matches(\"a\")",
                "trimEndMatches(t, \"a\")",
            ),
            (
                "&str",
                "t.trim_end_matches(p)",
                "strings.TrimRight(t, string(p))",
            ),
            (
                "&str",
                "t.trim_end_matches(h)",
                "strings.TrimRightFunc(t, H)",
            ),
        ];
        for (ty, value, expected) in cases {
            let ty = ty.replace('&', "&'a ");
            let source = format!(
                "const N: usize = 3; const C: char = 'a'; fn h(a: char) -> bool {{ true }}
                fn f<'a>(s: &'a String, m: &'a mut String, t: &'a str, b: &'a [u8], i: usize, c: char, p: &'a [char]) -> {ty} {{ {value} }}"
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
    fn when_read_text_with_before_a_change_then_returns_its_result_stored_first() {
        let cases = [
            (
                "g(s.contains(|a| a == c), { c = 'b'; 1 });",
                "bool = strings.ContainsFunc(s, func(a rune) bool { return a == c })",
            ),
            (
                "g(s.trim_start_matches(|a| a == c) == s, { c = 'b'; 1 });",
                "bool = strings.TrimLeftFunc(s, func(a rune) bool { return a == c }) == s",
            ),
            (
                "g(s.trim_end_matches(|a| a == c) == s, { c = 'b'; 1 });",
                "bool = strings.TrimRightFunc(s, func(a rune) bool { return a == c }) == s",
            ),
            (
                "g(s.contains(c), { c = 'b'; 1 });",
                "bool = strings.Contains(s, string(c))",
            ),
            (
                "g(s.contains(&v[..]), { v[0] = 'b'; 1 });",
                "bool = strings.ContainsAny(s, string(v))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn g(a: bool, b: u8) {{}} fn f(s: &str, mut c: char, mut v: Vec<char>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let mut lines = file.lines().map(str::trim);
            assert!(lines.any(|line| line.ends_with(expected)), "{body}: {file}");
        }
    }

    #[test]
    fn when_read_text_with_constants_before_a_change_then_returns_its_result_in_the_call() {
        let cases = [
            ("\"a\".contains('a')", "strings.Contains(\"a\", \"a\")"),
            (
                "\"a\".starts_with(\"a\")",
                "strings.HasPrefix(\"a\", \"a\")",
            ),
            ("\"a\".ends_with(\"a\")", "strings.HasSuffix(\"a\", \"a\")"),
            (
                "\"a\".trim_matches('a').is_empty()",
                "strings.Trim(\"a\", \"a\") == \"\"",
            ),
            (
                "\"a\".trim_start_matches('a').is_empty()",
                "strings.TrimLeft(\"a\", \"a\") == \"\"",
            ),
            (
                "\"a\".trim_end_matches('a').is_empty()",
                "strings.TrimRight(\"a\", \"a\") == \"\"",
            ),
            (
                "\"a\".replace('a', \"b\").is_empty()",
                "strings.ReplaceAll(\"a\", \"a\", \"b\") == \"\"",
            ),
            (
                "\"a\".split_whitespace().collect::<Vec<_>>().is_empty()",
                "len(strings.Fields(\"a\")) == 0",
            ),
            (
                "\"a\".split('a').collect::<Vec<_>>().is_empty()",
                "len(strings.Split(\"a\", \"a\")) == 0",
            ),
        ];
        for (value, expected) in cases {
            let source = format!(
                "fn g(a: bool, b: u8) {{}} fn f(mut n: u8) {{ g({value}, {{ n = 1; n }}); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(&format!("G({expected}, ")), "{value}: {file}");
        }
    }

    #[test]
    fn when_lower_with_iterator_over_text_then_returns_the_source_of_each_use() {
        let cases = [
            (
                "for a in s.split_whitespace() { g(a); }",
                "for _, a := range strings.Fields(s) {
                G(a)
                }",
            ),
            (
                "for a in m.lines() { g(a); }",
                "for _, a := range linesOf(*m) {
                G(a)
                }",
            ),
            (
                "for a in t.bytes() { h(a); }",
                "for _, a := range []uint8(t) {
                H(a)
                }",
            ),
            (
                "for a in t.split(',') { g(a); }",
                "for _, a := range strings.Split(t, \",\") {
                G(a)
                }",
            ),
            (
                "for a in t.split(\", \") { g(a); }",
                "for _, a := range strings.Split(t, \", \") {
                G(a)
                }",
            ),
            (
                "for a in t.split(c) { g(a); }",
                "for _, a := range strings.Split(t, string(c)) {
                G(a)
                }",
            ),
            (
                "for a in t.split(\"\") { g(a); }",
                "for _, a := range splitText(t, \"\") {
                G(a)
                }",
            ),
            (
                "for a in t.split(&s) { g(a); }",
                "for _, a := range splitText(t, s) {
                G(a)
                }",
            ),
            (
                "for a in t.split(p) { g(a); }",
                "for a := range valuesOf(splitFunc(t, isAnyOf(string(p)))) {
                G(a)
                }",
            ),
            (
                "for a in t.split(|b| b == c) { g(a); }",
                "for a := range valuesOf(splitFunc(t, func(b rune) bool { return b == c })) {
                G(a)
                }",
            ),
            (
                "let mut a = t.split(char::is_whitespace); a.next();",
                "var a Iterator[string] = splitFunc(t, func(value rune) bool { return isWhitespace(value) })
                a.Next()",
            ),
            (
                "let mut a = t.split(&s); a.next();",
                "var a Iterator[string] = iterSlice(splitText(t, s))
                a.Next()",
            ),
            (
                "let a: Vec<&str> = t.split(c).collect();",
                "var a []string = strings.Split(t, string(c))
                _ = a",
            ),
            (
                "let a: Vec<&str> = t.split(p).collect();",
                "var a []string = collectIter(splitFunc(t, isAnyOf(string(p))))
                _ = a",
            ),
            (
                "let mut n = 1; h(t.split(|b| { n += 1; b == c }).map(|b| 1).sum()); h(n);",
                "var n uint8 = 1
                H(sumIter(mapIter(splitFunc(t, func(b rune) bool {
                n = add(n, 1)
                return b == c
                }), func(b string) uint8 { return 1 })))
                H(n)",
            ),
            (
                "for a in m.chars() { i(a); }",
                "for _, a := range *m {
                I(a)
                }",
            ),
            (
                "for mut a in s.chars() { a = 'b'; }",
                "for _, a := range s {
                _ = a
                a = 'b'
                }",
            ),
            (
                "for _ in s.chars() { i('a'); }",
                "for range s {
                I('a')
                }",
            ),
            (
                "let mut a = t.chars(); a.next(); for b in a { i(b); }",
                "var a Iterator[rune] = iterChars(t)
                a.Next()
                for b := range valuesOf(a) {
                I(b)
                }",
            ),
            (
                "let a: Vec<char> = m.chars().filter(|b| *b > c).collect();",
                "var a []rune = collectIter(filterIter(iterChars(*m), func(b rune) bool { return b > c }))
                _ = a",
            ),
            (
                "let a: Vec<char> = m.chars().collect();",
                "var a []rune = []rune(*m)
                _ = a",
            ),
            (
                "for (a, b) in m.char_indices() { j(a); i(b); }",
                "for index, b := range *m {
                var a uint = uint(index)
                J(a)
                I(b)
                }",
            ),
            (
                "for (index, _) in s.char_indices() { j(index); }",
                "for index2 := range s {
                var index uint = uint(index2)
                J(index)
                }",
            ),
            (
                "let index = 1; for (mut a, _) in s.char_indices() { a += index; }",
                "var index uint = 1
                for index2 := range s {
                var a uint = uint(index2)
                _ = a
                a = add(a, index)
                }",
            ),
            (
                "for (_, b) in s.char_indices() { i(b); }",
                "for _, b := range s {
                I(b)
                }",
            ),
            (
                "for _ in s.char_indices() { i('a'); }",
                "for range s {
                I('a')
                }",
            ),
            (
                "for a in s.char_indices() { j(a.0); }",
                "for index, value2 := range s {
                var value uint = uint(index)
                var a Tuple2[uint, rune] = Tuple2[uint, rune]{Field0: value, Field1: value2}
                J(a.Field0)
                }",
            ),
            (
                "let mut a = t.char_indices(); a.next(); for (b, _) in a { j(b); }",
                "var a Iterator[Tuple2[uint, rune]] = iterCharIndices(t)
                a.Next()
                for value := range valuesOf(a) {
                var b uint = value.Field0
                J(b)
                }",
            ),
            (
                "let a: Vec<(usize, char)> = t.char_indices().collect();",
                "var a []Tuple2[uint, rune] = collectIter(iterCharIndices(t))
                _ = a",
            ),
            ("h(t.bytes().sum());", "H(sumIter(iterSlice([]uint8(t))))"),
            (
                "let mut a = t.lines(); a.next();",
                "var a Iterator[string] = iterSlice(linesOf(t))
                a.Next()",
            ),
            (
                "let a: Vec<&str> = s.split_whitespace().collect();",
                "var a []string = strings.Fields(s)
                _ = a",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn g(a: &str) {{}} fn h(a: u8) {{}} fn i(a: char) {{}} fn j(a: usize) {{}} fn f(s: String, m: &mut String, t: &str, c: char, p: &[char]) {{ {body} }}"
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
    fn when_lower_with_iterator_over_text_then_returns_the_files_it_needs() {
        let cases = [
            ("for a in s.lines() {}", "linesOf"),
            ("for a in s.split(s) {}", "splitText"),
            ("s.split(|c| c == 'a').next();", "Option Iterator splitFunc"),
            ("s.chars().next();", "Option Iterator iterChars"),
            (
                "s.char_indices().next();",
                "Option Iterator Tuple2 iterCharIndices",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(s: &str) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let shared = lower(&package, &program).shared;
            let shared: Vec<String> = shared.iter().map(ToString::to_string).collect();
            assert_eq!(shared.join(" "), expected, "{body}");
        }
    }

    #[test]
    fn when_replaced_text_with_effects_in_each_operand_then_returns_them_in_order() {
        let source = "fn g(a: u8) -> String { String::new() }
            fn f(mut n: u8) -> String { g(n).replace(&{ n = 1; g(2) }, &{ n = 2; g(3) }) }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let lines = file.lines().map(str::trim);
        let steps: Vec<&str> = lines
            .filter(|line| line.contains(" = ") || line.starts_with("return strings"))
            .collect();
        let expected = [
            "var value string = G(n)",
            "n = 1",
            "value2 = G(2)",
            "n = 2",
            "value3 = G(3)",
            "return strings.ReplaceAll(value, value2, value3)",
        ];
        assert_eq!(steps, expected);
    }

    #[test]
    fn when_replaced_text_with_a_set_then_returns_every_helper_it_calls() {
        let source = "fn f(s: &str, p: &[char]) -> String { s.replace(p, \"a\") }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let shared = lower(&PackageName::Library(package.parse().unwrap()), &program).shared;
        for helper in [
            HelperName::ReplaceAny,
            HelperName::ReplaceFunc,
            HelperName::IsAnyOf,
        ] {
            assert!(shared.contains(&Shared::Helper(helper)), "{helper}");
        }
    }

    #[test]
    fn when_change_of_a_text_with_each_method_then_returns_the_helper_that_changes_it() {
        let cases = [
            ("s.pop();", "popChar(&s)"),
            ("m.pop();", "popChar(m)"),
            ("c = m.remove(i);", "c = removeChar(m, i)"),
            (
                "p.name.remove(usize::MAX);",
                "removeChar(&p.Name, math.MaxUint)",
            ),
            (
                "s.insert(s.len(), 'x');",
                "insertText(&s, uint(len(s)), \"x\")",
            ),
            ("v[i].insert(0, c);", "insertText(&v[i], 0, string(c))"),
            (
                "s.make_ascii_uppercase();",
                "s = strings.Map(toASCIIUppercase, s)",
            ),
            (
                "v[g(i)].make_ascii_lowercase();",
                "var index uint = G(i)
                v[index] = strings.Map(toASCIILowercase, v[index])",
            ),
            ("b.insert_str(1, &s);", "insertText(b, 1, s)"),
            (
                "s.truncate(s.len() - 1);",
                "truncateText(&s, sub(uint(len(s)), 1))",
            ),
            (
                "h(\"-\".repeat(i), { c = 'y'; 3 });",
                "var value string = strings.Repeat(\"-\", int(i))
                var value2 uint
                {
                c = 'y'
                value2 = 3
                }
                H(value, value2)",
            ),
            (
                "s.insert(i, { i = 2; 'x' });",
                "var value2 uint = i
                var value rune
                {
                i = 2
                value = 'x'
                }
                insertText(&s, value2, string(value))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct P {{ name: String }} fn g(a: usize) -> usize {{ a }} fn h(a: String, b: usize) {{}}
                fn f(mut s: String, m: &mut String, mut p: P, mut v: Vec<String>, mut b: Box<String>, mut c: char, mut i: usize) {{ {body} }}"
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
}
