use std::collections::HashMap;

use crate::go;
use crate::lower::{Destination, Lifted, Lowering, ty};
use crate::names::{ExportedName, LocalName};
use crate::primitive::{Equality, Logical, Operator};
use crate::program::{Arm, Case, Constant, Expr, LocalId, Otherwise, Pattern, Type, Usage};

enum Selection {
    Constants(Vec<Vec<go::Expr>>),
    Variants(Vec<Vec<ExportedName>>),
    Conditions,
}

struct Assertion {
    subject: go::Expr,
    variant: ExportedName,
    value: LocalName,
    usage: Usage,
    holds: LocalName,
}

#[derive(Default)]
struct Assertions {
    made: Vec<Assertion>,
    known: HashMap<(go::Expr, ExportedName), usize>,
}

impl Assertions {
    fn of(&self, subject: &go::Expr, variant: &ExportedName) -> &Assertion {
        &self.made[self.known[&(subject.clone(), variant.clone())]]
    }

    fn condition(&self, case: &Case, subject: &go::Expr) -> go::Expr {
        joined(Logical::And, self.tests(case, subject))
    }

    fn tests(&self, case: &Case, subject: &go::Expr) -> Vec<go::Expr> {
        let (name, fields) = match case {
            Case::Constant(Constant::Bool(true)) => return vec![subject.clone()],
            Case::Constant(Constant::Bool(false)) => {
                return vec![go::Expr::Not(Box::new(subject.clone()))];
            }
            Case::Constant(value) => {
                return vec![go::Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: Box::new(subject.clone()),
                    right: Box::new(constant(value)),
                }];
            }
            Case::Variant { name, fields } => (name, fields),
        };
        let assertion = self.of(subject, name);
        let inside = fields.iter().flat_map(|(name, pattern)| match pattern {
            Pattern::Anything(_) => Vec::new(),
            Pattern::Cases(cases) => {
                let subject = field(&assertion.value, name);
                if let [case] = cases.as_slice() {
                    return self.tests(case, &subject);
                }
                let conditions = cases.iter().map(|case| self.condition(case, &subject));
                vec![joined(Logical::Or, conditions.collect())]
            }
        });
        let holds = go::Expr::Local(assertion.holds.clone());
        std::iter::once(holds).chain(inside).collect()
    }
}

#[derive(Clone, Copy)]
enum Introduction {
    New,
    Declared,
}

