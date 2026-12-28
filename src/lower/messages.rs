use crate::go;
use crate::lower::{Form, Lifted, Lowering, converted, form, ty};
use crate::names::{ExportedName, HelperName, Package};
use crate::primitive::{Alignment, Derived, Ending, Padding, Presentation, Sign, Stream, Width};
use crate::program::{ArgumentId, Expr, Kind, Message, Piece, Type};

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
            Ok([go::Format::Value(_, go::Expr::Character(character))]) => {
                Shown::Text(go::Expr::Text(character.to_string()))
            }
            Ok([go::Format::Value(go::Verb::Character, value)]) => Shown::Text(go::Expr::Call {
                callee: go::Callee::Conversion(go::Type::String),
                arguments: vec![value],
            }),
            Ok(cut @ [go::Format::Value(go::Verb::TextUpTo(_), _)]) => Shown::Format(cut.into()),
            Ok([go::Format::Value(_, value)]) => Shown::Value(value),
            Ok(padded) => Shown::Format(padded.into()),
            Err(format) if format.is_empty() => Shown::Text(go::Expr::Text(String::new())),
            Err(format) => Shown::Format(format),
        }
    }
}

pub(super) fn without_references(ty: &Type) -> &Type {
    match ty {
        Type::Reference(to) => without_references(to),
        ty => ty,
    }
}

fn shown_inside(ty: &Type, value: go::Expr) -> (&Type, go::Expr) {
    match ty {
        Type::Reference(to) => shown_inside(to, value),
        Type::Box(inside) => shown_inside(inside, go::Expr::Pointee(Box::new(value))),
        ty => (ty, value),
    }
}

fn helper_for(alignment: Alignment) -> HelperName {
    match alignment {
        Alignment::Left => HelperName::PadEnd,
        Alignment::Center => HelperName::PadBoth,
        Alignment::Right => HelperName::PadStart,
    }
}

fn is_same_for_debugging(ty: &Type, has_sign: bool, precision: Option<u16>) -> bool {
    match ty {
        Type::Integer(_) => !has_sign,
        Type::Bool => precision.is_none(),
        _ => false,
    }
}

fn is_in_order<V>(pieces: &[Piece], values: &[V], has_effect: impl Fn(&V) -> bool) -> bool {
    let has_effect = |id: &ArgumentId| has_effect(&values[id.0]);
    let evaluated = (0..values.len()).map(ArgumentId).filter(has_effect);
    let mut evaluated = evaluated.peekable();
    let shown: Vec<Vec<ArgumentId>> = pieces.iter().map(Piece::arguments).collect();
    let has_width_to_check = shown.iter().any(|shown| shown.len() > 1);
    evaluated.peek().is_none()
        || !has_width_to_check && shown.into_iter().flatten().filter(has_effect).eq(evaluated)
}

fn may_have_effect(source: &Expr<Type>) -> bool {
    match &source.kind {
        Kind::Bool(_)
        | Kind::Integer { .. }
        | Kind::Float(_)
        | Kind::Character(_)
        | Kind::Byte(_)
        | Kind::Text(_)
        | Kind::Constant(_)
        | Kind::Local(_) => false,
        Kind::Borrow(operand)
        | Kind::Dereference(operand)
        | Kind::Field {
            receiver: operand, ..
        } => may_have_effect(operand),
        _ => true,
    }
}

pub(super) fn form_of_message(source: &Message<Type>) -> Form {
    let start = match is_in_order(&source.pieces, &source.arguments, may_have_effect) {
        true => Form::Expression,
        false => Form::ExpressionAfterStatements,
    };
    source.arguments.iter().map(form).fold(start, Form::max)
}

impl Lowering<'_, '_> {
    pub(super) fn text(&mut self, source: &Message<Type>) -> Lifted {
        let (before, format) = self.format(source);
        let value = self.formatted(format);
        Lifted { before, value }
    }

