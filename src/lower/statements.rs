use crate::go;
use crate::lower::matching::impossible;
use crate::lower::places::{Closing, Taken, Used, value_of_a_map};
use crate::lower::{Form, Lifted, Lowering, converted, form, is_changing, ty};
use crate::names::Package;
use crate::primitive::{Integer, Logical, Operator};
use crate::program::{Block, Control, Expr, Kind, Let, Local, Statement, Type, Usage};

#[derive(Clone)]
pub(super) enum Destination {
    Return,
    Place(go::Target),
    Discard,
}

impl Destination {
    fn has_index(&self) -> bool {
        match self {
            Destination::Place(place) => {
                go::Expr::from(place).any(&|part| matches!(part, go::Expr::Index { .. }))
            }
            Destination::Return | Destination::Discard => false,
        }
    }

    fn reads(&self, changed: &go::Target) -> bool {
        match self {
            Destination::Place(place) => {
                let (place, changed) = (go::Expr::from(place), go::Expr::from(changed));
                place.any(&|part| matches!(part, go::Expr::Index { .. }))
                    && place.any(&|part| *part == changed)
            }
            Destination::Return | Destination::Discard => false,
        }
    }

    pub(super) fn receive(&self, value: go::Expr, ty: go::Type) -> go::Statement {
        match self {
            Destination::Return => go::Statement::Return(Some(value)),
            Destination::Place(place) if value == go::Expr::from(place) => {
                go::Statement::Discard(value)
            }
            Destination::Place(place) => go::Statement::Assign {
                place: place.clone(),
                value,
            },
            Destination::Discard => match value {
                go::Expr::Call {
                    callee:
                        callee @ (go::Callee::Item(_)
                        | go::Callee::Method { .. }
                        | go::Callee::Helper { .. }),
                    arguments,
                } => go::Statement::Call { callee, arguments },
                value => go::Statement::Discard(converted(value, ty)),
            },
        }
    }
}

fn ends_with_exit(statement: &go::Statement) -> bool {
    let body_ends = |body: &Vec<go::Statement>| body.last().is_some_and(ends_with_exit);
    match statement {
        go::Statement::Exit(_) => true,
        go::Statement::If(branches) => branch_ends_with_exit(branches),
        go::Statement::Block(inside) => body_ends(inside),
        go::Statement::Switch {
            cases, otherwise, ..
        }
        | go::Statement::ConditionSwitch { cases, otherwise } => {
            body_ends(otherwise) || cases.iter().any(|(_, body)| body_ends(body))
        }
        go::Statement::TypeSwitch {
            cases, otherwise, ..
        } => body_ends(otherwise) || cases.iter().any(|(_, body)| body_ends(body)),
        go::Statement::Var { .. }
        | go::Statement::Declare { .. }
        | go::Statement::Assign { .. }
        | go::Statement::Append { .. }
        | go::Statement::Discard(_)
        | go::Statement::Call { .. }
        | go::Statement::Return(_)
        | go::Statement::Assert { .. }
        | go::Statement::Panic(_)
        | go::Statement::Print { .. }
        | go::Statement::For { .. }
        | go::Statement::Break(_)
        | go::Statement::Continue(_) => false,
    }
}

fn branch_ends_with_exit(branches: &go::If) -> bool {
    let mut branches =
        std::iter::successors(Some(branches), |branches| match &branches.otherwise {
            go::Else::If(next) => Some(next),
            go::Else::Nothing | go::Else::Block(_) => None,
        });
    branches.any(
        |go::If {
             then, otherwise, ..
         }| {
            let last = match otherwise {
                go::Else::Block(statements) => statements.iter().last(),
                go::Else::Nothing | go::Else::If(_) => None,
            };
            last.into_iter().chain(then.last()).any(ends_with_exit)
        },
    )
}

impl Lowering<'_, '_> {
    pub(super) fn whole_body(
        &mut self,
        source: &Block<Type>,
        result: Option<&go::Type>,
    ) -> Vec<go::Statement> {
        let body = self.body(source, &Destination::Return);
        let needs_end = result.is_some() && body.last().is_some_and(ends_with_exit);
        let end = needs_end.then(impossible);
        body.into_iter().chain(end).collect()
    }

