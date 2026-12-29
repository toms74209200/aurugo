use crate::at_least_one::AtLeastOne;
use crate::collections::{self, taking};
use crate::go;
use crate::lower::matching::{Introduction, Reading, Test, conjuncts, joined, unread};
use crate::lower::statements::Destination;
use crate::lower::{Form, Lifted, Lowering, form};
use crate::primitive::Logical;
use crate::program::{
    Block, Case, Checked, Condition, Expr, Kind, Lent, LocalId, MatchedValue, Place, Statement,
    Step, Taking, Type, Usage,
};

type Statements = Vec<go::Statement>;

type Build<'b, 'a, 'd> = &'b mut dyn FnMut(&mut Lowering<'a, 'd>) -> Statements;

#[derive(Default)]
struct Bound {
    in_place: Vec<(LocalId, go::Expr)>,
    apart: Option<AtLeastOne<Test>>,
}

pub(super) struct Check {
    before: Statements,
    conditions: AtLeastOne<go::Expr>,
    changes_places: bool,
    bound: Bound,
}

impl Check {
    fn and(self, next: Check) -> Self {
        let [conditions, more] = [self.conditions, next.conditions].map(|conditions| {
            let AtLeastOne { first, more } = conditions.map(conjuncts);
            more.into_iter().fold(first, AtLeastOne::followed_by)
        });
        let in_place = self.bound.in_place.into_iter();
        Check {
            before: self.before.into_iter().chain(next.before).collect(),
            conditions: conditions.followed_by(more),
            changes_places: self.changes_places || next.changes_places,
            bound: Bound {
                in_place: in_place.chain(next.bound.in_place).collect(),
                apart: next.bound.apart,
            },
        }
    }
}

pub(super) fn is_place(source: &Expr<Type>) -> bool {
    match &source.kind {
        Kind::Local(_) => true,
        Kind::Field {
            receiver: inside, ..
        }
        | Kind::Borrow(inside)
        | Kind::Dereference(inside) => is_place(inside),
        Kind::MutableBorrow(Lent::Place(Place { steps, .. })) => {
            let mut steps = steps.iter();
            steps.all(|step| matches!(step, Step::Field(..)))
        }
        Kind::Tuple(parts) => parts.iter().all(is_place),
        _ => false,
    }
}

fn is_answer_of_a_set(condition: &Expr<Type>) -> bool {
    matches!(
        condition.kind,
        Kind::Taking {
            taking: Taking::Library(collections::Taking::With(
                taking::With::Added | taking::With::Member,
                _
            )),
            ..
        }
    )
}

fn is_bound_apart(cases: &AtLeastOne<Case<Type>>) -> bool {
    match cases.more.is_empty() {
        true => cases.first.inside().into_iter().any(is_bound_apart),
        false => !cases.first.bindings().is_empty(),
    }
}

fn has_variant(cases: &AtLeastOne<Case<Type>>) -> bool {
    cases.iter().any(|case| {
        matches!(case, Case::Variant { .. }) || case.inside().into_iter().any(has_variant)
    })
}

pub(super) fn form_of_matches(matched: &MatchedValue<Type>, guard: Option<&Expr<Type>>) -> Form {
    let MatchedValue { value, cases } = matched;
    match guard {
        Some(guard) if form(guard) > Form::Expression || is_bound_apart(cases) => Form::Statements,
        _ if is_place(value) && !has_variant(cases) => Form::Expression,
        _ => Form::ExpressionAfterStatements,
    }
}

fn unless(condition: go::Expr, then: Statements) -> go::Statement {
    let condition = match condition {
        go::Expr::Not(holds) => *holds,
        holds => go::Expr::Not(Box::new(holds)),
    };
    go::Statement::If(Box::new(go::If {
        condition,
        then,
        otherwise: go::Else::Nothing,
    }))
}

impl<'a, 'd> Lowering<'a, 'd> {
    pub(super) fn matched(&mut self, source: &MatchedValue<Type>) -> Check {
        let MatchedValue { value, cases } = source;
        let bound: Vec<LocalId> = cases.iter().flat_map(Case::bindings).collect();
        let (lifted, mut assertions) = self.subject(value, &bound);
        let Lifted {
            before,
            value: place,
        } = self.apart(&value.ty, lifted, Reading::WhereItStands);
        let tests = self.tests(&mut assertions, cases, &place);
        let read = tests.iter().flat_map(Test::read).chain(assertions.read());
        let discard = unread(&place, read);
        let before = before.into_iter().chain(discard);
        let before = before.chain(assertions.asserted()).collect();
        let conditions = tests.conjunction();
        let bound = match is_bound_apart(cases) {
            true => Bound {
                in_place: Vec::new(),
                apart: Some(tests),
            },
            false => Bound {
                in_place: tests.first.places().into_iter().cloned().collect(),
                apart: None,
            },
        };
        self.matched.extend(bound.in_place.iter().cloned());
        Check {
            before,
            conditions,
            changes_places: false,
            bound,
        }
    }