impl Lowering<'_> {
    pub(super) fn matching(
        &mut self,
        subject: &Expr<Type>,
        arms: &[Arm<Type>],
        otherwise: Option<&Otherwise<Type>>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let selection = self.selection(arms);
        let binding = otherwise.and_then(|otherwise| otherwise.binding);
        let binding = binding.filter(|local| self.is_read(*local));
        let lifted = self.value(subject);
        let in_place = match (&lifted.value, &selection, binding) {
            (go::Expr::Local(_), _, _) => true,
            (go::Expr::Integer { .. } | go::Expr::Struct { .. }, _, _)
            | (_, Selection::Conditions, _)
            | (_, _, Some(_)) => false,
            (_, Selection::Constants(_) | Selection::Variants(_), None) => true,
        };
        let Lifted { before, value } = match in_place {
            true => lifted,
            false => {
                let (name, before) = self.stored("value", subject.ty, lifted);
                let value = go::Expr::Local(name);
                Lifted { before, value }
            }
        };

        let bodies = arms.iter().map(|arm| &arm.value);
        let (asserted, switch) = match selection {
            Selection::Constants(cases) => {
                let bodies = bodies.map(|body| self.body(&[], body, destination));
                let cases = cases.into_iter().zip(bodies).collect();
                let otherwise = self.otherwise(otherwise, &value, destination);
                let switch = go::Statement::Switch {
                    subject: value,
                    cases,
                    otherwise,
                };
                (Vec::new(), switch)
            }
            Selection::Variants(cases) => {
                let outside = self.scope.enter();
                let variant = self.scope.introduce("variant");
                let otherwise = self.otherwise(otherwise, &value, destination);
                let mut bound = arms.iter().flat_map(|arm| &arm.cases);
                let is_used = bound.any(|case| !self.bound(case).is_empty());
                let none = Assertions::default();
                let cases = cases.into_iter().zip(arms).map(|(names, arm)| {
                    let outside = self.scope.enter();
                    let fields = arm.cases.iter().filter_map(Case::variant);
                    let bindings = fields.map(|(_, fields)| {
                        self.bindings(&none, fields, &variant, Introduction::New)
                    });
                    let bindings: Vec<_> = bindings.collect();
                    let body = self.body(&[], &arm.value, destination);
                    self.scope.leave(outside);
                    (names, bindings.into_iter().flatten().chain(body).collect())
                });
                let cases = cases.collect();
                self.scope.leave(outside);
                let switch = go::Statement::TypeSwitch {
                    name: is_used.then_some(variant),
                    subject: value,
                    cases,
                    otherwise,
                };
                (Vec::new(), switch)
            }
            Selection::Conditions => {
                let assertions = arms.iter().fold(Assertions::default(), |made, arm| {
                    self.assertions(made, &arm.cases, &value)
                });
                let cases = arms.iter().map(|arm| {
                    let conditions = arm.cases.iter();
                    let conditions = conditions.map(|case| assertions.condition(case, &value));
                    let outside = self.scope.enter();
                    let bindings =
                        self.alternatives(&assertions, &arm.cases, &value, Introduction::New);
                    let body = self.body(&[], &arm.value, destination);
                    self.scope.leave(outside);
                    let body = bindings.into_iter().chain(body);
                    (conditions.collect(), body.collect())
                });
                let cases = cases.collect();
                let otherwise = self.otherwise(otherwise, &value, destination);
                let switch = go::Statement::ConditionSwitch { cases, otherwise };
                let made = assertions.made.into_iter();
                let made = made.map(|assertion| go::Statement::Assert {
                    value: match assertion.usage {
                        Usage::Read => Some(assertion.value),
                        Usage::NeverRead => None,
                    },
                    holds: assertion.holds,
                    subject: assertion.subject,
                    variant: assertion.variant,
                });
                (made.collect(), switch)
            }
        };
        before.into_iter().chain(asserted).chain([switch]).collect()
    }

    fn selection(&self, arms: &[Arm<Type>]) -> Selection {
        let constants = arms.iter().map(|arm| {
            let cases = arm.cases.iter().map(|case| match case {
                Case::Constant(value) => Some(constant(value)),
                Case::Variant { .. } => None,
            });
            cases.collect()
        });
        if let Some(constants) = constants.collect() {
            return Selection::Constants(constants);
        }
        let variants = arms.iter().map(|arm| {
            let names = arm.cases.iter().map(|case| {
                let (name, fields) = case.variant()?;
                let any = |(_, field): &(_, Pattern)| matches!(field, Pattern::Anything(_));
                fields.iter().all(any).then(|| name.clone())
            });
            let bound = arm.cases.first().map(|case| self.bound(case));
            let binds_in_one_case =
                arm.cases.len() == 1 || bound.is_none_or(|bound| bound.is_empty());
            names.collect::<Option<_>>().filter(|_| binds_in_one_case)
        });
        let variants: Option<_> = variants.collect();
        variants.map_or(Selection::Conditions, Selection::Variants)
    }

    fn is_read(&self, local: LocalId) -> bool {
        self.locals[local.0].usage == Usage::Read
    }

    fn assertions(&mut self, made: Assertions, cases: &[Case], subject: &go::Expr) -> Assertions {
        cases.iter().fold(made, |mut made, case| {
            let Some((name, fields)) = case.variant() else {
                return made;
            };
            let next = made.made.len();
            let known = made.known.entry((subject.clone(), name.clone()));
            let index = *known.or_insert(next);
            if index == next {
                let names = ["as", "is"].map(|prefix| format!("{prefix}{name}"));
                let [value, holds] = names.map(|name| self.scope.introduce(&name));
                made.made.push(Assertion {
                    subject: subject.clone(),
                    variant: name.clone(),
                    value,
                    usage: Usage::NeverRead,
                    holds,
                });
            }
            fields.iter().fold(made, |mut made, (name, pattern)| {
                let assertion = &mut made.made[index];
                match pattern {
                    Pattern::Anything(Some(local)) if self.is_read(*local) => {
                        assertion.usage = Usage::Read;
                        made
                    }
                    Pattern::Anything(_) => made,
                    Pattern::Cases(cases) => {
                        assertion.usage = Usage::Read;
                        let inside = field(&assertion.value, name);
                        self.assertions(made, cases, &inside)
                    }
                }
            })
        })
    }

    fn alternatives(
        &mut self,
        assertions: &Assertions,
        cases: &[Case],
        subject: &go::Expr,
        introduction: Introduction,
    ) -> Vec<go::Statement> {
        let [first, middle @ .., last] = cases else {
            let bindings = cases
                .iter()
                .flat_map(|case| self.case(assertions, case, subject, introduction));
            return bindings.collect();
        };
        let bound = self.bound(first);
        if bound.is_empty() {
            return Vec::new();
        }
        let declared: Vec<go::Statement> = match introduction {
            Introduction::Declared => Vec::new(),
            Introduction::New => {
                let declared = bound.into_iter().map(|local| {
                    let (name, ty) = self.introduced(local);
                    go::Statement::Declare { name, ty }
                });
                declared.collect()
            }
        };
        let mut bindings = |case| self.case(assertions, case, subject, Introduction::Declared);
        let cases = std::iter::once(first).chain(middle).map(|case| {
            let condition = assertions.condition(case, subject);
            (vec![condition], bindings(case))
        });
        let switch = go::Statement::ConditionSwitch {
            cases: cases.collect(),
            otherwise: bindings(last),
        };
        declared.into_iter().chain([switch]).collect()
    }

    fn case(
        &mut self,
        assertions: &Assertions,
        case: &Case,
        subject: &go::Expr,
        introduction: Introduction,
    ) -> Vec<go::Statement> {
        let Some((name, fields)) = case.variant() else {
            return Vec::new();
        };
        let holder = &assertions.of(subject, name).value;
        self.bindings(assertions, fields, holder, introduction)
    }

    fn bindings(
        &mut self,
        assertions: &Assertions,
        fields: &[(ExportedName, Pattern)],
        holder: &LocalName,
        introduction: Introduction,
    ) -> Vec<go::Statement> {
        let bindings = fields.iter().flat_map(|(name, pattern)| match pattern {
            Pattern::Anything(Some(local)) if self.is_read(*local) => {
                vec![self.bind(*local, field(holder, name), introduction)]
            }
            Pattern::Anything(_) => Vec::new(),
            Pattern::Cases(cases) => {
                self.alternatives(assertions, cases, &field(holder, name), introduction)
            }
        });
        bindings.collect()
    }

    fn bound(&self, case: &Case) -> Vec<LocalId> {
        let Some((_, fields)) = case.variant() else {
            return Vec::new();
        };
        let bound = fields.iter().flat_map(|(_, pattern)| match pattern {
            Pattern::Anything(Some(local)) if self.is_read(*local) => vec![*local],
            Pattern::Anything(_) => Vec::new(),
            Pattern::Cases(cases) => cases.first().map_or(Vec::new(), |case| self.bound(case)),
        });
        bound.collect()
    }

    fn bind(
        &mut self,
        local: LocalId,
        value: go::Expr,
        introduction: Introduction,
    ) -> go::Statement {
        match introduction {
            Introduction::New => {
                let (name, ty) = self.introduced(local);
                let init = value;
                go::Statement::Var { name, ty, init }
            }
            Introduction::Declared => {
                let name = self.names[&local].clone();
                go::Statement::Assign { name, value }
            }
        }
    }

    fn introduced(&mut self, local: LocalId) -> (LocalName, go::Type) {
        let source = &self.locals[local.0];
        let name = self.scope.introduce(&source.name);
        self.names.insert(local, name.clone());
        (name, ty(self.definitions, source.ty))
    }

    fn otherwise(
        &mut self,
        otherwise: Option<&Otherwise<Type>>,
        subject: &go::Expr,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let Some(Otherwise { binding, value }) = otherwise else {
            return vec![go::Statement::Panic];
        };
        let outside = self.scope.enter();
        let binding = binding.filter(|local| self.is_read(*local));
        let binding = binding.map(|local| self.bind(local, subject.clone(), Introduction::New));
        let body = self.body(&[], value, destination);
        self.scope.leave(outside);
        binding.into_iter().chain(body).collect()
    }
}

