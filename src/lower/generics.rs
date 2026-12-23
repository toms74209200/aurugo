use std::collections::HashSet;

use crate::go;
use crate::lower::{Lowering, Named, is_exact, ty};
use crate::names::ExportedName;
use crate::program::{Invoked, ParameterId, Type, TypeParameter};

pub(super) struct Applied {
    pub(super) item: go::Item,
    pub(super) functions: Vec<go::Expr>,
}

pub(super) fn names(
    taken: &HashSet<ExportedName>,
    parameters: &[TypeParameter],
) -> Vec<ExportedName> {
    let parameters = parameters.iter();
    parameters.fold(Vec::new(), |mut names, parameter| {
        let name = ExportedName::from(parameter.name.as_str());
        names.push(name.unless_taken(|name| taken.contains(name) || names.contains(name)));
        names
    })
}

pub(super) fn declared(named: Named<'_>, parameters: &[TypeParameter]) -> Vec<go::TypeParameter> {
    let parameters = parameters.iter().zip(named.parameters);
    let parameters = parameters.map(|(TypeParameter { constraint, .. }, name)| {
        let traits = constraint.traits.iter();
        let traits = traits.map(|bound| named.traits[bound.0].name.clone());
        go::TypeParameter {
            name: name.clone(),
            constraint: go::Constraint {
                ability: constraint.ability,
                traits: traits.collect(),
            },
        }
    });
    parameters.collect()
}

fn parameter(ty: &Type) -> Option<ParameterId> {
    match ty {
        Type::Parameter(id) => Some(*id),
        Type::Reference(to) => parameter(to),
        _ => None,
    }
}

fn inexact<'a>(
    arguments: &[go::Type],
    declared: &Type,
    value: &'a go::Expr,
) -> Option<&'a go::Expr> {
    let ParameterId(id) = parameter(declared)?;
    (!is_exact(value, &arguments[id])).then_some(value)
}

