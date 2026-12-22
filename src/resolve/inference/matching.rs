use std::collections::HashSet;

use crate::error::{Error, Reason};
use crate::names::ExportedName;
use crate::primitive::Sign;
use crate::program::{
    Arm, Block, Case, Constant, Expr, ImpossibleCase, Kind, Let, LocalId, Otherwise, Pattern, Type,
};
use crate::resolve::inference::{
    Inference, OpenExpr, REFERENCE_TO_STR, REFERENCE_TO_STRING, common,
};
use crate::resolve::unknowns::{Inferred, Literal, Unknown};
use crate::resolve::{Field, Variant, integer};
use crate::syntax;

#[derive(Clone, Copy)]
enum Matched {
    Owned(Inferred),
    Borrowed(Type),
}

impl Matched {
    fn ty(self) -> Inferred {
        match self {
            Matched::Owned(ty) => ty,
            Matched::Borrowed(ty) => Inferred::Known(ty),
        }
    }

    fn behind_reference(self) -> Self {
        match self.ty() {
            Inferred::Known(Type::Reference(referent)) => {
                referent.ty().map_or(self, Matched::Borrowed)
            }
            Inferred::Known(Type::ReferenceToReference(referent)) => {
                Matched::Borrowed(referent.ty().unwrap_or(Type::Reference(referent)))
            }
            Inferred::Known(_) | Inferred::Integer(_) => self,
        }
    }

    fn field(self, ty: Type) -> Self {
        match self {
            Matched::Owned(_) => Matched::Owned(Inferred::Known(ty)),
            Matched::Borrowed(_) => Matched::Borrowed(ty),
        }
    }
}

struct Reached {
    arms: Vec<Arm<Inferred, Unknown>>,
    otherwise: Option<Otherwise<Inferred, Unknown>>,
    covered: HashSet<Case>,
}

impl Reached {
    fn add(mut self, pattern: Pattern, value: OpenExpr) -> Result<Self, (Self, Unreachable)> {
        if self.otherwise.is_some() {
            return Err((self, Unreachable));
        }
        let cases = match pattern {
            Pattern::Anything(binding) => {
                let value = Box::new(value);
                self.otherwise = Some(Otherwise { binding, value });
                return Ok(self);
            }
            Pattern::Cases(cases) => cases,
        };
        let is_new = |case: &Case| match case {
            Case::Variant { name, fields } => {
                let any = Case::Variant {
                    name: name.clone(),
                    fields: Vec::new(),
                };
                let covers = |(_, field): &(_, Pattern)| matches!(field, Pattern::Anything(_));
                match fields.iter().all(covers) {
                    true => self.covered.insert(any),
                    false => !self.covered.contains(&any),
                }
            }
            Case::Constant(_) => self.covered.insert(case.clone()),
        };
        let cases: Vec<Case> = cases.into_iter().filter(is_new).collect();
        if cases.is_empty() {
            return Err((self, Unreachable));
        }
        self.arms.push(Arm { cases, value });
        Ok(self)
    }
}

struct Unreachable;

