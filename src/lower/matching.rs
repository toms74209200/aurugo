use std::collections::HashMap;

use crate::at_least_one::AtLeastOne;
use crate::go;
use crate::lower::statements::Destination;
use crate::lower::{Lifted, Lowering, Named, item, ty};
use crate::names::{ExportedName, LocalName};
use crate::primitive::{Equality, Logical, Operator};
use crate::program::{
    Arm, Block, Case, Constant, Constructed, Expr, LocalId, Otherwise, Pattern, Type, Usage,
};

enum Selection<'a> {
    Constants(AtLeastOne<ArmOfConstants<'a>>),
    Variants(AtLeastOne<ArmOfVariants<'a>>),
    Conditions(&'a AtLeastOne<Arm<Type>>),
}

struct ArmOfConstants<'a> {
    constants: AtLeastOne<go::Expr>,
    body: &'a Block<Type>,
}

struct ArmOfVariants<'a> {
    variants: AtLeastOne<go::Instance>,
    bindings: &'a [(ExportedName, LocalId)],
    body: &'a Block<Type>,
}

impl<'a> Selection<'a> {
    fn new(named: Named<'_>, arms: &'a AtLeastOne<Arm<Type>>) -> Self {
        let constants = arms.borrowed().try_map(|arm| {
            let constants = arm.cases.borrowed().try_map(|case| match case {
                Case::Constant(value) => Some(expression(value)),
                Case::Constructed(_) | Case::Variant { .. } => None,
            })?;
            let body = &arm.body;
            Some(ArmOfConstants { constants, body })
        });
        if let Some(arms) = constants {
            return Selection::Constants(arms);
        }
        let variants = arms.borrowed().try_map(|arm| {
            let whole = arm.cases.borrowed().try_map(|case| match case {
                Case::Variant {
                    of,
                    name,
                    bindings,
                    inside,
                } if inside.is_empty() => Some(((of, name), bindings.as_slice())),
                _ => None,
            })?;
            let bindings = match (whole.first, whole.more.as_slice()) {
                ((_, bindings), []) | ((_, bindings @ []), _) => bindings,
                _ => return None,
            };
            Some(ArmOfVariants {
                variants: whole.map(|((of, name), _)| item(named, of, name)),
                bindings,
                body: &arm.body,
            })
        });
        variants.map_or(Selection::Conditions(arms), Selection::Variants)
    }
}

struct Assertion {
    subject: go::Subject,
    variant: go::Instance,
    value: LocalName,
    usage: Usage,
    holds: LocalName,
}

#[derive(Default)]
struct Assertions {
    made: Vec<Assertion>,
    known: HashMap<(go::Subject, ExportedName), usize>,
}

struct Test {
    condition: go::Expr,
    bindings: Vec<(LocalId, go::Expr)>,
    inside: Vec<AtLeastOne<Test>>,
}

impl Test {
    fn condition(&self) -> go::Expr {
        joined(Logical::And, self.conditions())
    }

    fn conditions(&self) -> AtLeastOne<go::Expr> {
        let more = self.inside.iter().flat_map(|alternatives| {
            if alternatives.more.is_empty() {
                return alternatives.first.conditions();
            }
            let alternatives = alternatives.borrowed().map(Test::condition);
            AtLeastOne {
                first: joined(Logical::Or, alternatives),
                more: Vec::new(),
            }
        });
        let first = self.condition.clone();
        let more = more.collect();
        AtLeastOne { first, more }
    }

    fn bound(&self) -> Vec<LocalId> {
        let bindings = self.bindings.iter().map(|(local, _)| *local);
        let inside = self.inside.iter();
        let inside = inside.flat_map(|alternatives| alternatives.first.bound());
        bindings.chain(inside).collect()
    }
}

fn can_be_impossible(case: &Case<Type>) -> bool {
    match case {
        Case::Constant(Constant::Unit(_)) | Case::Variant { .. } => true,
        Case::Constant(_) => false,
        Case::Constructed(constructed) => match constructed.payload().map(Box::as_ref) {
            None | Some(Pattern::Anything(_)) => false,
            Some(Pattern::Cases(cases)) => cases.iter().any(can_be_impossible),
        },
    }
}

#[derive(Clone, Copy)]
enum Introduction {
    New,
    Declared,
}