    pub(super) fn body(
        &mut self,
        source: &Block<Type>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let outside = self.scope.enter();
        let statements = self.statements(&source.statements);
        let value = source.value.iter();
        let value: Vec<_> = value
            .flat_map(|value| self.deliver(value, destination))
            .collect();
        self.scope.leave(outside);
        statements.into_iter().chain(value).collect()
    }

    pub(super) fn statements(&mut self, source: &[Statement<Type>]) -> Vec<go::Statement> {
        let statements = source.iter();
        let statements = statements.flat_map(|statement| self.statement(statement));
        statements.collect()
    }

    fn statement(&mut self, source: &Statement<Type>) -> Vec<go::Statement> {
        match source {
            Statement::Let(Let { local, init }) => {
                let Local {
                    name,
                    ty: declared,
                    usage,
                    ..
                } = &self.locals[local.0];
                let (name, statements, closing) = match init {
                    Some(init) if let Some(place) = value_of_a_map(init) => {
                        let name = self.scope.introduce(name);
                        let (copied, closing) = self.copied_from_map(place, Used::Named(&name));
                        (name, copied.before, closing)
                    }
                    Some(init) => {
                        let ((name, statements), after) =
                            self.with_after(|lowering| lowering.variable(name, init));
                        (name, statements, Closing::After(after))
                    }
                    None => {
                        let name = self.scope.introduce(name);
                        let declare = go::Statement::Declare {
                            name: name.clone(),
                            ty: ty(self.support.named, declared),
                        };
                        (name, vec![declare], Closing::After(Vec::new()))
                    }
                };
                self.names.insert(*local, name.clone());
                self.closing.insert(*local, closing);
                if self.is_pointer(*local) {
                    self.changes.pointing(name.clone());
                }
                let discard = match usage {
                    Usage::Read => None,
                    Usage::OnlyChanged | Usage::NeverRead => {
                        Some(go::Statement::Discard(go::Expr::Local(name)))
                    }
                };
                statements.into_iter().chain(discard).collect()
            }
            Statement::Destructure { pattern, value } => self.destructured(pattern, value),
            Statement::Unless { matched, otherwise } => self.unless(matched, otherwise),
            Statement::Evaluate(value) => self.deliver(value, &Destination::Discard),
            Statement::Call(call) => {
                let called = self.call(call);
                let (callee, arguments) = (called.callee, called.arguments);
                let call = go::Statement::Call { callee, arguments };
                let called = called.before.into_iter().chain([call]).chain(called.after);
                called.collect()
            }
            Statement::Control(control) => self.control(control, &Destination::Discard),
            Statement::Leaving(control) => self.control(control, &Destination::Return),
            Statement::Assign { place, value } => self.assign(place, value),
            Statement::Calculate {
                place,
                ty,
                operator,
                value,
            } => self.calculate((place, ty), *operator, value),
            Statement::Change { place, change } => self.change(place, change),
            Statement::Break { target, value } => self.left(*target, value.as_ref()),
            Statement::Continue(target) => vec![self.continued(*target)],
            Statement::Print {
                stream,
                ending,
                message,
            } => self.print(*stream, *ending, message),
            Statement::Panic(message) => {
                let Lifted { before, value } = self.text(message);
                let panic = go::Statement::Panic(value);
                before.into_iter().chain([panic]).collect()
            }
            Statement::Exit(status) => {
                let Lifted { before, value } = self.value(status);
                self.support.packages.insert(Package::Os);
                let status = match value {
                    literal @ (go::Expr::Integer { .. } | go::Expr::Named(_)) => literal,
                    value => go::Expr::Call {
                        callee: go::Callee::Conversion(go::Type::Integer(Integer::Isize)),
                        arguments: vec![value],
                    },
                };
                let exit = go::Statement::Exit(status);
                before.into_iter().chain([exit]).collect()
            }
            Statement::Impossible => vec![impossible()],
            Statement::Return(None) => vec![go::Statement::Return(None)],
            Statement::Return(Some(value)) => self.deliver(value, &Destination::Return),
        }
    }

    fn control(&mut self, source: &Control<Type>, destination: &Destination) -> Vec<go::Statement> {
        match source {
            Control::If {
                conditions,
                then,
                otherwise,
            } => self.branches(conditions, then, otherwise, destination),
            Control::Match {
                subject,
                arms,
                last,
            } => self.matching(subject, arms, last, destination),
            Control::Block(block) => vec![go::Statement::Block(self.body(block, destination))],
            Control::Loop { label, form, body } => {
                self.looping(label.as_ref(), form, body, destination)
            }
        }
    }

