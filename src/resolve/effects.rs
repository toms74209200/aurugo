use std::collections::HashSet;

use crate::names::ExportedName;
use crate::program::{FunctionId, Type, TypeId};
use crate::resolve::generics::{LibraryTrait, grouped, spread};
use crate::resolve::{Associated, Belonging, Declaration};

#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum Cause {
    Outside,
    Function(FunctionId),
    MethodOfTrait(ExportedName),
    Library(LibraryTrait, TypeId),
    LibraryOfAnyType(LibraryTrait),
}

impl Cause {
    pub(super) fn of_library(implemented: LibraryTrait, ty: &Type) -> Vec<Self> {
        let own = match (ty, implemented) {
            (Type::Reference(_), LibraryTrait::Clone) => return Vec::new(),
            (Type::Defined(id, _), _) => Some(Cause::Library(implemented, *id)),
            (Type::Parameter(_), _) => Some(Cause::LibraryOfAnyType(implemented)),
            _ => None,
        };
        let inside = ty.inside_of().into_iter();
        let inside = inside.flat_map(|ty| Cause::of_library(implemented, ty));
        own.into_iter().chain(inside).collect()
    }
}

pub(super) fn with_effect<'a, 'c>(
    declarations: &[Declaration<'_>],
    associated: impl Iterator<Item = &'a Associated>,
    functions: impl Iterator<Item = &'c [Cause]>,
) -> HashSet<Cause> {
    let functions = functions.zip((0..).map(FunctionId));
    let in_functions = functions.flat_map(|(causes, id)| {
        let causes = causes.iter().cloned();
        causes.map(move |cause| (cause, Cause::Function(id)))
    });
    let chosen = associated.flat_map(|associated| {
        let function = &associated.function;
        let owner = &associated.owner;
        let through = match owner.belonging {
            Belonging::Type(..) => Vec::new(),
            Belonging::Trait(_) => vec![Cause::MethodOfTrait(function.header.name.clone())],
            Belonging::Library(implemented) => vec![
                Cause::Library(implemented, owner.of.ty),
                Cause::LibraryOfAnyType(implemented),
            ],
        };
        let through = through.into_iter();
        through.map(|through| (Cause::Function(function.id), through))
    });
    let ids = (0..).map(TypeId);
    let derived = declarations.iter().zip(ids).flat_map(|(declaration, id)| {
        let implemented = declaration.derives.iter().copied();
        implemented.flat_map(move |implemented| {
            let fields = declaration.fields().into_iter();
            let causes = fields.flat_map(move |field| Cause::of_library(implemented, &field.ty));
            let of_fields = causes.filter(|cause| !matches!(cause, Cause::LibraryOfAnyType(_)));
            of_fields.map(move |cause| (cause, Cause::Library(implemented, id)))
        })
    });
    let edges = grouped(in_functions.chain(chosen).chain(derived));
    spread(&edges, HashSet::new(), Cause::Outside)
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_resolve_with_effect_on_the_left_side_of_zip_then_returns_error_with_its_line() {
        let cases = [
            "a.iter().map(|x| { println!(); x })",
            "a.iter().map(|x| { eprint!(\"{x}\"); x })",
            "a.iter().filter(|x| { if **x > 1 { std::process::exit(1); } true })",
            "a.iter().filter(|x| { if **x > 1 { ExitCode::SUCCESS.exit_process(); } true })",
            "a.iter().map(print)",
            "a.iter().map(|x| through(*x))",
            "a.iter().map(|x| called(print, x))",
            "a.iter().map(|x| Loud::made(*x))",
            "a.iter().map(|x| Loud::from(*x))",
            "a.iter().map(|x| { let l: Loud = (*x).into(); l })",
            "a.iter().map(|_| Loud::default())",
            "a.iter().map(|_| Holder::default())",
            "l.iter().map(|x| x.said())",
            "o.iter().map(|_| p.said())",
            "l.iter().map(|x| x.name())",
            "l.iter().map(|x| x.clone())",
            "l.iter().map(|x| *x == l[0])",
            "l.iter().map(|x| Some(x) == None)",
            "l.iter().cloned()",
            "h.iter().cloned()",
            "o.iter().cloned()",
            "h.iter().map(|x| *x == h[0])",
            "h.iter().map(|x| copied(x))",
            "g.iter().cloned()",
            "a.iter().map(|x| Either::One(Loud(*x)).clone())",
            "a.iter().map(|x| Around(Loud(*x)).clone())",
            "a.iter().map(|x| Around(Around(Loud(*x))).clone())",
            "g.iter().map(|x| x.name())",
            "a.iter().map(|x| { n += x; n })",
            "a.iter().chain(a.iter().filter(|x| { println!(); **x > 1 }))",
            "a.iter().zip(a.iter().map(print))",
            "a.iter().map(print).skip(1).take(1).enumerate()",
            "a.iter().map(say)",
            "a.iter().map(|x| say(x))",
            "a.iter().map(|x| again(x))",
            "a.iter().map(either)",
            "a.iter().map(if a.len() > 1 { |x: &u8| *x } else { |x: &u8| print(x) })",
            "a.iter().map(match n { 1 => |x: &u8| *x, 2 => |x: &u8| print(x), _ => |x: &u8| *x })",
            "a.iter().map(loop { if n > 1 { break |x: &u8| *x; } break |x: &u8| print(x); })",
            "a.iter().map(if n > 1 { say } else { |x: &u8| *x })",
            "a.iter().map(if n > 1 { |x: &u8| *x } else if n > 2 { |x: &u8| *x } else { say })",
        ];
        for left in cases {
            let source = format!(
                "
                #[derive(Clone, PartialEq, Default)]
                struct Holder {{ inside: Vec<Loud>, one: Loud }}
                #[derive(Clone)]
                enum Either {{ One(Loud), None }}
                #[derive(Clone)]
                struct Around<T>(T);
                struct Loud(u8);
                impl Loud {{
                    fn made(a: u8) -> Loud {{ println!(); Loud(a) }}
                    fn said(&self) -> u8 {{ println!(); self.0 }}
                }}
                trait Named {{ fn name(&self) -> u8 {{ println!(); 1 }} }}
                impl Named for Loud {{}}
                impl Clone for Loud {{ fn clone(&self) -> Loud {{ Loud::made(self.0) }} }}
                impl PartialEq for Loud {{
                    fn eq(&self, other: &Loud) -> bool {{ println!(); self.0 == other.0 }}
                }}
                impl Default for Loud {{ fn default() -> Loud {{ Loud::made(1) }} }}
                impl From<u8> for Loud {{ fn from(a: u8) -> Loud {{ Loud::made(a) }} }}
                fn print(a: &u8) -> u8 {{ println!(\"{{a}}\"); *a }}
                fn through(a: u8) -> u8 {{ if a > 1 {{ through(a - 1) }} else {{ print(&a) }} }}
                fn called(f: impl Fn(&u8) -> u8, a: &u8) -> u8 {{ f(a) }}
                fn copied<T: Clone>(a: &T) -> T {{ a.clone() }}
                fn f<T: Named + Clone>(
                    a: Vec<u8>, l: Vec<Loud>, h: Vec<Holder>, g: Vec<T>, p: Loud, o: Vec<Option<Loud>>,
                ) {{
                    let mut n = 1;
                    let say = |x: &u8| {{ println!(); *x }};
                    let again = |x: &u8| say(x);
                    let either = if a.len() > 1 {{ |x: &u8| *x }} else {{ |x: &u8| print(x) }};
                    {left}\n.zip(&a).next();
                }}"
            );
            let line = source.lines().count();
            let construct = "effect on the left side of";
            let name = "zip".to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(
                found.err(),
                Some(Error {
                    line: line - 1,
                    reason
                }),
                "{left}"
            );
        }
    }

    #[test]
    fn when_resolve_with_effect_elsewhere_than_on_the_left_side_of_zip_then_returns_program() {
        let cases = [
            "a.iter().map(|x| *x + 1).zip(&a)",
            "a.iter().map(silent).zip(&a)",
            "a.iter().map(|x| called(silent, x)).zip(&a)",
            "a.iter().map(|x| format!(\"{x}\")).zip(&a)",
            "a.iter().map(move |x| { n += x; n }).zip(&a)",
            "a.iter().map(|_| Quiet::default()).zip(&a)",
            "q.iter().cloned().zip(&a)",
            "q.iter().map(|x| *x == q[0]).zip(&a)",
            "q.iter().map(|x| x.shown()).zip(&a)",
            "l.iter().zip(&a)",
            "l.iter().map(|x| x).zip(&a)",
            "l.iter().map(|x| &x.0).cloned().zip(&a)",
            "r.iter().cloned().zip(&a)",
            "a.iter().map(|x| Around(*x).clone()).zip(&a)",
            "a.iter().zip(a.iter().map(print))",
            "a.iter().zip(l.iter().cloned())",
            "a.iter().zip(&a).map(|(x, y)| print(x) + print(y))",
        ];
        for zipped in cases {
            let source = format!(
                "
                #[derive(Clone, PartialEq, Default)]
                struct Quiet {{ inside: Vec<u8> }}
                #[derive(Clone)]
                struct Around<T>(T);
                struct Loud(u8);
                impl Clone for Loud {{ fn clone(&self) -> Loud {{ println!(); Loud(self.0) }} }}
                trait Named {{ fn name(&self) -> u8; }}
                trait Shown {{ fn shown(&self) -> u8; }}
                impl Named for Loud {{ fn name(&self) -> u8 {{ println!(); 1 }} }}
                impl PartialEq for Loud {{
                    fn eq(&self, other: &Loud) -> bool {{ println!(); self.0 == other.0 }}
                }}
                impl Shown for Quiet {{ fn shown(&self) -> u8 {{ 1 }} }}
                fn print(a: &u8) -> u8 {{ println!(); *a }}
                fn silent(a: &u8) -> u8 {{ *a }}
                fn called(f: impl Fn(&u8) -> u8, a: &u8) -> u8 {{ f(a) }}
                fn f(a: Vec<u8>, l: Vec<Loud>, q: Vec<Quiet>, r: Vec<&Loud>) {{
                    let mut n = 1;
                    print(&n);
                    l[0].name();
                    l[0].clone();
                    a.iter().map(|_| l[0] == l[0]).next();
                    {zipped}.next();
                }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), None, "{zipped}");
        }
    }
}