impl Lowering<'_, '_> {
    pub(super) fn applied(&mut self, invoked: &Invoked<Type>, values: &[go::Expr]) -> Applied {
        let named = self.support.named;
        let (function, type_arguments) = match invoked {
            Invoked::Plain(name) => {
                return Applied {
                    item: name.clone().into(),
                    functions: Vec::new(),
                };
            }
            Invoked::Generic {
                function,
                type_arguments,
            } => (&named.functions[function.0], type_arguments),
        };
        let arguments = type_arguments.iter().map(|argument| ty(named, argument));
        let arguments: Vec<go::Type> = arguments.collect();
        let declared = function.parameters.iter();
        let declared = declared.map(|local| &function.locals[local.0].ty);
        let given = declared.zip(values);
        let is_misleading = given.clone().any(|(declared, value)| {
            matches!(
                inexact(&arguments, declared, value),
                Some(go::Expr::Struct { .. })
            )
        });
        let exact =
            given.filter(|(declared, value)| inexact(&arguments, declared, value).is_none());
        let inferred: HashSet<ParameterId> = exact
            .flat_map(|(declared, _)| declared.mentioned())
            .collect();
        let is_inferred = inferred.len() == arguments.len() && !is_misleading;
        let functions = function.functions.iter();
        let functions =
            functions.map(|(id, derived)| self.support.function(*derived, &type_arguments[id.0]));
        Applied {
            functions: functions.collect(),
            item: go::Item {
                name: function.name.clone(),
                arguments: match is_inferred {
                    true => Vec::new(),
                    false => arguments,
                },
            },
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
    fn when_lower_with_each_bound_then_returns_the_constraint_that_says_the_same() {
        let cases = [
            ("fn f<T>(a: T) {}", "F[T any](a T)"),
            ("fn f<T, U: Clone>(a: T, b: U) {}", "F[T, U any](a T, b U)"),
            (
                "fn f<T: Hash, U>(a: T, b: U) {}",
                "F[T comparable, U any](a T, b U)",
            ),
            ("fn f<T: Ord>(a: T) {}", "F[T cmp.Ordered](a T)"),
            ("fn f<T: Sub<Output = T>>(a: T) {}", "F[T integer](a T)"),
            (
                "fn f<T: Eq + std::ops::AddAssign + Ord>(a: T) {}",
                "F[T integer](a T)",
            ),
            ("fn f<T: A + Debug + A>(a: T) {}", "F[T A](a T)"),
            ("fn f<T>(a: T) where T: Copy, T: A {}", "F[T A](a T)"),
            (
                "fn f<K, V>(a: HashMap<Option<K>, V>) {}",
                "F[K comparable, V any](a map[Option[K]]V)",
            ),
            (
                "fn f<T>(a: Vec<HashMap<u8, T>>) {}",
                "F[T any](a []map[uint8]T)",
            ),
            ("fn f<A>(a: A) {}", "F[A2 any](a A2)"),
            (
                "fn f<t, T, Option>(a: t, b: T, c: Option) {}",
                "F[T, T2, Option2 any](a T, b T2, c Option2)",
            ),
        ];
        for (source, expected) in cases {
            let source = format!("use std::collections::HashMap; trait A {{}} {source}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            assert!(file.contains(&format!("\nfunc {expected} {{\n")), "{file}");
        }
    }

    #[test]
    fn when_lower_with_two_bounds_then_returns_an_interface_with_both() {
        let source = "trait A {} trait B {} fn f<T: A + B>(a: T) {}";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let file = lower(&package, &program).to_string();
        let expected = "\nfunc F[T interface {\n\tA\n\tB\n}](a T) {\n";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_lower_with_calls_then_returns_type_arguments_only_where_go_needs_them() {
        let cases = [
            ("one(a);", "One(a)"),
            ("one(&a);", "One(a)"),
            ("one(5u8);", "One[uint8](5)"),
            ("one(5isize);", "One(5)"),
            ("two(a, 5);", "Two(a, 5)"),
            ("two(E::A, e);", "Two[E](EA{}, e)"),
            ("two(e, E::B(1));", "Two[E](e, EB{Field0: 1})"),
            ("one(vec![E::A]);", "One([]E{EA{}})"),
            (
                "let b: Option<u8> = empty();",
                "var b Option[uint8] = Empty[uint8]()",
            ),
            ("s.with(a);", "s.With(a)"),
            ("s.with(5u8);", "s.With[uint8](5)"),
            ("s.change(5u8);", "s.Change[uint8](5)"),
            ("e.put(5u8);", "EPut[uint8](&e, 5)"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A, B(u8) }} struct S {{}}
                fn one<T>(a: T) {{}} fn two<T>(a: T, b: T) {{}} fn empty<T>() -> Option<T> {{ None }}
                impl S {{ fn with<T>(&self, a: T) {{}} fn change<T>(&mut self, a: T) {{}} }}
                impl E {{ fn put<T>(&mut self, a: T) {{}} }}
                fn f(a: u8, mut s: S, mut e: E) {{ {body} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            assert!(file.contains(&format!("\n\t{expected}\n")), "{file}");
        }
    }

    #[test]
    fn when_lower_with_clone_and_equality_then_returns_functions_only_where_they_are_needed() {
        let cases = [
            (
                "fn f<T: Clone>(a: &T) -> T { a.clone() }",
                "F[T any](a T, cloneT func(T) T) T",
                "cloneT(a)",
            ),
            (
                "fn f<T: PartialEq>(a: T, b: T) -> bool { a != b }",
                "F[T any](a T, b T, equalT func(a, b T) bool) bool",
                "!equalT(a, b)",
            ),
            (
                "fn f<T: Copy + Clone>(a: &T) -> T { a.clone() }",
                "F[T any](a T) T",
                "a",
            ),
            (
                "fn f<T: Hash + Clone>(a: &T) -> T { a.clone() }",
                "F[T comparable](a T) T",
                "a",
            ),
            (
                "fn f<T: Ord>(a: T, b: T) -> bool { a == b }",
                "F[T cmp.Ordered](a T, b T) bool",
                "a == b",
            ),
            ("fn f<T>(a: &T) -> &T { a }", "F[T any](a T) T", "a"),
            (
                "fn f<T: Clone>(a: T) -> Vec<T> { vec![a; 2] }",
                "F[T any](a T, cloneT func(T) T) []T",
                "cloneSlices(cloneT)(slices.Repeat([]T{a}, 2))",
            ),
            (
                "fn f<T: Clone>(a: &[T], b: T) -> T { f(a, b) }",
                "F[T any](a []T, b T) T",
                "F(a, b)",
            ),
            (
                "fn f<T: Clone>(a: T) -> T { g(&a) } fn g<U: Clone>(a: &U) -> U { a.clone() }",
                "F[T any](a T, cloneT func(T) T) T",
                "G(a, cloneT)",
            ),
            (
                "fn f(a: S) -> S { g(&a) } fn g<U: Clone>(a: &U) -> U { a.clone() }",
                "F(a S) S",
                "G(a, S.clone)",
            ),
            (
                "fn f(a: u8) -> u8 { g(&a) } fn g<U: Clone>(a: &U) -> U { a.clone() }",
                "F(a uint8) uint8",
                "G(a, itself[uint8])",
            ),
            (
                "fn f<T: PartialEq>(a: T) -> bool { g(a, 1u8) } fn g<U: PartialEq, V: PartialEq>(a: U, b: V) -> bool { a == a && b == b }",
                "F[T any](a T, equalT func(a, b T) bool) bool",
                "G[T, uint8](a, 1, equalT, same[uint8])",
            ),
            (
                "fn f<T: Clone>(a: &Result<T, u8>) -> Result<T, u8> { a.clone() }",
                "F[T any](a Result[T, uint8], cloneT func(T) T) Result[T, uint8]",
                "cloneResults(cloneT, itself[uint8])(a)",
            ),
        ];
        for (source, signature, value) in cases {
            let source = format!("#[derive(Clone)] struct S {{ a: Vec<u8> }} {source}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let file = lower(&package, &program).to_string();
            let expected = format!("\nfunc {signature} {{\n\treturn {value}\n}}\n");
            assert!(file.contains(&expected), "{file}");
        }
    }
}
