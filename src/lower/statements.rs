use crate::go;
use crate::lower::{Form, Lifted, Lowering, converted, form, ty};
use crate::names::LocalName;
use crate::primitive::{Logical, Operator};
use crate::program::{Block, Control, Expr, Kind, Let, Local, Statement, Type, Usage};

pub(super) enum Destination {
    Return,
    Variable(LocalName),
    Discard,
}

impl Destination {
    fn receive(&self, value: go::Expr, ty: go::Type) -> go::Statement {
        match self {
            Destination::Return => go::Statement::Return(Some(value)),
            Destination::Variable(name) => go::Statement::Assign {
                name: name.clone(),
                value,
            },
            Destination::Discard => match value {
                go::Expr::Call {
                    callee: callee @ (go::Callee::Item(_) | go::Callee::Helper { .. }),
                    arguments,
                } => go::Statement::Call { callee, arguments },
                value => go::Statement::Discard(converted(value, ty)),
            },
        }
    }
}

impl Lowering<'_> {
    pub(super) fn body(
        &mut self,
        source: &Block<Type>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let outside = self.scope.enter();
        let statements = source.statements.iter();
        let statements: Vec<_> = statements
            .flat_map(|statement| self.statement(statement))
            .collect();
        let value = source.value.iter();
        let value: Vec<_> = value
            .flat_map(|value| self.deliver(value, destination))
            .collect();
        self.scope.leave(outside);
        statements.into_iter().chain(value).collect()
    }

    fn statement(&mut self, source: &Statement<Type>) -> Vec<go::Statement> {
        match source {
            Statement::Let(Let { local, init }) => {
                let Local { name, usage, .. } = &self.locals[local.0];
                let (name, statements) = self.variable(name, init);
                self.names.insert(*local, name.clone());
                let discard = match usage {
                    Usage::Read => None,
                    Usage::NeverRead => Some(go::Statement::Discard(go::Expr::Local(name))),
                };
                statements.into_iter().chain(discard).collect()
            }
            Statement::Evaluate(value) => self.deliver(value, &Destination::Discard),
            Statement::Call {
                function,
                arguments,
            } => {
                let arguments: Vec<_> = arguments.iter().collect();
                let (before, arguments) = self.operands(&arguments);
                let callee = go::Callee::Item(function.clone());
                let call = go::Statement::Call { callee, arguments };
                before.into_iter().chain([call]).collect()
            }
            Statement::Control(control) => self.control(control, &Destination::Discard),
            Statement::Return(None) => vec![go::Statement::Return(None)],
            Statement::Return(Some(value)) => self.deliver(value, &Destination::Return),
        }
    }

    fn control(&mut self, source: &Control<Type>, destination: &Destination) -> Vec<go::Statement> {
        match source {
            Control::If {
                condition,
                then,
                otherwise,
            } => {
                let Lifted { before, value } = self.value(condition);
                let branches = go::Statement::If {
                    condition: value,
                    then: self.body(then, destination),
                    otherwise: self.body(otherwise, destination),
                };
                before.into_iter().chain([branches]).collect()
            }
            Control::Match {
                subject,
                arms,
                otherwise,
            } => self.matching(subject, arms, otherwise.as_ref(), destination),
            Control::Block(block) => vec![go::Statement::Block(self.body(block, destination))],
        }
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
                let right = match &right.kind {
                    Kind::Control(Control::Block(block)) => self.body(block, destination),
                    _ => {
                        let outside = self.scope.enter();
                        let right = self.deliver(right, destination);
                        self.scope.leave(outside);
                        right
                    }
                };
                let skipped =
                    |value| vec![destination.receive(go::Expr::Bool(value), go::Type::Bool)];
                let (then, otherwise) = match operator {
                    Logical::And => (right, skipped(false)),
                    Logical::Or => (skipped(true), right),
                };
                let branches = go::Statement::If {
                    condition: value,
                    then,
                    otherwise,
                };
                before.into_iter().chain([branches]).collect()
            }
            Kind::Try { .. } if matches!(destination, Destination::Discard) => {
                self.value(source).before
            }
            _ => {
                let Lifted { before, value } = self.value(source);
                let received = destination.receive(value, ty(self.definitions, &source.ty));
                before.into_iter().chain([received]).collect()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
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
        ];
        for (statement, expected) in cases {
            let source = format!(
                "fn g(a: u8) -> u8 {{ a }}
                fn h(a: u8) {{}}
                fn f(a: u8) {{ {statement} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{statement}");
        }
    }

    #[test]
    fn when_statement_with_unused_question_mark_then_returns_only_its_check() {
        let source = "fn f(a: Option<u8>) -> Option<bool> { a?; Some(true) }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let file = lower(&package, &program).to_string();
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
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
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
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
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
        let program = resolve(&parse(source).unwrap()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let file = lower(&package, &program).to_string();
        let expected = "
	if a {
		var b bool = a
		return b
	} else {
";
        assert!(file.contains(expected), "{file}");
    }
}
