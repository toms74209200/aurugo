use crate::go;
use crate::lower::{Form, Lifted, Lowering, boxed, converted, form, member, name_of_value, ty};
use crate::primitive::{Logical, Operator};
use crate::program::{
    Block, Control, Expr, Kind, Let, Local, Place, Statement, Storage, StoredField, Type, Usage,
};

#[derive(Clone)]
pub(super) enum Destination {
    Return,
    Place(go::Subject),
    Discard,
}

impl Destination {
    fn receive(&self, value: go::Expr, ty: go::Type) -> go::Statement {
        match self {
            Destination::Return => go::Statement::Return(Some(value)),
            Destination::Place(place) if value == place.clone().into() => {
                go::Statement::Discard(value)
            }
            Destination::Place(place) => go::Statement::Assign {
                place: place.clone(),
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
                } = &self.locals[local.0];
                let (name, statements) = match init {
                    Some(init) => self.variable(name, init),
                    None => {
                        let name = self.scope.introduce(name);
                        let declare = go::Statement::Declare {
                            name: name.clone(),
                            ty: ty(self.definitions, declared),
                        };
                        (name, vec![declare])
                    }
                };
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
            Statement::Assign { place, value } => {
                let is_direct = |(field, _): &(StoredField, Type)| field.storage == Storage::Direct;
                if place.fields.iter().all(is_direct) {
                    let variable = self.names[&place.local].clone();
                    let fields = place.fields.iter();
                    let path = fields.map(|(field, _)| go::Member::Exported(field.name.clone()));
                    let path = path.collect();
                    let destination = Destination::Place(go::Subject { variable, path });
                    let statements = self.deliver(value, &destination);
                    self.changes.add(self.names[&place.local].clone());
                    return statements;
                }
                let lifted = self.value(value);
                self.changed(place, lifted)
            }
            Statement::Calculate {
                place,
                operator,
                value,
            } => {
                let Lifted { before, value } = self.value(value);
                let variable = go::Expr::Local(self.names[&place.local].clone());
                let read = place
                    .fields
                    .iter()
                    .fold(variable, |receiver, (field, _)| member(receiver, field));
                let value = self.calculation(*operator, None, read, value);
                self.changed(place, Lifted { before, value })
            }
            Statement::Break { target, value } => self.left(*target, value.as_ref()),
            Statement::Continue(target) => vec![self.continued(*target)],
            Statement::Return(None) => vec![go::Statement::Return(None)],
            Statement::Return(Some(value)) => self.deliver(value, &Destination::Return),
        }
    }

    fn changed(&mut self, place: &Place<Type>, lifted: Lifted) -> Vec<go::Statement> {
        let Lifted { before, value } = lifted;
        let variable = self.names[&place.local].clone();
        self.changes.add(variable.clone());
        let stored = self.store(variable.into(), &place.fields, value);
        before.into_iter().chain(stored).collect()
    }

    fn store(
        &mut self,
        mut place: go::Subject,
        fields: &[(StoredField, Type)],
        value: go::Expr,
    ) -> Vec<go::Statement> {
        let Some(((field, ty), inside)) = fields.split_first() else {
            return vec![go::Statement::Assign { place, value }];
        };
        place.path.push(go::Member::Exported(field.name.clone()));
        match field.storage {
            Storage::Direct => self.store(place, inside, value),
            Storage::Boxed if inside.is_empty() => {
                let value = boxed(value);
                vec![go::Statement::Assign { place, value }]
            }
            Storage::Boxed => {
                let opened = Lifted {
                    before: Vec::new(),
                    value: go::Expr::Unboxed(Box::new(place.clone().into())),
                };
                let (name, opened) = self.stored(name_of_value(ty), ty, opened);
                let stored = self.store(name.clone().into(), inside, value);
                let value = boxed(go::Expr::Local(name));
                let closed = go::Statement::Assign { place, value };
                opened.into_iter().chain(stored).chain([closed]).collect()
            }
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
            Control::Loop { label, form, body } => {
                self.looping(label.as_ref(), form, body, destination)
            }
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
    fn when_statement_with_let_without_value_then_returns_declaration() {
        let cases = [
            ("let b: bool; g(b)", "var b bool\nG(b)"),
            ("let b: bool;", "var b bool\n_ = b"),
            ("let b; b = a", "var b bool\n_ = b\nb = a"),
        ];
        for (body, expected) in cases {
            let source = format!("fn g(a: bool) {{}} fn f(a: bool) {{ {body} }}");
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
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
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
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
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
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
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
