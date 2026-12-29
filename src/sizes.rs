use crate::parsed::ParseError;
use crate::program::{Content, Definition, ParameterId, Storage, Type};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum InRust {
    Never,
    None,
    Some,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum InGo {
    None,
    Some,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Size {
    in_rust: InRust,
    in_go: InGo,
}

pub(crate) enum Element {
    WithoutSize,
    WithSize,
    OfParameter,
}

fn of_all(parts: impl Iterator<Item = InRust>) -> InRust {
    parts.fold(InRust::None, |all, part| match (all, part) {
        (InRust::Some, _) | (_, InRust::Some) => InRust::Some,
        (InRust::Never, _) | (_, InRust::Never) => InRust::Never,
        (InRust::None, InRust::None) => InRust::None,
    })
}

fn of_one(variants: impl Iterator<Item = InRust>) -> InRust {
    variants.fold(InRust::Never, |one, variant| match (one, variant) {
        (InRust::Never, only) | (only, InRust::Never) => only,
        (InRust::None | InRust::Some, InRust::None | InRust::Some) => InRust::Some,
    })
}

fn in_rust(
    definitions: &[Definition],
    of: &Type,
    parameters: &dyn Fn(ParameterId) -> InRust,
) -> InRust {
    let size = |ty: &Type| in_rust(definitions, ty, parameters);
    match of {
        Type::Bool
        | Type::Integer(_)
        | Type::Float(_)
        | Type::Char
        | Type::ExitCode
        | Type::ParseError(ParseError::Integer | ParseError::Float)
        | Type::IntErrorKind
        | Type::Str
        | Type::String
        | Type::Object(_)
        | Type::Reference(_)
        | Type::MutableReference(_)
        | Type::Box(_)
        | Type::Vec(_)
        | Type::Slice(_)
        | Type::HashMap(..)
        | Type::HashSet(_)
        | Type::Function { .. }
        | Type::Iterator(..)
        | Type::Range(..) => InRust::Some,
        Type::ParseError(ParseError::Bool) | Type::Unit => InRust::None,
        Type::Parameter(id) => parameters(*id),
        Type::Tuple(parts) => of_all(parts.iter().map(|part| size(part))),
        Type::Option(value) => of_one([InRust::None, size(value)].into_iter()),
        Type::Result(value, error) => of_one([size(value), size(error)].into_iter()),
        Type::Defined(id, arguments) => {
            let argument = |id: ParameterId| size(&arguments[id.0]);
            let size = |ty| in_rust(definitions, ty, &argument);
            match &definitions[id.0].content {
                Content::Struct { fields, .. } => of_all(fields.iter().map(|(_, ty)| size(ty))),
                Content::Units(units) => of_one(units.names().iter().map(|_| InRust::None)),
                Content::Variants { variants, .. } => {
                    let variants = variants.iter();
                    of_one(
                        variants.map(|(_, fields)| of_all(fields.iter().map(|(_, ty)| size(ty)))),
                    )
                }
            }
        }
    }
}

fn in_go(definitions: &[Definition], of: &Type, parameters: &dyn Fn(ParameterId) -> InGo) -> InGo {
    let size = |ty: &Type| in_go(definitions, ty, parameters);
    match of {
        Type::Bool
        | Type::Integer(_)
        | Type::Float(_)
        | Type::Char
        | Type::ExitCode
        | Type::ParseError(ParseError::Integer | ParseError::Float)
        | Type::IntErrorKind
        | Type::Str
        | Type::String
        | Type::Object(_)
        | Type::MutableReference(_)
        | Type::Box(_)
        | Type::Option(_)
        | Type::Result(..)
        | Type::Vec(_)
        | Type::Slice(_)
        | Type::HashMap(..)
        | Type::HashSet(_)
        | Type::Function { .. }
        | Type::Iterator(..)
        | Type::Range(..) => InGo::Some,
        Type::ParseError(ParseError::Bool) | Type::Unit => InGo::None,
        Type::Parameter(id) => parameters(*id),
        Type::Reference(to) => size(to),
        Type::Tuple(parts) => {
            let parts = parts.iter().map(|part| size(part));
            parts.fold(InGo::None, InGo::max)
        }
        Type::Defined(id, arguments) => {
            let argument = |id: ParameterId| size(&arguments[id.0]);
            match &definitions[id.0].content {
                Content::Struct { fields, .. } => {
                    let fields = fields.iter().map(|(field, ty)| match field.storage {
                        Storage::Direct => in_go(definitions, ty, &argument),
                        Storage::Boxed => InGo::Some,
                    });
                    fields.fold(InGo::None, InGo::max)
                }
                Content::Units(_) | Content::Variants { .. } => InGo::Some,
            }
        }
    }
}

pub(crate) fn size(definitions: &[Definition], of: &Type, parameters: &[Size]) -> Size {
    Size {
        in_rust: in_rust(definitions, of, &|id| parameters[id.0].in_rust),
        in_go: in_go(definitions, of, &|id| parameters[id.0].in_go),
    }
}

pub(crate) fn differs(definitions: &[Definition], vec: &Type, parameters: &[Size]) -> bool {
    let is_limited = match element(definitions, vec) {
        Element::WithoutSize => false,
        Element::WithSize | Element::OfParameter => true,
    };
    let elements = vec.inside_of().into_iter();
    let mut sizes = elements.map(|element| size(definitions, element, parameters));
    is_limited && sizes.any(|size| (size.in_rust == InRust::Some) != (size.in_go == InGo::Some))
}

pub(crate) fn element(definitions: &[Definition], vec: &Type) -> Element {
    let with = |parameter| {
        let elements = vec.inside_of().into_iter();
        of_all(elements.map(|element| in_rust(definitions, element, &|_| parameter)))
    };
    match (with(InRust::Some), with(InRust::None)) {
        (InRust::Never | InRust::None, _) => Element::WithoutSize,
        (InRust::Some, InRust::Never | InRust::None) => Element::OfParameter,
        (InRust::Some, InRust::Some) => Element::WithSize,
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
    fn when_element_with_each_type_then_returns_the_slice_that_takes_its_capacity() {
        let made = "make([]";
        let with_capacity = "withCapacity[";
        let without_limit = "withoutLimit[";
        let cases = [
            ("bool", made),
            ("f32", made),
            ("char", made),
            ("&str", made),
            ("Box<()>", made),
            ("Vec<()>", made),
            ("HashMap<u8, ()>", made),
            ("std::ops::Range<u8>", made),
            ("std::num::ParseIntError", made),
            ("std::num::ParseFloatError", made),
            ("std::str::ParseBoolError", without_limit),
            ("std::num::IntErrorKind", made),
            ("()", without_limit),
            ("Unit", without_limit),
            ("((), Unit)", without_limit),
            ("((), u8)", made),
            ("(T, u8)", made),
            ("(T, ())", with_capacity),
            ("T", with_capacity),
            ("Generic<T>", with_capacity),
            ("Generic<Generic<T>>", with_capacity),
            ("Generic<()>", without_limit),
            ("Generic<u8>", made),
            ("Generic<&T>", made),
            ("One", without_limit),
            ("Two", made),
            ("Around<()>", without_limit),
            ("Around<Two>", made),
            ("Around<T>", with_capacity),
            ("Either<()>", made),
            ("Either<Never>", without_limit),
            ("Never", without_limit),
            ("(Never, T)", with_capacity),
            ("(Never, u8)", made),
            ("Option<()>", made),
            ("Option<T>", made),
            ("Option<Never>", without_limit),
            ("Option<(Never, ())>", without_limit),
            ("Option<(Never, u8)>", made),
            ("Result<(), Never>", without_limit),
            ("Result<u8, Never>", made),
            ("Result<(), ()>", made),
            ("Linked", made),
        ];
        for (element, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; struct Unit; struct Generic<T> {{ a: (), b: T }}
                enum One {{ A }} enum Two {{ A, B }} enum Never {{}}
                enum Around<T> {{ A(T, ()) }} enum Either<T> {{ A, B(T) }}
                struct Linked {{ next: Option<Box<Linked>> }}
                fn f<T>(n: usize) -> usize {{ Vec::<{element}>::with_capacity(n).len() }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn uint(len({expected}");
            assert!(file.contains(&expected), "{element}: {file}");
        }
    }
}
