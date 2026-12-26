use crate::program::{Content, Definition, Type};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Size {
    None(Inhabited),
    OfParameter,
    Some,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Inhabited {
    Yes,
    No,
}

fn of_all(parts: impl IntoIterator<Item = Size>) -> Size {
    let nothing = Size::None(Inhabited::Yes);
    parts
        .into_iter()
        .fold(nothing, |size, part| match (size, part) {
            (Size::Some, _) | (_, Size::Some) => Size::Some,
            (Size::OfParameter, _) | (_, Size::OfParameter) => Size::OfParameter,
            (Size::None(Inhabited::No), _) | (_, Size::None(Inhabited::No)) => {
                Size::None(Inhabited::No)
            }
            (Size::None(Inhabited::Yes), Size::None(Inhabited::Yes)) => nothing,
        })
}

fn of_one(variants: impl IntoIterator<Item = Size>) -> Size {
    let never = Size::None(Inhabited::No);
    let mut possible = variants.into_iter().filter(|variant| *variant != never);
    match (possible.next(), possible.next()) {
        (None, _) => never,
        (Some(only), None) => only,
        (Some(_), Some(_)) => Size::Some,
    }
}

pub(super) fn size_of_element(definitions: &[Definition], vec: &Type) -> Size {
    let elements = vec.inside_of().into_iter();
    of_all(elements.map(|element| size(definitions, element, &[])))
}

fn size(definitions: &[Definition], of: &Type, parameters: &[Size]) -> Size {
    let size_of = |ty: &Type| size(definitions, ty, parameters);
    let nothing = Size::None(Inhabited::Yes);
    match of {
        Type::Bool
        | Type::Integer(_)
        | Type::Float(_)
        | Type::Char
        | Type::ExitCode
        | Type::Str
        | Type::String
        | Type::Object(_)
        | Type::Reference(_)
        | Type::MutableReference(_)
        | Type::Box(_)
        | Type::Vec(_)
        | Type::Slice(_)
        | Type::HashMap(..)
        | Type::Function { .. }
        | Type::Iterator(..) => Size::Some,
        Type::Unit => nothing,
        Type::Parameter(id) => parameters.get(id.0).copied().unwrap_or(Size::OfParameter),
        Type::Tuple(parts) => of_all(parts.iter().map(|part| size_of(part))),
        Type::Option(value) => of_one([nothing, size_of(value)]),
        Type::Result(value, error) => of_one([size_of(value), size_of(error)]),
        Type::Defined(id, arguments) => {
            let arguments: Vec<Size> = arguments.iter().map(|ty| size_of(ty)).collect();
            let size_of = |ty| size(definitions, ty, &arguments);
            match &definitions[id.0].content {
                Content::Struct { fields, .. } => of_all(fields.iter().map(|(_, ty)| size_of(ty))),
                Content::Units(units) => of_one(units.names().into_iter().map(|_| nothing)),
                Content::Variants { variants, .. } => {
                    let variants = variants.iter();
                    of_one(
                        variants
                            .map(|(_, fields)| of_all(fields.iter().map(|(_, ty)| size_of(ty)))),
                    )
                }
            }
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
    fn when_size_of_element_with_each_type_then_returns_the_slice_that_takes_its_capacity() {
        let made = "make([]";
        let with_capacity = "withCapacity[";
        let without_limit = "withoutLimit[";
        let cases = [
            ("bool", made),
            ("f32", made),
            ("char", made),
            ("&str", made),
            ("&()", made),
            ("Box<()>", made),
            ("Vec<()>", made),
            ("HashMap<u8, ()>", made),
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
