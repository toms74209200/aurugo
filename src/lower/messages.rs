use crate::go;
use crate::lower::{Lifted, Lowering, converted, ty};
use crate::names::{HelperName, Package};
use crate::primitive::{Alignment, Padding, Sign, Width};
use crate::program::{ArgumentId, Message, Piece, Type};

enum Shown {
    Text(go::Expr),
    Value(go::Expr),
    Format(Vec<go::Format>),
}

impl From<Vec<go::Format>> for Shown {
    fn from(format: Vec<go::Format>) -> Self {
        match <[go::Format; 1]>::try_from(format) {
            Ok([go::Format::Text(text)]) => Shown::Text(go::Expr::Text(text)),
            Ok([go::Format::Value(go::Verb::Text, value)]) => Shown::Text(value),
            Ok([go::Format::Value(_, value)]) => Shown::Value(value),
            Ok(padded) => Shown::Format(padded.into()),
            Err(format) if format.is_empty() => Shown::Text(go::Expr::Text(String::new())),
            Err(format) => Shown::Format(format),
        }
    }
}

fn verb(ty: &Type) -> go::Verb {
    match ty {
        Type::Reference(to) => verb(to),
        Type::Integer(_) => go::Verb::Integer,
        Type::Str | Type::String => go::Verb::Text,
        _ => go::Verb::Value,
    }
}

fn is_in_order(pieces: &[Piece], values: &[go::Expr]) -> bool {
    let has_effect = |id: &ArgumentId| values[id.0].has_effect();
    let evaluated = (0..values.len()).map(ArgumentId).filter(has_effect);
    let mut evaluated = evaluated.peekable();
    let shown: Vec<Vec<ArgumentId>> = pieces.iter().map(Piece::arguments).collect();
    let has_width_to_check = shown.iter().any(|shown| shown.len() > 1);
    evaluated.peek().is_none()
        || !has_width_to_check && shown.into_iter().flatten().filter(has_effect).eq(evaluated)
}

impl Lowering<'_, '_> {
    pub(super) fn text(&mut self, source: &Message<Type>) -> Lifted {
        let (before, format) = self.format(source);
        let value = self.formatted(format);
        Lifted { before, value }
    }

    fn formatted(&mut self, format: Vec<go::Format>) -> go::Expr {
        let formatted = match Shown::from(format) {
            Shown::Text(value) => return value,
            Shown::Value(value) => go::Expr::Call {
                callee: go::Callee::Sprint,
                arguments: vec![value],
            },
            Shown::Format(format) => go::Expr::Formatted(format),
        };
        self.support.packages.insert(Package::Fmt);
        formatted
    }

    fn format(&mut self, source: &Message<Type>) -> (Vec<go::Statement>, Vec<go::Format>) {
        let (before, values) = self.operands(&source.arguments);
        let is_in_order = is_in_order(&source.pieces, &values);
        let values = source.arguments.iter().zip(values);
        let values = values.map(|(argument, value)| {
            if is_in_order || !value.has_effect() {
                return (Vec::new(), value);
            }
            let before = Vec::new();
            let (name, before) = self.local(&argument.ty, Lifted { before, value });
            (before, go::Expr::Local(name))
        });
        let (stored, values): (Vec<_>, Vec<_>) = values.unzip();
        let before = before.into_iter().chain(stored.into_iter().flatten());
        let format = source.pieces.iter().map(|piece| match piece {
            Piece::Text(text) => go::Format::Text(text.clone()),
            Piece::Argument { id, padding } => {
                let shown = &source.arguments[id.0].ty;
                let value = converted(values[id.0].clone(), ty(self.support.named, shown));
                match padding {
                    None => go::Format::Value(verb(shown), value),
                    Some(padding) => {
                        let width = match padding.width {
                            Width::Literal(width) => Width::Literal(width),
                            Width::Argument(id) => {
                                let helper = HelperName::CheckedWidth;
                                self.support.helpers.insert(helper);
                                Width::Argument(go::Expr::Call {
                                    callee: go::Callee::Helper {
                                        helper,
                                        type_argument: None,
                                    },
                                    arguments: vec![values[id.0].clone()],
                                })
                            }
                        };
                        self.padded(verb(shown), value, padding, width)
                    }
                }
            }
        });
        let format = format.collect();
        (before.collect(), format)
    }

