use std::collections::HashSet;

use crate::go;
use crate::lower::{Lowering, Named, is_exact, ty};
use crate::names::ExportedName;
use crate::program::{Invoked, ParameterId, ParameterName, Type, TypeParameter};

pub(super) struct Applied {
    pub(super) item: go::Instance,
    pub(super) functions: Vec<go::Expr>,
}

pub(super) fn names(
    taken: &HashSet<ExportedName>,
    parameters: &[TypeParameter],
) -> Vec<ExportedName> {
    let parameters = parameters.iter();
    parameters.fold(Vec::new(), |mut names, parameter| {
        let (ParameterName::Named(name)
        | ParameterName::Implementor {
            parameter: name, ..
        }) = &parameter.name;
        let name = ExportedName::from(name.as_str());
        names.push(name.free(&|name| taken.contains(name) || names.contains(name)));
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
        let after_receiver = values.len() - function.parameters.len();
        let given = declared.zip(&values[after_receiver..]);
        let is_misleading = given.clone().any(|(declared, value)| {
            matches!(
                inexact(&arguments, declared, value),
                Some(go::Expr::Struct { .. })
            )
        });
        let exact =
            given.filter(|(declared, value)| inexact(&arguments, declared, value).is_none());
        let receiver = function.receiver.iter();
        let receiver = receiver.map(|receiver| &function.locals[receiver.local.0].ty);
        let exact = receiver.chain(exact.map(|(declared, _)| declared));
        let inferred: HashSet<ParameterId> = exact.flat_map(Type::mentioned).collect();
        let is_inferred = inferred.len() == arguments.len() && !is_misleading;
        let of_receiver = function
            .of()
            .map_or(Vec::new(), |(_, parameters)| parameters);
        let written = arguments.into_iter().zip((0..).map(ParameterId));
        let written = written.filter(|(_, id)| !of_receiver.contains(id));
        let functions = function.functions.iter();
        let functions =
            functions.map(|(id, derived)| self.support.function(*derived, &type_arguments[id.0]));
        Applied {
            functions: functions.collect(),
            item: go::Instance {
                name: function.name.clone(),
                arguments: match is_inferred {
                    true => Vec::new(),
                    false => written.map(|(argument, _)| argument).collect(),
                },
            },
        }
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
            ("fn f(a: impl A) {}", "F[A2 A](a A2)"),
            ("fn f(b: &impl A) {}", "F[B A](b B)"),
            (
                "fn f<T>(b: T, c: impl A, d: impl A) {}",
                "F[T any, C, D A](b T, c C, d D)",
            ),
            (
                "fn f<T2, T, t, t2>(a: T2, b: T, c: t, d: t2) {}",
                "F[T2, T, T3, T22 any](a T2, b T, c T3, d T22)",
            ),
            (
                "fn f<t, T, Option>(a: t, b: T, c: Option) {}",
                "F[T, T2, Option2 any](a T, b T2, c Option2)",
            ),
        ];
        for (source, expected) in cases {
            let source = format!("use std::collections::HashMap; trait A {{}} {source}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(&format!("\nfunc {expected} {{\n")), "{file}");
        }
    }

    #[test]
    fn when_lower_with_two_bounds_then_returns_an_interface_with_both() {
        let source = "trait A {} trait B {} fn f<T: A + B>(a: T) {}";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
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
            ("one::<u8>(a);", "One(a)"),
            ("empty::<u8>();", "Empty[uint8]()"),
            ("s.with::<u16>(1);", "s.With[uint16](1)"),
            ("S::with::<u8>(&s, a);", "s.With(a)"),
            ("let b = Vec::<u8>::new();", "var b []uint8 = []uint8{}"),
            (
                "let b = Option::<u8>::None;",
                "var b Option[uint8] = None[uint8]()",
            ),
            ("let b = None::<u8>;", "var b Option[uint8] = None[uint8]()"),
            (
                "let b = Some::<u8>(1);",
                "var b Option[uint8] = Some(uint8(1))",
            ),
            ("one(vec![E::A]);", "One([]E{EA{}})"),
            (
                "let b: Option<u8> = empty();",
                "var b Option[uint8] = Empty[uint8]()",
            ),
            ("s.with(a);", "s.With(a)"),
            ("s.with(5u8);", "s.With[uint8](5)"),
            ("s.change(5u8);", "s.Change[uint8](5)"),
            ("e.put(5u8);", "EPut[uint8](&e, 5)"),
            ("any(a);", "Any(a)"),
            ("any(5u8);", "Any[uint8](5)"),
            ("beside::<u8>(a, a);", "Beside(a, a)"),
            ("beside::<u8>(5, a);", "Beside[uint8, uint8](5, a)"),
            ("beside::<u8>(a, 5);", "Beside[uint8, int32](a, 5)"),
            (
                "beside::<Option<u8>>(None, E::A);",
                "Beside[Option[uint8], E](None[uint8](), EA{})",
            ),
            ("made::<u8>(5);", "Made[uint8, int32](5)"),
            ("s.near::<u16>(1, &a);", "s.Near[uint16, uint8](1, a)"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A, B(u8) }} struct S {{}}
                fn one<T>(a: T) {{}} fn two<T>(a: T, b: T) {{}} fn empty<T>() -> Option<T> {{ None }}
                fn any(a: impl Sized) {{}} fn beside<T>(a: T, b: impl Sized) {{}}
                fn made<T>(a: impl Sized) -> Option<T> {{ None }}
                impl S {{ fn near<T>(&self, a: T, b: &impl Sized) {{}} fn with<T>(&self, a: T) {{}} fn change<T>(&mut self, a: T) {{}} }}
                impl E {{ fn put<T>(&mut self, a: T) {{}} }}
                fn f(a: u8, mut s: S, mut e: E) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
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
                "cloneRepeated[T](cloneT, a, 2)",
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
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\nfunc {signature} {{\n\treturn {value}\n}}\n");
            assert!(file.contains(&expected), "{file}");
        }
    }

    #[test]
    fn when_lower_with_generic_types_then_returns_generic_definitions() {
        let cases = [
            ("struct S<T> { a: T }", "type S[T any] struct {\n\tA T\n}\n"),
            (
                "struct S<K, V> { a: M<K, V> } struct M<K, V> { a: HashMap<K, V> }",
                "type S[K comparable, V any] struct {\n\tA M[K, V]\n}\n",
            ),
            (
                "struct S<T: Ord> { a: T }",
                "import \"cmp\"\n\ntype S[T cmp.Ordered] struct {",
            ),
            (
                "struct S<T> where T: Sub<Output = T> { a: T }",
                "type S[T integer] struct {",
            ),
            ("struct S<T: A> { a: T } trait A {}", "type S[T A] struct {"),
            ("struct S<T> { a: Vec<S<T>>, b: T }", "\tA []S[T]\n"),
            (
                "struct S<T> { a: Option<&'static S<T>>, b: T }",
                "\tA Box[Option[S[T]]]\n",
            ),
            (
                "struct S { a: Option<P<&'static S>> } struct P<T> { a: T }",
                "\tA Box[Option[P[S]]]\n",
            ),
            (
                "enum E<T> { A, B(T) }",
                "type E[T any] interface {\n\tisE(T)\n}\n\ntype EA[T any] struct{}\n\nfunc (EA[T]) isE(T) {}\n",
            ),
        ];
        for (source, expected) in cases {
            let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{file}");
        }
    }

    #[test]
    fn when_lower_with_derives_of_generic_types_then_returns_methods_that_take_functions() {
        let cases = [
            (
                "struct S<T> { a: T, b: u8 }",
                "func (a S[T]) clone(cloneT func(T) T) S[T] {\n\ta.A = cloneT(a.A)\n\treturn a\n}\n",
            ),
            (
                "struct S<T> { a: T, b: u8 }",
                "func (a S[T]) equal(b S[T], equalT func(a, b T) bool) bool {\n\treturn a.B == b.B && equalT(a.A, b.A)\n}\n",
            ),
            (
                "struct S<K, V> { a: HashMap<K, V> }",
                "func (a S[K, V]) clone(cloneV func(V) V) S[K, V] {\n\ta.A = cloneMaps[K](cloneV)(a.A)",
            ),
            (
                "struct S<T> { a: P<u8, T> } #[derive(Clone, PartialEq)] struct P<A, B> { a: A, b: B }",
                "\ta.A = a.A.clone(itself[uint8], cloneT)\n",
            ),
            (
                "struct S<T> { a: T, b: Vec<S<T>> }",
                "\ta.B = cloneSlices(func(a S[T]) S[T] { return a.clone(cloneT) })(a.B)\n",
            ),
            (
                "struct S<T> { a: T, b: Vec<S<T>> }",
                " && equalSlices(func(a, b S[T]) bool { return a.equal(b, equalT) })(a.B, b.B)\n",
            ),
            (
                "enum S<T> { A(T) }",
                "\tclone(func(T) T) S[T]\n\tequal(S[T], func(a, b T) bool) bool\n}",
            ),
            (
                "enum S<T> { A(T) }",
                "func (a SA[T]) equal(other S[T], equalT func(a, b T) bool) bool {\n\tb, isSA := other.(SA[T])\n",
            ),
        ];
        for (source, expected) in cases {
            let source = format!("#[derive(Clone, PartialEq)] {source}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{file}");
        }
    }

    #[test]
    fn when_lower_with_impl_blocks_then_returns_methods_only_for_every_type_argument() {
        let cases = [
            (
                "impl<T, U> P<T, U> { fn f(self) {} }",
                "(self P[T, U]) F() {",
            ),
            (
                "impl<U, T> P<T, U> { fn f(self) {} }",
                "(self P[T, U]) F() {",
            ),
            (
                "impl<T, U> P<T, U> { fn f<V>(&self, a: V) {} }",
                "(self P[T, U]) F[V any](a V) {",
            ),
            (
                "impl<T, U> P<T, U> { fn f(&mut self) {} }",
                "(self *P[T, U]) F() {",
            ),
            (
                "impl<T: Clone, U> P<T, U> { fn f(&self) { self.a.clone(); } }",
                "(self P[T, U]) F(cloneT func(T) T) {",
            ),
            ("impl<T, U> P<T, U> { fn f() {} }", "PF[T, U any]() {"),
            (
                "impl<T: Ord, U> P<T, U> { fn f(self) {} }",
                "PF[T cmp.Ordered, U any](self P[T, U]) {",
            ),
            (
                "impl<T, U> P<T, U> { fn f(self) where T: Ord {} }",
                "PF[T cmp.Ordered, U any](self P[T, U]) {",
            ),
            (
                "impl<T> P<T, T> { fn f(&mut self) {} }",
                "PF[T any](self *P[T, T]) {",
            ),
            (
                "impl<T> P<T, u8> { fn f(self) {} }",
                "PF[T any](self P[T, uint8]) {",
            ),
            (
                "impl P<bool, u8> { fn f(self) {} }",
                "PF(self P[bool, uint8]) {",
            ),
            (
                "impl<T, U> P<T, U> { fn f(self) -> Self { Self { a: self.a, b: self.b } } }",
                "(self P[T, U]) F() P[T, U] {\n\treturn P[T, U]{A: self.A, B: self.B}\n",
            ),
            ("impl<T> M<T> { fn f(self) {} }", "(self M[T]) F() {"),
            (
                "impl<T: C + A + C> Q<T> { fn f(self) {} }",
                "(self Q[T]) F() {",
            ),
            ("impl<T> E<T> { fn f(self) {} }", "EF[T any](self E[T]) {"),
            (
                "impl<T> A for P<T, T> { fn a(&self) {} }",
                "PA[T any](self P[T, T]) {",
            ),
        ];
        for (source, expected) in cases {
            let types = "struct P<A, B> { a: A, b: B } struct M<T> { a: HashMap<T, u8> } enum E<T> { A(T) } trait A { fn a(&self); } trait C {} struct Q<T: A + C> { a: T }";
            let source = format!("{types} {source}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(&format!("\nfunc {expected}")), "{file}");
        }
    }

    #[test]
    fn when_lower_with_values_of_generic_types_then_returns_their_type_arguments() {
        let cases = [
            (
                "fn f(a: P<Vec<u8>>) -> P<Vec<u8>> { a.clone() }",
                "a.clone(slices.Clone[[]uint8])",
            ),
            ("fn f(a: P<u8>) -> P<u8> { a.clone() }", "a"),
            ("fn f(a: P<u8>) -> bool { a == a }", "a == a"),
            (
                "fn f(a: P<Vec<u8>>) -> bool { a != a }",
                "!a.equal(a, slices.Equal[[]uint8])",
            ),
            (
                "fn f(a: Vec<P<Vec<u8>>>) -> Vec<P<Vec<u8>>> { a.clone() }",
                "cloneSlices(func(a P[[]uint8]) P[[]uint8] { return a.clone(slices.Clone[[]uint8]) })(a)",
            ),
            (
                "fn f<T: Clone>(a: P<T>) -> P<T> { a.clone() }",
                "a.clone(cloneT)",
            ),
            ("fn f<T: Ord>(a: P<T>) -> bool { a == a }", "a == a"),
            ("fn f() -> P<u8> { P { a: 1 } }", "P[uint8]{A: 1}"),
            ("fn f() -> E<u8> { E::B(1) }", "EB[uint8]{Field0: 1}"),
            ("fn f() -> E<u8> { E::new() }", "ENew[uint8]()"),
            ("fn f() -> P<u8> { P::new(1) }", "PNew[uint8](1)"),
            ("fn f(a: P<u8>) -> u8 { a.sum(2) }", "PSum(a, 2)"),
            (
                "fn f(a: P<Vec<u8>>) -> Vec<u8> { a.get() }",
                "a.Get(slices.Clone[[]uint8])",
            ),
            ("fn f(a: P<u8>) -> u16 { a.with(1) }", "a.With[uint16](1)"),
            (
                "fn f(a: P<u8>) -> u16 { P::with(a, 1) }",
                "a.With[uint16](1)",
            ),
            (
                "fn f(a: E<u8>) -> u16 { a.with(1) }",
                "EWith[uint8, uint16](a, 1)",
            ),
            ("fn f(a: E<u8>, b: u16) -> u16 { a.with(b) }", "EWith(a, b)"),
        ];
        for (source, expected) in cases {
            let types = "#[derive(Clone, PartialEq)] struct P<T> { a: T } enum E<T> { A, B(T) }
                impl P<u8> { fn sum(self, a: u8) -> u8 { a } } impl<T> E<T> { fn new() -> Self { Self::A } }
                impl<T> P<T> { fn new(a: T) -> Self { P { a } } fn get(&self) -> T where T: Clone { self.a.clone() } }
                impl<T> P<T> { fn with<U>(self, a: U) -> U { a } } impl<T> E<T> { fn with<U>(self, a: U) -> U { a } }";
            let source = format!("{types} {source}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(
                file.contains(&format!("{{\n\treturn {expected}\n}}\n")),
                "{file}"
            );
        }
    }

    #[test]
    fn when_lower_with_match_on_generic_enum_then_returns_cases_with_type_arguments() {
        let cases = [
            ("match a { E::A => 1, _ => 2 }", "\tcase EA[uint8]:\n"),
            ("match a { E::B(1) => 1, _ => 2 }", "a.(EB[uint8])\n"),
        ];
        for (body, expected) in cases {
            let source = format!("enum E<T> {{ A, B(T) }} fn f(a: E<u8>) -> u8 {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{file}");
        }
    }
}
