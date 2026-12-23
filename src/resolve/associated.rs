use crate::error::{Error, Reason};
use crate::names::ExportedName;
use crate::resolve::{Associated, Declaration, Owner, Signature, Types};
use crate::syntax;

pub(super) fn functions<'a>(
    types: Types<'_>,
    declarations: &[Declaration<'_>],
    implementations: &'a [syntax::Implementation],
) -> Result<Vec<(&'a syntax::Function, Associated)>, Error> {
    let functions = implementations.iter().map(|implementation| {
        let syntax::NamedType { name, arguments } = &implementation.of;
        let Some(ty) = types.get(&name.text).filter(|_| arguments.is_empty()) else {
            let construct = "impl block for";
            let line = name.line;
            let name = name.text.clone();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        };
        let own = Some(ty);
        let types = Types { own, ..types };
        let declaration = &declarations[ty.0];
        let functions = implementation.functions.iter();
        let functions = functions.map(|syntax::AssociatedFunction { receiver, function }| {
            let receiver = *receiver;
            let name = go_name(declaration, receiver, &function.name.text);
            let signature = Signature::new(types, name, function)?;
            let owner = Owner { ty, receiver };
            Ok((function, Associated { owner, signature }))
        });
        functions.collect::<Result<Vec<_>, _>>()
    });
    let functions = functions.collect::<Result<Vec<_>, _>>()?;
    Ok(functions.into_iter().flatten().collect())
}

fn go_name(
    declaration: &Declaration<'_>,
    receiver: Option<syntax::Receiver>,
    rust_name: &str,
) -> ExportedName {
    if receiver.is_none() || !declaration.has_go_methods() {
        return ExportedName::inside(&declaration.rust_name.text, rust_name);
    }
    let name = ExportedName::from(rust_name);
    let fields = declaration.fields();
    match fields.iter().any(|field| field.stored.name == name) {
        true => name.getter(),
        false => name,
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::program::{LocalId, Passing, Receiver};
    use crate::resolve::resolve;

    #[test]
    fn when_functions_with_each_kind_of_type_then_returns_their_go_names() {
        let cases = [
            ("struct S { b: u8 }", "fn f() {}", "SF", false),
            ("struct S { b: u8 }", "fn f(&self) {}", "F", true),
            ("struct S { b: u8 }", "fn b(&self) {}", "GetB", true),
            ("struct S { b: u8 }", "fn b() {}", "SB", false),
            ("enum S { B }", "fn f(self) {}", "F", true),
            ("enum S { B }", "fn f() {}", "SF", false),
            ("enum S { B(u8) }", "fn f(self) {}", "SF", true),
        ];
        for (definition, function, name, has_receiver) in cases {
            let source = format!("{definition} impl S {{ {function} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let functions = program.functions.iter();
            let functions = functions.map(|function| (&function.name, function.receiver));
            let functions: Vec<_> = functions.collect();
            let receiver = Receiver {
                local: LocalId(0),
                passing: Passing::Value,
            };
            let receiver = has_receiver.then_some(receiver);
            let expected = [(&ExportedName::from(name), receiver)];
            assert_eq!(functions, expected, "{source}");
        }
    }

    #[test]
    fn when_functions_with_same_go_name_then_returns_the_line_of_the_second() {
        let of_type = "second field or method named in Go";
        let item = "second item named in Go";
        let cases = [
            (
                "impl S { fn f(&self) {} }\nimpl S { fn F(&self) {} }",
                of_type,
                "F",
            ),
            (
                "impl S { fn b(&self) {}\nfn get_b(&self) {} }",
                of_type,
                "GetB",
            ),
            ("impl S { fn f() {}\nfn F() {} }", item, "SF"),
            ("struct SF {}\nimpl S { fn f() {} }", item, "SF"),
            ("impl E { fn f(&self) {} }\nstruct EF {}", item, "EF"),
            ("\nimpl E { fn a() {} }", item, "EA"),
        ];
        for (items, construct, name) in cases {
            let source = format!("struct S {{ b: u8 }} enum E {{ A(u8) }} {items}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            assert_eq!(resolve(&parse(&source).unwrap()), expected, "{source}");
        }
    }

    #[test]
    fn when_functions_with_same_go_name_on_two_types_then_returns_program() {
        let source = "struct S {} enum E { A } impl S { fn f(&self) {} } impl E { fn f(&self) {} }
            fn f() {}";
        assert!(resolve(&parse(source).unwrap()).is_ok());
    }

    #[test]
    fn when_functions_with_unsupported_type_then_returns_it_with_its_line() {
        let cases = [
            ("impl\nu8 {}", "impl block for", "u8"),
            ("impl\nS<u8> {}", "impl block for", "S"),
            ("impl\nSelf {}", "impl block for", "Self"),
            ("impl S { fn f(\na: T) {} }", "type", "T"),
            ("impl S { fn f() ->\nT {} }", "type", "T"),
            ("fn f() ->\nSelf {}", "type", "Self"),
            ("fn f() {\nSelf::A; }", "path", "Self::A"),
            ("fn f() {\nself; }", "name", "self"),
        ];
        for (items, construct, name) in cases {
            let source = format!("struct S {{}} {items}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            assert_eq!(resolve(&parse(&source).unwrap()), expected, "{source}");
        }
    }
}