    fn padded(
        &mut self,
        verb: go::Verb,
        value: go::Expr,
        Padding {
            fill,
            alignment,
            has_zeros,
            ..
        }: &Padding<ArgumentId>,
        width: Width<go::Expr>,
    ) -> go::Format {
        let is_integer = verb == go::Verb::Integer;
        let by_type = match is_integer {
            true => Alignment::Right,
            false => Alignment::Left,
        };
        let helper = match (alignment.unwrap_or(by_type), fill) {
            _ if is_integer && *has_zeros => {
                return go::Format::Padded(go::Padded::Zeros, width, verb, value);
            }
            (Alignment::Left, ' ') => {
                return go::Format::Padded(go::Padded::End, width, verb, value);
            }
            (Alignment::Right, ' ') => {
                return go::Format::Padded(go::Padded::Start, width, verb, value);
            }
            (Alignment::Left, _) => HelperName::PadEnd,
            (Alignment::Center, _) => HelperName::PadBoth,
            (Alignment::Right, _) => HelperName::PadStart,
        };
        self.support.helpers.insert(helper);
        let text = self.formatted(vec![go::Format::Value(verb, value)]);
        let width = match width {
            Width::Literal(width) => go::Expr::Integer {
                sign: Sign::Positive,
                magnitude: width.into(),
            },
            Width::Argument(width) => width,
        };
        let fill = go::Expr::Text(fill.to_string());
        let padded = go::Expr::Call {
            callee: go::Callee::Helper {
                helper,
                type_argument: None,
            },
            arguments: vec![text, width, fill],
        };
        go::Format::Value(go::Verb::Text, padded)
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
    fn when_text_with_placeholders_then_returns_the_verb_of_each_type() {
        let cases = [
            (r#"format!("")"#, r#"return """#),
            (r#"format!("50% {{}}")"#, r#"return "50% {}""#),
            (r#"format!("{c}")"#, "return c"),
            (r#"format!("{a}")"#, "return fmt.Sprint(a)"),
            (r#"format!("{b}")"#, "return fmt.Sprint(b)"),
            (r#"format!("{}", 1)"#, "return fmt.Sprint(int32(1))"),
            (
                r#"format!("{a}: {b}, {c}", )"#,
                r#"return fmt.Sprintf("%d: %v, %s", a, b, c)"#,
            ),
            (
                r#"format!("{a}%\n{}", &c)"#,
                r#"return fmt.Sprintf("%d%%\n%s", a, c)"#,
            ),
            (
                r#"format!("{0}{x}{0}", 1u8, x = a / 2)"#,
                r#"return fmt.Sprintf("%d%d%d", uint8(1), a/2, uint8(1))"#,
            ),
        ];
        for (body, expected) in cases {
            let source =
                format!("fn f(a: i32, b: bool, c: String, d: usize) -> String {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_text_with_blank_padding_then_returns_a_width_in_the_verb() {
        let cases = [
            ("{a:5}", r#"return fmt.Sprintf("%5d", a)"#),
            ("{a:<5}", r#"return fmt.Sprintf("%-5d", a)"#),
            ("{c:5}", r#"return fmt.Sprintf("%-5s", c)"#),
            ("{c:>5}", r#"return fmt.Sprintf("%5s", c)"#),
            ("{b:5}", r#"return fmt.Sprintf("%-5v", b)"#),
            ("{b:>5}", r#"return fmt.Sprintf("%5v", b)"#),
            ("{a:05}", r#"return fmt.Sprintf("%05d", a)"#),
            ("{a:*<05}", r#"return fmt.Sprintf("%05d", a)"#),
            ("{c:05}", r#"return fmt.Sprintf("%-5s", c)"#),
            (
                "{a:0d$}",
                r#"return fmt.Sprintf("%0*d", checkedWidth(d), a)"#,
            ),
        ];
        for (format, expected) in cases {
            let body = format!("format!(\"{format}\")");
            let source =
                format!("fn f(a: i32, b: bool, c: String, d: usize) -> String {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_text_with_padding_that_go_does_not_have_then_returns_the_helper_for_it() {
        let cases = [
            ("{c:^5}", r#"return padBoth(c, 5, " ")"#),
            ("{a:^5}", r#"return padBoth(fmt.Sprint(a), 5, " ")"#),
            ("{b:*<5}", r#"return padEnd(fmt.Sprint(b), 5, "*")"#),
            ("{c:値>5}", r#"return padStart(c, 5, "値")"#),
            (
                "{a:*>d$}",
                r#"return padStart(fmt.Sprint(a), checkedWidth(d), "*")"#,
            ),
            (
                "{c:*^05}!",
                r#"return fmt.Sprintf("%s!", padBoth(c, 5, "*"))"#,
            ),
        ];
        for (format, expected) in cases {
            let body = format!("format!(\"{format}\")");
            let source =
                format!("fn f(a: i32, b: bool, c: String, d: usize) -> String {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_text_with_calls_then_returns_them_once_in_the_order_written() {
        let cases = [
            (
                r#"format!("{} {}", h(), h())"#,
                "return fmt.Sprintf(\"%d %d\", H(), H())",
            ),
            (
                r#"format!("{1} {0} {a}", h(), h())"#,
                "var value uint = H()\nvar value2 uint = H()\nreturn fmt.Sprintf(\"%d %d %d\", value2, value, a)",
            ),
            (
                r#"format!("{0} {0}", h())"#,
                "var value uint = H()\nreturn fmt.Sprintf(\"%d %d\", value, value)",
            ),
            (
                r#"format!("{:1$}", s.g(), h())"#,
                "var value uint8 = s.G()\nvar value2 uint = H()\nreturn fmt.Sprintf(\"%*d\", checkedWidth(value2), value)",
            ),
            (
                r#"format!("{a} {}", { a += 1; a })"#,
                "var value uint8\n{\na = add(a, 1)\nvalue = a\n}\nreturn fmt.Sprintf(\"%d %d\", a, value)",
            ),
            (
                r#"format!("{} {}", v[0], format!("{a}!"))"#,
                "return fmt.Sprintf(\"%d %s\", elementAt(v, 0), fmt.Sprintf(\"%d!\", a))",
            ),
            (
                r#"format!("{} {}", format!("{}!", v[0]), h())"#,
                "return fmt.Sprintf(\"%s %d\", fmt.Sprintf(\"%d!\", v[0]), H())",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct S {{ a: u8 }} impl S {{ fn g(&mut self) -> u8 {{ self.a }} }} fn h() -> usize {{ 1 }} fn f(mut a: u8, mut s: S, v: Vec<u8>) -> String {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }
}