impl Inference<'_> {
    pub(super) fn matching(
        &mut self,
        subject: &syntax::Expr,
        arms: &[syntax::Arm],
    ) -> Result<OpenExpr, Error> {
        let subject = Box::new(self.expr(subject)?);
        let start = Reached {
            arms: Vec::new(),
            otherwise: None,
            covered: HashSet::new(),
        };
        let start = (start, REFERENCE_TO_STRING);
        let (reached, ty) = arms.iter().try_fold(start, |(reached, ty), arm| {
            let outside = self.visible.len();
            let pattern = self.pattern(&arm.patterns, Matched::Owned(subject.ty), outside)?;
            let reads = self.reads.len();
            let value = self.expr(&arm.value)?;
            self.visible.truncate(outside);
            let ty = common(ty, value.ty);
            self.coerce(arm.value.line, value.ty, ty)?;
            let reached = reached.add(pattern, value);
            let reached = reached.unwrap_or_else(|(reached, Unreachable)| {
                self.reads.truncate(reads);
                reached
            });
            Ok((reached, ty))
        })?;
        let Reached {
            arms, otherwise, ..
        } = reached;
        let kind = match otherwise {
            Some(Otherwise { binding, value }) if arms.is_empty() => {
                let local = binding.unwrap_or_else(|| {
                    self.locals.push(("value".to_string(), subject.ty));
                    LocalId(self.locals.len() - 1)
                });
                let init = *subject;
                let lets = vec![Let { local, init }];
                Kind::Block(Block { lets, value })
            }
            otherwise => {
                if otherwise.is_none() {
                    self.impossible_case = ImpossibleCase::Present;
                }
                Kind::Match {
                    subject,
                    arms,
                    otherwise,
                }
            }
        };
        Ok(Expr { ty, kind })
    }

    fn pattern(
        &mut self,
        alternatives: &[syntax::Pattern],
        matched: Matched,
        outside: usize,
    ) -> Result<Pattern, Error> {
        let start = Pattern::Cases(Vec::new());
        alternatives.iter().try_fold(start, |found, alternative| {
            let next = self.alternative(alternative, matched, outside)?;
            Ok(match (found, next) {
                (Pattern::Cases(mut cases), Pattern::Cases(next)) => {
                    cases.extend(next);
                    Pattern::Cases(cases)
                }
                (Pattern::Anything(binding), _) | (_, Pattern::Anything(binding)) => {
                    Pattern::Anything(binding)
                }
            })
        })
    }

    fn alternative(
        &mut self,
        source: &syntax::Pattern,
        matched: Matched,
        outside: usize,
    ) -> Result<Pattern, Error> {
        let line = source.line;
        let unsupported = |construct, name: &str| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        };
        let behind = matched.behind_reference();
        let (ty, case) = match &source.form {
            syntax::PatternForm::Wildcard => return Ok(Pattern::Anything(None)),
            syntax::PatternForm::Binding(name) => {
                let ty = match matched {
                    Matched::Owned(ty) => ty,
                    Matched::Borrowed(ty) => Inferred::Known(ty.borrowed()),
                };
                return Ok(Pattern::Anything(Some(
                    self.bound(line, name, ty, outside)?,
                )));
            }
            syntax::PatternForm::Bool(value) => (
                Inferred::Known(Type::Bool),
                Case::Constant(Constant::Bool(*value)),
            ),
            syntax::PatternForm::Integer {
                sign,
                magnitude,
                suffix,
            } => {
                let suffix = match suffix {
                    None => None,
                    Some(suffix) => match integer(suffix) {
                        Some(integer) => Some(integer),
                        None => return unsupported("type", suffix),
                    },
                };
                let magnitude = *magnitude;
                let sign = match magnitude {
                    0 => Sign::Positive,
                    _ => *sign,
                };
                let ty = self.unknowns.integer(Literal { line, magnitude }, suffix);
                let value = Constant::Integer { sign, magnitude };
                (Inferred::Integer(ty), Case::Constant(value))
            }
            syntax::PatternForm::Text(value) => {
                let value = Constant::Text(value.clone());
                (REFERENCE_TO_STR, Case::Constant(value))
            }
            syntax::PatternForm::Variant { path, fields } => {
                let (id, variant) = self.variant(path)?;
                let declared = match variant {
                    Variant::Unit(_) => &[],
                    Variant::WithFields(_, declared) => declared,
                };
                let written = match fields {
                    syntax::Fields::Named(written) => Ok(with_names(declared, written)?),
                    syntax::Fields::Tuple(written) => in_order(declared, written),
                    syntax::Fields::Unit => in_order(declared, &[]),
                };
                let Ok(written) = written else {
                    return unsupported("number of fields for", &path.variant.text);
                };
                let fields = written.into_iter().map(|(field, patterns)| {
                    let pattern = self.pattern(patterns, behind.field(field.ty), outside)?;
                    Ok((field.name.clone(), pattern))
                });
                let fields: Vec<(ExportedName, Pattern)> = fields.collect::<Result<_, Error>>()?;
                let case = match variant {
                    Variant::Unit(name) => Case::Constant(Constant::Unit(name.clone())),
                    Variant::WithFields(name, _) => {
                        let name = name.clone();
                        Case::Variant { name, fields }
                    }
                };
                (Inferred::Known(Type::Defined(id)), case)
            }
        };
        self.coerce(line, ty, behind.ty())?;
        Ok(Pattern::Cases(vec![case]))
    }

    fn bound(
        &mut self,
        line: usize,
        name: &str,
        ty: Inferred,
        outside: usize,
    ) -> Result<LocalId, Error> {
        let mut bound = self.visible[outside..].iter();
        let bound = bound.find(|id| self.locals[id.0].0 == name).copied();
        if let Some(local) = bound {
            self.coerce(line, ty, self.locals[local.0].1)?;
            return Ok(local);
        }
        let local = LocalId(self.locals.len());
        self.locals.push((name.to_string(), ty));
        self.visible.push(local);
        Ok(local)
    }
}

