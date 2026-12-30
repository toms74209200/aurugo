use crate::at_least_one::AtLeastOne;
use crate::error::{Error, Reason};
use crate::program::{
    Arm, Block, Checked, Condition, Control, Expr, Kind, LastArm, MatchedValue, Pattern, Statement,
    Tried,
};
use crate::resolve::flow::Point;
use crate::resolve::inference::matching::{Alternatives, Matched};
use crate::resolve::inference::statements::{End, Evaluated};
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
        otherwise: Point,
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
                            let line = value.line;
                            let (value, subject) = self.subject_of(value, None)?;
                            let outside = self.visible.len();
                            let pattern = self.pattern(alternatives, subject, outside)?;
                            let float_tests = std::mem::take(&mut self.float_tests);
                            self.float_tests_of_matches.push(float_tests);
                            let value = self.opened_by(line, value, &pattern.bindings())?;
                            match pattern {
                                Pattern::Cases(cases) => {
                                    Checked::Matches(MatchedValue { value, cases })
                                }
                                pattern @ Pattern::Anything(_) => {
                                    before.push(self.bound(pattern, value));
                                    return Ok((conditions, before));
                                }
                            }
                        }
                    };
                    self.flow.may_go_to(otherwise);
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
        let [if_not, after] = [(); 2].map(|()| self.flow.point());
        let Tested { conditions, bound } = self.conditions(conditions, if_not)?;
        let then = self.block(then, expected)?;
        self.flow.may_go_to(after);
        self.flow.goes_on_at(if_not);
        self.visible.truncate(outside);
        let reads = std::mem::take(&mut self.reads);
        let otherwise = self.block(otherwise, expected)?;
        self.flow.goes_to(after);
        let read_otherwise = std::mem::replace(&mut self.reads, reads);
        let ends = [then.ty(), otherwise.ty()];
        let mut alike = |branch: Evaluated| {
            let end = self.behind_as_few_layers(line, &ends, branch.end)?;
            Ok(Evaluated { end, ..branch })
        };
        let [then, otherwise] = [alike(then)?, alike(otherwise)?];
        let end = self.joined(line, then.ty(), otherwise.ty())?;
        let then = Evaluated {
            statements: bound.into_iter().chain(then.statements).collect(),
            end: then.end,
        };
        let Some(conditions) = conditions else {
            return Ok(match then.end {
                End::Never(_) => Evaluated::of(Control::Block(then.into()), end),
                End::Unit | End::Value(_) => then,
            });
        };
        self.reads.extend(read_otherwise);
        let is_chain = !conditions.more.is_empty();
        let conditions = Box::new(conditions);
        if let (true, End::Never(_)) = (is_chain, &then.end) {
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
        (value, subject): (OpenExpr, Matched),
        otherwise: &syntax::Block,
    ) -> Result<Evaluated, Error> {
        let reads = std::mem::take(&mut self.reads);
        let after = self.flow.point();
        self.flow.may_go_to(after);
        let otherwise = self.block(otherwise, None)?;
        self.flow.goes_on_at(after);
        let read_otherwise = std::mem::replace(&mut self.reads, reads);
        let End::Never(_) = otherwise.end else {
            let line = pattern.line;
            let reason = Reason::Types;
            return Err(Error { line, reason });
        };
        let outside = self.visible.len();
        let line = pattern.line;
        let pattern = self.alternative(pattern, subject, outside)?;
        let float_tests = std::mem::take(&mut self.float_tests);
        self.float_tests_of_matches.push(float_tests);
        let value = self.opened_by(line, value, &pattern.bindings())?;
        let statement = match pattern {
            Pattern::Cases(cases) => {
                self.reads.extend(read_otherwise);
                let matched = MatchedValue { value, cases };
                let otherwise = otherwise.into();
                Statement::Unless { matched, otherwise }
            }
            pattern @ Pattern::Anything(_) => self.bound(pattern, value),
        };
        Ok(statement.into())
    }

    pub(super) fn matches(
        &mut self,
        syntax::Matched {
            alternatives,
            value,
        }: &syntax::Matched,
        guard: Option<&syntax::Expr>,
    ) -> Result<OpenExpr, Error> {
        let (value, subject) = self.subject_of(value, None)?;
        let outside = self.visible.len();
        let after = self.flow.point();
        self.flow.may_go_to(after);
        let (alternatives, float_tests) = self.guarded(alternatives, guard, subject)?;
        self.flow.goes_to(after);
        self.float_tests_of_matches.push(float_tests);
        let ty = Inferred::Value(Value::Bool);
        let (pattern, guard) = match alternatives {
            Alternatives::Unguarded(pattern) => (pattern, None),
            Alternatives::Guarded { tries, guard } if tries.more.is_empty() => {
                (tries.first, Some(guard))
            }
            Alternatives::Guarded { tries, guard } => {
                self.only_read_in_guard(outside);
                self.visible.truncate(outside);
                let [body, otherwise] = [true, false].map(|found| Block {
                    statements: Vec::new(),
                    value: Some(Box::new(Expr {
                        ty,
                        kind: Kind::Bool(found),
                    })),
                });
                let tried = Tried::Guarded { tries, guard };
                let kind = Kind::Control(Control::Match {
                    subject: Box::new(value),
                    arms: vec![Arm { tried, body }],
                    last: LastArm {
                        pattern: Pattern::Anything(Vec::new()),
                        body: otherwise,
                    },
                });
                return Ok(Expr { ty, kind });
            }
        };
        self.visible.truncate(outside);
        let kind = match pattern {
            Pattern::Cases(cases) => {
                let matched = Box::new(MatchedValue { value, cases });
                Kind::Matches { matched, guard }
            }
            pattern @ Pattern::Anything(_) => {
                let always = || {
                    let kind = Kind::Bool(true);
                    Box::new(Expr { ty, kind })
                };
                Kind::Control(Control::Block(Block {
                    statements: vec![self.bound(pattern, value)],
                    value: Some(guard.unwrap_or_else(always)),
                }))
            }
        };
        Ok(Expr { ty, kind })
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::program::Type;
    use crate::resolve::resolve;
    use std::rc::Rc;

    #[test]
    fn when_resolve_with_zero_after_a_zero_of_the_other_sign_then_returns_error_with_its_line() {
        let cases = [
            "if let (0.0, 1)\n| (-0.0, _) = a { 1 } else { 2 }",
            "while let (0.0, 1)\n| (-0.0, _) = a {} 1",
            "let ((0.0, 1)\n| (-0.0, _)) = a else { return 1 }; 2",
            "if matches!(a, (0.0, 1)\n| (-0.0, _)) { 1 } else { 2 }",
            "if matches!(a, (0.0, 1)\n| (-0.0, _) if b.1 == 1) { 1 } else { 2 }",
        ];
        for body in cases {
            let source = format!("fn f(a: (f64, u8), b: (f64, u8)) -> u8 {{ {body} }}");
            let construct = "zero after a zero of the other sign at the same place";
            let name = "-0.0".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Error { line: 2, reason };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_zeros_in_patterns_of_different_values_then_returns_no_error() {
        let cases = [
            "if let (0.0, 1) = a && let (-0.0, _) = b { 1 } else { 2 }",
            "while let (0.0, 1) = a { let (-0.0, _) = b else { return 1 }; } 2",
            "let (0.0, 1) = a else { return 1 }; if matches!(b, (-0.0, _)) { 2 } else { 3 }",
            "if matches!(a, (0.0, 1)) || matches!(b, (-0.0, _)) { 1 } else { 2 }",
        ];
        for body in cases {
            let source = format!("fn f(a: (f64, u8), b: (f64, u8)) -> u8 {{ {body} }}");
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), None, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_name_outside_its_pattern_then_returns_error_with_its_line() {
        let cases = [
            ("if let Some(b) = b\n{ 1 } else { 2 }", 1),
            ("if let Some(b) = a { 1 } else {\nb }", 2),
            ("if let Some(b) = a {}\nb", 2),
            ("while let Some(b) = a {}\nb", 2),
            ("let Some(b) = a else {\nreturn b };\n1", 2),
            (
                "if matches!(a, Some(b) if b > 1)\n&& b > 1 { 1 } else { 2 }",
                2,
            ),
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
            ("let _ = matches!(a.1,\nOk(_));", 2),
            ("let _ = matches!(a.1, Some(b)\nif b);", 2),
        ];
        for (body, line) in cases {
            let source = format!("fn f(a: (bool, Option<u8>)) {{ {body} }}");
            let reason = Reason::Types;
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line, reason }), "{body}");
        }
    }

    #[test]
    fn when_matches_with_guard_that_can_run_twice_then_returns_the_match_that_it_stands_for() {
        let cases = [
            "(b, 1) | (1, b) if b > 1",
            "(b @ 1, _) | (_, b) if { let c = b; c > 1 }",
        ];
        for arm in cases {
            let [found, same] = [
                format!("matches!(a, {arm})"),
                format!("match a {{ {arm} => true, _ => false }}"),
            ]
            .map(|body| {
                let source = format!("fn f(a: (u8, u8), b: bool) -> bool {{ b && {body} && b }}");
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            });
            assert_eq!(found, same, "{arm}");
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
                "while let b = a { if b > 1 { break; } c = b; } c",
                "loop { let b = a; if b > 1 { break; } c = b; } c",
            ),
            (
                "let d = c; let b = a else { return d }; b",
                "let d = c; let b = a; b",
            ),
            (
                "if matches!(a, b) { 1 } else { c }",
                "if { let b = a; true } { 1 } else { c }",
            ),
            (
                "if matches!(a, b if b > 1) { 1 } else { c }",
                "if { let b = a; b > 1 } { 1 } else { c }",
            ),
        ];
        for (body, same) in cases {
            let [found, expected] = [body, same].map(|body| {
                let source = format!("fn f(a: u8, mut c: u8) -> u8 {{ {body} }}");
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            });
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_branches_with_dropped_else_then_returns_its_type() {
        let source = "fn f(a: bool) { let b = if let _ = a { return } else { Some(a) }; }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let types = program.functions[0].locals.iter().map(|local| &local.ty);
        let expected = [Type::Bool, Type::Option(Rc::new(Type::Bool))];
        assert!(types.eq(&expected), "{program:?}");
    }
}
