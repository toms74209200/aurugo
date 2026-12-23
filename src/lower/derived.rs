use std::collections::BTreeSet;

use crate::at_least_one::AtLeastOne;
use crate::go;
use crate::lower::matching::joined;
use crate::lower::{boxed, member, ty};
use crate::names::{ExportedName, HelperName, LocalName, Scope};
use crate::primitive::{Derived, Equality, Logical, Operator};
use crate::program::{Content, Definition, Storage, StoredField, Type};

pub(super) struct Support<'a> {
    pub(super) definitions: &'a [Definition],
    pub(super) helpers: BTreeSet<HelperName>,
    pub(super) packages: BTreeSet<go::Package>,
}

impl<'a> From<&'a [Definition]> for Support<'a> {
    fn from(definitions: &'a [Definition]) -> Self {
        Support {
            definitions,
            helpers: BTreeSet::new(),
            packages: BTreeSet::new(),
        }
    }
}

impl Support<'_> {
    pub(super) fn ty(&self, written: &Type) -> go::Type {
        ty(self.definitions, written)
    }

    pub(super) fn helped(&mut self, helper: HelperName, arguments: Vec<go::Expr>) -> go::Expr {
        self.helpers.insert(helper);
        let type_argument = None;
        go::Expr::Call {
            callee: go::Callee::Helper {
                helper,
                type_argument,
            },
            arguments,
        }
    }

    pub(super) fn derivation(&mut self, derived: Derived, of: &Type) -> Option<go::Derivation> {
        let by = match (of, derived) {
            (Type::Bool | Type::Integer(_) | Type::Str | Type::String, _)
            | (Type::Reference(_) | Type::Slice(_), Derived::Clone) => return None,
            (Type::Defined(id), _) => {
                let definition = &self.definitions[id.0];
                if !definition.content.has_method(derived) {
                    return None;
                }
                go::DerivedBy::Method(definition.name.clone())
            }
            (Type::Reference(to), Derived::Equality) => return self.derivation(derived, to),
            (Type::Option(value), _) => {
                let value = self.derivation(derived, value)?;
                self.by_parts(derived, go::Whole::Option, vec![value])
            }
            (Type::Result(value, error), _) => {
                let parts = [value, error].map(|part| (part, self.derivation(derived, part)));
                if let [(_, None), (_, None)] = parts {
                    return None;
                }
                let parts = parts.map(|(part, found)| {
                    found.unwrap_or_else(|| {
                        self.helpers.insert(match derived {
                            Derived::Clone => HelperName::Itself,
                            Derived::Equality => HelperName::Same,
                        });
                        let by = go::DerivedBy::Nothing(self.ty(part));
                        go::Derivation { derived, by }
                    })
                });
                self.by_parts(derived, go::Whole::Result, parts.into())
            }
            (Type::Vec(element), _) | (Type::Slice(element), Derived::Equality) => {
                match self.derivation(derived, element) {
                    Some(element) => self.by_parts(derived, go::Whole::Slice, vec![element]),
                    None => self.by_package(go::Package::Slices, of),
                }
            }
            (Type::HashMap(key, value), _) => match self.derivation(derived, value) {
                Some(value) => {
                    let whole = go::Whole::Map { key: self.ty(key) };
                    self.by_parts(derived, whole, vec![value])
                }
                None => self.by_package(go::Package::Maps, of),
            },
        };
        Some(go::Derivation { derived, by })
    }

    fn by_parts(
        &mut self,
        derived: Derived,
        whole: go::Whole,
        parts: Vec<go::Derivation>,
    ) -> go::DerivedBy {
        self.helpers.insert(whole.helper(derived));
        go::DerivedBy::Parts { whole, parts }
    }

    fn by_package(&mut self, package: go::Package, of: &Type) -> go::DerivedBy {
        self.packages.insert(package);
        let ty = self.ty(of);
        go::DerivedBy::Package { package, ty }
    }

    pub(super) fn cloned(&mut self, of: &Type, value: go::Expr) -> go::Expr {
        match self.derivation(Derived::Clone, of) {
            None => value,
            Some(derivation) => go::Expr::Call {
                callee: go::Callee::Derived(derivation),
                arguments: vec![value],
            },
        }
    }

    pub(super) fn equal(&mut self, of: &Type, [left, right]: [go::Expr; 2]) -> Option<go::Expr> {
        let derivation = self.derivation(Derived::Equality, of)?;
        Some(go::Expr::Call {
            callee: go::Callee::Derived(derivation),
            arguments: vec![left, right],
        })
    }

    pub(super) fn methods(&mut self, definition: &Definition) -> Vec<go::Methods> {
        let of = &definition.name;
        match &definition.content {
            Content::Struct { fields, methods } => {
                let fields = fields.iter();
                let fields: Vec<_> = fields.map(|(field, ty)| (field.clone(), ty)).collect();
                let methods = methods.iter().map(|derived| {
                    let method = match derived {
                        Derived::Clone => self.clone_method(of, &fields),
                        Derived::Equality => self.equal_method(of, &fields),
                    };
                    go::Methods {
                        derived: *derived,
                        methods: vec![method],
                    }
                });
                methods.collect()
            }
            Content::Units(_) => Vec::new(),
            Content::Variants { variants, methods } => {
                let methods = methods.iter().map(|derived| {
                    let variants = variants.iter().map(|(name, fields)| {
                        let fields = fields.iter().map(|(field, ty)| {
                            let storage = Storage::Direct;
                            let name = field.clone();
                            (StoredField { name, storage }, ty)
                        });
                        let fields: Vec<_> = fields.collect();
                        match derived {
                            Derived::Clone => self.clone_method(name, &fields),
                            Derived::Equality => self.equal_variant(name, &fields),
                        }
                    });
                    go::Methods {
                        derived: *derived,
                        methods: variants.collect(),
                    }
                });
                methods.collect()
            }
        }
    }

    fn equal_method(&mut self, of: &ExportedName, fields: &[(StoredField, &Type)]) -> go::Method {
        let mut scope = Scope::default();
        let [receiver, other] = ["a", "b"].map(|name| scope.introduce(name));
        let equal = self.equal_fields([&receiver, &other], fields);
        let equal = AtLeastOne::new(equal);
        go::Method {
            of: of.clone(),
            receiver,
            other: Some(other),
            body: vec![go::Statement::Return(
                equal.map(|equal| joined(Logical::And, equal)),
            )],
        }
    }

    fn clone_method(&mut self, of: &ExportedName, fields: &[(StoredField, &Type)]) -> go::Method {
        let receiver = Scope::default().introduce("a");
        let changes = fields.iter().filter_map(|(field, ty)| {
            let derivation = self.derivation(Derived::Clone, ty)?;
            let value = go::Expr::Call {
                callee: go::Callee::Derived(derivation),
                arguments: vec![member(go::Expr::Local(receiver.clone()), field)],
            };
            Some(go::Statement::Assign {
                place: go::Target::from(receiver.clone()).field(field.name.clone()),
                value: match field.storage {
                    Storage::Direct => value,
                    Storage::Boxed => boxed(value),
                },
            })
        });
        let changes: Vec<_> = changes.collect();
        let result = go::Statement::Return(Some(go::Expr::Local(receiver.clone())));
        go::Method {
            of: of.clone(),
            receiver,
            other: None,
            body: changes.into_iter().chain([result]).collect(),
        }
    }

    fn equal_variant(&mut self, of: &ExportedName, fields: &[(StoredField, &Type)]) -> go::Method {
        let mut scope = Scope::default();
        let [receiver, other, same] = ["a", "other", "b"].map(|name| scope.introduce(name));
        let holds = scope.introduce(&format!("is{of}"));
        let is_variant = go::Expr::Local(holds.clone());
        let equal = self.equal_fields([&receiver, &same], fields);
        let assert = go::Statement::Assert {
            value: (!equal.is_empty()).then_some(same),
            holds,
            subject: other.clone().into(),
            variant: of.clone(),
        };
        let equal = AtLeastOne {
            first: is_variant,
            more: equal,
        };
        go::Method {
            of: of.clone(),
            receiver,
            other: Some(other),
            body: vec![
                assert,
                go::Statement::Return(Some(joined(Logical::And, equal))),
            ],
        }
    }

    fn equal_fields(
        &mut self,
        sides: [&LocalName; 2],
        fields: &[(StoredField, &Type)],
    ) -> Vec<go::Expr> {
        let equal = fields.iter().map(|(field, ty)| {
            let sides = sides.map(|side| go::Expr::Local(side.clone()));
            let opened = sides.clone().map(|side| member(side, field));
            self.equal(ty, opened).unwrap_or_else(|| {
                let [left, right] = sides.map(|side| {
                    let place = go::Expr::Field {
                        receiver: Box::new(side),
                        field: go::Member::Exported(field.name.clone()),
                    };
                    Box::new(place)
                });
                let operator = Operator::Equality(Equality::Equal);
                go::Expr::Binary {
                    operator,
                    left,
                    right,
                }
            })
        });
        equal.collect()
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
    fn when_cloned_with_each_type_then_returns_a_copy_only_of_what_go_shares() {
        let cases = [
            ("u8", "var b uint8 = a
                _ = b"),
            ("&'static str", "var b string = a
                _ = b"),
            ("&String", "var b string = a
                _ = b"),
            ("U", "var b U = a
                _ = b"),
            ("Option<u8>", "var b Option[uint8] = a
                _ = b"),
            ("&Vec<u8>", "var b []uint8 = slices.Clone(a)
                _ = b"),
            ("Vec<U>", "var b []U = slices.Clone(a)
                _ = b"),
            ("&[u8]", "var b []uint8 = a
                _ = b"),
            ("Vec<Vec<u8>>", "var b [][]uint8 = cloneSlices(slices.Clone[[]uint8])(a)
                _ = b"),
            ("S", "var b S = a.clone()
                _ = b"),
            ("Option<S>", "var b Option[S] = cloneOptions(S.clone)(a)
                _ = b"),
            ("Vec<S>", "var b []S = cloneSlices(S.clone)(a)
                _ = b"),
            ("Result<u8, Vec<u8>>", "var b Result[uint8, []uint8] = cloneResults(itself[uint8], slices.Clone[[]uint8])(a)
                _ = b"),
            ("HashMap<u8, bool>", "var b map[uint8]bool = maps.Clone(a)
                _ = b"),
            ("HashMap<u8, Vec<u8>>", "var b map[uint8][]uint8 = cloneMaps[uint8](slices.Clone[[]uint8])(a)
                _ = b"),
            ("HashMap<String, Option<Vec<u8>>>", "var b map[string]Option[[]uint8] = cloneMaps[string](cloneOptions(slices.Clone[[]uint8]))(a)
                _ = b"),
            ("Option<&'static Vec<u8>>", "var b Option[[]uint8] = a
                _ = b"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Clone, PartialEq)] struct S {{ v: Vec<u8> }} #[derive(Clone, PartialEq)] enum U {{ A, B }} fn f(a: {body}) {{ let b = a.clone(); }}"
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
    fn when_equal_with_each_type_then_returns_the_operator_where_go_means_the_same() {
        let cases = [
            (
                "u8",
                "var c bool = a == b
                _ = c",
            ),
            (
                "U",
                "var c bool = a == b
                _ = c",
            ),
            (
                "Option<U>",
                "var c bool = a == b
                _ = c",
            ),
            (
                "&String",
                "var c bool = a == b
                _ = c",
            ),
            (
                "Vec<u8>",
                "var c bool = slices.Equal(a, b)
                _ = c",
            ),
            (
                "&[u8]",
                "var c bool = slices.Equal(a, b)
                _ = c",
            ),
            (
                "Vec<Vec<u8>>",
                "var c bool = equalSlices(slices.Equal[[]uint8])(a, b)
                _ = c",
            ),
            (
                "S",
                "var c bool = a.equal(b)
                _ = c",
            ),
            (
                "&S",
                "var c bool = a.equal(b)
                _ = c",
            ),
            (
                "Option<S>",
                "var c bool = equalOptions(S.equal)(a, b)
                _ = c",
            ),
            (
                "Vec<S>",
                "var c bool = equalSlices(S.equal)(a, b)
                _ = c",
            ),
            (
                "Result<u8, Vec<u8>>",
                "var c bool = equalResults(same[uint8], slices.Equal[[]uint8])(a, b)
                _ = c",
            ),
            (
                "Result<&'static [u8], S>",
                "var c bool = equalResults(slices.Equal[[]uint8], S.equal)(a, b)
                _ = c",
            ),
            (
                "HashMap<u8, bool>",
                "var c bool = maps.Equal(a, b)
                _ = c",
            ),
            (
                "HashMap<u8, Vec<u8>>",
                "var c bool = equalMaps[uint8](slices.Equal[[]uint8])(a, b)
                _ = c",
            ),
            (
                "HashMap<u8, HashMap<u8, bool>>",
                "var c bool = equalMaps[uint8](maps.Equal[map[uint8]bool, map[uint8]bool])(a, b)
                _ = c",
            ),
            (
                "Option<&'static Vec<u8>>",
                "var c bool = equalOptions(slices.Equal[[]uint8])(a, b)
                _ = c",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Clone, PartialEq)] struct S {{ v: Vec<u8> }} #[derive(Clone, PartialEq)] enum U {{ A, B }} fn f(a: {body}, b: {body}) {{ let c = a == b; }}"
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
    fn when_methods_with_definitions_then_returns_them_only_where_go_shares_or_cannot_compare() {
        let cases = [
            (
                "#[derive(Clone)] struct A { a: u8, s: S, p: P, m: HashMap<u8, u8> }",
                "func (a A) clone() A {
                a.S = a.S.clone()
                a.M = maps.Clone(a.M)
                return a
                }",
            ),
            (
                "#[derive(PartialEq)] struct A { a: u8, s: S, p: P, m: HashMap<u8, u8> }",
                "func (a A) equal(b A) bool {
                return a.A == b.A && a.S.equal(b.S) && a.P == b.P && maps.Equal(a.M, b.M)
                }",
            ),
            (
                "#[derive(Clone)] enum A { B, C(u8, S), D { v: Vec<A> } }",
                "func (a AB) clone() A {
                return a
                }
                func (a AC) clone() A {
                a.Field1 = a.Field1.clone()
                return a
                }
                func (a AD) clone() A {
                a.V = cloneSlices(A.clone)(a.V)
                return a
                }",
            ),
            (
                "#[derive(PartialEq)] enum A { B, C(u8, S), D { v: Vec<A> } }",
                "func (a AB) equal(other A) bool {
                _, isAB := other.(AB)
                return isAB
                }
                func (a AC) equal(other A) bool {
                b, isAC := other.(AC)
                return isAC && a.Field0 == b.Field0 && a.Field1.equal(b.Field1)
                }
                func (a AD) equal(other A) bool {
                b, isAD := other.(AD)
                return isAD && equalSlices(A.equal)(a.V, b.V)
                }",
            ),
            ("#[derive(Clone, PartialEq)] struct A { p: P }", ""),
            ("#[derive(Clone)] struct A { s: &'static S }", ""),
            (
                "#[derive(Clone, PartialEq)] struct A { a: Option<&'static A>, v: Vec<u8> }",
                "func (a A) clone() A {
                a.V = slices.Clone(a.V)
                return a
                }
                func (a A) equal(b A) bool {
                return equalOptions(A.equal)(a.A.Get(), b.A.Get()) && slices.Equal(a.V, b.V)
                }",
            ),
            (
                "#[derive(Clone, PartialEq)] struct A { a: Option<&'static A> }",
                "",
            ),
            (
                "#[derive(Clone)] struct B { a: Option<&'static A>, v: Vec<u8> } #[derive(Clone)] struct A { b: B }",
                "func (a A) clone() A {
                a.B = NewBox(a.B.Get().clone())
                return a
                }",
            ),
            ("struct A { s: S }", ""),
        ];
        for (definition, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Clone, PartialEq)] struct S {{ v: Vec<u8> }}
                #[derive(Clone, PartialEq)] struct P {{ a: u8 }} {definition}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let methods = file
                .split("\n\n")
                .filter(|part| part.starts_with("func (a A"));
            let found: Vec<&str> = methods.flat_map(str::lines).map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{definition}");
        }
    }
}
