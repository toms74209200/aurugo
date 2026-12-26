use std::collections::HashSet;

use crate::error::{Error, Reason};
use crate::primitive::Integer;
use crate::program::{Definition, FunctionId, NamedConstant, ParameterId, Type, TypeId};
use crate::resolve::generics::{Instance, Of};
use crate::resolve::{Associated, Declaration};
use crate::sizes::{Size, differs, size};

const ORDINARY: Type = Type::Integer(Integer::U8);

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
    pub(super) constants: Vec<Uses>,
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
            let fields = fields.flat_map(|field| instances(field.line, &field.ty));
            let methods = associated.iter().filter(|associated| {
                associated.owner.of.ty == id && associated.owner.receiver.is_some()
            });
            let methods = methods.map(|associated| {
                let arguments = &associated.owner.of.arguments;
                let own = (0..associated.function.header.parameters.len()).map(ParameterId);
                let own = own.map(|own| {
                    let mut arguments = arguments.iter();
                    let index = arguments.position(|of| **of == Type::Parameter(own));
                    index.map_or(ORDINARY, |index| Type::Parameter(ParameterId(index)))
                });
                Instance {
                    line,
                    of: Of::Function(associated.function.id),
                    arguments: own.collect(),
                }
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

    pub(super) fn of_constants(constants: &[(NamedConstant, usize)]) -> Vec<Self> {
        let constants = constants.iter();
        let constants = constants.map(|(constant, line)| Uses {
            name: constant.initializer.name.to_string(),
            parameters: 0,
            instances: instances(*line, &constant.ty),
            reserved: Vec::new(),
        });
        constants.collect()
    }
}

fn instances(line: usize, ty: &Type) -> Vec<Instance> {
    let own = match ty {
        Type::Defined(id, arguments) => Some(Instance {
            line,
            of: Of::Type(*id),
            arguments: arguments.iter().map(|ty| Type::clone(ty)).collect(),
        }),
        _ => None,
    };
    let inside = ty.inside_of().into_iter();
    let inside = inside.flat_map(|ty| instances(line, ty));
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
        let functions = self.functions.iter();
        let functions = functions.zip((0..).map(|id| Of::Function(FunctionId(id))));
        let types = self.types.iter().zip((0..).map(|id| Of::Type(TypeId(id))));
        let starts = functions.chain(types);
        let starts = starts.map(|(uses, of)| (of, self.ordinary(uses)));
        let mut seen: HashSet<(Of, Vec<Size>)> = starts.collect();
        let all = self.functions.iter().chain(&self.types);
        let mut all = all.chain(&self.constants);
        all.find_map(|uses| self.refused_in(&mut seen, uses))
    }

    fn ordinary(&self, uses: &Uses) -> Vec<Size> {
        vec![size(self.definitions, &ORDINARY, &[]); uses.parameters]
    }

    fn refused_in(&self, seen: &mut HashSet<(Of, Vec<Size>)>, uses: &Uses) -> Option<Error> {
        let ordinary = self.ordinary(uses);
        let mut reserved = uses.reserved.iter();
        let mut instances = uses.instances.iter();
        match reserved.find(|(_, vec)| differs(self.definitions, vec, &ordinary)) {
            Some((line, _)) => Some(refused(*line, "with_capacity")),
            None => {
                let instance =
                    instances.find(|instance| self.differs(seen, instance, &ordinary))?;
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
        struct Owning<T> { b: T } impl<T> Owning<T> { fn own(&self) { Vec::<T>::with_capacity(1); } }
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
            ("fn f(a: Owning<One>) { a.own(); }", "Owning"),
            ("fn f(a: Owning<One>) {}", "Owning"),
            ("fn f() -> Option<Owning<One>> { None }", "Owning"),
            ("fn f<T>(a: T) { of(One::A); }", "of"),
            ("fn f<T>(a: T) { through(&()); }", "through"),
            (
                "fn f<T>(a: T) { g(a); } fn g<T>(a: T) { of(One::A); }",
                "of",
            ),
            (
                "fn f<T>(a: T) { Vec::<&()>::with_capacity(1); }",
                "with_capacity",
            ),
            (
                "struct F<T> { a: T } impl<T> F<T> { fn g(&self) { of(One::A); } }",
                "of",
            ),
            (
                "struct F<T> { a: T } impl<T> F<T> { fn g(a: T) { Vec::<&()>::with_capacity(1); } }",
                "with_capacity",
            ),
            ("struct F<T> { a: T, b: Owning<One> }", "Owning"),
            (
                "struct F<T> { a: T } impl<T> F<T> { fn g<U>(&self, b: U) { of((self.a, b)); of::<T>(self.a); } } fn g(a: F<One>) {}",
                "F",
            ),
            ("const F: Owning<One> = Owning { b: One::A };", "Owning"),
            ("fn f() { const F: Option<Owning<One>> = None; }", "Owning"),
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
            "struct F<T> { a: T } impl<T> F<T> { fn g(&self) {} fn new(a: T) { of(a); } } fn g(a: F<One>) { a.g(); }",
            "struct F<T> { a: T } impl<T> F<T> { fn g<U>(&self, a: U) { reference(a); } } fn g(a: F<One>) { a.g(1); }",
            "const F: Owning<u8> = Owning { b: 1 };",
            "fn f(a: usize) { Vec::<One>::with_capacity(a); }",
            "impl<T> Kept for Generic<T> { fn kept(&self) { Vec::<T>::with_capacity(1); } } fn f(a: Generic<u8>) { bounded(&a); }",
            "struct F<T> { a: T } impl<T> Kept for F<Vec<T>> { fn kept(&self) { Vec::<T>::with_capacity(1); } } fn g(a: F<One>) {}",
        ];
        for source in cases {
            let source = format!("{DECLARED}\n{source}");
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert!(resolved.is_ok(), "{source}: {:?}", resolved.err());
        }
    }
}
