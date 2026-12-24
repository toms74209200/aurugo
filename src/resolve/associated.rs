use std::collections::{HashMap, HashSet};

use crate::error::{Error, Reason};
use crate::names::ExportedName;
use crate::program::{FunctionId, Position, TraitId, Type};
use crate::resolve::generics::bounds;
use crate::resolve::names::{NamedItem, Names, Namespace};
use crate::resolve::{
    AllItems, Associated, Conversion, Declaration, DeclaredFunction, DeclaredMethod, DeclaredTrait,
    Own, Owner, Signature, Source, Types, WrittenMethod, WrittenTrait, generics, repeated, ty,
    value_type, without_mutable,
};
use crate::syntax;

pub(super) fn written<'a>(
    names: &Names<'_>,
    source: &AllItems<'a>,
) -> Result<Vec<WrittenTrait<'a>>, Error> {
    let implementing = source.implementations.iter();
    let implementing = implementing.filter_map(|(module, implementation)| {
        let item = |named: &syntax::NamedType| {
            names.item(*module, Namespace::Types, &named.name.segments())
        };
        let implemented = item(implementation.implemented.as_ref()?);
        match (implemented, item(&implementation.of)) {
            (NamedItem::Trait(implemented), NamedItem::Defined(id)) => {
                Some((implemented, source.definitions[id.0].1))
            }
            _ => None,
        }
    });
    let implementing: Vec<(TraitId, &syntax::Definition)> = implementing.collect();
    let traits = source.traits.iter().zip((0..).map(TraitId));
    let traits = traits.map(|(&(module, source_of_trait), id)| {
        let unsupported = |construct, line, name| {
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        };
        if source_of_trait.generics != syntax::Generics::default() {
            let name = &source_of_trait.name;
            return unsupported("generic trait", name.line, name.text.clone());
        }
        if let Some(name) = source_of_trait.supertraits.first() {
            return unsupported("supertrait", name.line, name.to_string());
        }
        let implementing = implementing
            .iter()
            .filter(|(implemented, _)| *implemented == id);
        let implementing: Vec<_> = implementing.map(|(_, definition)| *definition).collect();
        let methods = source_of_trait.functions.iter().map(|function| {
            let name = method(&implementing, &function.signature.name.text);
            let source = function;
            WrittenMethod { source, name }
        });
        let methods: Vec<WrittenMethod<'_>> = methods.collect();
        let names = methods.iter().map(|method| {
            let line = method.source.signature.name.line;
            (&method.name, line)
        });
        if let Some(repeated) = repeated(names) {
            let construct = "second method of a trait named in Go";
            return Err(repeated.clash(construct, repeated.name.to_string()));
        }
        Ok(WrittenTrait {
            module,
            source: source_of_trait,
            methods,
        })
    });
    traits.collect()
}

pub(super) fn traits<'a>(types: Types<'a>) -> Result<Vec<DeclaredTrait<'a>>, Error> {
    let traits = types.written_traits.iter().map(|written| {
        let module = written.module;
        let types = types.at(module);
        let methods = written
            .methods
            .iter()
            .map(|WrittenMethod { source, name }| {
                let (signature, body) = (&source.signature, &source.body);
                let unsupported = |construct, name: &syntax::Name| {
                    let line = name.line;
                    let name = name.text.clone();
                    let reason = Reason::Meaning { construct, name };
                    Error { line, reason }
                };
                let construct = "trait function without self";
                let receiver = source.receiver;
                let receiver = receiver.ok_or_else(|| unsupported(construct, &signature.name))?;
                if let Some(parameter) = signature.generics.parameters.first() {
                    let construct = "type parameter of a trait function";
                    return Err(unsupported(construct, &parameter.name));
                }
                Ok(DeclaredMethod {
                    source: Source {
                        module,
                        signature,
                        body,
                    },
                    receiver,
                    name: name.clone(),
                    signature: Signature::new(types, signature)?,
                })
            });
        Ok(DeclaredTrait {
            module,
            source: written.source,
            methods: methods.collect::<Result<_, _>>()?,
        })
    });
    traits.collect()
}

