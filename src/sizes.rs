use crate::program::{Content, Definition, ParameterId, Type};

#[derive(Clone, Copy, PartialEq)]
enum InRust {
    Never,
    None,
    Some,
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
        | Type::Iterator(..) => InRust::Some,
        Type::Unit => InRust::None,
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