type Written<'a> = Vec<(&'a Field, &'a [syntax::Pattern])>;

struct OtherNumber;

fn in_order<'a>(
    declared: &'a [Field],
    written: &'a [syntax::Listed<Vec<syntax::Pattern>>],
) -> Result<Written<'a>, OtherNumber> {
    let given = |listed: &'a [syntax::Listed<Vec<syntax::Pattern>>]| {
        let given = listed.iter().filter_map(|listed| match listed {
            syntax::Listed::Field(patterns) => Some(patterns.as_slice()),
            syntax::Listed::Rest => None,
        });
        given.collect::<Vec<_>>()
    };
    let is_rest = |listed| matches!(listed, &syntax::Listed::Rest);
    let rest = written.iter().position(is_rest);
    let (start, end) = written.split_at(rest.unwrap_or(written.len()));
    let (start, end) = (given(start), given(end));
    let omitted = declared.len().checked_sub(start.len() + end.len());
    match (rest, omitted) {
        (Some(_), Some(omitted)) | (None, Some(omitted @ 0)) => {
            let declared_at_end = declared.iter().skip(start.len() + omitted);
            let start = declared.iter().zip(start);
            Ok(start.chain(declared_at_end.zip(end)).collect())
        }
        (None, Some(_)) | (_, None) => Err(OtherNumber),
    }
}