impl Lowering<'_, '_> {
    pub(super) fn matching(
        &mut self,
        subject: &Expr<Type>,
        arms: &AtLeastOne<Arm<Type>>,
        otherwise: Option<&Otherwise<Type>>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let selection = Selection::new(self.support.named, arms);
        let lifted = self.value(subject);
        let (before, switch) = match selection {
            Selection::Constants(arms) => {
                let Lifted { before, value } = self.switched(&subject.ty, lifted, otherwise);
                let switch = self.switching(|lowering| {
                    let cases = arms.into_iter().map(|ArmOfConstants { constants, body }| {
                        (constants, lowering.body(body, destination))
                    });
                    go::Statement::Switch {
                        cases: cases.collect(),
                        otherwise: lowering.otherwise(otherwise, &value, destination),
                        subject: value,
                    }
                });
                (before, vec![switch])
            }
            Selection::Variants(arms) => {
                let Lifted { before, value } = self.switched(&subject.ty, lifted, otherwise);
                let outside = self.scope.enter();
                let variant = self.scope.introduce("variant");
                let is_used = arms.iter().any(|arm| !arm.bindings.is_empty());
                let (cases, otherwise) = self.switching(|lowering| {
                    let cases = arms.into_iter().map(|arm| {
                        let outside = lowering.scope.enter();
                        let bindings = arm.bindings.iter().map(|(name, local)| {
                            let value = go::Expr::from(go::Subject {
                                variable: variant.clone(),
                                path: vec![go::Member::Exported(name.clone())],
                            });
                            lowering.bind(*local, value, Introduction::New)
                        });
                        let bindings: Vec<_> = bindings.collect();
                        let body = lowering.body(arm.body, destination);
                        lowering.scope.leave(outside);
                        (arm.variants, bindings.into_iter().chain(body).collect())
                    });
                    let cases = cases.collect();
                    (cases, lowering.otherwise(otherwise, &value, destination))
                });
                self.scope.leave(outside);
                let switch = go::Statement::TypeSwitch {
                    name: is_used.then_some(variant),
                    subject: value,
                    cases,
                    otherwise,
                };
                (before, vec![switch])
            }
            Selection::Conditions(arms) => {
                let (variable, before) = self.local(&subject.ty, lifted);
                let path = Vec::new();
                let subject = go::Subject { variable, path };
                let mut assertions = Assertions::default();
                let tested = arms.iter().map(|arm| {
                    let cases = arm.cases.borrowed();
                    let tests = cases.map(|case| self.test(&mut assertions, case, &subject));
                    (tests, &arm.body)
                });
                let tested: Vec<_> = tested.collect();
                let mut cases = arms.iter().flat_map(|arm| arm.cases.iter());
                let (tested, last) = match (otherwise, tested.split_last()) {
                    (None, Some((last, first))) if !cases.any(can_be_impossible) => {
                        (first, Some(last))
                    }
                    _ => (&tested[..], None),
                };
                let of_library = matches!(arms.first.cases.first, Case::Constructed(_));
                let subject = go::Expr::from(subject);
                let rest = |lowering: &mut Self| match last {
                    Some((tests, body)) => lowering.arm(tests, body, destination),
                    None => lowering.otherwise(otherwise, &subject, destination),
                };
                let switch = match (tested, of_library) {
                    ([], _) => {
                        let is_read =
                            last.is_some_and(|(tests, _)| !tests.first.bound().is_empty());
                        let discard = go::Statement::Discard(subject.clone());
                        let discard = (!is_read).then_some(discard).into_iter();
                        go::Statement::Block(discard.chain(rest(self)).collect())
                    }
                    ([(tests, body)], true) => go::Statement::If(Box::new(go::If {
                        condition: joined(Logical::Or, tests.borrowed().map(Test::condition)),
                        then: self.arm(tests, body, destination),
                        otherwise: rest(self).into(),
                    })),
                    _ => self.switching(|lowering| {
                        let cases = tested.iter().map(|(tests, body)| {
                            let conditions = tests.borrowed().map(Test::condition);
                            (conditions, lowering.arm(tests, body, destination))
                        });
                        go::Statement::ConditionSwitch {
                            cases: cases.collect(),
                            otherwise: rest(lowering),
                        }
                    }),
                };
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
                (before, made.chain([switch]).collect())
            }
        };
        before.into_iter().chain(switch).collect()
    }

    fn arm(
        &mut self,
        tests: &AtLeastOne<Test>,
        body: &Block<Type>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let outside = self.scope.enter();
        let bindings = self.alternatives(tests, Introduction::New);
        let body = self.body(body, destination);
        self.scope.leave(outside);
        bindings.into_iter().chain(body).collect()
    }

    fn switched(
        &mut self,
        ty: &Type,
        lifted: Lifted,
        otherwise: Option<&Otherwise<Type>>,
    ) -> Lifted {
        let binding = otherwise.and_then(|otherwise| otherwise.binding);
        match (&lifted.value, binding) {
            (go::Expr::Integer { .. } | go::Expr::Struct { .. }, _) | (_, Some(_)) => {
                let (name, before) = self.local(ty, lifted);
                let value = go::Expr::Local(name);
                Lifted { before, value }
            }
            (_, None) => lifted,
        }
    }

