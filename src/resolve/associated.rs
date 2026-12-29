use std::collections::{BTreeMap, HashMap, HashSet};

use crate::error::{Error, Reason};
use crate::names::ExportedName;
use crate::program::{FunctionId, ParameterId, Position, TraitId, Type, TypeId};
use crate::resolve::generics::{BoundedParameter, LibraryTrait, bounds, grouped};
use crate::resolve::names::{NamedItem, Names, Namespace};
use crate::resolve::{
    AllItems, Associated, Belonging, Conversion, Declaration, DeclaredFunction, DeclaredMethod,
    DeclaredTrait, Header, Implemented, Implementor, Own, Owner, Signature, Source, Types,
    WrittenImplementation, WrittenMethod, WrittenTrait, generics, repeated, ty, value_type,
    without_mutable,
};
use crate::syntax;

pub(super) fn written<'a>(
    names: &Names<'_>,
    source: &AllItems<'a>,
) -> Result<Vec<WrittenTrait<'a>>, Error> {
    let implementations = source.implementations.iter();
    let implementations = implementations.filter_map(|&(module, implementation)| {
        let item = |named: &syntax::NamedType| {
            names.item(module.into(), Namespace::Types, &named.name.segments())
        };
        let NamedItem::Defined(of) = item(&implementation.of) else {
            return None;
        };
        let Some(implemented) = &implementation.implemented else {
            return Some((of, None, implementation));
        };
        match Implemented::new(&item(implemented), &implemented.arguments)? {
            Implemented::Trait(id) => Some((of, Some(id), implementation)),
            Implemented::Library(_) => Some((of, None, implementation)),
        }
    });
    let implementations: Vec<_> = implementations.collect();
    let named = implementations.iter();
    let named = named.flat_map(|&(of, implemented, implementation)| {
        let functions: Vec<&syntax::Signature> = match implemented {
            None => {
                let functions = implementation.functions.iter();
                functions.map(|function| &function.item.signature).collect()
            }
            Some(TraitId(id)) => {
                let functions = source.traits[id].1.functions.iter();
                functions.map(|function| &function.signature).collect()
            }
        };
        let functions = functions.into_iter();
        functions.map(move |signature| {
            let name = ExportedName::from(signature.name.text.as_str());
            ((of, name), implemented)
        })
    });
    let named = grouped(named);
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
        if let Some(syntax::Bound { name, .. }) = source_of_trait.supertraits.first() {
            return unsupported("supertrait", name.line, name.to_string());
        }
        let implementing = implementations.iter();
        let implementing = implementing.filter(|(_, implemented, _)| *implemented == Some(id));
        let implementing: Vec<TypeId> = implementing.map(|(of, ..)| *of).collect();
        let definitions = implementing.iter().map(|of| source.definitions[of.0].1);
        let definitions: Vec<&syntax::Definition> = definitions.collect();
        let methods = source_of_trait.functions.iter().map(|function| {
            let rust_name = &function.signature.name.text;
            let name = ExportedName::from(rust_name.as_str());
            let mut owners = implementing
                .iter()
                .flat_map(|of| &named[&(*of, name.clone())]);
            let written = match owners.any(|owner| *owner != Some(id)) {
                true => format!("{}_{rust_name}", source_of_trait.name.text),
                false => rust_name.clone(),
            };
            let name = method(&definitions, &written);
            let source = function;
            WrittenMethod {
                source,
                written,
                name,
            }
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
    let traits = types.written_traits.iter().zip((0..).map(TraitId));
    let traits = traits.map(|(written, id)| {
        let module = written.module;
        let types = types.at(module);
        let methods = written
            .methods
            .iter()
            .map(|WrittenMethod { source, name, .. }| {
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
                    header: Header {
                        module,
                        name: name.clone(),
                        parameters: vec![BoundedParameter::itself(id)],
                        signature: Signature::new(types, signature)?,
                    },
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

pub(super) fn implementations<'a>(
    types: Types<'_>,
    source: &AllItems<'a>,
) -> Result<Vec<WrittenImplementation<'a>>, Error> {
    let implementations = source.implementations.iter();
    let implementations = implementations.filter(|(module, implementation)| {
        let types = types.at(*module);
        converted(types, implementation).is_none()
    });
    let implementations = implementations.map(|&(module, source)| {
        let types = types.at(module);
        let unsupported = |construct, name: &syntax::QualifiedName| {
            let line = name.line;
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let implemented = source.implemented.as_ref();
        let implemented = implemented.map(|syntax::NamedType { name, arguments }| {
            let implemented = Implemented::new(&types.item(name), arguments);
            let implemented = implemented.ok_or_else(|| unsupported("impl of", name))?;
            let Implemented::Library(library) = implemented else {
                return Ok(implemented);
            };
            let functions = source.functions.iter();
            let functions = functions.map(|function| &function.item.signature.name);
            let mut others = functions.filter(|function| library.method() != Some(&function.text));
            match others.next() {
                None if library.method().is_some() && source.functions.is_empty() => {
                    Err(unsupported("impl of", name))
                }
                None => Ok(implemented),
                Some(other) => {
                    let construct = "function by hand of a library trait";
                    let (line, name) = (other.line, other.text.clone());
                    let reason = Reason::Meaning { construct, name };
                    Err(Error { line, reason })
                }
            }
        });
        let implemented = implemented.transpose()?;
        let parameters = generics::parameters(types, bounds(&[&source.generics])?, &[])?;
        let types = Types {
            parameters: &parameters,
            ..types
        };
        let syntax::NamedType { name, arguments } = &source.of;
        let Some(Type::Defined(ty, arguments)) = value_type(types, name, arguments)? else {
            return Err(unsupported("impl block for", name));
        };
        Ok(WrittenImplementation {
            module,
            source,
            implemented,
            of: Implementor {
                ty,
                parameters,
                arguments,
            },
        })
    });
    implementations.collect()
}

pub(super) fn by_hand(
    declarations: &[Declaration<'_>],
    implementations: &[WrittenImplementation<'_>],
) -> Result<HashMap<TypeId, BTreeMap<LibraryTrait, Vec<BoundedParameter>>>, Error> {
    let implementations = implementations.iter().filter_map(|implementation| {
        let WrittenImplementation {
            source,
            implemented,
            of,
            ..
        } = implementation;
        let Some(Implemented::Library(library)) = implemented else {
            return None;
        };
        let declared = declarations[of.ty.0].parameters.iter();
        let parameters = declared.zip(&of.arguments).map(|(declared, argument)| {
            let Type::Parameter(id) = argument.as_ref() else {
                return None;
            };
            let parameter = &of.parameters[id.0];
            let has_no_more = parameter.constraint.ability <= declared.constraint.ability
                && parameter.constraint.traits == declared.constraint.traits;
            has_no_more.then(|| parameter.clone())
        });
        let parameters: Option<Vec<BoundedParameter>> = parameters.collect();
        let mentioned = of.arguments.iter().flat_map(|ty| ty.mentioned());
        let mentioned: HashSet<ParameterId> = mentioned.collect();
        let parameters = parameters.filter(|parameters| mentioned.len() == parameters.len());
        Some(match parameters {
            Some(parameters) => Ok((of.ty, (*library, parameters))),
            None => {
                let construct = "impl of a library trait for some instances of";
                let line = source.of.name.line;
                let name = source.of.name.to_string();
                let reason = Reason::Meaning { construct, name };
                Err(Error { line, reason })
            }
        })
    });
    let implementations = implementations.collect::<Result<Vec<_>, _>>()?;
    let by_hand = grouped(implementations).into_iter();
    let by_hand = by_hand.map(|(ty, implemented)| (ty, implemented.into_iter().collect()));
    Ok(by_hand.collect())
}

pub(super) fn functions<'a>(
    types: Types<'_>,
    declarations: &[Declaration<'_>],
    traits: &[DeclaredTrait<'a>],
    implementations: &[WrittenImplementation<'a>],
) -> Result<Vec<(Source<'a>, Associated)>, Error> {
    let functions = implementations.iter().map(|implementation| {
        let WrittenImplementation {
            module,
            source: implementation,
            implemented,
            of,
        } = implementation;
        let module = *module;
        let of_trait = match implemented {
            Some(Implemented::Trait(id)) => Some(*id),
            Some(Implemented::Library(_)) | None => None,
        };
        let Implementor { ty, arguments, .. } = of;
        let own = Some(Own { ty: *ty, arguments });
        let types = Types {
            own,
            ..types.at(module)
        };
        let declaration = &declarations[ty.0];

        let names = of_trait.into_iter();
        let names = names.flat_map(|TraitId(id)| &types.written_traits[id].methods);
        let names = names.map(|method| (method.source.signature.name.text.as_str(), method));
        let names: HashMap<&str, &WrittenMethod<'_>> = names.collect();
        let written = implementation.functions.iter().map(|function| {
            let syntax::Visible {
                visibility,
                item: function,
            } = function;
            let belonging = match implemented {
                Some(Implemented::Trait(id)) => Belonging::Trait(*id),
                Some(Implemented::Library(library)) => Belonging::Library(*library),
                None => Belonging::Type(module, *visibility),
            };
            let (signature, body) = (&function.signature, &function.body);
            let source = Source {
                module,
                signature,
                body,
            };
            (belonging, function.receiver, source, None)
        });
        let replaced = implementation.functions.iter();
        let replaced = replaced.map(|function| function.item.signature.name.text.as_str());
        let replaced: HashSet<&str> = replaced.collect();
        let provided = of_trait.into_iter().flat_map(|id| {
            let methods = traits[id.0].methods.iter();
            methods.map(move |method| (id, method))
        });
        let provided = provided.filter_map(|(id, method)| {
            let source = method.source.provided()?;
            let is_replaced = replaced.contains(source.signature.name.text.as_str());
            let itself = BoundedParameter::itself(id);
            let receiver = Some(method.receiver);
            (!is_replaced).then_some((Belonging::Trait(id), receiver, source, Some(itself)))
        });
        let functions = written
            .chain(provided)
            .map(|(belonging, receiver, source, itself)| {
                let rust_name = source.signature.name.text.as_str();
                let generics = [&implementation.generics, &source.signature.generics];
                let (parameters, signature) =
                    Signature::generic(types, declarations, &generics, &source)?;
                let position = declaration.receiver_position(arguments, &parameters);
                let owner = Owner {
                    belonging,
                    of: of.clone(),
                    receiver: receiver.map(|receiver| (receiver, position)),
                };
                let name = match (owner.receiver, names.get(rust_name)) {
                    (None | Some((_, Position::FirstParameter)), of_trait) => {
                        let written = of_trait.map_or(rust_name, |method| &method.written);
                        ExportedName::inside(&declaration.rust_name.text, written)
                    }
                    (Some((_, Position::BeforeName)), Some(method)) => method.name.clone(),
                    (Some((_, Position::BeforeName)), None) => {
                        method(&[types.definitions[ty.0].1], rust_name)
                    }
                };
                let provided = itself.map(|itself| {
                    let inside = parameters.iter().cloned();
                    inside.chain([itself]).collect()
                });
                let header = Header {
                    module,
                    name,
                    parameters,
                    signature,
                };
                Ok((source, owner, header, provided))
            });
        functions.collect::<Result<Vec<_>, _>>()
    });
    let functions = functions.collect::<Result<Vec<_>, _>>()?;
    let functions = functions.into_iter().flatten().zip((0..).map(FunctionId));
    let functions = functions.map(|((source, owner, header, provided), id)| {
        let function = DeclaredFunction { id, header };
        let associated = Associated {
            owner,
            function,
            provided,
        };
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
        functions.map(move |function| (types, from, implementation, &function.item))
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
            module: types.scope.module,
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
                id,
                header: Header {
                    module: types.scope.module,
                    name,
                    parameters,
                    signature,
                },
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
        (NamedItem::Library(name), [from]) if name == "From" => Some(from),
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
        syntax::Type::Slice { element, .. }
        | syntax::Type::MutableReferenceToSlice { element, .. } => {
            format!("slice_{}", words(element))
        }
        syntax::Type::MutableReference { to, .. } => words(to),
        syntax::Type::Object(object) | syntax::Type::ReferenceToObject(object) => {
            object.of.name.name.clone()
        }
        syntax::Type::Unit { .. } | syntax::Type::ReferenceToUnit { .. } => "tuple".to_string(),
        syntax::Type::Omitted { .. } | syntax::Type::ReferenceToOmitted { .. } => "_".to_string(),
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
    use std::rc::Rc;

    use crate::error::{Error, Reason};
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::program::{
        Call, Callee, Expr, FunctionId, Held, Invoked, Kind, LocalId, ParameterId, Position,
        Receiver, TraitId, Type, TypeId,
    };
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
                "trait T { fn f(&self); } impl T for S { fn f(&self) {} }
                impl S { fn f(&self) {} fn t_f(&self) {} }",
                of_type,
                "TF",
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
    fn when_functions_with_name_in_two_impls_then_returns_those_of_traits_with_the_trait() {
        let cases = [
            (
                "P",
                "impl S { fn f(&self) {} }",
                ["TF", "TF", "F"],
                ["TF", "F"],
            ),
            ("P", "impl S { fn f() {} }", ["TF", "TF", "SF"], ["TF", "F"]),
            (
                "P",
                "impl S { fn F(&self) {} }",
                ["TF", "TF", "F"],
                ["TF", "F"],
            ),
            (
                "P",
                "impl R { fn f(&self) {} }",
                ["F", "F", "F"],
                ["F", "F"],
            ),
            (
                "E",
                "impl E { fn f(&self) {} }",
                ["TF", "ETF", "EF"],
                ["TF", "F"],
            ),
            ("P", "impl U for S {}", ["TF", "TF", "UF"], ["TF", "UF"]),
            ("E", "impl U for E {}", ["TF", "ETF", "EUF"], ["TF", "UF"]),
            ("P", "impl U for R {}", ["F", "F", "F"], ["F", "F"]),
            (
                "P",
                "impl From<u8> for S { fn f(a: u8) -> S { S } }",
                ["F", "F", "SFromU8"],
                ["F", "F"],
            ),
        ];
        for (other, implementation, of_types, of_traits) in cases {
            let source = format!(
                "struct S; struct R; struct P; enum E {{ A(u8) }}
                trait T {{ fn f(&self) {{}} }} trait U {{ fn f(&self) {{}} }}
                impl T for S {{}} impl T for {other} {{}} {implementation}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let functions = program.functions.iter();
            let functions: Vec<_> = functions
                .map(|function| function.name.to_string())
                .collect();
            assert_eq!(functions, of_types, "{source}");
            let methods = program.traits.iter().flat_map(|defined| &defined.methods);
            let methods: Vec<_> = methods.map(|method| method.name.to_string()).collect();
            assert_eq!(methods, of_traits, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_enum_with_fields_as_dyn_then_returns_the_struct_that_holds_it() {
        let held = |ty, by| Held {
            ty: TypeId(ty),
            by: TraitId(by),
        };
        let cases = [
            (
                "fn f(a: E) -> Box<dyn T> { Box::new(a) }",
                vec![(held(0, 0), "EAsT", "Value2")],
            ),
            (
                "fn f(a: E) { let b: &dyn U = &a; }",
                vec![(held(0, 1), "EAsU", "Value")],
            ),
            (
                "fn f(a: G) -> Box<dyn U> { Box::new(a) } fn j(a: E) -> Box<dyn U> { Box::new(a) }
                fn h(a: E) -> Box<dyn U> { Box::new(a) } fn i(a: E) -> Box<dyn T> { Box::new(a) }",
                vec![
                    (held(0, 0), "EAsT", "Value2"),
                    (held(0, 1), "EAsU", "Value"),
                    (held(1, 1), "GAsU", "Value"),
                ],
            ),
            ("fn f(a: S) -> Box<dyn U> { Box::new(a) }", vec![]),
            ("fn f(a: N) -> Box<dyn U> { Box::new(a) }", vec![]),
            ("fn f(a: Box<dyn U>) -> Box<dyn U> { a }", vec![]),
            ("fn f<P: U>(a: P) -> Box<dyn U> { Box::new(a) }", vec![]),
        ];
        for (source, expected) in cases {
            let source = format!(
                "enum E {{ A(u8) }} enum G {{ A(u8) }} struct S; enum N {{ A }}
                trait T {{ fn value(&self); }} trait U {{}}
                impl T for E {{ fn value(&self) {{}} }}
                impl U for E {{}} impl U for G {{}} impl U for S {{}} impl U for N {{}} {source}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let holders = program.holders.iter();
            let holders = holders.map(|holder| {
                (
                    holder.held,
                    holder.name.to_string(),
                    holder.value.to_string(),
                )
            });
            let expected = expected.into_iter();
            let expected =
                expected.map(|(held, name, value)| (held, name.to_string(), value.to_string()));
            assert_eq!(
                holders.collect::<Vec<_>>(),
                expected.collect::<Vec<_>>(),
                "{source}"
            );
        }
    }

    #[test]
    fn when_resolve_with_equal_methods_of_an_enum_as_dyn_then_returns_those_of_the_trait() {
        let source = "enum E { A(u8) } trait T { fn g(&self); fn f(&self) {} } trait U { fn f(&self); }
            impl E { fn g(&self) {} } impl U for E { fn f(&self) {} } impl T for E { fn g(&self) {} }
            fn h(a: E) -> Box<dyn T> { Box::new(a) }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let methods = program.holders.iter().flat_map(|holder| &holder.methods);
        let methods = methods.map(|(name, FunctionId(id))| {
            (name.to_string(), program.functions[*id].name.to_string())
        });
        let expected = [("TG", "ETG"), ("TF", "ETF")];
        let expected = expected.map(|(name, called)| (name.to_string(), called.to_string()));
        assert_eq!(methods.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn when_resolve_with_struct_named_as_the_one_that_holds_an_enum_then_returns_the_line_of_both()
    {
        let source = "struct EAsT;\nenum E { A(u8) } trait T {} impl T for E {}
            fn f(a: E) {\nlet b: &dyn T = &a;\nlet c: &dyn T = &a; }";
        let reason = Reason::Clash {
            construct: "second item named in Go",
            name: "EAsT".to_string(),
            first: 1,
        };
        let expected = Err(Error { line: 4, reason });
        assert_eq!(resolve(&parse(0, source).unwrap().items.into()), expected);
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
    fn when_functions_with_impl_by_hand_then_returns_names_beside_those_of_traits() {
        let cases = [
            ("struct S;", "", vec!["Clone", "Eq"]),
            ("enum S { A }", "", vec!["Clone", "Eq"]),
            ("enum S { A(u8) }", "", vec!["SClone", "SEq"]),
            ("struct S { clone: u8 }", "", vec!["GetClone", "Eq"]),
            (
                "struct S;",
                "trait T { fn clone(&self); } impl T for S { fn clone(&self) {} }",
                vec!["Clone", "Eq", "TClone"],
            ),
            (
                "struct S;",
                "trait T { fn eq(&self); } impl T for S { fn eq(&self) {} }",
                vec!["Clone", "Eq", "TEq"],
            ),
        ];
        for (definition, items, expected) in cases {
            let source = format!(
                "{definition} impl Clone for S {{ fn clone(&self) -> S {{ loop {{}} }} }} impl Eq for S {{}}
                impl std::cmp::PartialEq for S {{ fn eq(&self, a: &Self) -> bool {{ true }} }} {items}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let functions = program.functions.iter();
            let names = functions.map(|function| function.name.to_string());
            assert_eq!(names.collect::<Vec<_>>(), expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_unsupported_impl_by_hand_then_returns_what_with_its_line() {
        let other = "function by hand of a library trait";
        let instances = "impl of a library trait for some instances of";
        let cases = [
            ("impl\nClone for S {}", "impl of", "Clone"),
            ("impl\nPartialEq for S {}", "impl of", "PartialEq"),
            (
                "impl Clone for S { fn clone(&self) -> S { S }\nfn clone_from(&mut self, a: &S) {} }",
                other,
                "clone_from",
            ),
            (
                "impl PartialEq for S {\nfn ne(&self, a: &S) -> bool { true } fn eq(&self, a: &S) -> bool { true } }",
                other,
                "ne",
            ),
            (
                "impl\nPartialEq<u8> for S { fn eq(&self, a: &u8) -> bool { true } }",
                "impl of",
                "PartialEq",
            ),
            ("impl\nHash for S { fn hash(&self) {} }", "impl of", "Hash"),
            (
                "impl Clone for\nP<u8, u8> { fn clone(&self) -> Self { loop {} } }",
                instances,
                "P",
            ),
            (
                "impl<X> Clone for\nP<X, X> { fn clone(&self) -> Self { loop {} } }",
                instances,
                "P",
            ),
            (
                "impl<X: Ord, Y> Clone for\nP<X, Y> { fn clone(&self) -> Self { loop {} } }",
                instances,
                "P",
            ),
            (
                "trait T {} impl<X: T, Y> Copy for\nP<X, Y> {}",
                instances,
                "P",
            ),
            (
                "impl<X: Clone, Y> PartialEq for P<X, Y> {\nfn eq(&self, a: &Self) -> bool { self.x.clone(); true } }",
                "clone in a trait function of",
                "X",
            ),
            (
                "impl<X: Clone, Y> Clone for P<X, Y> { fn clone(&self) -> Self { loop {} } }
                fn f(a: P<S, u8>, b: P<u8, S>) { b.clone();\na.clone(); }",
                "clone of",
                "S",
            ),
            (
                "impl Clone for S { fn clone(&self) -> S { S } } fn f(\na: HashMap<S, u8>) {}",
                "key of a HashMap or HashSet",
                "S",
            ),
            (
                "impl PartialEq for S { fn eq(&self, a: &S) -> bool { true } } fn f(\na: HashMap<S, u8>) {}",
                "key of a HashMap or HashSet",
                "S",
            ),
        ];
        for (items, construct, name) in cases {
            let source = format!(
                "use std::collections::HashMap; struct S; struct P<X, Y> {{ x: X, y: Y }} {items}"
            );
            let line = source.lines().count();
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line, reason }), "{source}");
        }
    }

    #[test]
    fn when_traits_with_unsupported_form_then_returns_it_with_its_line() {
        let cases = [
            ("trait T:\nU {} trait U {}", "supertrait", "U"),
            (
                "trait T<'a>: 'a +\nU<'a> {} trait U<'a> {}",
                "supertrait",
                "U",
            ),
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
    fn when_functions_with_call_on_self_in_a_provided_one_then_returns_the_function_of_the_type() {
        let plain = |name| Invoked::Plain(ExportedName::from(name));
        let generic = || Invoked::Generic {
            function: FunctionId(0),
            type_arguments: vec![Type::Parameter(ParameterId(0))],
        };
        let cases = [
            ("S", "S", plain("F"), Position::BeforeName),
            ("E", "E", plain("EF"), Position::FirstParameter),
            ("<U> G", "G<U>", generic(), Position::BeforeName),
            ("<U> D", "D<U>", generic(), Position::FirstParameter),
        ];
        for (declared, ty, invoked, position) in cases {
            let (parameters, name) = declared.split_once(' ').unwrap_or(("", declared));
            let source = format!(
                "trait T {{ fn f(&self) -> u8; fn g(&self) -> u8 {{ self.f() }} }}
                struct S; enum E {{ A(u8) }} struct G<U> {{ a: U }} enum D<U> {{ A(U) }}
                impl{parameters} T for {ty} {{ fn f(&self) -> u8 {{ 1 }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let definitions = program.definitions.iter();
            let names: Vec<_> = definitions.map(|definition| &definition.name).collect();
            let id = names.iter().position(|of| **of == ExportedName::from(name));
            let arguments = match parameters {
                "" => Vec::new(),
                _ => vec![Rc::new(Type::Parameter(ParameterId(0)))],
            };
            let owner = Type::Defined(TypeId(id.unwrap()), arguments);
            let itself = Expr {
                ty: Type::Reference(Rc::new(owner)),
                kind: Kind::Local(LocalId(0)),
            };
            let expected = match position {
                Position::BeforeName => Call {
                    callee: Callee::Method {
                        receiver: Box::new(itself),
                        method: invoked,
                    },
                    arguments: Vec::new(),
                },
                Position::FirstParameter => Call {
                    callee: Callee::Function(invoked),
                    arguments: vec![itself],
                },
            };
            let value = program.functions[1].body.value.as_deref();
            let kind = value.map(|value| &value.kind);
            assert_eq!(kind, Some(&Kind::Call(expected)), "{source}");
        }
    }

    #[test]
    fn when_functions_with_unsupported_form_in_a_provided_one_then_returns_it_with_its_line() {
        let implementations = [
            "",
            "impl T for S { fn g(&self) -> u8 { 1 } }",
            "impl T for S {}",
            "impl T for E {}",
            "impl T for P<bool> {}",
        ];
        let cases = [
            (
                "(1u8)\n.rotate_left(1)",
                "method of an integer",
                "rotate_left",
            ),
            ("self\n.h()", "method of a type parameter", "h"),
            ("self\n.clone(); 1", "clone of", "Self"),
        ];
        for implementation in implementations {
            for (body, construct, name) in cases {
                let source = format!(
                    "#[derive(Clone)] struct S; #[derive(Clone)] enum E {{ A(u8) }}
                    #[derive(Clone)] struct P<U> {{ a: U }} impl S {{ fn h(&self) -> u8 {{ 1 }} }}
                    trait T {{ fn g(&self) -> u8 {{ {body} }} }}
                    {implementation}"
                );
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                let expected = Err(Error { line: 4, reason });
                assert_eq!(
                    resolve(&parse(0, &source).unwrap().items.into()),
                    expected,
                    "{source}"
                );
            }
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
                "struct S; impl From<()> for S {{ fn from(a: ()) -> S {{ Self::from((true,)) }} }}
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