    pub(super) fn inside_braces(
        &mut self,
        source: &Expr<Type>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        if let Kind::Control(Control::Block(block)) = &source.kind {
            return self.body(block, destination);
        }
        let outside = self.scope.enter();
        let delivered = self.deliver(source, destination);
        self.scope.leave(outside);
        delivered
    }

    pub(super) fn deliver(
        &mut self,
        source: &Expr<Type>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        match &source.kind {
            Kind::Control(control) => self.control(control, destination),
            Kind::Binary {
                operator: Operator::Logical(operator),
                left,
                right,
            } if form(right) > Form::Expression => {
                let Lifted { before, value } = self.value(left);
                let right = self.inside_braces(right, destination);
                let skipped =
                    |value| vec![destination.receive(go::Expr::Bool(value), go::Type::Bool)];
                let (then, otherwise) = match operator {
                    Logical::And => (right, skipped(false)),
                    Logical::Or => (skipped(true), right),
                };
                let branches = go::Statement::If(Box::new(go::If {
                    condition: value,
                    then,
                    otherwise: otherwise.into(),
                }));
                before.into_iter().chain([branches]).collect()
            }
            Kind::Matches {
                matched,
                guard: Some(guard),
            } if form(source) == Form::Statements => {
                let check = self.matched(matched);
                let skipped = || destination.receive(go::Expr::Bool(false), go::Type::Bool);
                self.satisfied(
                    (check, &[]),
                    &mut |lowering| lowering.deliver(guard, destination),
                    &mut |_| vec![skipped()],
                )
            }
            Kind::Try { .. } | Kind::Done(_) if matches!(destination, Destination::Discard) => {
                self.value(source).before
            }
            _ if is_changing(source) && matches!(destination, Destination::Discard) => {
                let Taken { lifted, after } = self.unstored(source);
                let Lifted { before, value } = lifted;
                let received = destination.receive(value, ty(self.support.named, &source.ty));
                before.into_iter().chain([received]).chain(after).collect()
            }
            _ => {
                let lifted = self.immediate(source);
                let (before, value) = match &source.kind {
                    Kind::Taking { place, .. } if destination.reads(&self.root(place.root)) => {
                        let (name, before) = self.local(&source.ty, lifted);
                        (before, go::Expr::Local(name))
                    }
                    _ if is_changing(source) && destination.has_index() => {
                        let (name, before) = self.local(&source.ty, lifted);
                        (before, go::Expr::Local(name))
                    }
                    _ => (lifted.before, lifted.value),
                };
                let received = destination.receive(value, ty(self.support.named, &source.ty));
                before.into_iter().chain([received]).collect()
            }
        }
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
    fn when_statement_with_unused_value_then_returns_call_or_discard() {
        let cases = [
            ("g(a);", "G(a)"),
            ("a + 1;", "add(a, 1)"),
            ("a;", "_ = a"),
            ("5u8;", "_ = uint8(5)"),
            ("a == 1;", "_ = a == 1"),
            ("Some(g(a));", "_ = Some(G(a))"),
            ("h(g(a));", "H(G(a))"),
            (
                "h({ let b = a; b });",
                "var value uint8\n{\nvar b uint8 = a\nvalue = b\n}\nH(value)",
            ),
            ("{ let b = a; g(b) };", "{\nvar b uint8 = a\nG(b)\n}"),
            (
                "if a == 1 { g(a) } else { a };",
                "if a == 1 {\nG(a)\n} else {\n_ = a\n}",
            ),
            ("();", ""),
            ("let _ = h(a);", "H(a)"),
        ];
        for (statement, expected) in cases {
            let source = format!(
                "fn g(a: u8) -> u8 {{ a }}
                fn h(a: u8) {{}}
                fn f(a: u8) {{ {statement} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{statement}");
        }
    }

    #[test]
    fn when_statement_with_unit_as_a_value_then_returns_what_gives_it_before() {
        let cases = [
            (
                "g((a, b(a)))",
                "B(a)\nG(Tuple2[uint8, struct{}]{Field0: a, Field1: struct{}{}})",
            ),
            (
                "g((c(a), b(a)))",
                "var value uint8 = C(a)\nB(a)\nG(Tuple2[uint8, struct{}]{Field0: value, Field1: struct{}{}})",
            ),
            (
                "g((c(a), ()))",
                "G(Tuple2[uint8, struct{}]{Field0: C(a), Field1: struct{}{}})",
            ),
            (
                "g((a, { let d = a; b(d); })); let d = a; b(d)",
                "{\nvar d uint8 = a\nB(d)\n}\nG(Tuple2[uint8, struct{}]{Field0: a, Field1: struct{}{}})\nvar d uint8 = a\nB(d)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn b(a: u8) {{}} fn c(a: u8) -> u8 {{ a }} fn g(a: (u8, ())) {{}}
                fn f(a: u8) {{ {body} }}"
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
    fn when_statement_with_unused_question_mark_then_returns_only_its_check() {
        let source = "fn f(a: Option<u8>) -> Option<bool> { a?; Some(true) }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
func F(a Option[uint8]) Option[bool] {
	if !a.some {
		return None[bool]()
	}
	return Some(true)
}
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_statement_with_return_then_returns_it_with_the_value_delivered() {
        let cases = [
            ("-> u8", "return a", "return a"),
            (
                "-> u8",
                "return if a == 1 { 2 } else { a }",
                "if a == 1 {\nreturn 2\n} else {\nreturn a\n}",
            ),
            ("", "return;", "return"),
            ("", "return g(a)", "G(a)\nreturn"),
        ];
        for (result, body, expected) in cases {
            let source = format!("fn g(a: u8) {{}} fn f(a: u8) {result} {{ {body} }}");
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
    fn when_statement_with_exit_then_returns_its_status_as_an_int() {
        let cases = [
            ("exit(2)", "os.Exit(2)"),
            ("exit(-1);", "os.Exit(-1)"),
            ("exit(i32::MAX)", "os.Exit(math.MaxInt32)"),
            ("exit(a)", "os.Exit(int(a))"),
            ("exit(*b)", "os.Exit(int(b))"),
            ("exit(c.unwrap())", "os.Exit(int(unwrapOption(c)))"),
            (
                "exit({ let d = a; d })",
                "var value int32\n{\nvar d int32 = a\nvalue = d\n}\nos.Exit(int(value))",
            ),
            ("exit(2); g();", "os.Exit(2)"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::process::exit; fn g() {{}}
                fn f(a: i32, b: &i32, c: Option<i32>) {{ {body} }}"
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
    fn when_body_with_exit_code_then_returns_its_number() {
        let cases = [
            ("ExitCode::SUCCESS", "return 0"),
            ("ExitCode::FAILURE", "return 1"),
            ("std::process::ExitCode::from(7)", "return 7"),
            ("ExitCode::from(a)", "return a"),
            ("ExitCode::from(a & 1)", "return a & 1"),
            ("b.clone()", "return b"),
            ("c.unwrap()", "return unwrapOption(c)"),
            (
                "if *b == ExitCode::SUCCESS { c.unwrap() } else { *b }",
                "if b == 0 {\nreturn unwrapOption(c)\n} else {\nreturn b\n}",
            ),
            (
                "let d = Some(ExitCode::from(7)); d.unwrap()",
                "var d Option[uint8] = Some(uint8(7))\nreturn unwrapOption(d)",
            ),
            (
                "b.exit_process()",
                "os.Exit(int(b))\npanic(\"unreachable\")",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::process::ExitCode;
                fn f(a: u8, b: &ExitCode, c: Option<ExitCode>) -> ExitCode {{ {body} }}"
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
    fn when_body_with_kind_of_an_error_then_returns_its_field_beside_the_constants() {
        let cases = [
            ("a.kind() == &Empty", "return a.Kind == IntErrorKindEmpty"),
            (
                "*a.kind() != IntErrorKind::Zero",
                "return a.Kind != IntErrorKindZero",
            ),
            (
                "b.kind().clone() == std::num::IntErrorKind::NegOverflow",
                "return b.Kind == IntErrorKindNegOverflow",
            ),
            (
                "matches!(a.kind(), InvalidDigit | IntErrorKind::Empty)",
                "return a.Kind == IntErrorKindInvalidDigit || a.Kind == IntErrorKindEmpty",
            ),
            (
                "match *a.kind() { PosOverflow => true, _ => false }",
                "switch a.Kind {\ncase IntErrorKindPosOverflow:\nreturn true\ndefault:\nreturn false\n}",
            ),
            (
                "{ use std::num::IntErrorKind::*; matches!(a.kind(), NegOverflow) }",
                "return a.Kind == IntErrorKindNegOverflow",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::num::{{IntErrorKind::{{self, Empty, InvalidDigit, PosOverflow}}, ParseIntError}};
                fn f(a: &ParseIntError, b: &Box<ParseIntError>) -> bool {{ {body} }}"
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
    fn when_body_with_parse_then_returns_the_function_for_the_type() {
        let cases = [
            ("s.parse::<i8>().ok()", "okOption(parseInt[int8](s))"),
            ("s.parse::<i16>().ok()", "okOption(parseInt[int16](s))"),
            ("s.parse::<u32>().ok()", "okOption(parseInt[uint32](s))"),
            ("t.parse::<i64>().ok()", "okOption(parseInt[int64](t))"),
            ("t.parse::<usize>().ok()", "okOption(parseInt[uint](t))"),
            ("s.parse::<f32>().ok()", "okOption(parseFloat[float32](s))"),
            ("s.parse::<bool>().ok()", "okOption(parseBool(s))"),
            ("s.parse::<f64>().ok()", "okOption(parseFloat[float64](s))"),
            (
                "s.trim().parse::<isize>().ok()",
                "okOption(parseInt[int](strings.TrimSpace(s)))",
            ),
            (
                "\"1\".parse::<u8>().ok()",
                "okOption(parseInt[uint8](\"1\"))",
            ),
        ];
        for (body, expected) in cases {
            let (_, of) = body.split_once('<').unwrap();
            let (of, _) = of.split_once('>').unwrap();
            let source = format!("fn f(s: &str, t: &String) -> Option<{of}> {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn {expected}\n}}\n");
            assert!(file.ends_with(&expected), "{body}: {file}");
        }
    }

    #[test]
    fn when_body_with_parse_then_returns_the_helpers_it_calls() {
        let cases = [
            ("bool", vec![Shared::Helper(HelperName::ParseBool)]),
            (
                "u8",
                vec![Shared::Integer, Shared::Helper(HelperName::ParseInt)],
            ),
            (
                "f32",
                vec![
                    Shared::Helper(HelperName::ParseFloat),
                    Shared::Helper(HelperName::PointFirst),
                    Shared::Helper(HelperName::QuietNan),
                ],
            ),
        ];
        for (ty, expected) in cases {
            let source = format!("fn f(s: &str) -> bool {{ s.parse::<{ty}>().is_ok() }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let shared = lower(&PackageName::Library(package.parse().unwrap()), &program).shared;
            let shared = shared.into_iter();
            let shared = shared.filter(|shared| !matches!(shared, Shared::Library(_)));
            let found: BTreeSet<Shared> = shared.collect();
            assert_eq!(found, expected.into_iter().collect(), "{ty}");
        }
    }

    #[test]
    fn when_body_with_parse_of_a_text_after_statements_then_returns_them_only_where_it_runs() {
        let source = "fn f(a: bool, s: &str) -> bool {
            a && (if s.is_empty() { \"1\" } else { s }).parse::<u8>().is_ok()
        }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "\tif a {
		var value string
		if s == \"\" {
			value = \"1\"
		} else {
			value = s
		}
		return parseInt[uint8](value).ok
	} else {
		return false
	}
}
";
        assert!(file.ends_with(expected), "{file}");
    }

    #[test]
    fn when_whole_body_with_exit_at_its_end_then_returns_a_panic_that_ends_it_for_go() {
        let cases = [
            ("exit(2)", "os.Exit(2)\npanic(\"unreachable\")"),
            (
                "{ let c = a; exit(c) };",
                "{\nvar c int32 = a\nos.Exit(int(c))\n}\npanic(\"unreachable\")",
            ),
            (
                "if a == 1 { exit(2) } else { a }",
                "if a == 1 {\nos.Exit(2)\n} else {\nreturn a\n}\npanic(\"unreachable\")",
            ),
            (
                "if a == 1 { a } else { exit(2) }",
                "if a == 1 {\nreturn a\n} else {\nos.Exit(2)\n}\npanic(\"unreachable\")",
            ),
            (
                "if a == 1 { a } else if a == 2 { exit(2) } else { a }",
                "if a == 1 {\nreturn a\n} else if a == 2 {\nos.Exit(2)\n} else {\nreturn a\n}\npanic(\"unreachable\")",
            ),
            (
                "if a == 1 { exit(2) } a",
                "if a == 1 {\nos.Exit(2)\n}\nreturn a",
            ),
            (
                "match a { 1 => exit(2), _ => a }",
                "switch a {\ncase 1:\nos.Exit(2)\ndefault:\nreturn a\n}\npanic(\"unreachable\")",
            ),
            (
                "match a { 1 => a, _ => exit(2) }",
                "switch a {\ncase 1:\nreturn a\ndefault:\nos.Exit(2)\n}\npanic(\"unreachable\")",
            ),
            (
                "match a { 1 => a, 2.. => exit(2), _ => 3 }",
                "switch {\ncase a == 1:\nreturn a\ncase a >= 2:\nos.Exit(2)\ndefault:\nreturn 3\n}\npanic(\"unreachable\")",
            ),
            (
                "match b { E::A => exit(2), E::B(c) => c }",
                "switch variant := b.(type) {\ncase EA:\nos.Exit(2)\ncase EB:\nvar c int32 = variant.Field0\nreturn c\ndefault:\npanic(\"unreachable\")\n}\npanic(\"unreachable\")",
            ),
            ("loop { exit(2) }", "for {\nos.Exit(2)\n}"),
            (
                "h(|| exit(2))",
                "return H(func() int32 {\nos.Exit(2)\npanic(\"unreachable\")\n})",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::process::exit; enum E {{ A, B(i32) }} fn h(a: impl Fn() -> i32) -> i32 {{ a() }}
                fn f(a: i32, b: E) -> i32 {{ {body} }}"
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
    fn when_statement_with_only_an_if_in_else_then_returns_else_if() {
        let cases = [
            (
                "if a == 1 { g(1); } else if a == 2 { g(2); }",
                "if a == 1 {\nG(1)\n} else if a == 2 {\nG(2)\n}",
            ),
            (
                "if a == 1 { g(1); } else { if a == 2 { g(2); } }",
                "if a == 1 {\nG(1)\n} else if a == 2 {\nG(2)\n}",
            ),
            (
                "g(if a == 1 { 1 } else if a == 2 { 2 } else { a });",
                "var value uint8\nif a == 1 {\nvalue = 1\n} else if a == 2 {\nvalue = 2\n} else {\nvalue = a\n}\nG(value)",
            ),
            (
                "match b { Some(_) => {} None => if a == 1 { g(1); } }",
                "if b.some {\n} else if a == 1 {\nG(1)\n}",
            ),
        ];
        for (body, expected) in cases {
            let source =
                format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8, b: Option<u8>) {{ {body} }}");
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
    fn when_statement_with_more_than_an_if_in_else_then_returns_a_block() {
        let cases = [
            (
                "if a == 1 { g(1); } else { g(3); if a == 2 { g(2); } }",
                "if a == 1 {\nG(1)\n} else {\nG(3)\nif a == 2 {\nG(2)\n}\n}",
            ),
            (
                "if a == 1 { g(1); } else { if a == 2 { g(2); } g(3); }",
                "if a == 1 {\nG(1)\n} else {\nif a == 2 {\nG(2)\n}\nG(3)\n}",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8) {{ {body} }}");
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
    fn when_statement_with_condition_that_needs_statements_in_else_then_returns_them_after_else() {
        let cases = [
            (
                "if a == 1 { g(1); } else if { g(3); a == 2 } { g(2); }",
                "if a == 1 {\nG(1)\n} else {\nvar value bool\n{\nG(3)\nvalue = a == 2\n}\nif value {\nG(2)\n}\n}",
            ),
            (
                "if a == 1 { g(1); } else if a > 1 && { g(3); a == 2 } { g(2); }",
                "if a == 1 {\nG(1)\n} else {\nvar value bool\nif a > 1 {\nG(3)\nvalue = a == 2\n} else {\nvalue = false\n}\nif value {\nG(2)\n}\n}",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8) {{ {body} }}");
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
    fn when_statement_with_let_without_value_then_returns_declaration() {
        let cases = [
            ("let b: bool; g(b)", "var b bool\nG(b)"),
            ("let b: bool;", "var b bool\n_ = b"),
            ("let b; b = a", "var b bool\n_ = b\nb = a"),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: bool) {{}} fn f(a: bool) {{ {body} }}");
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
    fn when_statement_with_assignment_then_returns_value_delivered_into_the_place() {
        let cases = [
            ("a = b.c", "a = b.C"),
            ("b.c = a", "b.C = a"),
            (
                "b.c = if a == 1 { 2 } else { return }",
                "if a == 1 {\nb.C = 2\n} else {\nreturn\n}",
            ),
            ("a = a", "_ = a"),
            ("a = { let c = a; c }", "{\nvar c uint8 = a\na = c\n}"),
        ];
        for (body, expected) in cases {
            let source = format!("struct S {{ c: u8 }} fn f(a: u8, b: S) {{ {body} }}");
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
    fn when_store_with_boxed_fields_then_returns_a_new_box_for_each() {
        let cases = [
            ("a.b = b", "a.B = NewBox(b)"),
            (
                "a.b.f = c",
                "var value B = a.B.Get()\nvalue.F = c\na.B = NewBox(value)",
            ),
            (
                "a.b.d.e.f = c + 1",
                "var value B = a.B.Get()
                var value2 E = value.D.E.Get()
                value2.F = add(c, 1)
                value.D.E = NewBox(value2)
                a.B = NewBox(value)",
            ),
            (
                "a.b.f = if c == 1 { 2 } else { return }",
                "var value uint8
                if c == 1 {
                value = 2
                } else {
                return
                }
                var value2 B = a.B.Get()
                value2.F = value
                a.B = NewBox(value2)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct E {{ d: Option<&'static D>, f: u8 }}
                struct D {{ e: E }}
                struct B {{ a: Option<&'static A>, d: D, f: u8 }}
                struct A {{ b: B }}
                fn f(a: A, b: B, c: u8) {{ {body} }}"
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
    fn when_statement_with_change_after_a_read_then_returns_the_value_read_before_it() {
        let changed = "var value uint8\n{\na = 2\nvalue = a\n}";
        let cases = [
            ("g(a, { a = 2; a })", "G(value2, value)", true),
            ("a + { a = 2; a };", "add(value2, value)", true),
            ("a == { a = 2; a };", "_ = value2 == value", true),
            ("g({ a = 2; a }, a)", "G(value, a)", false),
            ("g(b, { a = 2; a })", "G(b, value)", false),
        ];
        for (body, last, is_saved) in cases {
            let source = format!("fn g(a: u8, b: u8) {{}} fn f(a: u8, b: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let saved = is_saved.then_some("var value2 uint8 = a");
            let expected: Vec<&str> = saved
                .into_iter()
                .chain(changed.lines())
                .chain([last])
                .collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_statement_with_compound_assignment_then_returns_calculation_after_the_value() {
        let cases = [
            ("a += b.c", "a = add(a, b.C)"),
            ("a /= 2", "a = a / 2"),
            ("a /= 0", "a = div(a, 0)"),
            ("b.c -= a", "b.C = sub(b.C, a)"),
            (
                "a *= { a = 3; 2 }",
                "var value uint8\n{\na = 3\nvalue = 2\n}\na = mul(a, value)",
            ),
            (
                "d.e.f %= a",
                "var value E = d.E.Get()
                value.F = rem(d.E.Get().F, a)
                d.E = NewBox(value)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct S {{ c: u8 }}
                struct E {{ d: Option<&'static D>, f: u8 }}
                struct D {{ e: E }}
                fn f(a: u8, b: S, d: D) {{ {body} }}"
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
    fn when_control_with_branch_without_value_then_returns_only_the_other() {
        let cases = [
            ("if a == 1 { g(a) }", "if a == 1 {\nG(a)\n}"),
            (
                "if a == 1 {} else { g(a) }",
                "if a == 1 {\n} else {\nG(a)\n}",
            ),
            (
                "match a { 0 => {} _ => g(a) }",
                "switch a {\ncase 0:\ndefault:\nG(a)\n}",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: u8) {{}} fn f(a: u8) {{ {body} }}");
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
    fn when_deliver_with_block_on_the_right_of_logical_then_returns_its_lets_in_the_branch() {
        let source = "fn f(a: bool) -> bool { a && { let b = a; b } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
	if a {
		var b bool = a
		return b
	} else {
";
        assert!(file.contains(expected), "{file}");
    }
}