    pub(super) fn print(
        &mut self,
        stream: Stream,
        ending: Ending,
        source: &Message<Type>,
    ) -> Vec<go::Statement> {
        let (before, format) = self.format(source);
        let with_format = |mut format: Vec<go::Format>| {
            if ending == Ending::Line {
                format.push(go::Format::Text("\n".to_string()));
            }
            go::Printed::Format(format)
        };
        let may_be_mistaken = |value: &go::Expr| match value {
            go::Expr::Text(text) => {
                text.contains('%') || ending == Ending::Line && text.ends_with('\n')
            }
            value => value.is_constant(),
        };
        let printed = match Shown::from(format) {
            Shown::Text(go::Expr::Text(text)) if text.is_empty() => {
                go::Printed::Value(None, ending)
            }
            Shown::Text(value) if may_be_mistaken(&value) => {
                with_format(vec![go::Format::Value(go::Verb::Text, value)])
            }
            Shown::Text(value) | Shown::Value(value) => go::Printed::Value(Some(value), ending),
            Shown::Format(format) => with_format(format),
        };
        self.support.packages.insert(Package::Fmt);
        if stream == Stream::Error {
            self.support.packages.insert(Package::Os);
        }
        let print = go::Statement::Print { stream, printed };
        before.into_iter().chain([print]).collect()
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
        let is_in_order = is_in_order(&source.pieces, &values, go::Expr::has_effect);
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
            Piece::Argument {
                id,
                presentation,
                padding,
                precision,
            } => {
                let argument = &source.arguments[id.0].ty;
                let (shown, value) = shown_inside(argument, values[id.0].clone());
                let value = converted(value, ty(self.support.named, shown));
                let padding = padding.as_ref().map(|padding| {
                    let width = match padding.width {
                        Width::Literal(width) => Width::Literal(width),
                        Width::Argument(id) => {
                            let width = vec![values[id.0].clone()];
                            Width::Argument(self.helped(HelperName::CheckedWidth, None, width))
                        }
                    };
                    (padding, width)
                });
                if let Presentation::Debug { layout, has_sign } = *presentation
                    && !is_same_for_debugging(shown, has_sign, *precision)
                {
                    let format = go::DebugFormat {
                        layout,
                        has_sign,
                        padding: padding.map(|(padding, width)| go::DebugPadding {
                            has_zeros: padding.has_zeros,
                            width,
                            fill: padding.fill,
                            pad: padding.alignment.map(helper_for),
                        }),
                        precision: *precision,
                    };
                    return go::Format::Value(go::Verb::Text, self.debugged(shown, value, format));
                }
                let (verb, value) = self.shown(shown, value, *precision);
                match padding {
                    None => go::Format::Value(verb, value),
                    Some((padding, width)) => self.padded(shown, (verb, value), padding, width),
                }
            }
        });
        let format = format.collect();
        (before.collect(), format)
    }

    fn debugged(&mut self, ty: &Type, value: go::Expr, format: go::DebugFormat) -> go::Expr {
        let pad = format.padding.as_ref().and_then(|padding| padding.pad);
        let helpers = [HelperName::DebugFormat].into_iter().chain(pad);
        self.support.helpers.extend(helpers);
        let derived = Derived::Debug;
        let by = self.support.passed(derived, ty);
        go::Expr::Call {
            callee: go::Callee::Derived { derived, by },
            arguments: vec![value, go::Expr::DebugFormat(Box::new(format))],
        }
    }

    fn shown(
        &mut self,
        ty: &Type,
        value: go::Expr,
        precision: Option<u16>,
    ) -> (go::Verb, go::Expr) {
        let (ty, value) = match ty {
            Type::ParseError(_) => {
                let method = ExportedName::from("Error").into();
                let receiver = Box::new(value);
                let callee = go::Callee::Method { receiver, method };
                let arguments = Vec::new();
                (&Type::String, go::Expr::Call { callee, arguments })
            }
            ty => (ty, value),
        };
        let verb = match (ty, precision) {
            (Type::Float(_), None) => {
                let text = self.helped(HelperName::FormatFloat, None, vec![value]);
                return (go::Verb::Text, text);
            }
            (Type::Float(_), Some(precision)) => {
                let (sign, magnitude) = (Sign::Positive, precision.into());
                let arguments = vec![value, go::Expr::Integer { sign, magnitude }];
                let text = self.helped(HelperName::FormatDecimals, None, arguments);
                return (go::Verb::Text, text);
            }
            (Type::Integer(_), _) => go::Verb::Integer,
            (Type::Char, _) => go::Verb::Character,
            (Type::Str | Type::String, None) => go::Verb::Text,
            (Type::Str | Type::String, Some(precision)) => go::Verb::TextUpTo(precision),
            _ => go::Verb::Value,
        };
        (verb, value)
    }

    fn padded(
        &mut self,
        ty: &Type,
        (verb, value): (go::Verb, go::Expr),
        Padding {
            fill,
            alignment,
            has_zeros,
            ..
        }: &Padding<ArgumentId>,
        width: Width<go::Expr>,
    ) -> go::Format {
        let by_type = match ty {
            Type::Integer(_) | Type::Float(_) => Alignment::Right,
            _ => Alignment::Left,
        };
        let filling = || Some(go::Expr::Text(fill.to_string()));
        let (helper, fill) = match (ty, alignment.unwrap_or(by_type), fill) {
            (Type::Integer(_), ..) if *has_zeros => {
                return go::Format::Padded(go::Padded::Zeros, width, verb, value);
            }
            (Type::Float(_), ..) if *has_zeros => (HelperName::PadZeros, None),
            (_, Alignment::Left, ' ') => {
                return go::Format::Padded(go::Padded::End, width, verb, value);
            }
            (_, Alignment::Right, ' ') => {
                return go::Format::Padded(go::Padded::Start, width, verb, value);
            }
            (_, alignment, _) => (helper_for(alignment), filling()),
        };
        let text = self.formatted(vec![go::Format::Value(verb, value)]);
        let width = match width {
            Width::Literal(width) => go::Expr::Integer {
                sign: Sign::Positive,
                magnitude: width.into(),
            },
            Width::Argument(width) => width,
        };
        let arguments = [text, width].into_iter().chain(fill);
        let padded = self.helped(helper, None, arguments.collect());
        go::Format::Value(go::Verb::Text, padded)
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
    use std::collections::BTreeSet;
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
            (r#"format!("{e}")"#, "return fmt.Sprint(**e)"),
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
            let source = format!(
                "fn f(a: i32, b: bool, c: String, d: usize, e: &Box<Box<u8>>) -> String {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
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
            let package = PackageName::Library(package.parse().unwrap());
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
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_text_with_floats_then_returns_the_helper_that_writes_them_as_rust() {
        let cases = [
            ("a.to_string()", "formatFloat(a)"),
            (r#"format!("{a}")"#, "formatFloat(a)"),
            (r#"format!("{}", 1.5f32)"#, "formatFloat(float32(1.5))"),
            (r#"format!("{a:.2}")"#, "formatDecimals(a, 2)"),
            (
                r#"format!("{a:.0}%")"#,
                r#"fmt.Sprintf("%s%%", formatDecimals(a, 0))"#,
            ),
            (
                r#"format!("{a:8.3}")"#,
                r#"fmt.Sprintf("%8s", formatDecimals(a, 3))"#,
            ),
            (
                r#"format!("{a:<8}")"#,
                r#"fmt.Sprintf("%-8s", formatFloat(a))"#,
            ),
            (
                r#"format!("{:08.2}", &a)"#,
                "padZeros(formatDecimals(a, 2), 8)",
            ),
            (r#"format!("{a:^8}")"#, r#"padBoth(formatFloat(a), 8, " ")"#),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: f64) -> String {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("func F(a float64) string {{\n\treturn {expected}\n}}\n");
            assert!(file.contains(&expected), "{body}: {file}");
        }
    }

    #[test]
    fn when_text_with_precision_then_returns_it_only_where_it_cuts_text() {
        let cases = [
            ("{a:.2}", r#"fmt.Sprintf("%.2s", a)"#),
            ("{a:>6.2}", r#"fmt.Sprintf("%6.2s", a)"#),
            ("{a:*<6.2}", r#"padEnd(fmt.Sprintf("%.2s", a), 6, "*")"#),
            ("{b:.2}", "fmt.Sprint(b)"),
            ("{b:06.2}", r#"fmt.Sprintf("%06d", b)"#),
        ];
        for (text, expected) in cases {
            let source = format!("fn f(a: &str, b: u8) -> String {{ format!(\"{text}\") }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(
                file.contains(&format!("return {expected}\n")),
                "{text}: {file}"
            );
        }
    }

    #[test]
    fn when_text_with_characters_then_returns_them_as_text_and_not_as_numbers() {
        let cases = [
            ("a.to_string()", "string(a)"),
            ("'b'.to_string()", "\"b\""),
            ("(97 as char).to_string()", "string(rune(97))"),
            (r#"format!("{a}")"#, "string(a)"),
            (
                r#"format!("{a}{}", &'b')"#,
                r#"fmt.Sprintf("%c%c", a, 'b')"#,
            ),
            (r#"format!("{a:3}")"#, r#"fmt.Sprintf("%-3c", a)"#),
            (r#"format!("{a:>3}")"#, r#"fmt.Sprintf("%3c", a)"#),
            (r#"format!("{a:03}")"#, r#"fmt.Sprintf("%-3c", a)"#),
            (r#"format!("{a:^3}")"#, r#"padBoth(string(a), 3, " ")"#),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: char) -> String {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("func F(a rune) string {{\n\treturn {expected}\n}}\n");
            assert!(file.contains(&expected), "{body}: {file}");
        }
    }

    #[test]
    fn when_print_with_each_macro_then_returns_the_function_that_writes_the_same() {
        let cases = [
            ("println!()", "fmt.Println()"),
            ("println!(\"\")", "fmt.Println()"),
            ("println!(\"a\")", "fmt.Println(\"a\")"),
            ("println!(\"{a}\")", "fmt.Println(a)"),
            ("println!(\"{}\", a / 2)", "fmt.Println(a / 2)"),
            ("println!(\"{a} {b}\")", "fmt.Printf(\"%d %v\\n\", a, b)"),
            ("print!(\"\")", "fmt.Print()"),
            ("print!(\"{c}\")", "fmt.Print(c)"),
            ("print!(\"{a:5}\")", "fmt.Printf(\"%5d\", a)"),
            ("eprintln!()", "fmt.Fprintln(os.Stderr)"),
            ("eprintln!(\"{}\", a / 2)", "fmt.Fprintln(os.Stderr, a/2)"),
            (
                "eprintln!(\"{a:5}\")",
                "fmt.Fprintf(os.Stderr, \"%5d\\n\", a)",
            ),
            ("eprint!(\"a\")", "fmt.Fprint(os.Stderr, \"a\")"),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: i32, b: bool, c: String, d: usize) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_print_with_text_that_go_vet_may_mistake_then_returns_it_as_an_argument() {
        let cases = [
            (r#"println!("5%")"#, r#"fmt.Printf("%s\n", "5%")"#),
            (r#"print!("5%")"#, r#"fmt.Printf("%s", "5%")"#),
            (r#"println!("a\n")"#, r#"fmt.Printf("%s\n", "a\n")"#),
            (r#"println!("{}", '\n')"#, r#"fmt.Printf("%s\n", "\n")"#),
            (
                r#"println!("{}", "x".to_string() + "\n")"#,
                r#"fmt.Printf("%s\n", "x"+"\n")"#,
            ),
            (
                r#"println!("{}", "5%".to_string() + "d")"#,
                r#"fmt.Printf("%s\n", "5%"+"d")"#,
            ),
            (
                r#"print!("{}", "5%".to_string() + "d")"#,
                r#"fmt.Printf("%s", "5%"+"d")"#,
            ),
            (
                r#"println!("{}", 10u8 as char)"#,
                r#"fmt.Printf("%s\n", string(rune(10)))"#,
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: i32, b: bool, c: String, d: usize) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_print_with_text_that_go_vet_accepts_then_returns_it_as_a_value() {
        let cases = [
            (r#"print!("a\n")"#, r#"fmt.Print("a\n")"#),
            (
                r#"println!("{}", c + "%d\n")"#,
                r#"fmt.Println(c + "%d\n")"#,
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: i32, b: bool, c: String, d: usize) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_statement_with_panic_then_returns_its_text_as_the_value() {
        let cases = [
            ("panic!()", "panic(\"explicit panic\")"),
            ("panic!(\"5%\")", "panic(\"5%\")"),
            ("panic!(\"{c}\")", "panic(c)"),
            ("panic!(\"a {a}\")", "panic(fmt.Sprintf(\"a %d\", a))"),
            (
                "panic!(\"{}\", { let e = a; e })",
                "var value int32\n{\nvar e int32 = a\nvalue = e\n}\npanic(fmt.Sprint(value))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: i32, b: bool, c: String, d: usize) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_print_with_calls_then_returns_them_once_in_the_order_written() {
        let cases = [
            (
                r#"println!("{} {}", h(), h())"#,
                "fmt.Printf(\"%d %d\\n\", H(), H())",
            ),
            (
                r#"println!("{1} {0} {a}", h(), h())"#,
                "var value uint = H()\nvar value2 uint = H()\nfmt.Printf(\"%d %d %d\\n\", value2, value, a)",
            ),
            (
                r#"println!("{0} {0}", h())"#,
                "var value uint = H()\nfmt.Printf(\"%d %d\\n\", value, value)",
            ),
            (
                r#"println!("{:1$}", s.g(), h())"#,
                "var value uint8 = s.G()\nvar value2 uint = H()\nfmt.Printf(\"%*d\\n\", checkedWidth(value2), value)",
            ),
            (
                r#"println!("{a} {}", { a += 1; a })"#,
                "var value uint8\n{\na = add(a, 1)\nvalue = a\n}\nfmt.Printf(\"%d %d\\n\", a, value)",
            ),
            (
                r#"println!("{} {}", v[0], format!("{a}!"))"#,
                "fmt.Printf(\"%d %s\\n\", elementAt(v, 0), fmt.Sprintf(\"%d!\", a))",
            ),
            (
                r#"println!("{} {}", format!("{}!", v[0]), h())"#,
                "fmt.Printf(\"%s %d\\n\", fmt.Sprintf(\"%d!\", v[0]), H())",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct S {{ a: u8 }} impl S {{ fn g(&mut self) -> u8 {{ self.a }} }} fn h() -> usize {{ 1 }} fn f(mut a: u8, mut s: S, v: Vec<u8>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_text_with_call_before_it_then_returns_the_calls_in_the_order_written() {
        let cases = [
            (
                r#"g(h(), format!("{} {}", h(), h()))"#,
                "return G(H(), fmt.Sprintf(\"%d %d\", H(), H()))",
            ),
            (
                r#"g(h(), format!("{1} {0}", h(), h()))"#,
                "var value uint = H()\nvar value2 uint = H()\nvar value3 uint = H()\nreturn G(value, fmt.Sprintf(\"%d %d\", value3, value2))",
            ),
            (
                r#"g(h(), format!("{:1$}", h(), a))"#,
                "var value uint = H()\nvar value2 uint = H()\nreturn G(value, fmt.Sprintf(\"%*d\", checkedWidth(a), value2))",
            ),
            (
                r#"g(h(), format!("{1} {0} {2}", a, &s.a, 1u8))"#,
                "return G(H(), fmt.Sprintf(\"%d %d %d\", s.A, a, uint8(1)))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct S {{ a: u8 }} fn h() -> usize {{ 1 }} fn g(a: usize, b: String) -> String {{ b }} fn f(a: usize, s: S) -> String {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_text_with_an_error_of_parse_then_returns_what_its_method_says() {
        let cases = [
            ("a.to_string()", "a.Error()"),
            ("format!(\"{b}\")", "b.Error()"),
            ("format!(\"{c}\")", "c.Error()"),
            ("format!(\"n: {a}\")", "fmt.Sprintf(\"n: %s\", a.Error())"),
            ("format!(\"{a:>9}\")", "fmt.Sprintf(\"%9s\", a.Error())"),
            ("format!(\"{a:.2}\")", "fmt.Sprintf(\"%.2s\", a.Error())"),
            ("format!(\"{a:*^9}\")", "padBoth(a.Error(), 9, \"*\")"),
        ];
        for (text, expected) in cases {
            let source = format!(
                "use std::{{num::{{ParseFloatError, ParseIntError}}, str::ParseBoolError}};
                fn f(a: ParseIntError, b: &ParseFloatError, c: &Box<ParseBoolError>) -> String {{ {text} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn {expected}\n}}\n");
            assert!(file.ends_with(&expected), "{text}: {file}");
        }
    }

    #[test]
    fn when_text_with_debug_then_returns_the_function_of_the_type_with_the_options() {
        let cases = [
            ("{b:?}", "fmt.Sprint(b)"),
            ("{b:5?}", r#"fmt.Sprintf("%5d", b)"#),
            ("{b:#.1?}", "fmt.Sprint(b)"),
            ("{b:+?}", "debugInteger(b, debugFormat{hasSign: true})"),
            ("{c:?}", "fmt.Sprint(c)"),
            ("{c:+5?}", r#"fmt.Sprintf("%-5v", c)"#),
            ("{c:.1?}", "debugBool(c, debugFormat{precision: new(1)})"),
            ("{a:?}", "debugString(a, debugFormat{})"),
            (
                "{a:?}: {a}",
                r#"fmt.Sprintf("%s: %s", debugString(a, debugFormat{}), a)"#,
            ),
            (
                "{g:?}",
                "debugRanges(debugInteger[uint8])(g, debugFormat{})",
            ),
            (
                "{g:05?}",
                "debugRanges(debugInteger[uint8])(g, debugFormat{hasZeros: true, width: 5})",
            ),
            ("{e:?}", "(*e).debug(debugFormat{})"),
            ("{e:#?}", "(*e).debug(debugFormat{isIndented: true})"),
            ("{e:5?}", "(*e).debug(debugFormat{width: 5})"),
            (
                "{e:+#05.2?}",
                "(*e).debug(debugFormat{isIndented: true, hasSign: true, hasZeros: true, width: 5, precision: new(2)})",
            ),
            (
                r#"{e:\"<d$?}"#,
                r#"(*e).debug(debugFormat{width: checkedWidth(d), fill: "\"", pad: padEnd})"#,
            ),
            ("{e:^5?}", "(*e).debug(debugFormat{width: 5, pad: padBoth})"),
            (
                "{e:*>5?}",
                r#"(*e).debug(debugFormat{width: 5, fill: "*", pad: padStart})"#,
            ),
        ];
        for (text, expected) in cases {
            let source = format!(
                "#[derive(Debug)] struct S {{}}
                fn f(a: &str, b: u8, c: bool, d: usize, e: &Box<S>, g: std::ops::Range<u8>) -> String {{ format!(\"{text}\") }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn {expected}\n}}\n");
            assert!(file.ends_with(&expected), "{text}: {file}");
        }
    }

    #[test]
    fn when_text_with_debug_then_returns_the_helpers_it_calls() {
        let every_format = [
            HelperName::DebugFormat,
            HelperName::PadStart,
            HelperName::PadEnd,
            HelperName::PadZeros,
        ];
        let cases = [
            (
                "char",
                "*^5?",
                vec![
                    HelperName::DebugChar,
                    HelperName::EscapeChar,
                    HelperName::EscapedRunes,
                    HelperName::PadBoth,
                ],
            ),
            (
                "std::process::ExitCode",
                "?",
                vec![
                    HelperName::DebugExitCode,
                    HelperName::DebugValues,
                    HelperName::DebugInteger,
                ],
            ),
            (
                "std::num::ParseIntError",
                "?",
                vec![
                    HelperName::DebugParseIntError,
                    HelperName::DebugFields,
                    HelperName::DebugIntErrorKind,
                ],
            ),
            (
                "std::num::ParseFloatError",
                "?",
                vec![HelperName::DebugParseFloatError, HelperName::DebugFields],
            ),
            (
                "f32",
                "?",
                vec![
                    HelperName::DebugFloat,
                    HelperName::FormatFloat,
                    HelperName::FormatDecimals,
                ],
            ),
            (
                "Result<(), ()>",
                "?",
                vec![
                    HelperName::DebugResults,
                    HelperName::DebugValues,
                    HelperName::DebugUnit,
                ],
            ),
            (
                "std::ops::Range<u8>",
                "?",
                vec![HelperName::DebugRanges, HelperName::DebugInteger],
            ),
            (
                "std::ops::RangeInclusive<u8>",
                "?",
                vec![HelperName::DebugInclusiveRanges, HelperName::DebugInteger],
            ),
            (
                "std::ops::RangeFrom<u8>",
                "?",
                vec![HelperName::DebugRangesFrom, HelperName::DebugInteger],
            ),
        ];
        for (ty, form, expected) in cases {
            let source = format!("fn f(a: {ty}) -> String {{ format!(\"{{a:{form}}}\") }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let shared = lower(&PackageName::Library(package.parse().unwrap()), &program).shared;
            let helpers = shared.into_iter().filter_map(|shared| match shared {
                Shared::Helper(helper) => Some(helper),
                _ => None,
            });
            let expected = expected.into_iter().chain(every_format);
            assert_eq!(helpers.collect::<BTreeSet<_>>(), expected.collect(), "{ty}");
        }
    }
}