pub(super) fn functions<'a>(
    types: Types<'_>,
    declarations: &[Declaration<'_>],
    traits: &[DeclaredTrait<'a>],
    source: &AllItems<'a>,
) -> Result<Vec<(Source<'a>, Associated)>, Error> {
    let implementations = source.implementations.iter();
    let implementations = implementations.filter(|(module, implementation)| {
        let types = types.at(*module);
        converted(types, implementation).is_none()
    });
    let functions = implementations.map(|&(module, implementation)| {
        let types = types.at(module);
        let unsupported = |construct, name: &syntax::QualifiedName| {
            let line = name.line;
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let implemented = implementation.implemented.as_ref();
        let implemented = implemented.map(|syntax::NamedType { name, arguments }| {
            match (types.item(name), arguments.as_slice()) {
                (NamedItem::Trait(id), []) => Ok(id),
                _ => Err(unsupported("impl of", name)),
            }
        });
        let implemented = implemented.transpose()?;
        let methods = implemented
            .into_iter()
            .flat_map(|TraitId(id)| &traits[id].methods);
        let parameters = generics::parameters(types, bounds(&[&implementation.generics])?, &[])?;
        let typed = Types {
            parameters: &parameters,
            ..types
        };
        let syntax::NamedType { name, arguments } = &implementation.of;
        let of = value_type(typed, name, arguments)?;
        let Some(Type::Defined(ty, arguments)) = of else {
            return Err(unsupported("impl block for", name));
        };
        let own = Some(Own {
            ty,
            arguments: &arguments,
        });
        let types = Types { own, ..types };
        let declaration = &declarations[ty.0];

        let names = methods.clone().map(|method| {
            let rust_name = method.source.signature.name.text.as_str();
            (rust_name, &method.name)
        });
        let names: HashMap<&str, &ExportedName> = names.collect();
        let written = implementation.functions.iter().map(|function| {
            let (signature, body) = (&function.signature, &function.body);
            let source = Source {
                module,
                signature,
                body,
            };
            (function.receiver, source)
        });
        let replaced = implementation.functions.iter();
        let replaced = replaced.map(|function| function.signature.name.text.as_str());
        let replaced: HashSet<&str> = replaced.collect();
        let provided = methods.filter_map(|method| {
            let Source {
                module,
                signature,
                body,
            } = method.source;
            let body = body.as_ref()?;
            let is_replaced = replaced.contains(signature.name.text.as_str());
            let source = Source {
                module,
                signature,
                body,
            };
            (!is_replaced).then_some((Some(method.receiver), source))
        });
        let functions = written.chain(provided).map(|(receiver, source)| {
            let rust_name = source.signature.name.text.as_str();
            let generics = [&implementation.generics, &source.signature.generics];
            let (parameters, signature) =
                Signature::generic(types, declarations, &generics, &source)?;
            let position = declaration.receiver_position(&arguments, &parameters);
            let owner = Owner {
                implemented,
                ty,
                parameters: implementation.generics.parameters.len(),
                arguments: arguments.clone(),
                receiver: receiver.map(|receiver| (receiver, position)),
            };
            let name = match (owner.receiver, names.get(rust_name)) {
                (None | Some((_, Position::FirstParameter)), _) => {
                    ExportedName::inside(&declaration.rust_name.text, rust_name)
                }
                (Some((_, Position::BeforeName)), Some(name)) => (*name).clone(),
                (Some((_, Position::BeforeName)), None) => {
                    method(&[types.definitions[ty.0].1], rust_name)
                }
            };
            let function = move |id| DeclaredFunction {
                module,
                id,
                name,
                parameters,
                signature,
            };
            Ok((source, owner, function))
        });
        functions.collect::<Result<Vec<_>, _>>()
    });
    let functions = functions.collect::<Result<Vec<_>, _>>()?;
    let functions = functions.into_iter().flatten().zip((0..).map(FunctionId));
    let functions = functions.map(|((source, owner, function), id)| {
        let function = function(id);
        let associated = Associated { owner, function };
        (source, associated)
    });
    Ok(functions.collect())
}

pub(super) fn conversions<'a>(
    types: Types<'_>,
    declarations: &[Declaration<'_>],
    FunctionId(first): FunctionId,
    source: &AllItems<'a>,
) -> Result<Vec<Conversion<'a>>, Error> {
    let implementations = source.implementations.iter();
    let implementations = implementations.filter_map(|&(module, implementation)| {
        let types = types.at(module);
        let from = converted(types, implementation)?;
        Some((types, from, implementation))
    });
    let functions = implementations.flat_map(|(types, from, implementation)| {
        let functions = implementation.functions.iter();
        functions.map(move |function| (types, from, implementation, function))
    });
    let conversions = functions.zip((first..).map(FunctionId));
    let conversions = conversions.map(|((types, from, implementation, function), id)| {
        if let Some(parameter) = implementation.generics.parameters.first() {
            let construct = "type parameter of an impl of From";
            let line = parameter.name.line;
            let name = parameter.name.text.clone();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        let syntax::NamedType { name, arguments } = &implementation.of;
        let (NamedItem::Defined(into), []) = (types.item(name), arguments.as_slice()) else {
            let construct = "impl block for";
            let line = name.line;
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        };
        let own = Some(Own {
            ty: into,
            arguments: &[],
        });
        let types = Types { own, ..types };
        let (signature, body) = (&function.signature, &function.body);
        let source = Source {
            module: types.module,
            signature,
            body,
        };
        let rust_name = &declarations[into.0].rust_name.text;
        let name = ExportedName::inside(rust_name, &format!("from_{}", words(from)));
        let generics = [&implementation.generics, &signature.generics];
        let (parameters, signature) = Signature::generic(types, declarations, &generics, &source)?;
        Ok(Conversion {
            source,
            from: without_mutable((from.line(), "From"), ty(types, from)?)?,
            into,
            function: DeclaredFunction {
                module: types.module,
                id,
                name,
                parameters,
                signature,
            },
        })
    });
    conversions.collect()
}

fn converted<'a>(
    types: Types<'_>,
    implementation: &'a syntax::Implementation,
) -> Option<&'a syntax::Type> {
    let syntax::NamedType { name, arguments } = implementation.implemented.as_ref()?;
    match (types.item(name), arguments.as_slice()) {
        (NamedItem::Library(name), [from])
            if ["From", "std::convert::From"].contains(&name.as_str()) =>
        {
            Some(from)
        }
        _ => None,
    }
}