    fn test(
        &mut self,
        assertions: &mut Assertions,
        case: &Case<Type>,
        subject: &go::Subject,
    ) -> Test {
        let constant = |condition| Test {
            condition,
            bindings: Vec::new(),
            inside: Vec::new(),
        };
        let (variant, bindings, inside) = match case {
            Case::Constant(Constant::Bool(true)) => return constant(subject.clone().into()),
            Case::Constant(Constant::Bool(false)) => {
                return constant(go::Expr::Not(Box::new(subject.clone().into())));
            }
            Case::Constant(value) => {
                return constant(go::Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: Box::new(subject.clone().into()),
                    right: Box::new(expression(value)),
                });
            }
            Case::Constructed(constructed) => {
                return self.constructed(assertions, constructed, subject);
            }
            Case::Variant {
                of,
                name,
                bindings,
                inside,
            } => (item(self.support.named, of, name), bindings, inside),
        };
        let usage = match bindings.is_empty() && inside.is_empty() {
            true => Usage::NeverRead,
            false => Usage::Read,
        };
        let (value, holds) = self.asserted(assertions, variant, subject, usage);
        let field = |name: &ExportedName| go::Subject {
            variable: value.clone(),
            path: vec![go::Member::Exported(name.clone())],
        };
        let bindings = bindings.iter();
        let bindings = bindings.map(|(name, local)| (*local, field(name).into()));
        let inside = inside.iter().map(|(name, cases)| {
            let subject = field(name);
            let cases = cases.borrowed();
            cases.map(|case| self.test(assertions, case, &subject))
        });
        Test {
            condition: go::Expr::Local(holds),
            bindings: bindings.collect(),
            inside: inside.collect(),
        }
    }

    fn constructed(
        &mut self,
        assertions: &mut Assertions,
        constructed: &Constructed<Box<Pattern<Type>>, ()>,
        subject: &go::Subject,
    ) -> Test {
        let member = |member| {
            let path = subject.path.iter().cloned().chain([member]);
            go::Subject {
                variable: subject.variable.clone(),
                path: path.collect(),
            }
        };
        let flag = |flag| go::Expr::from(member(flag));
        let not = |flag| go::Expr::Not(Box::new(flag));
        let (condition, payload) = match constructed {
            Constructed::Some(payload) => {
                let value = member(go::Member::Value);
                (flag(go::Member::IsSome), Some((payload, value)))
            }
            Constructed::None(()) => (not(flag(go::Member::IsSome)), None),
            Constructed::Ok(payload, ()) => {
                let value = member(go::Member::Value);
                (flag(go::Member::IsOk), Some((payload, value)))
            }
            Constructed::Err(payload, ()) => {
                let error = member(go::Member::Error);
                (not(flag(go::Member::IsOk)), Some((payload, error)))
            }
        };
        let payload = payload.map(|(pattern, subject)| (pattern.as_ref(), subject));
        let (bindings, inside) = match payload {
            None | Some((Pattern::Anything(None), _)) => (Vec::new(), Vec::new()),
            Some((Pattern::Anything(Some(local)), subject)) => {
                (vec![(*local, subject.into())], Vec::new())
            }
            Some((Pattern::Cases(cases), subject)) => {
                let cases = cases.borrowed();
                let tests = cases.map(|case| self.test(assertions, case, &subject));
                (Vec::new(), vec![tests])
            }
        };
        Test {
            condition,
            bindings,
            inside,
        }
    }

    fn asserted(
        &mut self,
        assertions: &mut Assertions,
        variant: go::Instance,
        subject: &go::Subject,
        usage: Usage,
    ) -> (LocalName, LocalName) {
        let next = assertions.made.len();
        let known = (subject.clone(), variant.name.clone());
        let index = *assertions.known.entry(known).or_insert(next);
        if index == next {
            assertions.made.push(Assertion {
                subject: subject.clone(),
                value: self.scope.introduce(&format!("as{}", variant.name)),
                usage: Usage::NeverRead,
                holds: self.scope.introduce(&format!("is{}", variant.name)),
                variant,
            });
        }
        let assertion = &mut assertions.made[index];
        if usage == Usage::Read {
            assertion.usage = usage;
        }
        (assertion.value.clone(), assertion.holds.clone())
    }

    fn alternatives(
        &mut self,
        tests: &AtLeastOne<Test>,
        introduction: Introduction,
    ) -> Vec<go::Statement> {
        let first = &tests.first;
        let Some((last, middle)) = tests.more.split_last() else {
            return self.bindings(first, introduction);
        };
        let bound = first.bound();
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
        let cases = std::iter::once(first).chain(middle).map(|test| {
            let first = test.condition();
            let more = Vec::new();
            let bindings = self.bindings(test, Introduction::Declared);
            (AtLeastOne { first, more }, bindings)
        });
        let switch = go::Statement::ConditionSwitch {
            cases: cases.collect(),
            otherwise: self.bindings(last, Introduction::Declared),
        };
        declared.into_iter().chain([switch]).collect()
    }

    fn bindings(&mut self, test: &Test, introduction: Introduction) -> Vec<go::Statement> {
        let bindings = test.bindings.iter();
        let bindings =
            bindings.map(|(local, value)| self.bind(*local, value.clone(), introduction));
        let bindings: Vec<_> = bindings.collect();
        let inside = test.inside.iter();
        let inside = inside.flat_map(|tests| self.alternatives(tests, introduction));
        bindings.into_iter().chain(inside).collect()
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
                let place = self.names[&local].clone().into();
                go::Statement::Assign { place, value }
            }
        }
    }

    fn introduced(&mut self, local: LocalId) -> (LocalName, go::Type) {
        let source = &self.locals[local.0];
        let name = self.scope.introduce(&source.name);
        self.names.insert(local, name.clone());
        (name, ty(self.support.named, &source.ty))
    }

    fn otherwise(
        &mut self,
        otherwise: Option<&Otherwise<Type>>,
        subject: &go::Expr,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let Some(Otherwise { binding, body }) = otherwise else {
            return vec![go::Statement::Panic(go::Expr::Text(
                "unreachable".to_string(),
            ))];
        };
        let outside = self.scope.enter();
        let binding = binding.map(|local| self.bind(local, subject.clone(), Introduction::New));
        let body = self.body(body, destination);
        self.scope.leave(outside);
        binding.into_iter().chain(body).collect()
    }
}

