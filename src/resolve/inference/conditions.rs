use crate::at_least_one::AtLeastOne;
use crate::error::{Error, Reason};
use crate::program::{Checked, Condition, Control, MatchedValue, Pattern, Statement};
use crate::resolve::inference::matching::Matched;
use crate::resolve::inference::statements::{End, Evaluated, bound};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Unknown, Value};
use crate::syntax;

pub(super) struct Tested {
    pub(super) conditions: Option<AtLeastOne<Condition<Inferred, Unknown>>>,
    pub(super) bound: Vec<Statement<Inferred, Unknown>>,
}

impl Inference<'_> {
    pub(super) fn conditions(
        &mut self,
        source: &AtLeastOne<syntax::Condition>,
    ) -> Result<Tested, Error> {
        let start = (Vec::new(), Vec::new());
        let (conditions, bound) =
            source
                .iter()
                .try_fold(start, |(mut conditions, mut before), next| {
                    let checked = match next {
                        syntax::Condition::Holds(condition) => {
                            Checked::Holds(self.typed(condition, Inferred::Value(Value::Bool))?)
                        }
                        syntax::Condition::Matches(matched) => {
                            let syntax::Matched {
                                alternatives,
                                value,
                            } = &**matched;
                            let value = self.expr(value, None)?;
                            let outside = self.visible.len();
                            match self.pattern(alternatives, Matched::new(value.ty), outside)? {
                                Pattern::Cases(cases) => {
                                    Checked::Matches(MatchedValue { value, cases })
                                }
                                pattern @ Pattern::Anything(_) => {
                                    before.push(bound(pattern, value));
                                    return Ok((conditions, before));
                                }
                            }
                        }
                    };
                    conditions.push(Condition { before, checked });
                    Ok((conditions, Vec::new()))
                })?;
        Ok(Tested {
            conditions: AtLeastOne::new(conditions),
            bound,
        })
    }

    pub(super) fn branches(
        &mut self,
        line: usize,
        conditions: &AtLeastOne<syntax::Condition>,
        [then, otherwise]: [&syntax::Block; 2],
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let outside = self.visible.len();
        let Tested { conditions, bound } = self.conditions(conditions)?;
        let then = self.block(then, expected)?;
        self.visible.truncate(outside);
        let reads = std::mem::take(&mut self.reads);
        let otherwise = self.block(otherwise, expected)?;
        let read_otherwise = std::mem::replace(&mut self.reads, reads);
        let end = self.joined(line, then.ty(), otherwise.ty())?;
        let then = Evaluated {
            statements: bound.into_iter().chain(then.statements).collect(),
            end: then.end,
        };
        let Some(conditions) = conditions else {
            return Ok(match then.end {
                End::Never => Evaluated::of(Control::Block(then.into()), end),
                End::Unit | End::Value(_) => then,
            });
        };
        self.reads.extend(read_otherwise);
        let is_chain = !conditions.more.is_empty();
        let conditions = Box::new(conditions);
        if let (true, End::Never) = (is_chain, &then.end) {
            let left = Statement::Control(Control::If {
                conditions,
                then: then.into(),
                otherwise: Evaluated::default().into(),
            });
            return Ok(Evaluated {
                statements: [left].into_iter().chain(otherwise.statements).collect(),
                end: otherwise.end,
            });
        }
        let control = Control::If {
            conditions,
            then: then.into(),
            otherwise: otherwise.into(),
        };
        Ok(Evaluated::of(control, end))
    }

    pub(super) fn unless(
        &mut self,
        pattern: &syntax::Pattern,
        (value, ty): (OpenExpr, Inferred),
        otherwise: &syntax::Block,
    ) -> Result<Evaluated, Error> {
        let reads = std::mem::take(&mut self.reads);
        let otherwise = self.block(otherwise, None)?;
        let read_otherwise = std::mem::replace(&mut self.reads, reads);
        let End::Never = otherwise.end else {
            let line = pattern.line;
            let reason = Reason::Types;
            return Err(Error { line, reason });
        };
        let outside = self.visible.len();
        let statement = match self.alternative(pattern, Matched::new(ty), outside)? {
            Pattern::Cases(cases) => {
                self.reads.extend(read_otherwise);
                let matched = MatchedValue { value, cases };
                let otherwise = otherwise.into();
                Statement::Unless { matched, otherwise }
            }
            pattern @ Pattern::Anything(_) => bound(pattern, value),
        };
        Ok(statement.into())
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_resolve_with_name_outside_its_pattern_then_returns_error_with_its_line() {
        let cases = [
            ("if let Some(b) = b\n{ 1 } else { 2 }", 1),
            ("if let Some(b) = a { 1 } else {\nb }", 2),
            ("if let Some(b) = a {}\nb", 2),
            ("while let Some(b) = a {}\nb", 2),
            ("let Some(b) = a else {\nreturn b };\n1", 2),
        ];
        for (body, line) in cases {
            let source = format!("fn f(a: Option<u8>) -> u8 {{ {body} }}");
            let construct = "name";
            let name = "b".to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line, reason }), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_condition_of_another_type_then_returns_error_with_its_line() {
        let cases = [
            ("if a.0 && let Some(b) = a.1\n&& b {}", 2),
            ("if let Some(true)\n= a.1 {}", 1),
            ("while let Some(b) = a.1 &&\nb {}", 2),
            ("let\nSome(b) = a.1 else {};", 2),
        ];
        for (body, line) in cases {
            let source = format!("fn f(a: (bool, Option<u8>)) {{ {body} }}");
            let reason = Reason::Types;
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line, reason }), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_pattern_that_always_matches_then_returns_no_test() {
        let cases = [
            (
                "let d = c; if let b = a { b } else { d }",
                "let d = c; { let b = a; b }",
            ),
            (
                "if let b = a && b > 1 { b } else { c }",
                "{ let b = a; if b > 1 { b } else { c } }",
            ),
            (
                "while let b = a { if b > 1 { break; } c = b; } c",
                "loop { let b = a; if b > 1 { break; } c = b; } c",
            ),
            (
                "let d = c; let b = a else { return d }; b",
                "let d = c; let b = a; b",
            ),
        ];
        for (body, same) in cases {
            let [found, expected] = [body, same].map(|body| {
                let source = format!("fn f(a: u8, mut c: u8) -> u8 {{ {body} }}");
                let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
                lower(&"p".parse().unwrap(), &program).files[&ModuleId::ROOT].to_string()
            });
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_branches_with_dropped_else_then_returns_its_type() {
        let source = "fn f(a: bool) { let b = if let _ = a { return } else { Some(a) }; }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let written = lower(&"p".parse().unwrap(), &program).files[&ModuleId::ROOT].to_string();
        assert!(written.contains("\tvar b Option[bool]\n"), "{written}");
    }
}
