use crate::primitive::{Float, Integer};
use crate::program::{TraitId, Type};
use crate::resolve::Implementor;
use crate::resolve::generics::{BoundedParameter, LibraryTrait};
use crate::resolve::inference::Inference;
use crate::resolve::unknowns::{Inferred, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Fit {
    No,
    Open,
    Yes,
}

impl Fit {
    fn of_every(fits: impl IntoIterator<Item = Fit>) -> Self {
        fits.into_iter().min().unwrap_or(Fit::Yes)
    }
}

impl From<bool> for Fit {
    fn from(fits: bool) -> Self {
        match fits {
            true => Fit::Yes,
            false => Fit::No,
        }
    }
}

pub(super) enum OpenNumbers {
    FitEveryType,
    FitTheFallback,
}

impl Inference<'_> {
    pub(super) fn fit_of(&self, value: Value, implementor: &Implementor) -> Fit {
        let Implementor {
            parameters,
            arguments,
            ..
        } = implementor;
        let ty = (&implementor.itself(), &parameters[..]);
        let fit = self.fits(Inferred::Value(value), ty, &OpenNumbers::FitEveryType);
        let mentioned = arguments.iter().flat_map(|ty| ty.mentioned());
        match mentioned.count() > parameters.len() {
            true => fit.min(Fit::Open),
            false => fit,
        }
    }

    pub(super) fn converts(&self, found: Inferred, expected: &Type, open: &OpenNumbers) -> Fit {
        self.fits(found, (expected, &[]), open)
    }

    fn fits(
        &self,
        found: Inferred,
        (ty, parameters): (&Type, &[BoundedParameter]),
        open: &OpenNumbers,
    ) -> Fit {
        let inside = |found, ty: &Type| self.fits(found, (ty, parameters), open);
        let slot = |slot, ty: &Type| inside(Inferred::Value(Value::Open(slot)), ty);
        match (self.unknowns.found(found), ty) {
            (Inferred::Value(Value::Str | Value::Slice(_)), Type::Parameter(_)) => Fit::No,
            (found, Type::Parameter(id)) => {
                let bounds = parameters.get(id.0);
                bounds.map_or(Fit::No, |parameter| self.meets(found, parameter))
            }
            (Inferred::Value(Value::Open(_)), _) => Fit::Open,
            (Inferred::Value(Value::OpenInteger(_)), Type::Integer(integer)) => match open {
                OpenNumbers::FitEveryType => Fit::Open,
                OpenNumbers::FitTheFallback => Fit::from(*integer == Integer::FALLBACK),
            },
            (Inferred::Value(Value::OpenFloat(_)), Type::Float(float)) => match open {
                OpenNumbers::FitEveryType => Fit::Open,
                OpenNumbers::FitTheFallback => Fit::from(*float == Float::FALLBACK),
            },
            (Inferred::Value(Value::Bool), Type::Bool)
            | (Inferred::Value(Value::Char), Type::Char)
            | (Inferred::Value(Value::ExitCode), Type::ExitCode)
            | (Inferred::Value(Value::IntErrorKind), Type::IntErrorKind)
            | (Inferred::Value(Value::Str), Type::Str)
            | (Inferred::Value(Value::String), Type::String)
            | (Inferred::Value(Value::Unit), Type::Unit) => Fit::Yes,
            (Inferred::Value(Value::Float(found)), Type::Float(float)) => {
                Fit::from(found == *float)
            }
            (Inferred::Value(Value::Integer(found)), Type::Integer(integer)) => {
                Fit::from(found == *integer)
            }
            (Inferred::Value(Value::ParseError(found)), Type::ParseError(error)) => {
                Fit::from(found == *error)
            }
            (Inferred::Value(Value::Object(found)), Type::Object(id)) => Fit::from(found == *id),
            (Inferred::Value(Value::Defined(found, slots)), Type::Defined(id, arguments))
                if found == *id =>
            {
                let arguments = slots.types().zip(arguments);
                Fit::of_every(arguments.map(|(found, ty)| inside(found, ty)))
            }
            (Inferred::Value(Value::Tuple(slots)), Type::Tuple(parts))
                if slots.types().iter().count() == parts.iter().count() =>
            {
                let parts = slots.types().into_iter().zip(parts.iter());
                Fit::of_every(parts.map(|(found, ty)| inside(found, ty)))
            }
            (Inferred::Reference(found), Type::Reference(ty))
            | (Inferred::Value(Value::Box(found)), Type::Box(ty))
            | (Inferred::Value(Value::Option(found)), Type::Option(ty))
            | (Inferred::Value(Value::Vec(found)), Type::Vec(ty))
            | (Inferred::Value(Value::HashSet(found)), Type::HashSet(ty))
            | (Inferred::Value(Value::Slice(found)), Type::Slice(ty)) => slot(found, ty),
            (Inferred::Value(Value::Range(found, end)), Type::Range(kind, ty))
                if found == *kind =>
            {
                slot(end, ty)
            }
            (Inferred::Value(Value::Result(first, second)), Type::Result(left, right))
            | (Inferred::Value(Value::HashMap(first, second)), Type::HashMap(left, right)) => {
                slot(first, left).min(slot(second, right))
            }
            _ => Fit::No,
        }
    }

    fn meets(&self, found: Inferred, parameter: &BoundedParameter) -> Fit {
        let library = parameter.bounds.iter();
        let library = library.map(|bound| self.has(found, *bound));
        let traits = parameter.constraint.traits.iter();
        let traits = traits.map(|bound| self.implements(found, *bound));
        Fit::of_every(library.chain(traits))
    }

    fn implements(&self, found: Inferred, bound: TraitId) -> Fit {
        match found {
            Inferred::Value(Value::Open(_)) => Fit::Open,
            Inferred::Value(Value::Parameter(id)) => {
                Fit::from(self.parameters[id.0].constraint.traits.contains(&bound))
            }
            Inferred::Value(value @ Value::Defined(..)) => {
                let implementors = self.items.implementors.get(&bound).into_iter().flatten();
                let fits = implementors.map(|implementor| self.fit_of(value, implementor));
                fits.max().unwrap_or(Fit::No)
            }
            _ => Fit::No,
        }
    }

    pub(super) fn has(&self, found: Inferred, bound: LibraryTrait) -> Fit {
        use LibraryTrait::{Calculated, Clone, Copy, Eq, Hash, Ord, PartialOrd, Send, Sized, Sync};
        let found = self.unknowns.found(found);
        let inside = match (found, bound) {
            (Inferred::Value(Value::Object(_)), _) => return Fit::No,
            (_, Sized) => return Fit::Yes,
            (Inferred::Value(Value::Open(_)), _)
            | (Inferred::Value(Value::Defined(..)), Send | Sync)
            | (
                Inferred::Value(
                    Value::Integer(_)
                    | Value::OpenInteger(_)
                    | Value::Float(_)
                    | Value::OpenFloat(_),
                ),
                Calculated,
            ) => return Fit::Open,
            (Inferred::Value(Value::Parameter(id)), bound) => {
                let is_bound = self.parameters[id.0].is(bound);
                return match bound {
                    Calculated => Fit::from(is_bound).min(Fit::Open),
                    _ => Fit::from(is_bound),
                };
            }
            (Inferred::Reference(_), Clone | Copy) => return Fit::Yes,
            (Inferred::MutableReference(_), Clone | Copy)
            | (_, Calculated)
            | (
                Inferred::Value(Value::String | Value::Box(_) | Value::Vec(_) | Value::Range(..)),
                Copy,
            )
            | (Inferred::Value(Value::Range(..)), Ord | PartialOrd)
            | (
                Inferred::Value(Value::HashMap(..) | Value::HashSet(_)),
                Copy | Hash | Ord | PartialOrd,
            )
            | (Inferred::Value(Value::ExitCode), Eq | Hash | Ord | PartialOrd)
            | (Inferred::Value(Value::ParseError(_)), Copy | Hash | Ord | PartialOrd)
            | (Inferred::Value(Value::IntErrorKind), Ord | PartialOrd)
            | (Inferred::Value(Value::Float(_) | Value::OpenFloat(_)), Eq | Hash | Ord) => {
                return Fit::No;
            }
            (Inferred::Value(Value::Defined(id, slots)), bound)
                if let Some(parameters) = self.items.declarations[id.0].by_hand.get(&bound) =>
            {
                let arguments = slots.types().zip(parameters);
                return Fit::of_every(arguments.map(|(ty, parameter)| self.meets(ty, parameter)));
            }
            (Inferred::Value(Value::Defined(id, _)), bound)
                if !self.items.declarations[id.0].derives.contains(&bound) =>
            {
                return Fit::No;
            }
            (found, _) => self.unknowns.inside(found).into_iter(),
        };
        Fit::of_every(inside.map(|ty| self.has(ty, bound)))
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::program::{Call, Callee, FunctionId, Invoked, Statement};
    use crate::resolve::resolve;

    #[test]
    fn when_fit_of_with_type_of_the_library_as_type_argument_then_returns_the_impl_for_it_only() {
        let refused = || Error {
            line: 2,
            reason: Reason::Meaning {
                construct: "method of a struct",
                name: "b".to_string(),
            },
        };
        let types = [
            "std::process::ExitCode",
            "std::num::ParseIntError",
            "std::num::IntErrorKind",
        ];
        let others = ["u8", "std::num::ParseFloatError"];
        let cases = types.map(|ty| types.map(|argument| (ty, argument, ty == argument)));
        let others = types.map(|ty| others.map(|argument| (ty, argument, false)));
        let cases = cases.into_iter().flatten();
        for (ty, argument, fits) in cases.chain(others.into_iter().flatten()) {
            let source = format!(
                "struct G<T> {{ a: T }} impl G<{ty}> {{ fn b(self) {{}} }}
                fn f(g: G<{argument}>) {{ g.b() }}"
            );
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            let expected = (!fits).then(refused);
            assert_eq!(resolved.err(), expected, "{ty} {argument}");
        }
    }

    #[test]
    fn when_fit_of_with_bounds_then_returns_whether_the_type_argument_meets_them() {
        let [own, of_trait] = [FunctionId(1), FunctionId(2)];
        let cases = [
            ("", "Sized", "R", own),
            ("", "Clone", "String", own),
            ("", "Clone", "C", own),
            ("", "Clone", "R", of_trait),
            ("", "Clone", "&R", own),
            ("", "Clone", "Box<dyn N>", of_trait),
            ("", "Clone", "&dyn N", own),
            ("", "Copy", "bool", own),
            ("", "Copy", "u8", own),
            ("", "Copy", "f64", own),
            ("", "Copy", "&str", own),
            ("", "Copy", "&[R]", own),
            ("", "Copy", "&String", own),
            ("", "Copy", "&Box<u8>", own),
            ("", "Copy", "Box<u8>", of_trait),
            ("", "Clone", "Box<u8>", own),
            ("", "Clone", "Box<R>", of_trait),
            ("", "PartialEq", "Box<C>", of_trait),
            ("", "Eq", "Box<u8>", own),
            ("", "Copy", "Option<u8>", own),
            ("", "Copy", "Option<R>", of_trait),
            ("", "Copy", "Result<u8, String>", of_trait),
            ("", "Copy", "Result<String, u8>", of_trait),
            ("", "Copy", "(u8, String)", of_trait),
            ("", "Copy", "String", of_trait),
            ("", "Copy", "Vec<u8>", of_trait),
            ("", "Copy", "HashMap<u8, u8>", of_trait),
            ("", "Copy", "Range<u8>", of_trait),
            ("", "Clone", "Range<u8>", own),
            ("", "PartialEq", "Range<f64>", own),
            ("", "Eq", "Range<u8>", own),
            ("", "Eq", "Range<f64>", of_trait),
            ("", "Hash", "Range<char>", own),
            ("", "Hash", "Range<f32>", of_trait),
            ("", "Ord", "Range<u8>", of_trait),
            ("", "PartialOrd", "Range<u8>", of_trait),
            ("", "Copy", "D", of_trait),
            ("", "Copy", "G<C>", own),
            ("", "Copy", "G<D>", of_trait),
            ("", "PartialEq", "f64", own),
            ("", "PartialEq", "HashMap<u8, u8>", own),
            ("", "PartialEq", "HashMap<u8, R>", of_trait),
            ("", "PartialEq", "Vec<R>", of_trait),
            ("", "PartialEq", "&[R]", of_trait),
            ("", "PartialEq", "&R", of_trait),
            ("", "Eq", "u8", own),
            ("", "Eq", "f64", of_trait),
            ("", "Eq", "(u8, f64)", of_trait),
            ("", "Hash", "String", own),
            ("", "Hash", "f64", of_trait),
            ("", "Hash", "HashMap<u8, u8>", of_trait),
            ("", "PartialOrd", "f64", own),
            ("", "PartialOrd", "HashMap<u8, u8>", of_trait),
            ("", "PartialOrd", "R", of_trait),
            ("", "Ord", "char", own),
            ("", "Copy", "std::process::ExitCode", own),
            ("", "PartialEq", "std::process::ExitCode", own),
            ("", "Eq", "std::process::ExitCode", of_trait),
            ("", "Hash", "std::process::ExitCode", of_trait),
            ("", "Ord", "std::process::ExitCode", of_trait),
            ("", "PartialOrd", "std::process::ExitCode", of_trait),
            ("", "Clone", "std::num::ParseIntError", own),
            ("", "Eq", "std::num::ParseIntError", own),
            ("", "Copy", "std::num::ParseIntError", of_trait),
            ("", "Hash", "std::num::ParseIntError", of_trait),
            ("", "Ord", "std::num::ParseIntError", of_trait),
            ("", "PartialOrd", "std::num::ParseFloatError", of_trait),
            ("", "Copy", "std::num::IntErrorKind", own),
            ("", "Hash", "std::num::IntErrorKind", own),
            ("", "Ord", "std::num::IntErrorKind", of_trait),
            ("", "PartialOrd", "std::num::IntErrorKind", of_trait),
            ("", "Ord", "f64", of_trait),
            ("", "Ord", "HashMap<u8, u8>", of_trait),
            ("", "Debug", "C", own),
            ("", "Debug", "R", of_trait),
            ("", "Debug", "Box<dyn N>", of_trait),
            ("", "Send", "Vec<u8>", own),
            ("", "AddAssign", "String", of_trait),
            ("", "AddAssign", "&u8", of_trait),
            ("", "N", "C", own),
            ("", "N", "R", of_trait),
            ("", "N", "u8", of_trait),
            ("", "N", "&C", of_trait),
            ("", "V", "C", of_trait),
            ("", "N", "Box<dyn N>", of_trait),
            ("", "N", "G<C>", own),
            ("", "N", "G<D>", of_trait),
            ("", "Clone + N", "D", of_trait),
            ("", "Clone", "I<C>", own),
            ("", "Clone", "I<R>", of_trait),
            ("", "Copy", "I<C>", own),
            ("", "PartialEq", "I<C>", of_trait),
            ("<Y>", "Sized", "Y", own),
            ("<Y>", "Clone", "Y", of_trait),
            ("<Y: Clone>", "Clone", "Y", own),
            ("<Y: Copy>", "Clone", "Y", own),
            ("<Y: Clone>", "Copy", "Y", of_trait),
            ("<Y: Eq>", "PartialEq", "Y", own),
            ("<Y: PartialEq>", "Eq", "Y", of_trait),
            ("<Y: PartialOrd>", "PartialEq", "Y", own),
            ("<Y: Ord>", "Eq", "Y", own),
            ("<Y: Ord>", "PartialEq", "Y", own),
            ("<Y: Ord>", "PartialOrd", "Y", own),
            ("<Y: Ord>", "Hash", "Y", of_trait),
            ("<Y: Ord>", "AddAssign", "Y", of_trait),
            ("<Y: N>", "N", "Y", own),
            ("<Y: Clone>", "N", "Y", of_trait),
        ];
        for (generics, bound, argument, expected) in cases {
            let source = format!(
                "use std::{{collections::HashMap, fmt::Debug, hash::Hash, ops::{{Add, AddAssign, Neg}}}};
                #[derive(Clone, Copy, Debug)] struct C; struct R; #[derive(Clone)] struct D;
                #[derive(Clone, Copy)] struct G<X> {{ g: X }} trait N {{ fn n(&self); }}
                struct P<X> {{ a: X }} trait U {{ fn f(&self); }} trait V {{}} struct I<X> {{ i: X }}
                impl<X: Clone> Clone for I<X> {{ fn clone(&self) -> Self {{ loop {{}} }} }}
                impl<X> Copy for I<X> {{}}
                impl<X: {bound}> P<X> {{ fn f(&self) {{}} }} impl<X> U for P<X> {{ fn f(&self) {{}} }}
                impl<X: Copy> N for G<X> {{ fn n(&self) {{}} }} impl N for C {{ fn n(&self) {{}} }}
                fn h{generics}(a: P<{argument}>) {{ a.f(); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let statements = &program.functions.last().unwrap().body.statements;
            assert!(
                matches!(&statements[0], Statement::Call(Call {
                    callee: Callee::Function(Invoked::Generic { function, .. })
                        | Callee::Method { method: Invoked::Generic { function, .. }, .. },
                    ..
                }) if *function == expected),
                "{source}: {statements:?}"
            );
        }
    }

    #[test]
    fn when_fit_of_with_a_mutable_reference_then_returns_no_for_a_bound_that_it_does_not_meet() {
        let cases = [
            ("Clone", "method of a struct", "f"),
            ("Copy", "method of a struct", "f"),
            ("PartialEq", "mutable reference inside", "X"),
        ];
        for (bound, construct, name) in cases {
            let source = format!(
                "struct K<X> {{ k: X }} impl<X: {bound}> K<X> {{ fn f(&self) {{}} }}
                fn h(a: &mut u8) {{\nK {{ k: a }}.f(); }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let refused = resolve(&parse(0, &source).unwrap().items.into()).err();
            assert_eq!(refused, Some(Error { line: 3, reason }), "{bound}");
        }
    }

    #[test]
    fn when_fit_of_with_an_impl_of_some_types_then_returns_whether_the_type_is_one() {
        let [own, of_trait] = [FunctionId(0), FunctionId(1)];
        let cases = [
            ("bool, Y", "bool, u8", own),
            ("char, Y", "char, u8", own),
            ("bool, Y", "char, u8", of_trait),
            ("&str, Y", "&str, u8", own),
            ("String, Y", "String, u8", own),
            ("String, Y", "&str, u8", of_trait),
            ("(), Y", "(), u8", own),
            ("u8, Y", "u8, u8", own),
            ("u8, Y", "u16, u8", of_trait),
            ("f32, Y", "f32, u8", own),
            ("f32, Y", "f64, u8", of_trait),
            ("G<u8>, Y", "G<u8>, u8", own),
            ("G<u8>, Y", "G<u16>, u8", of_trait),
            ("G<u8>, Y", "C<u8>, u8", of_trait),
            ("Box<dyn N>, Y", "Box<dyn N>, u8", own),
            ("Box<dyn N>, Y", "Box<dyn U>, u8", of_trait),
            ("(u8, bool), Y", "(u8, bool), u8", own),
            ("(u8, bool), Y", "(u8, char), u8", of_trait),
            ("(u8, bool), Y", "(u8, bool, u8), u8", of_trait),
            ("&u8, Y", "&u8, u8", own),
            ("&u8, Y", "&u16, u8", of_trait),
            ("&u8, Y", "u8, u8", of_trait),
            ("&Y, u8", "&bool, u8", own),
            ("&Y, u8", "&str, u8", of_trait),
            ("&Y, u8", "&[bool], u8", of_trait),
            ("Option<u8>, Y", "Option<u8>, u8", own),
            ("Option<u8>, Y", "Option<bool>, u8", of_trait),
            ("Vec<u8>, Y", "Vec<u8>, u8", own),
            ("Vec<u8>, Y", "Vec<bool>, u8", of_trait),
            ("&[u8], Y", "&[u8], u8", own),
            ("&[u8], Y", "&[bool], u8", of_trait),
            ("Result<u8, bool>, Y", "Result<u8, bool>, u8", own),
            ("Result<u8, bool>, Y", "Result<u8, u8>, u8", of_trait),
            ("Result<u8, bool>, Y", "Result<bool, bool>, u8", of_trait),
            ("HashMap<u8, bool>, Y", "HashMap<u8, bool>, u8", own),
            ("HashMap<u8, bool>, Y", "HashMap<u8, u8>, u8", of_trait),
            ("HashMap<u8, bool>, Y", "HashMap<bool, bool>, u8", of_trait),
            ("Range<u8>, Y", "Range<u8>, u8", own),
            ("Range<u8>, Y", "Range<u16>, u8", of_trait),
            ("Range<u8>, Y", "RangeInclusive<u8>, u8", of_trait),
        ];
        for (implemented, arguments, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; use std::ops::{{Range, RangeInclusive}};
                struct C<X> {{ c: X }} struct G<X> {{ g: X }} trait N {{ fn n(&self); }}
                struct P<X, Y> {{ a: X, b: Y }} trait U {{ fn f(&self); }}
                impl<Y> P<{implemented}> {{ fn f(&self) {{}} }}
                impl<X, Y> U for P<X, Y> {{ fn f(&self) {{}} }}
                fn h(a: P<{arguments}>) {{ a.f(); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let statements = &program.functions.last().unwrap().body.statements;
            assert!(
                matches!(&statements[0], Statement::Call(Call {
                    callee: Callee::Function(Invoked::Generic { function, .. })
                        | Callee::Method { method: Invoked::Generic { function, .. }, .. },
                    ..
                }) if *function == expected),
                "{source}: {statements:?}"
            );
        }
    }

    #[test]
    fn when_fit_of_with_an_open_type_that_decides_nothing_then_returns_whether_the_type_is_one() {
        let [own, of_trait] = [FunctionId(0), FunctionId(1)];
        let cases = [
            ("<X: Copy>", "X", "1", "a.a = 2;", own),
            ("<X: Copy>", "X", "Vec::new()", "a.a = vec![C];", of_trait),
            ("<X: Eq>", "X", "1.5", "a.a = 2.5;", of_trait),
            ("<X: N>", "X", "1", "a.a = 2;", of_trait),
            ("<X>", "Vec<X>", "Vec::new()", "a.a = vec![C];", own),
            ("<X: Sized>", "Vec<X>", "Vec::new()", "a.a = vec![C];", own),
            ("", "bool", "1", "a.a = 2;", of_trait),
            ("", "bool", "Vec::new()", "a.a = vec![C];", of_trait),
        ];
        for (generics, implemented, value, later, expected) in cases {
            let source = format!(
                "struct C; struct P<X> {{ a: X }} trait U {{ fn f(&self); }} trait N {{ fn n(&self); }}
                impl{generics} P<{implemented}> {{ fn f(&self) {{}} }}
                impl<X> U for P<X> {{ fn f(&self) {{}} }}
                fn h() {{ let mut a = P {{ a: {value} }}; a.f(); {later} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let statements = &program.functions.last().unwrap().body.statements;
            assert!(
                matches!(&statements[1], Statement::Call(Call {
                    callee: Callee::Function(Invoked::Generic { function, .. })
                        | Callee::Method { method: Invoked::Generic { function, .. }, .. },
                    ..
                }) if *function == expected),
                "{source}: {statements:?}"
            );
        }
    }

    #[test]
    fn when_fit_of_with_an_open_type_that_decides_the_choice_then_returns_its_line() {
        let cases = [
            ("<X: Send, Y>", "X, Y", "C"),
            ("<X: Sync, Y>", "X, Y", "vec![C]"),
            ("<X: Add<Output = X>, Y>", "X, Y", "1"),
            ("<X: Add<Output = X>, Y>", "X, Y", "1u8"),
            ("<X: Neg<Output = X>, Y>", "X, Y", "1.5"),
            ("<X: Neg<Output = X>, Y>", "X, Y", "1.5f32"),
            ("<X: AddAssign, Y>", "X, Y", "z"),
            ("<X: Clone, Y>", "X, Y", "Vec::new()"),
            ("<X: N, Y>", "Vec<X>, Y", "Vec::new()"),
            ("<Y>", "Vec<u8>, Y", "Vec::new()"),
            ("<Y>", "u8, Y", "1"),
            ("<Y>", "f32, Y", "1.5"),
            ("<Y>", "Y, Y", "true"),
        ];
        for (generics, implemented, value) in cases {
            let source = format!(
                "use std::ops::{{Add, AddAssign, Neg}}; struct C; trait N {{ fn n(&self); }}
                struct P<X, Y> {{ a: X, b: Y }} trait U {{ fn f(&self); }}
                impl{generics} P<{implemented}> {{ fn f(&self) {{}} }}
                impl<X, Y> U for P<X, Y> {{ fn f(&self) {{}} }}
                fn h<Z: AddAssign>(z: Z) {{ let a = P {{ a: {value}, b: true }};\na.f(); }}"
            );
            let construct = "choice between impls with the method";
            let name = "f".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 6, reason });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, expected, "{source}");
        }
    }
}