    fn followed_by(&mut self, check: Check, next: Check) -> Check {
        if next.before.is_empty() || !check.changes_places {
            return check.and(next);
        }
        let answer = Lifted {
            before: check.before,
            value: joined(Logical::And, check.conditions),
        };
        let (name, before) = self.stored("value", &Type::Bool, answer);
        let check = Check {
            before,
            conditions: AtLeastOne {
                first: go::Expr::Local(name),
                more: Vec::new(),
            },
            changes_places: false,
            bound: check.bound,
        };
        check.and(next)
    }

    fn holding(&mut self, source: &Expr<Type>) -> Check {
        let Lifted { before, value } = match &source.kind {
            Kind::Not(operand) if is_answer_of_a_set(operand) => {
                let Lifted { before, value } = self.immediate(operand);
                let value = go::Expr::Not(Box::new(value));
                Lifted { before, value }
            }
            _ if is_answer_of_a_set(source) => self.immediate(source),
            _ => self.value(source),
        };
        let is_call = |part: &go::Expr| matches!(part, go::Expr::Call { .. });
        let changes_places = form(source) > Form::Expression && value.any(&is_call);
        Check {
            before,
            conditions: AtLeastOne {
                first: value,
                more: Vec::new(),
            },
            changes_places,
            bound: Bound::default(),
        }
    }

    fn checked(&mut self, source: &Checked<Type>) -> Check {
        match source {
            Checked::Holds(condition) => self.holding(condition),
            Checked::Matches(matched) => self.matched(matched),
        }
    }

    pub(super) fn matches(
        &mut self,
        matched: &MatchedValue<Type>,
        guard: Option<&Expr<Type>>,
    ) -> Lifted {
        let check = self.matched(matched);
        let check = match guard {
            Some(guard) => check.and(self.holding(guard)),
            None => check,
        };
        Lifted {
            before: check.before,
            value: joined(Logical::And, check.conditions),
        }
    }

    fn needs_variable(&self, value: &Expr<Type>, bound: &Bound) -> bool {
        let opened = match &value.kind {
            Kind::Dereference(operand) => &operand.kind,
            _ => return false,
        };
        let mut in_place = bound.in_place.iter().map(|(local, _)| *local);
        in_place.any(|bound| match opened {
            Kind::Local(local) => bound == *local && self.is_copy(bound),
            Kind::MutableBorrow(Lent::Place(place)) => bound == place.root.local(),
            _ => false,
        })
    }

    fn is_known_with(
        &mut self,
        check: &Check,
        Condition { before, checked }: &Condition<Type>,
    ) -> bool {
        check.bound.apart.is_none()
            && before.is_empty()
            && match checked {
                Checked::Holds(condition) => form(condition) == Form::Expression,
                Checked::Matches(MatchedValue { value, cases }) => {
                    let is_boxed = |part: &go::Expr| matches!(part, go::Expr::Unboxed(_));
                    is_place(value)
                        && !self.needs_variable(value, &check.bound)
                        && !(has_variant(cases) && self.value(value).value.any(&is_boxed))
                }
            }
    }

