use std::collections::HashSet;

use crate::error::{Error, Reason};
use crate::program::{Definition, FunctionId, ParameterId, Type, TypeId};
use crate::resolve::generics::{Instance, Of};
use crate::resolve::{Associated, Belonging, Declaration};
use crate::sizes::{Size, differs, size};

#[derive(Default)]
pub(super) struct Uses {
    pub(super) name: String,
    pub(super) parameters: usize,
    pub(super) instances: Vec<Instance>,
    pub(super) reserved: Vec<(usize, Type)>,
}

pub(super) struct AllUses<'a> {
    pub(super) definitions: &'a [Definition],
    pub(super) types: Vec<Uses>,
    pub(super) functions: Vec<Uses>,
}

impl Uses {
    pub(super) fn of_types(
        declarations: &[Declaration<'_>],
        associated: &[&Associated],
    ) -> Vec<Self> {
        let types = declarations.iter().zip((0..).map(TypeId));
        let types = types.map(|(declaration, id)| {
            let line = declaration.rust_name.line;
            let fields = declaration.fields().into_iter();
            let fields = fields.flat_map(|field| {
                let instances = instances(&field.ty).into_iter();
                instances.map(|(of, arguments)| Instance {
                    line: field.line,
                    of: Of::Type(of),
                    arguments,
                })
            });
            let methods = associated.iter().filter(|associated| {
                associated.owner.of.ty == id
                    && match associated.owner.belonging {
                        Belonging::Trait(_) | Belonging::Library(_) => true,
                        Belonging::Type(..) => false,
                    }
            });
            let methods = methods.filter_map(|associated| {
                let arguments = &associated.owner.of.arguments;
                let own = (0..associated.function.header.parameters.len()).map(ParameterId);
                let own = own.map(|own| {
                    let mut arguments = arguments.iter();
                    let index = arguments.position(|of| **of == Type::Parameter(own))?;
                    Some(Type::Parameter(ParameterId(index)))
                });
                Some(Instance {
                    line,
                    of: Of::Function(associated.function.id),
                    arguments: own.collect::<Option<_>>()?,
                })
            });
            Uses {
                name: declaration.rust_name.text.clone(),
                parameters: declaration.parameters.len(),
                instances: fields.chain(methods).collect(),
                reserved: Vec::new(),
            }
        });
        types.collect()
    }
}

fn instances(ty: &Type) -> Vec<(TypeId, Vec<Type>)> {
    let own = match ty {
        Type::Defined(id, arguments) => {
            let arguments = arguments.iter().map(|ty| Type::clone(ty));
            Some((*id, arguments.collect()))
        }
        _ => None,
    };
    let inside = ty.inside_of().into_iter().flat_map(instances);
    own.into_iter().chain(inside).collect()
}

fn refused(line: usize, name: &str) -> Error {
    let construct = "type whose size differs in Go for";
    let name = name.to_string();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

impl AllUses<'_> {
    pub(super) fn refused(&self) -> Option<Error> {
        let mut uses = self.functions.iter().chain(&self.types);
        let mut seen = HashSet::new();
        uses.find_map(|uses| match uses.parameters {
            0 => self.refused_in(&mut seen, uses),
            _ => None,
        })
    }

    fn refused_in(&self, seen: &mut HashSet<(Of, Vec<Size>)>, uses: &Uses) -> Option<Error> {
        let mut reserved = uses.reserved.iter();
        let mut instances = uses.instances.iter();
        match reserved.find(|(_, vec)| differs(self.definitions, vec, &[])) {
            Some((line, _)) => Some(refused(*line, "with_capacity")),
            None => {
                let instance = instances.find(|instance| self.differs(seen, instance, &[]))?;
                Some(refused(instance.line, &self.uses(instance.of).name))
            }
        }
    }

    fn uses(&self, of: Of) -> &Uses {
        match of {
            Of::Type(TypeId(id)) => &self.types[id],
            Of::Function(FunctionId(id)) => &self.functions[id],
        }
    }

    fn differs(
        &self,
        seen: &mut HashSet<(Of, Vec<Size>)>,
        instance: &Instance,
        parameters: &[Size],
    ) -> bool {
        let arguments = instance.arguments.iter();
        let arguments = arguments.map(|ty| size(self.definitions, ty, parameters));
        let arguments: Vec<Size> = arguments.collect();
        let uses = self.uses(instance.of);
        let (mut reserved, mut instances) = (uses.reserved.iter(), uses.instances.iter());
        seen.insert((instance.of, arguments.clone()))
            && (reserved.any(|(_, vec)| differs(self.definitions, vec, &arguments))
                || instances.any(|instance| self.differs(seen, instance, &arguments)))
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    const DECLARED: &str = "use std::collections::HashMap;
        struct Unit; struct Generic<T> { a: (), b: T } struct Only { a: One }
        enum One { A } enum Two { A, B } enum Never {} enum Around<T> { A(T) } enum E<T> { A, B(T) }
        struct Linked { next: Option<Box<Linked>> } struct Behind<'a> { next: Option<&'a Behind<'a>> }
        trait Kept { fn kept(&self); fn provided(&self) { self.kept() } }
        fn of<T>(a: T) { Vec::<T>::with_capacity(1); }
        fn beside<T>(a: T) { Vec::<(T, u8)>::with_capacity(1); }
        fn of_option<T>(a: Option<T>) { Vec::<Option<T>>::with_capacity(1); }
        fn of_result<T, U>(a: Result<T, U>) { Vec::<Result<T, U>>::with_capacity(1); }
        fn of_e<T>(a: E<T>) { Vec::<E<T>>::with_capacity(1); }
        fn of_around<T>(a: Around<T>) { Vec::<Around<T>>::with_capacity(1); }
        fn of_vec<T>(a: T) { Vec::<Vec<T>>::with_capacity(1); }
        fn of_one<T>(a: T) { Vec::<One>::with_capacity(1); }
        fn through<T>(a: T) { of(a); }
        fn reference<T>(a: T) { of(&a); }
        fn again<T>(a: T, b: bool) { if b { of(a); } else { again(a, true); } }
        fn both<T, U>(a: T, b: U) { of((a, b)); }
        impl<T> Generic<T> { fn own(&self) { Vec::<T>::with_capacity(1); } fn other(&self) {} }
        fn bounded<T: Kept>(a: &T) { a.provided(); }";

    #[test]
    fn when_resolve_with_type_whose_size_differs_in_go_for_a_capacity_then_returns_its_line() {
        let cases = [
            ("fn f(a: One) { of(a); }", "of"),
            ("fn f(a: Only) { of(a); }", "of"),
            ("fn f(a: One) { of(1); of(a); }", "of"),
            ("fn f(a: Option<Never>) { of(a); }", "of"),
            ("fn f(a: Result<(), Never>) { of(a); }", "of"),
            ("fn f(a: Around<()>) { of(a); }", "of"),
            ("fn f(a: (One, ())) { of(a); }", "of"),
            ("fn f(a: Generic<One>) { of(a); }", "of"),
            ("fn f(a: &()) { of(a); }", "of"),
            ("fn f(a: &Unit) { of(a); }", "of"),
            ("fn f(a: &Generic<()>) { of(a); }", "of"),
            ("fn f() { Some(One::A).map(of); }", "of"),
            ("fn f(a: Option<Never>) { of_option(a); }", "of_option"),
            ("fn f(a: Result<(), Never>) { of_result(a); }", "of_result"),
            ("fn f(a: E<Never>) { of_e(a); }", "of_e"),
            ("fn f(a: Around<()>) { of_around(a); }", "of_around"),
            ("fn f(a: One) { through(a); }", "through"),
            ("fn f(a: &()) { through(a); }", "through"),
            ("fn f(a: ()) { reference(a); }", "reference"),
            ("fn f(a: One) { again(a, false); }", "again"),
            ("fn f(a: One) { both(a, ()); }", "both"),
            ("fn f(a: Generic<One>) { a.own(); }", "own"),
            ("fn f<T>(a: T) { of(One::A); } fn g() { f(1); }", "f"),
            (
                "fn f(a: usize) { Vec::<&()>::with_capacity(a); }",
                "with_capacity",
            ),
            (
                "impl<T> Kept for Generic<T> { fn kept(&self) { Vec::<T>::with_capacity(1); } } struct F { a: Generic<One> }",
                "Generic",
            ),
            (
                "struct F<T> { a: T } impl<T: Clone> Clone for F<T> { fn clone(&self) -> F<T> { of(self.a.clone()); F { a: self.a.clone() } } } fn g(a: Vec<F<One>>) {}",
                "F",
            ),
        ];
        for (source, name) in cases {
            let source = format!("{DECLARED}\n{source}");
            let line = source.lines().count();
            let error = resolve(&parse(0, &source).unwrap().items.into()).unwrap_err();
            let construct = "type whose size differs in Go for";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            assert_eq!(error, Error { line, reason }, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_type_whose_size_is_kept_for_a_capacity_then_returns_program() {
        let cases = [
            "fn f(a: ()) { of(a); through(a); again(a, true); both(a, a); }",
            "fn f(a: Unit) { of(a); }",
            "fn f(a: Generic<()>) { of(a); }",
            "fn f<T>(a: T) { of(a); } fn g(a: ()) { f(a); }",
            "fn f(a: &u8) { of(a); through(a); }",
            "fn f(a: u8) { of(a); reference(a); both(a, ()); both((), a); }",
            "fn f(a: One) { beside(a); reference(a); of_vec(a); of_one(a); }",
            "fn f(a: &One, b: &Two) { of(a); of(b); }",
            "fn f(a: Option<()>, b: E<One>) { of_option(a); of_e(b); }",
            "fn f(a: Option<Vec<()>>, b: Box<()>, c: HashMap<u8, ()>) { of(a); of(b); of(c); }",
            "fn f(a: Around<u8>) { of(a); }",
            "fn f(a: Linked, b: Behind, c: &Linked) { of(a); of(b); of(c); }",
            "fn f(a: Generic<One>) { a.other(); }",
            "fn f<T>(a: T) { of(One::A); }",
            "fn f(a: usize) { Vec::<One>::with_capacity(a); }",
            "impl<T> Kept for Generic<T> { fn kept(&self) { Vec::<T>::with_capacity(1); } } fn f(a: Generic<u8>) { bounded(&a); }",
            "impl<T> Kept for Generic<Vec<T>> { fn kept(&self) { Vec::<T>::with_capacity(1); } } fn f(a: Generic<One>) {}",
        ];
        for source in cases {
            let source = format!("{DECLARED}\n{source}");
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert!(resolved.is_ok(), "{source}: {:?}", resolved.err());
        }
    }
}