fn with_names<'a>(
    declared: &'a [Field],
    written: &'a [syntax::Listed<(syntax::Name, Vec<syntax::Pattern>)>],
) -> Result<Written<'a>, Error> {
    let given = written.iter().filter_map(|listed| match listed {
        syntax::Listed::Field(field) => Some(field),
        syntax::Listed::Rest => None,
    });
    let found = given.map(|(name, patterns)| {
        let mut declared = declared.iter();
        let field = declared.find(|field| field.rust_name == name.text);
        let field = field.ok_or_else(|| Error {
            line: name.line,
            reason: Reason::Meaning {
                construct: "field",
                name: name.text.clone(),
            },
        })?;
        Ok((field, patterns.as_slice()))
    });
    found.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;
    use crate::primitive::Integer;
    use crate::program::{Function, TypeId, Usage};
    use crate::resolve::resolve;

    #[test]
    fn when_matching_with_each_pattern_then_returns_the_cases_it_covers() {
        let name = |text: &str| ExportedName::from(text);
        let integer = |sign, magnitude| Case::Constant(Constant::Integer { sign, magnitude });
        let bool = |value| Case::Constant(Constant::Bool(value));
        let text = |value: &str| Case::Constant(Constant::Text(value.to_string()));
        let unit = |text| Case::Constant(Constant::Unit(name(text)));
        let variant = |text, fields| Case::Variant {
            name: name(text),
            fields,
        };
        let field = |text, cases| (name(text), Pattern::Cases(cases));
        let any = |text| (name(text), Pattern::Anything(None));
        let one = || vec![integer(Sign::Positive, 1)];
        let two = || vec![integer(Sign::Positive, 2)];
        let cases = [
            ("i8", "1", one()),
            ("i8", "-1i8", vec![integer(Sign::Negative, 1)]),
            ("i8", "-0", vec![integer(Sign::Positive, 0)]),
            ("i8", "1 | 2", [one(), two()].concat()),
            ("bool", "true", vec![bool(true)]),
            ("&str", "\"a\"", vec![text("a")]),
            ("U", "U::A", vec![unit("UA")]),
            ("U", "U::B()", vec![unit("UB")]),
            ("U", "U::A {} | U::B(..)", vec![unit("UA"), unit("UB")]),
            ("&U", "U::A", vec![unit("UA")]),
            ("E", "E::A", vec![variant("EA", vec![])]),
            ("E", "E::A(..)", vec![variant("EA", vec![])]),
            ("E", "E::B { .. }", vec![variant("EB", vec![])]),
            ("&E", "E::B(1, _, _)", {
                let fields = vec![field("Field0", one()), any("Field1"), any("Field2")];
                vec![variant("EB", fields)]
            }),
            ("E", "E::B(1, ..)", {
                vec![variant("EB", vec![field("Field0", one())])]
            }),
            ("E", "E::B(.., 1)", {
                vec![variant("EB", vec![field("Field2", one())])]
            }),
            ("E", "E::B(1, .., 2)", {
                let fields = vec![field("Field0", one()), field("Field2", two())];
                vec![variant("EB", fields)]
            }),
            ("E", "E::B(1, _, .., 2)", {
                let fields = vec![
                    field("Field0", one()),
                    any("Field1"),
                    field("Field2", two()),
                ];
                vec![variant("EB", fields)]
            }),
            ("E", "E::C { d: E::A, c: U::A | U::B }", {
                let units = vec![unit("UA"), unit("UB")];
                let fields = vec![field("D", vec![variant("EA", vec![])]), field("C", units)];
                vec![variant("EC", fields)]
            }),
            ("&E", "E::C { c: U::A | _, .. }", {
                vec![variant("EC", vec![any("C")])]
            }),
        ];
        for (ty, pattern, expected) in cases {
            let source = format!(
                "enum U {{ A, B() }} enum E {{ A, B(i8, i8, i8), C {{ c: U, d: &'static E }} }}
                fn f(a: {ty}) -> bool {{ match a {{ {pattern} => true, _ => false }} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let found = &program.functions[0].body.value.kind;
            let is_expected = matches!(
                found,
                Kind::Match { arms, .. } if arms[0].cases == expected
            );
            assert!(is_expected, "{pattern}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_binding_then_returns_reference_for_what_is_behind_one() {
        let byte = Type::Integer(Integer::U8);
        let of_enum = Type::Defined(TypeId(0));
        let cases = [
            ("E", "b", of_enum),
            ("&E", "b", of_enum.borrowed()),
            ("E", "E::A(b, ..)", byte),
            ("&E", "E::A(b, ..)", byte.borrowed()),
            ("&E", "E::B { b }", Type::Bool.borrowed()),
            ("&E", "E::C(b)", Type::String.borrowed()),
            ("E", "E::A(_, b)", of_enum.borrowed()),
            ("&E", "E::A(_, b)", of_enum.borrowed().borrowed()),
            ("E", "E::A(_, E::A(b, _))", byte.borrowed()),
            ("&E", "E::A(_, E::A(_, b))", {
                of_enum.borrowed().borrowed()
            }),
        ];
        for (ty, pattern, expected) in cases {
            let source = format!(
                "enum E {{ A(u8, &'static E), B {{ b: bool }}, C(String) }}
                fn f(a: {ty}) -> bool {{ match a {{ {pattern} => true, _ => false }} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            assert_eq!(
                program.functions[0].locals[1].ty, expected,
                "{ty} {pattern}"
            );
        }
    }

    #[test]
    fn when_matching_with_binding_to_reference_then_returns_program() {
        for (field, body) in [
            ("&'static E", "match b { E::B => true, _ => false }"),
            ("&'static E", "g(b) && b == b && *b == &E::B && **b == E::B"),
            ("&'static E", "g(match a { E::A(c) => b, E::B => &E::B })"),
            (
                "&'static str",
                "match b { \"c\" => b.is_empty(), _ => false }",
            ),
            ("&'static str", "h(b) && b == b && *b == \"c\""),
            ("&'static String", "h(b) && h(*b) && **b == \"c\""),
        ] {
            let source = format!(
                "#[derive(PartialEq)] enum E {{ A({field}), B }}
                fn g(a: &E) -> bool {{ true }} fn h(a: &str) -> bool {{ true }}
                fn f(a: &E) -> bool {{ match a {{ E::A(b) => {body}, E::B => false }} }}"
            );
            assert!(resolve(&parse(&source).unwrap()).is_ok(), "{body}");
        }
    }

    #[test]
    fn when_matching_with_references_to_values_then_returns_the_result_of_operators_as_values() {
        let byte = Type::Integer(Integer::I8);
        let cases = [
            ("b + 1", byte),
            ("1 + b", byte),
            ("b * b", byte),
            ("-b", byte),
            ("*b", byte),
            ("b", byte.borrowed()),
            ("!c", Type::Bool),
            ("*c", Type::Bool),
            ("b < b", Type::Bool),
            ("c == c", Type::Bool),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A(i8, bool) }}
                fn f(a: &E) -> bool {{ match a {{ E::A(b, c) => {{ let d = {body}; true }} }} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            assert_eq!(program.functions[0].locals[3].ty, expected, "{body}");
        }
    }

    #[test]
    fn when_matching_with_name_in_many_alternatives_then_returns_one_local() {
        let source = "enum E { A(u8, u8), B { b: u8, c: u8 } }
            fn f(a: E) -> u8 { match a { E::A(b, c) | E::B { c, b } => b } }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let Function { locals, body, .. } = &program.functions[0];
        let names: Vec<&str> = locals.iter().map(|local| local.name.as_str()).collect();
        assert_eq!(names, ["a", "b", "c"]);
        let fields = |fields: [(&str, usize); 2]| {
            let binding = |local| Pattern::Anything(Some(LocalId(local)));
            let fields = fields.map(|(name, local)| (ExportedName::from(name), binding(local)));
            fields.into()
        };
        let expected = [
            Case::Variant {
                name: ExportedName::from("EA"),
                fields: fields([("Field0", 1), ("Field1", 2)]),
            },
            Case::Variant {
                name: ExportedName::from("EB"),
                fields: fields([("C", 2), ("B", 1)]),
            },
        ];
        let expected = Arm {
            cases: expected.into(),
            value: Expr {
                ty: Type::Integer(Integer::U8),
                kind: Kind::Local(LocalId(1)),
            },
        };
        assert!(matches!(&body.value.kind, Kind::Match { arms, .. } if *arms == [expected]));
    }

    #[test]
    fn when_matching_with_binding_named_as_local_then_returns_the_local_after_the_arm() {
        let source = "fn f(a: u8, b: u8) -> u8 { let c = match b { 0 => 1, a => a }; a }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let Block { lets, value } = &program.functions[0].body;
        assert!(matches!(
            &lets[0].init.kind,
            Kind::Match { otherwise: Some(Otherwise { value, .. }), .. }
                if value.kind == Kind::Local(LocalId(2))
        ));
        assert_eq!(value.kind, Kind::Local(LocalId(0)));
    }

    #[test]
    fn when_matching_with_arms_that_cannot_be_reached_then_returns_the_others() {
        let cases = [
            ("E", "E::A => 0, E::A => 1, _ => 2", vec![0]),
            ("E", "E::B(_) => 0, E::B(1) => 1, _ => 2", vec![0]),
            (
                "E",
                "E::B(1) => 0, E::B(b) => 1, E::B(_) => 2, _ => 3",
                vec![0, 1],
            ),
            ("E", "E::B(1) => 0, E::B(1) => 1, _ => 2", vec![0, 1]),
            ("E", "E::A => 0, _ => 1, E::B(_) => 2", vec![0]),
            ("E", "E::A => 0, b => 1, _ => 2", vec![0]),
            ("i8", "0 => 0, -0 => 1, 1 => 2, _ => 3", vec![0, 2]),
            ("i8", "0 => 0, 0 | 1 => 1, _ => 2", vec![0, 1]),
            ("&str", "\"\" => 0, \"\" => 1, _ => 2", vec![0]),
            ("bool", "true => 0, true => 1, false => 2", vec![0, 2]),
        ];
        for (ty, arms, expected) in cases {
            let source =
                format!("enum E {{ A, B(u8) }} fn f(a: {ty}) -> u8 {{ match a {{ {arms} }} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let expected = expected.into_iter().map(|magnitude| Kind::Integer {
                ty: Integer::U8,
                sign: Sign::Positive,
                magnitude,
            });
            let expected: Vec<Kind<Type>> = expected.collect();
            let found = &program.functions[0].body.value.kind;
            let is_expected = matches!(
                found,
                Kind::Match { arms, .. } if arms.iter().map(|arm| &arm.value.kind).eq(&expected)
            );
            assert!(is_expected, "{arms}: {found:?}");
        }
    }

    #[test]
    fn when_matching_with_alternative_of_earlier_arm_then_returns_it_once() {
        let source = "fn f(a: u8) -> u8 { match a { 0 | 1 => 0, 1 | 2 | 2 => 1, _ => 2 } }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let two = Constant::Integer {
            sign: Sign::Positive,
            magnitude: 2,
        };
        assert!(matches!(
            &program.functions[0].body.value.kind,
            Kind::Match { arms, .. } if arms[1].cases == [Case::Constant(two)]
        ));
    }

    #[test]
    fn when_matching_with_locals_then_returns_as_read_only_those_in_arms_that_can_be_reached() {
        let cases = [
            ("0 => b, _ => 1", Usage::Read),
            ("0 => 1, _ => b", Usage::Read),
            ("_ => 1, 0 => b", Usage::NeverRead),
            ("0 => 1, 0 => b, _ => 2", Usage::NeverRead),
            ("0 => b, 0 => b, _ => 2", Usage::Read),
        ];
        for (arms, expected) in cases {
            let source = format!("fn f(a: u8, b: u8) -> u8 {{ match a {{ {arms} }} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            assert_eq!(program.functions[0].locals[1].usage, expected, "{arms}");
        }
    }

    #[test]
    fn when_matching_with_only_one_arm_for_every_value_then_returns_block() {
        let cases = [("b", "b"), ("_", "value")];
        for (pattern, name) in cases {
            let source = format!("fn f(a: u8) -> bool {{ match a {{ {pattern} => true }} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let Function { locals, body, .. } = &program.functions[0];
            let expected = Kind::Block(Block {
                lets: vec![Let {
                    local: LocalId(1),
                    init: Expr {
                        ty: Type::Integer(Integer::U8),
                        kind: Kind::Local(LocalId(0)),
                    },
                }],
                value: Box::new(Expr {
                    ty: Type::Bool,
                    kind: Kind::Bool(true),
                }),
            });
            assert_eq!(body.value.kind, expected, "{pattern}");
            assert_eq!(locals[1].name, name);
        }
    }

    #[test]
    fn when_matching_with_or_without_arm_for_every_value_then_returns_impossible_case_as_present() {
        let cases = [
            ("true => 1, false => 2", ImpossibleCase::Present),
            ("true => 1, _ => 2", ImpossibleCase::Absent),
            ("true => 1, b => 2", ImpossibleCase::Absent),
            ("_ => 1", ImpossibleCase::Absent),
        ];
        for (arms, expected) in cases {
            let source = format!("fn f(a: bool) -> u8 {{ match a {{ {arms} }} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            assert_eq!(program.functions[0].impossible_case, expected, "{arms}");
        }
    }

    #[test]
    fn when_matching_with_integers_as_values_then_returns_one_type_for_all_arms() {
        let source = "fn f(a: u8) -> u8 { let b = match a { 1 => 2, _ => match a { _ => 3 } }; b }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let locals = program.functions[0].locals.iter().map(|local| local.ty);
        assert_eq!(locals.collect::<Vec<_>>(), [Type::Integer(Integer::U8); 3]);
    }

    #[test]
    fn when_matching_with_other_types_then_returns_the_line_of_the_first() {
        let cases = [
            ("true => 1,\n_ => 2", 2),
            ("0 => 1,\n_ => true", 3),
            ("0 => 1,\n\"a\" => 2", 3),
            ("0 => 1,\nE::A(_) => 2", 3),
            ("0u8 => 1,\n1i8 => 2", 3),
        ];
        for (arms, line) in cases {
            let source =
                format!("enum E {{ A(u8) }} fn f(a: u8) -> u8 {{ match a {{\n{arms}\n}} }}");
            let reason = Reason::Types;
            let expected = Error { line, reason };
            assert_eq!(resolve(&parse(&source).unwrap()), Err(expected), "{arms}");
        }
    }
}