fn field(holder: &LocalName, name: &ExportedName) -> go::Expr {
    go::Expr::Field {
        receiver: Box::new(go::Expr::Local(holder.clone())),
        field: name.clone(),
    }
}

fn joined(operator: Logical, operands: Vec<go::Expr>) -> go::Expr {
    match <[go::Expr; 1]>::try_from(operands) {
        Ok([operand]) => operand,
        Err(operands) => go::Expr::Joined { operator, operands },
    }
}

fn constant(value: &Constant) -> go::Expr {
    match value {
        Constant::Bool(value) => go::Expr::Bool(*value),
        Constant::Integer { sign, magnitude } => go::Expr::Integer {
            sign: *sign,
            magnitude: *magnitude,
        },
        Constant::Text(value) => go::Expr::Text(value.clone()),
        Constant::Unit(name) => go::Expr::Constant(name.clone()),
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
    fn when_matching_with_each_form_of_arms_then_returns_the_switch_for_it() {
        let cases = [
            (
                "a: u8",
                "match a { 0 | 1 => 1, _ => 2 }",
                "switch a {
                case 0, 1:
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "a: bool",
                "match a { true => 1, false => 2 }",
                "switch a {
                case true:
                    return 1
                case false:
                    return 2
                default:
                    panic(\"unreachable\")
                }",
            ),
            (
                "a: &str",
                "match a { \"b\" => 1, _ => 2 }",
                "switch a {
                case \"b\":
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "a: U",
                "match a { U::A => 1, b => 2 }",
                "switch a {
                case UA:
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "a: E",
                "match a { E::A => 1, E::B(b, _) => b, E::C { d } | E::D(d) => 2 }",
                "switch variant := a.(type) {
                case EA:
                    return 1
                case EB:
                    var b uint8 = variant.Field0
                    return b
                case EC, ED:
                    return 2
                default:
                    panic(\"unreachable\")
                }",
            ),
            (
                "a: E",
                "match a { E::B(b, _) => 1, _ => 2 }",
                "switch a.(type) {
                case EB:
                    return 1
                default:
                    return 2
                }",
            ),
            (
                "a: E",
                "match a { E::B(1, _) | E::A => 1, E::B(b, U::A | U::B) => b, _ => 2 }",
                "asEB, isEB := a.(EB)
                _, isEA := a.(EA)
                switch {
                case isEB && asEB.Field0 == 1, isEA:
                    return 1
                case isEB && (asEB.Field1 == UA || asEB.Field1 == UB):
                    var b uint8 = asEB.Field0
                    return b
                default:
                    return 2
                }",
            ),
            (
                "a: E",
                "match a { E::F(true, _) => 1, E::F(false, E::F(_, E::A)) => 2, _ => 3 }",
                "asEF, isEF := a.(EF)
                asEF2, isEF2 := asEF.Field1.(EF)
                _, isEA := asEF2.Field1.(EA)
                switch {
                case isEF && asEF.Field0:
                    return 1
                case isEF && !asEF.Field0 && isEF2 && isEA:
                    return 2
                default:
                    return 3
                }",
            ),
        ];
        for (parameter, body, expected) in cases {
            let source = format!(
                "enum U {{ A, B }}
                enum E {{ A, B(u8, U), C {{ d: u8 }}, D(u8), F(bool, &'static E) }}
                fn f({parameter}) -> u8 {{ {body} }}"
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
    fn when_matching_with_bindings_in_alternatives_then_returns_them_declared_before_a_switch() {
        let cases = [
            (
                "E::A(b, c) | E::B(c, b) => g(*b, *c), E::C(_) => 1",
                "case isEA, isEB:
                    var b uint8
                    var c uint8
                    switch {
                    case isEA:
                        b = asEA.Field0
                        c = asEA.Field1
                    default:
                        c = asEB.Field0
                        b = asEB.Field1
                    }
                    return G(b, c)",
            ),
            (
                "E::C(E::A(b, _) | E::B(_, b)) => *b, _ => 1",
                "case isEC && (isEA || isEB):
                    var b uint8
                    switch {
                    case isEA:
                        b = asEA.Field0
                    default:
                        b = asEB.Field1
                    }
                    return b",
            ),
            (
                "E::A(b, 1) | E::C(E::A(b, _) | E::C(E::B(b, _))) => *b, _ => 1",
                "case isEA && asEA.Field1 == 1, isEC && (isEA2 || isEC2 && isEB):
                    var b uint8
                    switch {
                    case isEA && asEA.Field1 == 1:
                        b = asEA.Field0
                    default:
                        switch {
                        case isEA2:
                            b = asEA2.Field0
                        default:
                            b = asEB.Field0
                        }
                    }
                    return b",
            ),
        ];
        for (arms, expected) in cases {
            let source = format!(
                "enum E {{ A(u8, u8), B(u8, u8), C(&'static E) }}
                fn g(a: u8, b: u8) -> u8 {{ a }}
                fn f(a: &E) -> u8 {{ match a {{ {arms} }} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file
                .lines()
                .skip_while(|line| !line.starts_with("\tcase isE"));
            let lines = lines.take_while(|line| !["\tdefault:", "\tcase isEC:"].contains(line));
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{arms}");
        }
    }

    #[test]
    fn when_matching_with_each_subject_then_returns_it_stored_where_go_needs_a_variable() {
        let cases = [
            ("match g(a) { 0 => 1, _ => 2 }", vec!["switch G(a) {"]),
            (
                "match g(a) { 0 => 1, b => b }",
                vec!["var value uint8 = G(a)", "switch value {"],
            ),
            ("match a / 2 { 0 => 1, _ => 2 }", vec!["switch a / 2 {"]),
            (
                "match 5u8 { 0 => 1, _ => a }",
                vec!["var value uint8 = 5", "switch value {"],
            ),
            (
                "match E::A(a) { E::A(_) => 1, _ => 2 }",
                vec!["var value E = EA{Field0: a}", "switch value.(type) {"],
            ),
            ("match h(a) { E::A(_) => 1, _ => 2 }", {
                vec!["switch H(a).(type) {"]
            }),
            (
                "match h(a) { E::A(1) => 1, _ => 2 }",
                vec!["var value E = H(a)", "asEA, isEA := value.(EA)", "switch {"],
            ),
            (
                "match (if a == 1 { a } else { 2 }) { 1 => 1, _ => 2 }",
                vec![
                    "var value uint8",
                    "if a == 1 {",
                    "value = a",
                    "} else {",
                    "value = 2",
                    "}",
                    "switch value {",
                ],
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), B }} fn g(a: u8) -> u8 {{ a }} fn h(a: u8) -> E {{ E::A(a) }}
                fn f(a: u8) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| !line.starts_with("\tcase"));
            let found: Vec<&str> = lines.map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_local_named_panic_then_returns_it_renamed_only_next_to_a_panic() {
        let cases = [
            (
                "true => panic, false => 1",
                "func F(a bool, panic2 uint8) uint8 {",
            ),
            (
                "true => panic, _ => 1",
                "func F(a bool, panic uint8) uint8 {",
            ),
        ];
        for (arms, expected) in cases {
            let source = format!("fn f(a: bool, panic: u8) -> u8 {{ match a {{ {arms} }} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            assert!(file.contains(expected), "{file}");
        }
    }

    #[test]
    fn when_matching_with_let_then_returns_switch_that_assigns_the_variable() {
        let source = "fn f(a: u8) -> u8 { let b = match a { 0 => 1, c => c }; b + a }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let file = lower(&package, &program).to_string();
        let expected = "
	var b uint8
	switch a {
	case 0:
		b = 1
	default:
		var c uint8 = a
		b = c
	}
	return add(b, a)
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_matching_with_local_named_variant_in_each_arm_then_returns_it_renamed() {
        let source = "enum E { A(u8), B }
            fn f(a: E) -> u8 {
                match a { E::A(variant) => variant, _ => { let variant = 1; variant } }
            }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let file = lower(&package, &program).to_string();
        let expected = "
	switch variant := a.(type) {
	case EA:
		var variant2 uint8 = variant.Field0
		return variant2
	default:
		var variant2 uint8 = 1
		return variant2
	}
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_matching_with_names_of_the_translation_then_returns_other_names_for_it() {
        let source = "enum E { A(u8), B(&'static E) }
            fn f(a: E, variant: u8, isEB: u8) -> u8 {
                match a {
                    E::A(b) => match a { E::B(E::A(0)) => variant, E::A(c) => b + isEB, _ => 1 },
                    E::B(_) => 2,
                }
            }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let file = lower(&package, &program).to_string();
        let expected = "
	switch variant2 := a.(type) {
	case EA:
		var b uint8 = variant2.Field0
		asEB, isEB2 := a.(EB)
		asEA, isEA := asEB.Field0.(EA)
		_, isEA2 := a.(EA)
		switch {
		case isEB2 && isEA && asEA.Field0 == 0:
			return variant
		case isEA2:
			return add(b, isEB)
";
        assert!(file.contains(expected), "{file}");
    }
}