fn words(ty: &syntax::Type) -> String {
    match ty {
        syntax::Type::Value(named) | syntax::Type::Reference(named) => {
            let arguments = named.arguments.iter().map(words);
            let words = std::iter::once(named.name.name.clone()).chain(arguments);
            words.collect::<Vec<_>>().join("_")
        }
        syntax::Type::Slice { element, .. } => format!("slice_{}", words(element)),
        syntax::Type::MutableReference { to, .. } => words(to),
        syntax::Type::Object(object) | syntax::Type::ReferenceToObject(object) => {
            object.of.name.name.clone()
        }
        syntax::Type::Unit { .. } | syntax::Type::ReferenceToUnit { .. } => "tuple".to_string(),
        syntax::Type::Tuple { parts, .. } | syntax::Type::ReferenceToTuple { parts, .. } => {
            let parts = parts.iter().map(words);
            let words = std::iter::once("tuple".to_string()).chain(parts);
            words.collect::<Vec<_>>().join("_")
        }
    }
}

fn method(definitions: &[&syntax::Definition], rust_name: &str) -> ExportedName {
    let name = ExportedName::from(rust_name);
    let mut fields = definitions.iter().flat_map(|definition| {
        let fields: Vec<ExportedName> = match &definition.content {
            syntax::Content::Struct(syntax::Fields::Named(fields)) => {
                let names = fields.iter().map(|field| field.name.text.as_str());
                names.map(ExportedName::from).collect()
            }
            syntax::Content::Struct(syntax::Fields::Tuple(types)) => {
                (0..types.len()).map(ExportedName::unnamed).collect()
            }
            syntax::Content::Struct(syntax::Fields::Unit) | syntax::Content::Enum(_) => Vec::new(),
        };
        fields
    });
    match fields.any(|field| field == name) {
        true => name.getter(),
        false => name,
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::program::{Callee, Invoked, Kind, LocalId, Position, Receiver};
    use crate::resolve::resolve;

    #[test]
    fn when_functions_with_each_kind_of_type_then_returns_their_go_names() {
        let cases = [
            ("struct S { b: u8 }", "fn f() {}", "SF", None),
            (
                "struct S { b: u8 }",
                "fn f(&self) {}",
                "F",
                Some(Position::BeforeName),
            ),
            (
                "struct S { b: u8 }",
                "fn b(&self) {}",
                "GetB",
                Some(Position::BeforeName),
            ),
            ("struct S { b: u8 }", "fn b() {}", "SB", None),
            (
                "struct S(u8, u8);",
                "fn field1(&self) {}",
                "GetField1",
                Some(Position::BeforeName),
            ),
            (
                "struct S(u8, u8);",
                "fn field2(&self) {}",
                "Field2",
                Some(Position::BeforeName),
            ),
            (
                "struct S;",
                "fn field0(&self) {}",
                "Field0",
                Some(Position::BeforeName),
            ),
            (
                "enum S { B }",
                "fn f(self) {}",
                "F",
                Some(Position::BeforeName),
            ),
            ("enum S { B }", "fn f() {}", "SF", None),
            (
                "enum S { B(u8) }",
                "fn f(self) {}",
                "SF",
                Some(Position::FirstParameter),
            ),
        ];
        for (definition, function, name, position) in cases {
            let source = format!("{definition} impl S {{ {function} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let functions = program.functions.iter();
            let functions = functions.map(|function| (&function.name, function.receiver));
            let functions: Vec<_> = functions.collect();
            let receiver = position.map(|position| Receiver {
                local: LocalId(0),
                position,
            });
            let expected = [(&ExportedName::from(name), receiver)];
            assert_eq!(functions, expected, "{source}");
        }
    }

    #[test]
    fn when_functions_with_same_go_name_then_returns_the_line_of_both() {
        let of_type = "second field or method named in Go";
        let of_trait = "second method of a trait named in Go";
        let item = "second item named in Go";
        let cases = [
            ("trait T { fn x_y(&self);\nfn xY(&self); }", of_trait, "XY"),
            (
                "trait T { fn b(&self);\nfn get_b(&self); } impl T for S {}",
                of_trait,
                "GetB",
            ),
            ("trait T {}\nstruct T {}", item, "T"),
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
            (
                "trait T { fn f(&self); } impl T for S { fn f(&self) {} } impl S {\nfn f(&self) {} }",
                of_type,
                "F",
            ),
            ("impl S { fn f() {}\nfn F() {} }", item, "SF"),
            ("struct SF {}\nimpl S { fn f() {} }", item, "SF"),
            ("impl E { fn f(&self) {} }\nstruct EF {}", item, "EF"),
            ("\nimpl E { fn a() {} }", item, "EA"),
        ];
        for (items, construct, name) in cases {
            let source = format!("struct S {{ b: u8 }} enum E {{ A(u8) }} {items}");
            let name = name.to_string();
            let reason = Reason::Clash {
                construct,
                name,
                first: 1,
            };
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn when_functions_with_trait_then_returns_its_own_ones_unless_they_are_replaced() {
        let cases = [
            ("impl T for S {}", vec!["F", "GetB"]),
            ("impl T for S { fn f(&self) {} }", vec!["F", "GetB"]),
            ("impl T for E {}", vec!["F", "GetB"]),
            ("impl T for D {}", vec!["DF", "DB"]),
            (
                "impl T for S { fn f(&self) {} } impl S { fn g(&self) {} }",
                vec!["F", "GetB", "G"],
            ),
            (
                "impl T for S {} impl T for D {}",
                vec!["F", "GetB", "DF", "DB"],
            ),
        ];
        for (implementations, expected) in cases {
            let source = format!(
                "struct S {{ b: u8 }} enum E {{ B }} enum D {{ C(u8) }} trait T {{ fn f(&self) {{}} fn b(&self) {{}} }}
                impl T for S {{}} {implementations}"
            );
            let source = match implementations.contains("T for S") {
                true => source.replacen("impl T for S {}", "", 1),
                false => source,
            };
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let names = program
                .functions
                .iter()
                .map(|function| function.name.to_string());
            let names: Vec<String> = names.collect();
            let from = names.len() - expected.len();
            assert_eq!(names[from..], expected[..], "{source}");
        }
    }

    #[test]
    fn when_traits_with_unsupported_form_then_returns_it_with_its_line() {
        let cases = [
            ("trait T:\nU {} trait U {}", "supertrait", "U"),
            ("trait T {\nfn f(); }", "trait function without self", "f"),
            ("trait T { fn f(&self,\na: Self); }", "type", "Self"),
            ("trait T { fn f(&self) ->\nV; }", "type", "V"),
            ("impl\nT for S {}", "impl of", "T"),
            (
                "impl From<u8> for\nu8 { fn from(a: u8) -> u8 { a } }",
                "impl block for",
                "u8",
            ),
            ("impl\nFrom for S {}", "impl of", "From"),
            ("trait From {} impl\nFrom<u8> for S {}", "impl of", "From"),
            ("trait T {} impl\nT<u8> for S {}", "impl of", "T"),
            ("trait T {} impl T for\nu8 {}", "impl block for", "u8"),
            ("fn f(\na: &dyn T) {}", "dyn of", "T"),
            ("fn f(\na: Box<dyn T>) {}", "dyn of", "T"),
            ("trait T {} fn f(\na: Rc<dyn T>) {}", "type", "Rc"),
            ("trait T {} fn f(\na: T) {}", "type", "T"),
        ];
        for (items, construct, name) in cases {
            let source = format!("struct S {{}} {items}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn when_functions_with_same_go_name_on_two_types_then_returns_program() {
        let source = "struct S {} enum E { A } impl S { fn f(&self) {} } impl E { fn f(&self) {} }
            fn f() {}";
        assert!(resolve(&parse(0, source).unwrap().items.into()).is_ok());
    }

    #[test]
    fn when_functions_with_from_of_unit_beside_tuples_then_returns_the_call_of_the_one_for_it() {
        let cases = [
            ("()", "SFromTuple"),
            ("(1, true)", "SFromTupleU8Bool"),
            ("(true,)", "SFromTupleBool"),
        ];
        for (argument, name) in cases {
            let source = format!(
                "struct S; impl From<()> for S {{ fn from(a: ()) -> S {{ S }} }}
                impl From<(u8, bool)> for S {{ fn from(a: (u8, bool)) -> S {{ S }} }}
                impl From<(bool,)> for S {{ fn from(a: (bool,)) -> S {{ S }} }}
                fn f() -> S {{ S::from({argument}) }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let body = &program.functions.last().unwrap().body;
            let value = body.value.as_deref().map(|value| &value.kind);
            let expected = Invoked::Plain(ExportedName::from(name));
            assert!(
                matches!(value, Some(Kind::Call(call)) if call.callee == Callee::Function(expected)),
                "{argument}: {program:?}"
            );
        }
    }

    #[test]
    fn when_functions_with_from_of_tuples_then_returns_a_name_with_their_parts() {
        let source = "struct S; impl From<(u8, bool)> for S { fn from(a: (u8, bool)) -> S { S } }
            impl From<&(u8,)> for S { fn from(a: &(u8,)) -> S { S } }
            impl From<&()> for S { fn from(a: &()) -> S { S } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let names = program.functions.iter().map(|function| &function.name);
        let names: Vec<_> = names.collect();
        let expected = ["SFromTupleU8Bool", "SFromTupleU8", "SFromTuple"].map(ExportedName::from);
        assert_eq!(names, expected.iter().collect::<Vec<_>>());
    }

    #[test]
    fn when_functions_with_unsupported_type_then_returns_it_with_its_line() {
        let cases = [
            ("impl\nu8 {}", "impl block for", "u8"),
            ("impl\nS<u8> {}", "number of type arguments for", "S"),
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
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{source}"
            );
        }
    }
}