    fn first_check<'s>(
        &mut self,
        Condition { before, checked }: &Condition<Type>,
        more: &'s [Condition<Type>],
    ) -> (Check, &'s [Condition<Type>]) {
        let before = self.statements(before);
        let first = self.checked(checked);
        let first = Check {
            before: before.into_iter().chain(first.before).collect(),
            ..first
        };
        self.with_known(first, more)
    }

    fn with_known<'s>(
        &mut self,
        check: Check,
        more: &'s [Condition<Type>],
    ) -> (Check, &'s [Condition<Type>]) {
        match more {
            [next, more @ ..] if self.is_known_with(&check, next) => {
                let next = self.checked(&next.checked);
                let check = self.followed_by(check, next);
                self.with_known(check, more)
            }
            _ => (check, more),
        }
    }

    fn binding(&mut self, bound: Bound, build: Build<'_, 'a, 'd>) -> Statements {
        let Bound { in_place, apart } = bound;
        let started = self.changes.now();
        let introduced = in_place
            .into_iter()
            .map(|(local, place)| (local, self.introduced(local), place));
        let introduced: Vec<_> = introduced.collect();
        let apart = apart.iter();
        let apart: Vec<_> = apart
            .flat_map(|tests| self.alternatives(tests, Introduction::New))
            .collect();
        let inside = build(self);
        let bindings = introduced
            .into_iter()
            .flat_map(|(local, (name, ty), init)| {
                let variable = go::Expr::Local(name.clone());
                let is_changed = self.locals[local.0].usage == Usage::OnlyChanged
                    || self.changes.reach(&self.scope, started, &variable);
                let bind = go::Statement::Var { name, ty, init };
                match (self.read.contains(&local), is_changed) {
                    (true, _) => vec![bind],
                    (false, true) => vec![bind, go::Statement::Discard(variable)],
                    (false, false) => Vec::new(),
                }
            });
        bindings.chain(apart).chain(inside).collect()
    }

    pub(super) fn satisfied(
        &mut self,
        (check, more): (Check, &[Condition<Type>]),
        then: Build<'_, 'a, 'd>,
        skipped: Build<'_, 'a, 'd>,
    ) -> Statements {
        let outside = self.scope.enter();
        let body = self.binding(check.bound, &mut |lowering| match more {
            [] => then(lowering),
            [first, more @ ..] => {
                let next = lowering.first_check(first, more);
                lowering.satisfied(next, then, skipped)
            }
        });
        self.scope.leave(outside);
        let branches = go::Statement::If(Box::new(go::If {
            condition: joined(Logical::And, check.conditions),
            then: body,
            otherwise: skipped(self).into(),
        }));
        check.before.into_iter().chain([branches]).collect()
    }

    pub(super) fn branches(
        &mut self,
        conditions: &AtLeastOne<Condition<Type>>,
        then: &Block<Type>,
        otherwise: &Block<Type>,
        destination: &Destination,
    ) -> Statements {
        let tested = self.first_check(&conditions.first, &conditions.more);
        let has_otherwise = !otherwise.statements.is_empty() || otherwise.value.is_some();
        if tested.1.is_empty() || !has_otherwise {
            return self.satisfied(
                tested,
                &mut |lowering| lowering.body(then, destination),
                &mut |lowering| lowering.body(otherwise, destination),
            );
        }
        let flag = match destination {
            Destination::Return => None,
            Destination::Place(_) | Destination::Discard => Some(self.scope.introduce("matched")),
        };
        let inside = self.satisfied(
            tested,
            &mut |lowering| {
                let assign = flag.iter().map(|name| go::Statement::Assign {
                    place: name.clone().into(),
                    value: go::Expr::Bool(true),
                });
                assign.chain(lowering.body(then, destination)).collect()
            },
            &mut |_| Vec::new(),
        );
        let otherwise = self.body(otherwise, destination);
        let Some(name) = flag else {
            return inside.into_iter().chain(otherwise).collect();
        };
        let declare = go::Statement::Declare {
            name: name.clone(),
            ty: go::Type::Bool,
        };
        let inside = [declare].into_iter().chain(inside);
        let otherwise = unless(go::Expr::Local(name), otherwise);
        inside.chain([otherwise]).collect()
    }

    pub(super) fn while_all(
        &mut self,
        conditions: &AtLeastOne<Condition<Type>>,
        body: &[Statement<Type>],
    ) -> (go::Clause, Statements) {
        let (check, more) = self.first_check(&conditions.first, &conditions.more);
        let condition = joined(Logical::And, check.conditions);
        let turn = self.binding(check.bound, &mut |lowering| lowering.turn(more, body));
        if check.before.is_empty() {
            return (go::Clause::While(condition), turn);
        }
        let left = unless(condition, vec![go::Statement::Break(None)]);
        let turn = check.before.into_iter().chain([left]).chain(turn);
        (go::Clause::Endless, turn.collect())
    }

    fn turn(&mut self, conditions: &[Condition<Type>], body: &[Statement<Type>]) -> Statements {
        let [first, more @ ..] = conditions else {
            return self.statements(body);
        };
        let (check, more) = self.first_check(first, more);
        let left = unless(
            joined(Logical::And, check.conditions),
            vec![go::Statement::Break(None)],
        );
        let turn = self.binding(check.bound, &mut |lowering| lowering.turn(more, body));
        check.before.into_iter().chain([left]).chain(turn).collect()
    }

    pub(super) fn unless(
        &mut self,
        matched: &MatchedValue<Type>,
        otherwise: &Block<Type>,
    ) -> Statements {
        let check = self.matched(matched);
        let otherwise = self.body(otherwise, &Destination::Discard);
        let left = unless(joined(Logical::And, check.conditions), otherwise);
        let Bound { in_place, apart } = check.bound;
        let bound = in_place
            .into_iter()
            .flat_map(|(local, place)| self.bind(local, place, Introduction::New));
        let bound: Vec<_> = bound.collect();
        let apart = apart.iter();
        let apart: Vec<_> = apart
            .flat_map(|tests| self.alternatives(tests, Introduction::New))
            .collect();
        let checked = check.before.into_iter().chain([left]);
        checked.chain(bound).chain(apart).collect()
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
    fn when_branches_with_let_then_returns_one_test_while_no_value_needs_a_statement() {
        let cases = [
            (
                "if let Some(x) = a { x } else { 0 }",
                "if a.some {
                    var x uint8 = a.value
                    return x
                } else {
                    return 0
                }",
            ),
            (
                "if let None = a { 1 } else { 0 }",
                "if !a.some {
                    return 1
                } else {
                    return 0
                }",
            ),
            (
                "if let Some(x) = a && x > 2 { 1 } else { 0 }",
                "if a.some && a.value > 2 {
                    return 1
                } else {
                    return 0
                }",
            ),
            (
                "if let Some(x) = s.o && let Some(y) = a && b && x < y { x } else { 0 }",
                "if s.O.some && a.some && b && s.O.value < a.value {
                    var x uint8 = s.O.value
                    return x
                } else {
                    return 0
                }",
            ),
            (
                "if let x = g(1) && x == None { 1 } else { 0 }",
                "var x Option[uint8] = G(1)
                if x == None[uint8]() {
                    return 1
                } else {
                    return 0
                }",
            ),
            (
                "if b && let (Some(x), true) = (a, b) { x } else { 0 }",
                "if b && a.some && b {
                    var x uint8 = a.value
                    return x
                } else {
                    return 0
                }",
            ),
            (
                "if let Some(1 | 2) = a && b { 1 } else { 0 }",
                "if a.some && (a.value == 1 || a.value == 2) && b {
                    return 1
                } else {
                    return 0
                }",
            ),
            (
                "if let (Some(x), y) = (g(1), g(2)) { x } else { 0 }",
                "var option Option[uint8] = G(1)
                var option2 Option[uint8] = G(2)
                _ = option2
                if option.some {
                    var x uint8 = option.value
                    return x
                } else {
                    return 0
                }",
            ),
            (
                "if b && let E::A(x) = e { *x } else { 0 }",
                "asEA, isEA := e.(EA)
                if b && isEA {
                    var x uint8 = asEA.Field0
                    return x
                } else {
                    return 0
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), B }} struct S {{ o: Option<u8> }}
                fn g(a: u8) -> Option<u8> {{ None }}
                fn f(a: Option<u8>, b: bool, s: S, e: &E) -> u8 {{ {body} }}"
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
    fn when_branches_with_value_after_statements_then_returns_a_test_inside_the_test_before() {
        let cases = [
            (
                "if let Some(x) = a && let Some(y) = g(x) && y > x { h(y) }",
                "if a.some {
                    var x uint8 = a.value
                    var option Option[uint8] = G(x)
                    if option.some && option.value > x {
                        var y uint8 = option.value
                        H(y)
                    }
                }",
            ),
            (
                "if let Some(x) = a && let Some(y) = g(1) { h(y) }",
                "if a.some {
                    var option Option[uint8] = G(1)
                    if option.some {
                        var y uint8 = option.value
                        H(y)
                    }
                }",
            ),
            (
                "if let Some(x) = a && let Some(_) = g(1) { h(2) } else { h(3) }",
                "var matched bool
                if a.some {
                    var option Option[uint8] = G(1)
                    if option.some {
                        matched = true
                        H(2)
                    }
                }
                if !matched {
                    H(3)
                }",
            ),
            (
                "let z = if let Some(x) = a && let y = x + 1 && y > 2 { x } else { 3 }; h(z)",
                "var z uint8
                var matched bool
                if a.some {
                    var x uint8 = a.value
                    var y uint8 = add(x, 1)
                    if y > 2 {
                        matched = true
                        z = x
                    }
                }
                if !matched {
                    z = 3
                }
                H(z)",
            ),
            (
                "if let Ok(x) | Err(x) = r && x > 1 { h(1) }",
                "if r.ok || !r.ok {
                    var x uint8
                    switch {
                    case r.ok:
                        x = r.value
                    default:
                        x = r.err
                    }
                    if x > 1 {
                        H(1)
                    }
                }",
            ),
            (
                "if let Some(x) = a && matches!(g(x), Some(1)) { h(1) }",
                "if a.some {
                    var x uint8 = a.value
                    var option Option[uint8] = G(x)
                    if option.some && option.value == 1 {
                        H(1)
                    }
                }",
            ),
            (
                "if let Some(mut x) = a && x > 1 { x = 3 }",
                "if a.some && a.value > 1 {
                    var x uint8 = a.value
                    _ = x
                    x = 3
                }",
            ),
            (
                "if let Some(mut x) = a { match r { _ => {} Ok(y) => { x = y; } } }",
                "if a.some {
                    var x uint8 = a.value
                    _ = x
                    var value Result[uint8, uint8] = r
                    _ = value
                }",
            ),
            (
                "if let Some(m) = n && let Some(l) = m.next && let E::A(1) = l.e { h(1) }",
                "if n.some && n.value.Next.Get().some {
                    var l N = n.value.Next.Get().value
                    asEA, isEA := l.E.(EA)
                    if isEA && asEA.Field0 == 1 {
                        H(1)
                    }
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct N {{ next: Option<&'static N>, e: E }} enum E {{ A(u8), B }}
                fn g(a: u8) -> Option<u8> {{ None }} fn h(a: u8) {{}}
                fn f(a: Option<u8>, r: Result<u8, u8>, n: Option<&N>) {{ {body} }}"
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
    fn when_branches_with_returned_value_then_returns_the_else_after_the_tests() {
        let cases = [
            "if let Some(x) = a && let Some(y) = g(x) { y } else { h(); 1 }",
            "if let Some(x) = a && let Some(y) = g(x) { return y; } else { h(); 1 }",
            "if let Some(x) = a && let Some(y) = g(x) { return y; } else { h(); } 1",
        ];
        for body in cases {
            let source = format!(
                "fn g(a: u8) -> Option<u8> {{ None }} fn h() {{}}
                fn f(a: Option<u8>) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected = [
                "if a.some {",
                "var x uint8 = a.value",
                "var option Option[uint8] = G(x)",
                "if option.some {",
                "var y uint8 = option.value",
                "return y",
                "}",
                "}",
                "H()",
                "return 1",
            ];
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_while_all_with_let_then_returns_a_break_for_each_test_after_statements() {
        let cases = [
            (
                "while let Some(x) = a && x > 1 { a = g(x) }",
                "for a.some && a.value > 1 {
                    var x uint8 = a.value
                    a = G(x)
                }",
            ),
            (
                "while let Some(x) = g(1) { a = g(x) }",
                "for {
                    var option Option[uint8] = G(1)
                    if !option.some {
                        break
                    }
                    var x uint8 = option.value
                    a = G(x)
                }",
            ),
            (
                "while let Some(x) = a && let None = g(x) { a = None }",
                "for a.some {
                    var x uint8 = a.value
                    var option Option[uint8] = G(x)
                    if option.some {
                        break
                    }
                    a = None[uint8]()
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn g(a: u8) -> Option<u8> {{ None }} fn f(mut a: Option<u8>) {{ {body} }}"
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
    fn when_unless_with_pattern_then_returns_its_bindings_after_the_early_return() {
        let cases = [
            (
                "let Some(x) = a else { return 1 }; x",
                "if !a.some {
                    return 1
                }
                var x uint8 = a.value
                return x",
            ),
            (
                "let None = a else { return 1 }; 2",
                "if a.some {
                    return 1
                }
                return 2",
            ),
            (
                "let (Ok(x) | Err(x)) = r else { return 1 }; x",
                "if !(r.ok || !r.ok) {
                    return 1
                }
                var x uint8
                switch {
                case r.ok:
                    x = r.value
                default:
                    x = r.err
                }
                return x",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: Option<u8>, r: Result<u8, u8>) -> u8 {{ {body} }}");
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
    fn when_lower_with_names_around_patterns_then_returns_each_only_where_it_is_visible() {
        let cases = [
            (
                "if let Some(x) = a { h(x); } let x = 1; h(x);",
                "if a.some {
                    var x uint8 = a.value
                    H(x)
                }
                var x uint8 = 1
                H(x)",
            ),
            (
                "if let Some(x) = a { let x = 1; h(x); }",
                "if a.some {
                    var x uint8 = 1
                    H(x)
                }",
            ),
            (
                "{ let Some(x) = a else { return }; h(x); } let x = 1; h(x);",
                "{
                    if !a.some {
                        return
                    }
                    var x uint8 = a.value
                    H(x)
                }
                var x uint8 = 1
                H(x)",
            ),
            (
                "let mut x = 1; x = 2; if let Some(_) = a {} else { h(x); }",
                "var x uint8 = 1
                x = 2
                if a.some {
                } else {
                    H(x)
                }",
            ),
            (
                "let mut x = 1; x = 2; let Some(y) = a else { h(x); return }; h(y);",
                "var x uint8 = 1
                x = 2
                if !a.some {
                    H(x)
                    return
                }
                var y uint8 = a.value
                H(y)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn h(a: u8) {{}} fn f(a: Option<u8>) {{ {body} }}");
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
    fn when_matches_with_guard_then_returns_a_condition_unless_it_needs_statements() {
        let cases = [
            (
                "matches!(a, Some(1 | 2))",
                "return a.some && (a.value == 1 || a.value == 2)",
            ),
            (
                "matches!(a, Some(x) if x > 1)",
                "return a.some && a.value > 1",
            ),
            (
                "b && !matches!((a, b), (Some(1), true))",
                "return b && !(a.some && a.value == 1 && b)",
            ),
            ("!matches!(a, None)", "return a.some"),
            (
                "b || matches!(&a, Some(1))",
                "return b || a.some && a.value == 1",
            ),
            (
                "b || matches!(*p, (1, Some(2)))",
                "return b || p.Field0 == 1 && p.Field1.some && p.Field1.value == 2",
            ),
            (
                "b || matches!((a, g(1)), (Some(1), None))",
                "if b {
                    return true
                } else {
                    var option Option[uint8] = G(1)
                    return a.some && a.value == 1 && !option.some
                }",
            ),
            (
                "b && matches!(o, Some(E::A(_)) | None)",
                "if b {
                    _, isEA := o.value.(EA)
                    return o.some && isEA || !o.some
                } else {
                    return false
                }",
            ),
            (
                "b && matches!((e, b), (E::A(_), true))",
                "if b {
                    _, isEA := e.(EA)
                    return isEA && b
                } else {
                    return false
                }",
            ),
            (
                "matches!((b, g(1)).1, Some(1))",
                "var option Option[uint8] = Tuple2[bool, Option[uint8]]{Field0: b, Field1: G(1)}.Field1
                return option.some && option.value == 1",
            ),
            (
                "matches!(g(1), Some(x) if x > 1)",
                "var option Option[uint8] = G(1)
                return option.some && option.value > 1",
            ),
            (
                "matches!(e, E::A(_))",
                "_, isEA := e.(EA)
                return isEA",
            ),
            (
                "b && matches!(e, E::A(_))",
                "if b {
                    _, isEA := e.(EA)
                    return isEA
                } else {
                    return false
                }",
            ),
            (
                "matches!(a, Some(x) if matches!(g(x), None))",
                "if a.some {
                    var x uint8 = a.value
                    var option Option[uint8] = G(x)
                    return !option.some
                } else {
                    return false
                }",
            ),
            (
                "let c = matches!(r, Ok(x) | Err(x) if x > 1); c",
                "var c bool
                if r.ok || !r.ok {
                    var x uint8
                    switch {
                    case r.ok:
                        x = r.value
                    default:
                        x = r.err
                    }
                    c = x > 1
                } else {
                    c = false
                }
                return c",
            ),
            (
                "(matches!(a, Some(x) if { let y = x; y > 1 }), b).1",
                "var value bool
                if a.some {
                    var x uint8 = a.value
                    {
                        var y uint8 = x
                        value = y > 1
                    }
                } else {
                    value = false
                }
                return Tuple2[bool, bool]{Field0: value, Field1: b}.Field1",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), B }} fn g(a: u8) -> Option<u8> {{ None }}
                fn f(a: Option<u8>, r: Result<u8, u8>, e: &E, b: bool, p: &(u8, Option<u8>), o: &Option<E>) -> bool {{ {body} }}"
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
    fn when_matches_with_changeable_receiver_then_returns_a_condition_on_what_it_points_to() {
        let source = "enum E { A, B } impl E { fn f(&mut self) -> bool { matches!(self, E::A) } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let file = lower(&PackageName::Library(package.parse().unwrap()), &program).files
            [&ModuleId::ROOT]
            .to_string();
        assert!(file.contains("{\n\treturn *self == EA\n}"), "{file}");
    }

    #[test]
    fn when_matches_with_alternatives_inside_a_pattern_then_returns_the_guard_after_their_names() {
        let cases = [
            (
                "b: bool",
                "matches!((r, b), (Ok(x) | Err(x), true) if x > 1)",
                "if (r.ok || !r.ok) && b {
                    var x uint8
                    switch {
                    case r.ok:
                        x = r.value
                    default:
                        x = r.err
                    }",
            ),
            (
                "e: E",
                "matches!(e, E::A(Ok(x) | Err(x)) if x > 1)",
                "asEA, isEA := e.(EA)
                if isEA && (asEA.Field0.ok || !asEA.Field0.ok) {
                    var x uint8
                    switch {
                    case asEA.Field0.ok:
                        x = asEA.Field0.value
                    default:
                        x = asEA.Field0.err
                    }",
            ),
        ];
        for (parameter, value, expected) in cases {
            let source = format!(
                "enum E {{ A(Result<u8, u8>), B }}
                fn f(r: Result<u8, u8>, {parameter}) -> bool {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected = expected.lines().map(str::trim);
            let end = ["return x > 1", "} else {", "return false", "}"];
            let expected: Vec<&str> = expected.chain(end).collect();
            assert_eq!(found, expected, "{value}");
        }
    }

    #[test]
    fn when_branches_with_changed_bindings_then_returns_the_variant_stored_after_each_change() {
        let cases = [
            (
                "a: &mut S",
                "if let Some(D::L(b, _)) = &mut a.o { *b = 1; }",
                "asDL, isDL := a.O.value.(DL)
                if a.O.some && isDL {
                    var b *uint8 = &asDL.Field0
                    *b = 1
                    a.O.value = asDL
                }",
            ),
            (
                "a: &mut Option<u8>",
                "if let Some(b) = a { *b = 1; }",
                "if a.some {
                    var b *uint8 = &a.value
                    *b = 1
                }",
            ),
            (
                "a: &mut E",
                "let E::A(b) = a else { return; }; u(b);",
                "asEA, isEA := (*a).(EA)
                if !isEA {
                    return
                }
                var b *uint8 = &asEA.Field0
                U(b)
                *a = asEA",
            ),
            (
                "a: &mut E",
                "while let E::A(b) = a { *b = 1; *a = E::N; }",
                "for {
                    asEA, isEA := (*a).(EA)
                    if !isEA {
                        break
                    }
                    var b *uint8 = &asEA.Field0
                    *b = 1
                    *a = asEA
                    *a = EN{}
                }",
            ),
            (
                "a: &mut E",
                "let b = matches!(a, E::A(c) if *c == 1);",
                "asEA, isEA := (*a).(EA)
                var b bool = isEA && asEA.Field0 == 1
                _ = b",
            ),
            (
                "a: &mut E, b: &mut E",
                "if let E::A(c) = a && let E::A(d) = b { w(c, d); }",
                "asEA, isEA := (*a).(EA)
                asEA2, isEA2 := (*b).(EA)
                if isEA && isEA2 {
                    var c *uint8 = &asEA.Field0
                    var d *uint8 = &asEA2.Field0
                    W(c, d)
                    *a = asEA
                    *b = asEA2
                }",
            ),
            (
                "a: &mut E",
                "if let E::P { c, .. } = a { if let D::L(d, _) = c { *d = 1; } }",
                "asEP, isEP := (*a).(EP)
                if isEP {
                    var c *D = &asEP.C
                    asDL, isDL := (*c).(DL)
                    if isDL {
                        var d *uint8 = &asDL.Field0
                        *d = 1
                        *c = asDL
                        *a = asEP
                    }
                }",
            ),
            (
                "a: &mut Option<(u8, u8)>",
                "if let Some((b, c)) = a { *b = *c; }",
                "if a.some {
                    var b *uint8 = &a.value.Field0
                    var c uint8 = a.value.Field1
                    *b = c
                }",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), P {{ b: u8, c: D }}, N }} enum D {{ L(u8, u8), O }} struct S {{ o: Option<D> }}
                fn u(a: &mut u8) {{}} fn w(a: &mut u8, b: &mut u8) {{}}
                fn f({parameters}) {{ {body} }}"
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
    fn when_branches_with_mutable_references_in_a_chain_then_returns_one_test_only_for_fields() {
        let cases = [
            (
                "a: &mut Option<u8>, s: &mut S",
                "if let Some(b) = a && let Some(c) = &mut s.o { *b = *c; *c = 1; }",
                "if a.some && s.O.some {
                    var b *uint8 = &a.value
                    var c *uint8 = &s.O.value
                    *b = *c
                    *c = 1
                }",
            ),
            (
                "a: &mut Option<u8>, v: &mut Vec<Option<u8>>",
                "if let Some(b) = a && let Some(c) = &mut v[0] { *b = *c; *c = 1; }",
                "if a.some {
                    var b *uint8 = &a.value
                    var value *Option[uint8] = &(*v)[0]
                    if value.some {
                        var c *uint8 = &value.value
                        *b = *c
                        *c = 1
                    }
                }",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "struct S {{ o: Option<u8> }}
                fn f({parameters}) {{ {body} }}"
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
    fn when_holding_with_answer_of_a_set_then_returns_it_as_the_condition() {
        let cases = [
            (
                "if s.insert(1) { a = 2; }",
                "if insertMember(s, 1) {
                a = 2
                }",
            ),
            (
                "if !s.remove(&a) { a = 2; }",
                "if !removeMember(s, a) {
                a = 2
                }",
            ),
            (
                "while s.insert(a) { a += 1; }",
                "for insertMember(s, a) {
                a = add(a, 1)
                }",
            ),
            (
                "if let Some(b) = o && s.insert(b) { a = b; }",
                "if o.some {
                var b uint8 = o.value
                if insertMember(s, b) {
                a = b
                }
                }",
            ),
            (
                "if let E::V(b) = e { if b.insert(1) { a = 2; } }",
                "asEV, isEV := (*e).(EV)
                if isEV {
                var b *map[uint8]struct{} = &asEV.Field0
                var value bool = insertMember(*b, 1)
                *e = asEV
                if value {
                a = 2
                }
                }",
            ),
            (
                "if !v.pop().is_some() { a = 2; }",
                "var option Option[uint8] = popLast(&v)
                if !option.some {
                a = 2
                }",
            ),
            (
                "if w.remove(0) { a = 2; }",
                "var value bool = removeElement(&w, 0)
                if value {
                a = 2
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashSet; enum E {{ V(HashSet<u8>), W }}
                fn f(mut s: HashSet<u8>, mut a: u8, o: Option<u8>, e: &mut E, mut v: Vec<u8>, mut w: Vec<bool>) {{ {body} }}"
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
    fn when_followed_by_with_statements_before_the_if_then_returns_a_changing_answer_before_them() {
        let cases = [
            ("s.insert(next())", "insertMember(s, next())", "value"),
            ("!s.remove(&next())", "!removeMember(s, next())", "value"),
            ("v.remove(next())", "removeElement(&v, next())", "value"),
            ("next() == 1", "next() == 1", "value"),
            ("next() == 1 && b", "next() == 1 && b", "value"),
            (
                "s.insert(next()) && let None = o",
                "insertMember(s, next()) && !o.some",
                "value",
            ),
            ("s.contains(&1)", "", "hasKey(s, 1)"),
            ("b", "", "b"),
        ];
        for (condition, answer, tested) in cases {
            let source = format!(
                "enum E {{ V(u8), W }}
                fn f(mut s: std::collections::HashSet<usize>, mut v: Vec<bool>, b: bool, o: Option<u8>, mut e: E) -> u8 {{
                    let mut next = || {{ e = E::V(9); 1usize }};
                    if {condition} && let E::V(x) = e {{ x }} else {{ 0 }}
                }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.map(str::trim).skip_while(|line| *line != "}");
            let lines = lines
                .skip(1)
                .take_while(|line| *line != "var x uint8 = asEV.Field0");
            let found: Vec<&str> = lines.filter(|line| *line != "_ = next").collect();
            let stored = format!("var value bool = {answer}");
            let test = format!("if {tested} && isEV {{");
            let expected = [stored.as_str(), "asEV, isEV := e.(EV)", &test];
            let expected = expected.into_iter().skip(usize::from(answer.is_empty()));
            assert!(found.iter().copied().eq(expected), "{condition}: {found:?}");
        }
    }
}
