use crate::go;
use crate::lower::statements::Destination;
use crate::lower::{Lifted, Lowering};
use crate::names::LocalName;
use crate::program::{Expr, LoopForm, LoopId, Statement, Type};

pub(super) struct Enclosing {
    label: String,
    used_label: Option<LocalName>,
    destination: Destination,
}

#[derive(Clone, Copy)]
pub(super) enum Innermost {
    Loop,
    Switch,
}

impl Lowering<'_> {
    pub(super) fn looping(
        &mut self,
        label: Option<&String>,
        form: &LoopForm<Type>,
        body: &[Statement<Type>],
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let outside = self.scope.enter();
        let innermost = std::mem::replace(&mut self.innermost, Innermost::Loop);
        let depth = self.loops.len();
        self.loops.push(Enclosing {
            label: label.cloned().unwrap_or_else(|| "loop".to_string()),
            used_label: None,
            destination: destination.clone(),
        });
        let (clause, before) = match form {
            LoopForm::Endless => (go::Clause::Endless, Vec::new()),
            LoopForm::While(condition) => match self.value(condition) {
                Lifted { before, value } if before.is_empty() => (go::Clause::While(value), before),
                Lifted { before, value } => {
                    let left = go::Statement::If {
                        condition: go::Expr::Not(Box::new(value)),
                        then: vec![go::Statement::Break(None)],
                        otherwise: Vec::new(),
                    };
                    let before = before.into_iter().chain([left]);
                    (go::Clause::Endless, before.collect())
                }
            },
        };
        let body = before.into_iter().chain(self.statements(body)).collect();
        let label = self.loops[depth].used_label.take();
        self.loops.truncate(depth);
        self.innermost = innermost;
        self.scope.leave(outside);
        vec![go::Statement::For {
            label,
            clause,
            body,
        }]
    }

    pub(super) fn switching<T>(&mut self, build: impl FnOnce(&mut Self) -> T) -> T {
        let innermost = std::mem::replace(&mut self.innermost, Innermost::Switch);
        let switch = build(self);
        self.innermost = innermost;
        switch
    }

    pub(super) fn left(
        &mut self,
        target: LoopId,
        value: Option<&Expr<Type>>,
    ) -> Vec<go::Statement> {
        let label = match self.innermost {
            Innermost::Loop if self.is_innermost(target) => None,
            _ => Some(target),
        };
        let left = |lowering: &mut Self| {
            let label = label.map(|target| lowering.label(target));
            go::Statement::Break(label)
        };
        let Some(value) = value else {
            return vec![left(self)];
        };
        let destination = self.loops[target.0].destination.clone();
        let delivered = self.deliver(value, &destination);
        let left = match destination {
            Destination::Return => None,
            Destination::Place(_) | Destination::Discard => Some(left(self)),
        };
        delivered.into_iter().chain(left).collect()
    }

    pub(super) fn continued(&mut self, target: LoopId) -> go::Statement {
        let label = match self.is_innermost(target) {
            true => None,
            false => Some(self.label(target)),
        };
        go::Statement::Continue(label)
    }

    fn is_innermost(&self, target: LoopId) -> bool {
        target.0 + 1 == self.loops.len()
    }

    fn label(&mut self, target: LoopId) -> LocalName {
        let Enclosing {
            label, used_label, ..
        } = &mut self.loops[target.0];
        let used = used_label.get_or_insert_with(|| self.labels.introduce(label));
        used.clone()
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
    fn when_looping_with_each_form_then_returns_its_clause() {
        let cases = [
            (
                "loop {}",
                "for {
                }",
            ),
            (
                "while a == 1 {} None",
                "for a == 1 {
                }
                return None[uint8]()",
            ),
            (
                "while g(a)? == 1 {} None",
                "for {
                var option Option[uint8] = G(a)
                if !option.some {
                return None[uint8]()
                }
                if !(option.value == 1) {
                break
                }
                }
                return None[uint8]()",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn g(a: u8) -> Option<u8> {{ g(a) }} fn f(a: u8) -> Option<u8> {{ {body} }}"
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
    fn when_left_with_value_then_returns_it_delivered_before_the_break() {
        let cases = [
            (
                "loop { break a }",
                "for {
                return a
                }",
            ),
            (
                "let b = loop { break a }; b",
                "var b uint8
                for {
                b = a
                break
                }
                return b",
            ),
            (
                "loop { break a }; a",
                "for {
                _ = a
                break
                }
                return a",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: u8) -> u8 {{ {body} }}");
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
    fn when_left_with_switch_around_it_then_returns_the_label_of_the_loop() {
        let cases = [
            (
                "loop { match a { 0 => break, _ => {} } }",
                "loop:
                for {
                switch a {
                case 0:
                break loop
                default:
                }
                }",
            ),
            (
                "loop { match a { 0 => continue, _ => {} } }",
                "for {
                switch a {
                case 0:
                continue
                default:
                }
                }",
            ),
            (
                "loop { match b { Some(_) => break, None => {} } }",
                "for {
                if b.some {
                break
                }
                }",
            ),
            (
                "loop { match a { 0 => loop { break }, _ => {} } }",
                "for {
                switch a {
                case 0:
                for {
                break
                }
                default:
                }
                }",
            ),
            (
                "loop { match b { Some(1) | None => break, Some(2) => {}, _ => {} } }",
                "loop:
                for {
                switch {
                case b.some && b.value == 1, !b.some:
                break loop
                case b.some && b.value == 2:
                default:
                }
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: u8, b: Option<u8>) {{ {body} }}");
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
    fn when_label_with_outer_loop_then_returns_one_name_for_each_loop() {
        let cases = [
            (
                "'a: loop { loop { break 'a } }",
                "a:
                for {
                for {
                break a
                }
                }",
            ),
            (
                "'a: loop { loop { continue 'a } }",
                "a:
                for {
                for {
                continue a
                }
                }",
            ),
            (
                "'a: loop { 'a: loop { break 'a } }",
                "for {
                for {
                break
                }
                }",
            ),
            (
                "'go: loop { while true { if a { break 'go } continue 'go } }",
                "go_:
                for {
                for true {
                if a {
                break go_
                }
                continue go_
                }
                }",
            ),
            (
                "'a: while a { loop { break 'a } } 'a: loop { loop { break 'a } }",
                "a:
                for a {
                for {
                break a
                }
                }
                a2:
                for {
                for {
                break a2
                }
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: bool) {{ {body} }}");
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
}