pub(super) fn joined(operator: Logical, operands: AtLeastOne<go::Expr>) -> go::Expr {
    let AtLeastOne { first, more } = operands;
    match AtLeastOne::new(more) {
        None => first,
        Some(more) => go::Expr::Joined {
            operator,
            first: Box::new(first),
            more: Box::new(more),
        },
    }
}

fn expression(value: &Constant) -> go::Expr {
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
    use crate::modules::ModuleId;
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
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_library_types_then_returns_tests_of_their_flags() {
        let cases = [
            (
                "a: Option<u8>",
                "match a { Some(b) => b, None => 1 }",
                "if a.some {
                    var b uint8 = a.value
                    return b
                } else {
                    return 1
                }",
            ),
            (
                "a: &Result<Option<u8>, String>",
                "match a { Ok(None) => 1, Ok(Some(b)) => *b, Err(_) => 2 }",
                "switch {
                case a.ok && !a.value.some:
                    return 1
                case a.ok && a.value.some:
                    var b uint8 = a.value.value
                    return b
                default:
                    return 2
                }",
            ),
            (
                "a: Option<bool>",
                "match a { Some(true) | None => 1, Some(false) => 2 }",
                "if a.some && a.value || !a.some {
                    return 1
                } else {
                    return 2
                }",
            ),
            (
                "a: Option<u8>",
                "match a { Some(0 | 1) | None => 1, Some(_) => 2 }",
                "if a.some && (a.value == 0 || a.value == 1) || !a.some {
                    return 1
                } else {
                    return 2
                }",
            ),
            (
                "a: &Option<u8>",
                "match g(a) { Some(b) => *b, None => 1 }",
                "var option Option[uint8] = G(a)
                if option.some {
                    var b uint8 = option.value
                    return b
                } else {
                    return 1
                }",
            ),
            (
                "a: Option<u8>",
                "match a { Some(_) | None => 1 }",
                "{
                    _ = a
                    return 1
                }",
            ),
            (
                "a: Option<u8>",
                "match a { None => 1, b => f(b) }",
                "if !a.some {
                    return 1
                } else {
                    var b Option[uint8] = a
                    return F(b)
                }",
            ),
            (
                "a: Option<E>",
                "match a { Some(E::A(b)) => b, Some(E::B(c)) => c, None => 1 }",
                "asEA, isEA := a.value.(EA)
                asEB, isEB := a.value.(EB)
                switch {
                case a.some && isEA:
                    var b uint8 = asEA.Field0
                    return b
                case a.some && isEB:
                    var c uint8 = asEB.Field0
                    return c
                case !a.some:
                    return 1
                default:
                    panic(\"unreachable\")
                }",
            ),
        ];
        for (parameter, body, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let source = format!(
                "enum E {{ A(u8), B(u8) }} fn f({parameter}) -> u8 {{ {body} }}
                fn g(a: &Option<u8>) -> &Option<u8> {{ a }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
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
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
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
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| !line.starts_with("\tcase"));
            let found: Vec<&str> = lines.map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_let_then_returns_switch_that_assigns_the_variable() {
        let source = "fn f(a: u8) -> u8 { let b = match a { 0 => 1, c => c }; b + a }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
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
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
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
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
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
