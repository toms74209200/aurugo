use crate::go;
use crate::primitive::{Equality, Integer, Operator};
use crate::texts::Alone;

pub(super) fn read_alone(method: Alone, value: go::Expr) -> go::Expr {
    match method {
        Alone::Itself => value,
        Alone::IsEmpty => go::Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: Box::new(value),
            right: Box::new(go::Expr::Text(String::new())),
        },
        Alone::Bytes => {
            let byte = go::Type::Integer(Integer::U8);
            go::Expr::Call {
                callee: go::Callee::Conversion(go::Type::Slice(Box::new(byte))),
                arguments: vec![value],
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
    fn when_read_alone_with_each_method_then_returns_the_expression_of_go() {
        let cases = [
            ("String", "t.to_owned()", "t"),
            ("&str", "s.as_str()", "s"),
            ("&str", "m.as_str()", "*m"),
            ("&[u8]", "t.as_bytes()", "[]uint8(t)"),
            ("u8", "t.as_bytes()[i]", "[]uint8(t)[i]"),
            ("Vec<u8>", "m.to_owned().into_bytes()", "[]uint8(*m)"),
            (
                "usize",
                "\"ab\".as_bytes().len()",
                "uint(len([]uint8(\"ab\")))",
            ),
            ("Vec<u8>", "b.to_owned()", "slices.Clone(b)"),
        ];
        for (ty, value, expected) in cases {
            let ty = ty.replace('&', "&'a ");
            let source = format!(
                "fn f<'a>(s: &'a String, m: &'a mut String, t: &'a str, b: &'a [u8], i: usize) -> {ty} {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn {expected}");
            assert!(file.lines().any(|line| line == expected), "{value}: {file}");
        }
    }
}
