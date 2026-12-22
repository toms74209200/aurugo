mod inference;
mod library;
mod unknowns;

use std::collections::HashMap;
use std::rc::Rc;

use crate::error::{Error, Reason};
use crate::names::ExportedName;
use crate::primitive::Integer;
use crate::program::{Content, Definition, Program, Type, TypeId};
use crate::syntax;

struct Items<'a> {
    types: HashMap<&'a str, TypeId>,
    declarations: &'a [Declaration<'a>],
    variants: HashMap<(&'a str, &'a str), (TypeId, Variant<'a>)>,
    functions: HashMap<&'a str, &'a Signature>,
}

struct Declaration<'a> {
    rust_name: &'a syntax::Name,
    name: ExportedName,
    inside: Inside<'a>,
    equality: DerivedEquality,
}

enum Inside<'a> {
    Struct(Vec<Field>),
    Units(Vec<(&'a str, ExportedName)>),
    Variants(Vec<(&'a str, ExportedName, Vec<Field>)>),
}

struct Field {
    rust_name: String,
    name: ExportedName,
    ty: Type,
}

#[derive(Clone, Copy)]
enum Variant<'a> {
    Unit(&'a ExportedName),
    WithFields(&'a ExportedName, &'a [Field]),
}

enum DerivedEquality {
    Missing,
    Present,
}

struct Signature {
    name: ExportedName,
    parameters: Vec<Type>,
    result: Type,
}

pub(crate) fn resolve(source: &syntax::File) -> Result<Program, Error> {
    let written = source.definitions.iter().map(|definition| &definition.name);
    let types = (0..).map(TypeId);
    let types = written.clone().map(|name| name.text.as_str()).zip(types);
    let types: HashMap<&str, TypeId> = types.collect();
    let written = written.chain(source.functions.iter().map(|function| &function.name));
    let written = written.map(|name| (ExportedName::from(name.text.as_str()), name.line));
    let variants = source.definitions.iter().flat_map(|definition| {
        let variants = variants_of(definition).iter().map(|variant| &variant.name);
        variants.map(|variant| {
            let name = ExportedName::of_variant(&definition.name.text, &variant.text);
            (name, variant.line)
        })
    });
    distinct(written.chain(variants), "second item named in Go")?;

    let declarations = source.definitions.iter();
    let declarations = declarations
        .map(|definition| {
            let equality = equality(&definition.derives)?;
            let inside = match &definition.content {
                syntax::Content::Struct(written) => Inside::Struct(named(&types, written)?),
                syntax::Content::Enum(variants) => {
                    let variants = variants.iter().map(|variant| {
                        let rust_name = variant.name.text.as_str();
                        let name = ExportedName::of_variant(&definition.name.text, rust_name);
                        let fields = match &variant.fields {
                            syntax::Fields::Unit => Vec::new(),
                            syntax::Fields::Tuple(written) => positional(&types, written)?,
                            syntax::Fields::Named(written) => named(&types, written)?,
                        };
                        Ok((rust_name, name, fields))
                    });
                    let variants: Vec<_> = variants.collect::<Result<_, _>>()?;
                    match variants.iter().all(|(_, _, fields)| fields.is_empty()) {
                        true => {
                            let units = variants.into_iter();
                            Inside::Units(
                                units
                                    .map(|(rust_name, name, _)| (rust_name, name))
                                    .collect(),
                            )
                        }
                        false => Inside::Variants(variants),
                    }
                }
            };
            Ok(Declaration {
                rust_name: &definition.name,
                name: ExportedName::from(definition.name.text.as_str()),
                inside,
                equality,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let ids = (0..declarations.len()).map(TypeId);
    let ends = ids
        .into_iter()
        .try_fold(HashMap::new(), |known, id| ending(&declarations, known, id));
    ends.map_err(|EndlessStruct(name)| Error {
        line: name.line,
        reason: Reason::Meaning {
            construct: "struct that contains itself",
            name: name.text.clone(),
        },
    })?;
    let variants = declarations.iter().zip(0..).flat_map(|(declaration, id)| {
        let variants: Vec<(&str, Variant<'_>)> = match &declaration.inside {
            Inside::Struct(_) => Vec::new(),
            Inside::Units(units) => {
                let units = units.iter();
                units
                    .map(|(rust_name, name)| (*rust_name, Variant::Unit(name)))
                    .collect()
            }
            Inside::Variants(variants) => {
                let variants = variants.iter();
                variants
                    .map(|(rust_name, name, fields)| {
                        (*rust_name, Variant::WithFields(name, fields))
                    })
                    .collect()
            }
        };
        let of_enum = declaration.rust_name.text.as_str();
        let variants = variants.into_iter();
        variants.map(move |(rust_name, variant)| ((of_enum, rust_name), (TypeId(id), variant)))
    });
    let variants = variants.collect();

    let signatures = source.functions.iter();
    let signatures = signatures
        .map(|function| {
            let parameters = function.parameters.iter();
            let parameters = parameters.map(|parameter| ty(&types, &parameter.ty));
            Ok(Signature {
                name: ExportedName::from(function.name.text.as_str()),
                parameters: parameters.collect::<Result<_, _>>()?,
                result: ty(&types, &function.result)?,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

    let rust_names = source.functions.iter();
    let rust_names = rust_names.map(|function| function.name.text.as_str());
    let items = Items {
        types,
        declarations: &declarations,
        variants,
        functions: rust_names.zip(&signatures).collect(),
    };
    let functions = source.functions.iter().zip(&signatures);
    let functions = functions
        .map(|(function, signature)| inference::function(&items, signature, function))
        .collect::<Result<_, _>>()?;
    let definitions = declarations.into_iter().map(|declaration| {
        let fields = |fields: Vec<Field>| {
            let fields = fields.into_iter();
            fields.map(|field| (field.name, field.ty)).collect()
        };
        let content = match declaration.inside {
            Inside::Struct(inside) => Content::Struct(fields(inside)),
            Inside::Units(units) => {
                Content::Units(units.into_iter().map(|(_, name)| name).collect())
            }
            Inside::Variants(variants) => {
                let variants = variants.into_iter();
                let variants = variants.map(|(_, name, inside)| (name, fields(inside)));
                Content::Variants(variants.collect())
            }
        };
        let name = declaration.name;
        Definition { name, content }
    });
    Ok(Program {
        definitions: definitions.collect(),
        functions,
    })
}

fn variants_of(definition: &syntax::Definition) -> &[syntax::Variant] {
    match &definition.content {
        syntax::Content::Struct(_) => &[],
        syntax::Content::Enum(variants) => variants,
    }
}

fn named(types: &HashMap<&str, TypeId>, written: &[syntax::Field]) -> Result<Vec<Field>, Error> {
    let names = written.iter().map(|field| &field.name);
    let names = names.map(|name| (ExportedName::from(name.text.as_str()), name.line));
    distinct(names, "second field named in Go")?;
    let fields = written.iter().map(|field| {
        Ok(Field {
            rust_name: field.name.text.clone(),
            name: ExportedName::from(field.name.text.as_str()),
            ty: ty(types, &field.ty)?,
        })
    });
    fields.collect()
}

fn positional(
    types: &HashMap<&str, TypeId>,
    written: &[syntax::Type],
) -> Result<Vec<Field>, Error> {
    let fields = written.iter().enumerate().map(|(position, written)| {
        Ok(Field {
            rust_name: position.to_string(),
            name: ExportedName::from(format!("field{position}").as_str()),
            ty: ty(types, written)?,
        })
    });
    fields.collect()
}

fn distinct(
    mut names: impl Iterator<Item = (ExportedName, usize)>,
    construct: &'static str,
) -> Result<(), Error> {
    let taken = names.try_fold(HashMap::new(), |mut taken, (name, line)| {
        match taken.get(&name).copied() {
            None => {
                taken.insert(name, line);
                Ok(taken)
            }
            Some(other) => Err(Error {
                line: line.max(other),
                reason: Reason::Meaning {
                    construct,
                    name: name.to_string(),
                },
            }),
        }
    });
    taken.map(|_: HashMap<ExportedName, usize>| ())
}

fn equality(derives: &[syntax::Name]) -> Result<DerivedEquality, Error> {
    derives
        .iter()
        .try_fold(DerivedEquality::Missing, |equality, derive| {
            match derive.text.as_str() {
                "PartialEq" => Ok(DerivedEquality::Present),
                "Clone" | "Copy" | "Debug" | "Default" | "Eq" | "Hash" | "Ord" | "PartialOrd" => {
                    Ok(equality)
                }
                _ => Err(Error {
                    line: derive.line,
                    reason: Reason::Meaning {
                        construct: "derive of",
                        name: derive.text.clone(),
                    },
                }),
            }
        })
}

enum Progress {
    Entered,
    Ends,
}

struct EndlessStruct<'a>(&'a syntax::Name);

fn ending<'a>(
    declarations: &[Declaration<'a>],
    mut known: HashMap<TypeId, Progress>,
    id: TypeId,
) -> Result<HashMap<TypeId, Progress>, EndlessStruct<'a>> {
    let declaration = &declarations[id.0];
    let Inside::Struct(fields) = &declaration.inside else {
        return Ok(known);
    };
    match known.get(&id) {
        Some(Progress::Ends) => return Ok(known),
        Some(Progress::Entered) => return Err(EndlessStruct(declaration.rust_name)),
        None => known.insert(id, Progress::Entered),
    };
    let types = fields.iter().map(|field| contained(&field.ty));
    let mut known = types.into_iter().try_fold(known, |known, ty| match ty {
        Some(inside) => ending(declarations, known, inside),
        None => Ok(known),
    })?;
    known.insert(id, Progress::Ends);
    Ok(known)
}

fn contained(ty: &Type) -> Option<TypeId> {
    match ty {
        Type::Defined(id) => Some(*id),
        Type::Reference(to) => contained(to),
        Type::Bool | Type::Integer(_) | Type::Str | Type::String => None,
    }
}

fn ty(types: &HashMap<&str, TypeId>, written: &syntax::Type) -> Result<Type, Error> {
    let (found, construct, name, arguments) = match written {
        syntax::Type::Value(syntax::NamedType { name, arguments }) => {
            let text = name.text.as_str();
            let found = match (types.get(text), text) {
                (Some(id), _) => Some(Type::Defined(*id)),
                (None, "bool") => Some(Type::Bool),
                (None, "String") => Some(Type::String),
                (None, text) => integer(text).map(Type::Integer),
            };
            (found, "type", name, arguments)
        }
        syntax::Type::Reference(syntax::NamedType { name, arguments }) => {
            let text = name.text.as_str();
            let found = match (types.get(text), text) {
                (Some(id), _) => Some(Type::Reference(Rc::new(Type::Defined(*id)))),
                (None, "str") => Some(Type::Str),
                (None, "String") => Some(Type::Reference(Rc::new(Type::String))),
                _ => None,
            };
            (found, "reference to", name, arguments)
        }
    };
    let construct = match (found, arguments.as_slice()) {
        (Some(found), []) => return Ok(found),
        (Some(_), _) => "number of type arguments for",
        (None, _) => construct,
    };
    Err(Error {
        line: name.line,
        reason: Reason::Meaning {
            construct,
            name: name.text.clone(),
        },
    })
}

fn integer(name: &str) -> Option<Integer> {
    match name {
        "i8" => Some(Integer::I8),
        "i16" => Some(Integer::I16),
        "i32" => Some(Integer::I32),
        "i64" => Some(Integer::I64),
        "isize" => Some(Integer::Isize),
        "u8" => Some(Integer::U8),
        "u16" => Some(Integer::U16),
        "u32" => Some(Integer::U32),
        "u64" => Some(Integer::U64),
        "usize" => Some(Integer::Usize),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;
    use crate::primitive::{Arithmetic, Equality, Logical, Operator, Ordering, Sign};
    use crate::program::{Block, Expr, Function, Kind, Let, Local, LocalId, StrMethod, Usage};

    #[test]
    fn when_resolve_with_each_type_then_returns_its_type() {
        let cases = [
            ("bool", Type::Bool),
            ("i8", Type::Integer(Integer::I8)),
            ("i16", Type::Integer(Integer::I16)),
            ("i32", Type::Integer(Integer::I32)),
            ("i64", Type::Integer(Integer::I64)),
            ("isize", Type::Integer(Integer::Isize)),
            ("u8", Type::Integer(Integer::U8)),
            ("u16", Type::Integer(Integer::U16)),
            ("u32", Type::Integer(Integer::U32)),
            ("u64", Type::Integer(Integer::U64)),
            ("usize", Type::Integer(Integer::Usize)),
            ("String", Type::String),
            ("&str", Type::Str),
            ("&String", Type::Reference(Rc::new(Type::String))),
        ];
        for (written, ty) in cases {
            let source = format!("fn f(a: {written}) -> {written} {{ a }}");
            let expected = Function {
                name: ExportedName::from("f"),
                parameters: vec![LocalId(0)],
                locals: vec![Local {
                    name: "a".to_string(),
                    ty: ty.clone(),
                    usage: Usage::Read,
                }],
                result: ty.clone(),
                body: Block {
                    lets: vec![],
                    value: Box::new(Expr {
                        ty,
                        kind: Kind::Local(LocalId(0)),
                    }),
                },
            };
            let functions = vec![expected];
            let program = resolve(&parse(&source).unwrap());
            assert_eq!(
                program,
                Ok(Program {
                    definitions: vec![],
                    functions
                }),
                "{written}"
            );
        }
    }

    #[test]
    fn when_resolve_with_structs_then_returns_their_fields_with_types() {
        let source = "struct S { b_c: Inner, a: &'static Inner, r#type: u8 } struct Inner {}";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let inner = TypeId(1);
        let expected = [
            Definition {
                name: ExportedName::from("S"),
                content: Content::Struct(vec![
                    (ExportedName::from("b_c"), Type::Defined(inner)),
                    (
                        ExportedName::from("a"),
                        Type::Reference(Rc::new(Type::Defined(inner))),
                    ),
                    (ExportedName::from("type"), Type::Integer(Integer::U8)),
                ]),
            },
            Definition {
                name: ExportedName::from("Inner"),
                content: Content::Struct(vec![]),
            },
        ];
        assert_eq!(program.definitions, expected);
    }

    #[test]
    fn when_resolve_with_enum_then_returns_its_variants_with_named_fields() {
        let source = "enum E { A, B(u8, F), C { b_c: bool } } enum F { A, B(), C {} } enum G {}";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let name = |text: &str| ExportedName::from(text);
        let variants = vec![
            (name("EA"), vec![]),
            (
                name("EB"),
                vec![
                    (name("Field0"), Type::Integer(Integer::U8)),
                    (name("Field1"), Type::Defined(TypeId(1))),
                ],
            ),
            (name("EC"), vec![(name("BC"), Type::Bool)]),
        ];
        let units = ["FA", "FB", "FC"].map(name).into();
        let contents = [
            ("E", Content::Variants(variants)),
            ("F", Content::Units(units)),
            ("G", Content::Units(vec![])),
        ];
        let expected = contents.map(|(text, content)| Definition {
            name: name(text),
            content,
        });
        assert_eq!(program.definitions, expected);
    }

    #[test]
    fn when_resolve_with_enum_that_contains_itself_then_returns_program() {
        for source in [
            "enum E { A, B(&'static E) }",
            "struct S { e: E } enum E { A, B(&'static S) }",
            "enum E { A, B(&'static S) } struct S { e: E }",
        ] {
            assert!(resolve(&parse(source).unwrap()).is_ok(), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_variants_then_returns_typed_values_in_the_order_written() {
        let u8 = Type::Integer(Integer::U8);
        let integer = |magnitude| Expr {
            ty: u8.clone(),
            kind: Kind::Integer {
                ty: Integer::U8,
                sign: Sign::Positive,
                magnitude,
            },
        };
        let name = |text: &str| ExportedName::from(text);
        let of_fields = |variant: &str, fields| {
            let name = name(variant);
            (Type::Defined(TypeId(0)), Kind::Struct { name, fields })
        };
        let cases = [
            ("E::A", of_fields("EA", vec![])),
            ("E::B(1, 2)", {
                let fields = ["Field0", "Field1"].map(name).into_iter();
                of_fields("EB", fields.zip([integer(1), integer(2)]).collect())
            }),
            ("E::C { b: 1, a: 2 }", {
                let fields = ["B", "A"].map(name).into_iter();
                of_fields("EC", fields.zip([integer(1), integer(2)]).collect())
            }),
            ("E::A {}", of_fields("EA", vec![])),
            ("G::A", {
                (Type::Defined(TypeId(1)), Kind::Unit(name("GA")))
            }),
            ("G::B()", {
                (Type::Defined(TypeId(1)), Kind::Unit(name("GB")))
            }),
        ];
        for (text, (ty, kind)) in cases {
            let source = format!(
                "enum E {{ A, B(u8, u8), C {{ a: u8, b: u8 }} }} enum G {{ A, B() }}
                fn f() -> bool {{ let b = {text}; true }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let init = &program.functions[0].body.lets[0].init;
            assert_eq!(*init, Expr { ty, kind }, "{text}");
        }
    }

    #[test]
    fn when_resolve_with_struct_named_as_a_type_of_rust_then_returns_the_struct() {
        let of_struct = Type::Defined(TypeId(0));
        let reference = Type::Reference(Rc::new(Type::Defined(TypeId(0))));
        let cases = [
            ("u8", "u8", of_struct.clone()),
            ("String", "String", of_struct),
            ("String", "&String", reference.clone()),
            ("str", "&str", reference),
        ];
        for (name, written, ty) in cases {
            let source = format!("fn f(a: {written}) -> {written} {{ a }} struct {name} {{}}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            assert_eq!(program.functions[0].result, ty, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_struct_that_contains_itself_then_returns_it_with_its_line() {
        let cases = [
            ("struct A { a: A }", "A", 1),
            ("struct A { a: &'static A }", "A", 1),
            ("struct A { b: B }\nstruct B { b: B }", "B", 2),
            (
                "struct A { b: B }\nstruct B { a: u8, c: C }\nstruct C { b: B }",
                "B",
                2,
            ),
            (
                "struct A {}\nstruct B { a: A, c: C }\nstruct C { a: A, b: B }",
                "B",
                2,
            ),
        ];
        for (source, name, line) in cases {
            let expected = Error {
                line,
                reason: Reason::Meaning {
                    construct: "struct that contains itself",
                    name: name.to_string(),
                },
            };
            assert_eq!(resolve(&parse(source).unwrap()), Err(expected), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_struct_in_many_places_then_returns_program() {
        let source = "struct A { b: B, c: C, d: B } struct B { c: C } struct C { a: String }";
        assert!(resolve(&parse(source).unwrap()).is_ok());
    }

    #[test]
    fn when_resolve_with_same_go_name_then_returns_the_line_of_the_second() {
        for source in [
            "\nstruct IsLow {}\nfn is_low() -> bool { true }",
            "\nfn is_low() -> bool { true }\nstruct IsLow {}",
        ] {
            let error = resolve(&parse(source).unwrap()).unwrap_err();
            assert_eq!(error.line, 3, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_operators_then_returns_the_operands_they_take() {
        let i8 = Type::Integer(Integer::I8);
        let cases = [
            (
                "true && false",
                Operator::Logical(Logical::And),
                Type::Bool,
                (Kind::Bool(true), Kind::Bool(false)),
            ),
            (
                "false == true",
                Operator::Equality(Equality::Equal),
                Type::Bool,
                (Kind::Bool(false), Kind::Bool(true)),
            ),
            (
                "-1 < 2i8",
                Operator::Ordering(Ordering::Less),
                i8.clone(),
                (
                    Kind::Integer {
                        ty: Integer::I8,
                        sign: Sign::Negative,
                        magnitude: 1,
                    },
                    Kind::Integer {
                        ty: Integer::I8,
                        sign: Sign::Positive,
                        magnitude: 2,
                    },
                ),
            ),
            (
                "0x10i8 != 1_0",
                Operator::Equality(Equality::NotEqual),
                i8,
                (
                    Kind::Integer {
                        ty: Integer::I8,
                        sign: Sign::Positive,
                        magnitude: 16,
                    },
                    Kind::Integer {
                        ty: Integer::I8,
                        sign: Sign::Positive,
                        magnitude: 10,
                    },
                ),
            ),
        ];
        for (body, operator, ty, (left, right)) in cases {
            let source = format!("fn f() -> bool {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let expected = Box::new(Expr {
                ty: Type::Bool,
                kind: Kind::Binary {
                    operator,
                    left: Box::new(Expr {
                        ty: ty.clone(),
                        kind: left,
                    }),
                    right: Box::new(Expr { ty, kind: right }),
                },
            });
            assert_eq!(program.functions[0].body.value, expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_let_of_integer_then_returns_type_from_its_later_use() {
        let source = "fn f(a: i64) -> bool { let b = 1; let c = b; a == c }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let locals = program.functions[0].locals.iter();
        let types: Vec<&Type> = locals.map(|local| &local.ty).collect();
        assert_eq!(types, [&Type::Integer(Integer::I64); 3]);
    }

    #[test]
    fn when_resolve_with_literal_in_let_then_returns_it_with_the_type_of_its_later_use() {
        let source = "fn f(a: i64) -> bool { let b = 1; a == b }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let init = Expr {
            ty: Type::Integer(Integer::I64),
            kind: Kind::Integer {
                ty: Integer::I64,
                sign: Sign::Positive,
                magnitude: 1,
            },
        };
        assert_eq!(program.functions[0].body.lets[0].init, init);
    }

    #[test]
    fn when_resolve_with_call_then_returns_go_name_with_typed_arguments() {
        let source = "fn is_low(a: u8, b: bool) -> bool { !is_low(1, b) }";
        let functions = resolve(&parse(source).unwrap()).unwrap().functions;
        let call = Kind::Call {
            function: ExportedName::from("is_low"),
            arguments: vec![
                Expr {
                    ty: Type::Integer(Integer::U8),
                    kind: Kind::Integer {
                        ty: Integer::U8,
                        sign: Sign::Positive,
                        magnitude: 1,
                    },
                },
                Expr {
                    ty: Type::Bool,
                    kind: Kind::Local(LocalId(1)),
                },
            ],
        };
        let expected = Box::new(Expr {
            ty: Type::Bool,
            kind: Kind::Not(Box::new(Expr {
                ty: Type::Bool,
                kind: call,
            })),
        });
        assert_eq!(functions[0].body.value, expected);
    }

    #[test]
    fn when_resolve_with_shadowed_local_then_returns_innermost() {
        let source = "fn f(a: bool) -> bool { let a = a; if a { let a = false; a } else { a } }";
        let functions = resolve(&parse(source).unwrap()).unwrap().functions;
        let local = |id| Expr {
            ty: Type::Bool,
            kind: Kind::Local(LocalId(id)),
        };
        let then = Block {
            lets: vec![Let {
                local: LocalId(2),
                init: Expr {
                    ty: Type::Bool,
                    kind: Kind::Bool(false),
                },
            }],
            value: Box::new(local(2)),
        };
        let expected = Block {
            lets: vec![Let {
                local: LocalId(1),
                init: local(0),
            }],
            value: Box::new(Expr {
                ty: Type::Bool,
                kind: Kind::If {
                    condition: Box::new(local(1)),
                    then,
                    otherwise: Block {
                        lets: vec![],
                        value: Box::new(local(1)),
                    },
                },
            }),
        };
        assert_eq!(functions[0].body, expected);
    }

    #[test]
    fn when_resolve_with_locals_then_returns_whether_each_is_read() {
        let source = "fn f(a: u8, b: u8) -> bool { let c = a; let d = c; let c = d; true }";
        let functions = resolve(&parse(source).unwrap()).unwrap().functions;
        let usages: Vec<_> = functions[0]
            .locals
            .iter()
            .map(|local| (local.name.as_str(), local.usage))
            .collect();
        let expected = [
            ("a", Usage::Read),
            ("b", Usage::NeverRead),
            ("c", Usage::Read),
            ("d", Usage::Read),
            ("c", Usage::NeverRead),
        ];
        assert_eq!(usages, expected);
    }

    #[test]
    fn when_resolve_with_other_types_than_expected_then_returns_types() {
        let cases = [
            "true",
            "-true",
            "true + true",
            "a + true",
            "a * 1i8",
            "f(true)",
            "f(1i8)",
            "if 1 { 1 } else { 2 }",
            "if true { false } else { 1 }",
            "let b: u8 = 1i8; 1",
            "let b = a && true; 1",
            "let b = true || a; 1",
            "let b = a == true; 1",
            "let b = 1 == true; 1",
            "let b = 1; let c = b == a; let d = b == 1i8; 1",
            "let b = if true { a } else { 1i8 }; 1",
            "let b = { let c = 1i8; c } + a; 1",
        ];
        for body in cases {
            let source = format!("fn f(a: u8) -> u8 {{ {body} }}");
            let expected = Error {
                line: 1,
                reason: Reason::Types,
            };
            assert_eq!(resolve(&parse(&source).unwrap()), Err(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_other_kinds_of_strings_then_returns_types() {
        let cases = [
            "let d: &str = a; true",
            "let d: String = b; true",
            "let d: &String = b; true",
            "let d: String = c; true",
            "let d = if true { a } else { b }; true",
            "let d = if true { c } else { a }; true",
            "g(a)",
            "a == c",
            "c == a",
            "a < b",
            "b < a",
            "*a == a",
            "c < b",
            "b == 1",
            "1 == b",
            "b && true",
            "!b",
            "-a",
            "-b",
            "b + b",
            "a - b",
            "1 + b",
        ];
        for body in cases {
            let source = format!(
                "fn f(a: String, b: &str, c: &String) -> bool {{ {body} }} fn g(a: &str) -> bool {{ true }}"
            );
            let expected = Error {
                line: 1,
                reason: Reason::Types,
            };
            assert_eq!(resolve(&parse(&source).unwrap()), Err(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_strings_that_rust_compares_then_returns_operands_with_their_own_types() {
        let equal = ("==", Operator::Equality(Equality::Equal));
        let less = ("<", Operator::Ordering(Ordering::Less));
        let string = ("String", Type::String);
        let str = ("&str", Type::Str);
        let reference = ("&String", Type::Reference(Rc::new(Type::String)));
        let cases = [
            (equal, string.clone(), string.clone()),
            (equal, string.clone(), str.clone()),
            (equal, str.clone(), string.clone()),
            (equal, str.clone(), str.clone()),
            (equal, str.clone(), reference.clone()),
            (equal, reference.clone(), str.clone()),
            (equal, reference.clone(), reference.clone()),
            (less, string.clone(), string),
            (less, str.clone(), str.clone()),
            (less, str, reference.clone()),
            (less, reference.clone(), reference),
        ];
        for ((symbol, operator), (left, left_type), (right, right_type)) in cases {
            let source = format!("fn f(a: {left}, b: {right}) -> bool {{ a {symbol} b }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let local = |id, ty| {
                let kind = Kind::Local(LocalId(id));
                Box::new(Expr { ty, kind })
            };
            let expected = Kind::Binary {
                operator,
                left: local(0, left_type),
                right: local(1, right_type),
            };
            assert_eq!(program.functions[0].body.value.kind, expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_reference_to_string_where_str_is_expected_then_returns_program() {
        let cases = [
            "a",
            "let c: &str = a; c",
            "g(a)",
            "g(&b)",
            "if true { a } else { a }",
        ];
        for body in cases {
            let source = format!(
                "fn f(a: &String, b: String) -> &str {{ {body} }} fn g(a: &str) -> &str {{ a }}"
            );
            assert!(resolve(&parse(&source).unwrap()).is_ok(), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_let_of_strings_then_returns_type_of_the_variable() {
        let (str, string) = (Type::Str, Type::Reference(Rc::new(Type::String)));
        let cases = [
            (r#"let b = "b";"#, str.clone()),
            ("let b = a;", string.clone()),
            ("let b: &str = a;", str.clone()),
            ("let b = &c;", string.clone()),
            ("let b = c;", Type::String),
            (r#"let b = if true { "b" } else { a };"#, str.clone()),
            (r#"let b = if true { a } else { "b" };"#, str),
            ("let b = if true { a } else { a };", string),
        ];
        for (binding, ty) in cases {
            let source = format!("fn f(a: &String, c: String) -> bool {{ {binding} true }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            assert_eq!(program.functions[0].locals[2].ty, ty, "{binding}");
        }
    }

    #[test]
    fn when_resolve_with_methods_of_strings_then_returns_the_type_of_their_result() {
        let str = Type::Str;
        let string = Type::Reference(Rc::new(Type::String));
        let methods = [
            ("len", StrMethod::Len, Type::Integer(Integer::Usize)),
            ("is_empty", StrMethod::IsEmpty, Type::Bool),
            ("to_string", StrMethod::ToString, Type::String),
        ];
        for (written, of) in [("&str", str), ("String", Type::String), ("&String", string)] {
            for (name, method, ty) in methods.clone() {
                let source = format!("fn f(a: {written}) -> bool {{ let b = a.{name}(); true }}");
                let program = resolve(&parse(&source).unwrap()).unwrap();
                let receiver = Box::new(Expr {
                    ty: of.clone(),
                    kind: Kind::Local(LocalId(0)),
                });
                let kind = Kind::StrMethod { method, receiver };
                let init = &program.functions[0].body.lets[0].init;
                assert_eq!(*init, Expr { ty, kind }, "{source}");
            }
        }
    }

    #[test]
    fn when_resolve_with_other_structs_then_returns_types() {
        let cases = [
            "let c = I { b: 1 }; true",
            "let c = I { b: b }; true",
            "let c = E::B(1); true",
            "let c = E::C { b: 1 }; true",
            "let c: A = E::D; true",
            "e == G::A",
            "let c: B = a; true",
            "let c: A = r; true",
            "let c: &A = a; true",
            "let c: &A = &b; true",
            "let c = if true { a } else { b }; true",
            "a == b",
            "a == r",
            "a < b",
            r#"r == "r""#,
            r#""r" == r"#,
            "a == 1",
            "a && true",
            "!a",
            "!r",
            "-a",
            "a + a",
            "1 + a",
        ];
        for body in cases {
            let source = format!(
                "struct A {{}} struct B {{}} struct I {{ b: bool }}
                #[derive(PartialEq)] enum E {{ B(bool), C {{ b: bool }}, D }} enum G {{ A }}
                fn f(a: A, b: B, r: &A, e: E) -> bool {{ {body} }}"
            );
            let expected = Error {
                line: 3,
                reason: Reason::Types,
            };
            assert_eq!(resolve(&parse(&source).unwrap()), Err(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_each_derive_of_rust_then_returns_program() {
        let source = "#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
            struct S {}";
        assert!(resolve(&parse(source).unwrap()).is_ok());
    }

    #[test]
    fn when_resolve_with_derived_equality_then_returns_comparison_of_structs() {
        let of_struct = Type::Defined(TypeId(0));
        let reference = Type::Reference(Rc::new(Type::Defined(TypeId(0))));
        let cases = [
            ("S", "==", of_struct.clone(), Equality::Equal),
            ("S", "!=", of_struct, Equality::NotEqual),
            ("&S", "==", reference, Equality::Equal),
        ];
        for (written, symbol, ty, equality) in cases {
            let source = format!(
                "#[derive(PartialEq)] struct S {{}} fn f(a: {written}) -> bool {{ a {symbol} a }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let [left, right] = [(); 2].map(|()| {
                let kind = Kind::Local(LocalId(0));
                Box::new(Expr {
                    ty: ty.clone(),
                    kind,
                })
            });
            let expected = Kind::Binary {
                operator: Operator::Equality(equality),
                left,
                right,
            };
            assert_eq!(program.functions[0].body.value.kind, expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_field_then_returns_its_go_name_with_its_type() {
        let [first, second] = [0, 1].map(TypeId);
        let receivers = [
            ("S", Type::Defined(first)),
            ("&S", Type::Reference(Rc::new(Type::Defined(first)))),
        ];
        let fields = [
            ("r#type", "type", Type::Integer(Integer::U8)),
            ("a", "a", Type::Defined(second)),
        ];
        for (written, of) in receivers {
            for (text, name, ty) in fields.clone() {
                let source = format!(
                    "struct S {{ r#type: u8, a: T }} struct T {{}}
                    fn f(s: {written}) -> bool {{ let b = s.{text}; true }}"
                );
                let program = resolve(&parse(&source).unwrap()).unwrap();
                let receiver = Box::new(Expr {
                    ty: of.clone(),
                    kind: Kind::Local(LocalId(0)),
                });
                let field = ExportedName::from(name);
                let kind = Kind::Field { receiver, field };
                let init = &program.functions[0].body.lets[0].init;
                assert_eq!(*init, Expr { ty, kind }, "{source}");
            }
        }
    }

    #[test]
    fn when_resolve_with_literal_next_to_field_then_returns_it_with_the_type_of_the_field() {
        let source = "struct S { a: i64 } fn f(s: S) -> bool { let b = 1; s.a == b }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let ty = &program.functions[0].locals[1].ty;
        assert_eq!(*ty, Type::Integer(Integer::I64));
    }

    #[test]
    fn when_resolve_with_field_of_local_then_returns_the_local_as_read() {
        let source = "struct S { a: bool } fn f(s: S) -> bool { s.a }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        assert_eq!(program.functions[0].locals[0].usage, Usage::Read);
    }

    #[test]
    fn when_resolve_with_struct_literal_then_returns_typed_values_in_the_order_written() {
        let source =
            "struct S { a: i64, r#type: T } struct T {} fn f() -> S { S { r#type: T {}, a: 1 } }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let inner = Expr {
            ty: Type::Defined(TypeId(1)),
            kind: Kind::Struct {
                name: ExportedName::from("T"),
                fields: vec![],
            },
        };
        let one = Expr {
            ty: Type::Integer(Integer::I64),
            kind: Kind::Integer {
                ty: Integer::I64,
                sign: Sign::Positive,
                magnitude: 1,
            },
        };
        let expected = Box::new(Expr {
            ty: Type::Defined(TypeId(0)),
            kind: Kind::Struct {
                name: ExportedName::from("S"),
                fields: vec![
                    (ExportedName::from("type"), inner),
                    (ExportedName::from("a"), one),
                ],
            },
        });
        assert_eq!(program.functions[0].body.value, expected);
    }

    #[test]
    fn when_resolve_with_unsupported_literal_then_returns_the_line_of_its_cause() {
        let cases = [
            ("S {\n a: 1,\n b: 2,\n c: 3 }", "field", "c", 4),
            (
                "S {\n a: 1,\n a: 2,\n b: 3 }",
                "second value for field",
                "a",
                3,
            ),
            ("S {\n b: 1 }", "missing field", "a", 1),
            ("S {}", "missing field", "a", 1),
            ("T {}", "struct", "T", 1),
            ("u8 {}", "struct", "u8", 1),
            ("S { a,\n b }", "name", "b", 2),
        ];
        for (body, construct, name, line) in cases {
            let source = format!("struct S {{ a: u8, b: u8 }} fn f(a: u8) -> S {{ {body} }}");
            let name = name.to_string();
            let expected = Error {
                line,
                reason: Reason::Meaning { construct, name },
            };
            assert_eq!(resolve(&parse(&source).unwrap()), Err(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_field_from_reference_to_string_where_str_is_expected_then_returns_program()
    {
        let source = "struct S { a: &'static str } fn f(a: &'static String) -> S { S { a } }";
        assert!(resolve(&parse(source).unwrap()).is_ok());
    }

    #[test]
    fn when_resolve_with_local_as_value_of_field_then_returns_the_local_as_read() {
        for body in ["S { a: b }", "S { a }"] {
            let source = format!("struct S {{ a: u8 }} fn f(a: u8, b: u8) -> S {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let locals = program.functions[0].locals.iter();
            let read = locals.filter(|local| local.usage == Usage::Read);
            assert_eq!(read.count(), 1, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_borrow_of_struct_then_returns_reference_to_it() {
        let source = "struct S {} fn f(a: S) -> bool { let b = &a; true }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let operand = Box::new(Expr {
            ty: Type::Defined(TypeId(0)),
            kind: Kind::Local(LocalId(0)),
        });
        let expected = Expr {
            ty: Type::Reference(Rc::new(Type::Defined(TypeId(0)))),
            kind: Kind::Borrow(operand),
        };
        assert_eq!(program.functions[0].body.lets[0].init, expected);
    }

    #[test]
    fn when_resolve_with_dereference_then_returns_the_value_behind_the_reference() {
        let cases = [("&String", Type::String), ("&S", Type::Defined(TypeId(0)))];
        for (written, ty) in cases {
            let source = format!("struct S {{}} fn f(a: {written}) -> bool {{ let b = *a; true }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let operand = Box::new(Expr {
                ty: Type::Reference(Rc::new(ty.clone())),
                kind: Kind::Local(LocalId(0)),
            });
            let kind = Kind::Dereference(operand);
            let init = &program.functions[0].body.lets[0].init;
            assert_eq!(*init, Expr { ty, kind }, "{written}");
        }
    }

    #[test]
    fn when_resolve_with_borrow_then_returns_reference_to_the_string() {
        let program = resolve(&parse("fn f(a: String) -> &String { &a }").unwrap()).unwrap();
        let operand = Box::new(Expr {
            ty: Type::String,
            kind: Kind::Local(LocalId(0)),
        });
        let expected = Box::new(Expr {
            ty: Type::Reference(Rc::new(Type::String)),
            kind: Kind::Borrow(operand),
        });
        assert_eq!(program.functions[0].body.value, expected);
    }

    #[test]
    fn when_resolve_with_unsupported_meaning_then_returns_construct() {
        let cases = [
            (
                "fn a_b() -> bool { true } fn aB() -> bool { true }",
                "second item named in Go",
                "AB",
            ),
            ("fn f(a: f64) -> bool { true }", "type", "f64"),
            ("enum E { A_B, AB }", "second item named in Go", "EAB"),
            (
                "enum E { AB } enum EA { B }",
                "second item named in Go",
                "EAB",
            ),
            (
                "enum E { A } fn e_a() -> bool { true }",
                "second item named in Go",
                "EA",
            ),
            (
                "enum E { A { a_b: u8, aB: u8 } }",
                "second field named in Go",
                "AB",
            ),
            ("enum E { A(char) }", "type", "char"),
            ("fn f(a: Vec<u8>) -> bool { true }", "type", "Vec"),
            (
                "fn f(a: u8<u8>) -> bool { true }",
                "number of type arguments for",
                "u8",
            ),
            (
                "struct S {} fn f(a: &S<u8>) -> bool { true }",
                "number of type arguments for",
                "S",
            ),
            ("enum E { A { a: char } }", "type", "char"),
            ("#[derive(Serialize)] enum E {}", "derive of", "Serialize"),
            (
                "enum E { A } fn f(a: E) -> bool { a == a }",
                "equality of",
                "E",
            ),
            (
                "enum E { A } fn f(a: E) -> bool { a.b }",
                "field of an enum",
                "b",
            ),
            (
                "enum E { A(u8) } fn f(a: &E) -> bool { a.b }",
                "field of an enum",
                "b",
            ),
            (
                "enum E { A } fn f(a: E) -> bool { a.b() }",
                "method of an enum",
                "b",
            ),
            (
                "enum E { A(u8) } fn f(a: &E) -> bool { a.b() }",
                "method of an enum",
                "b",
            ),
            ("enum E { A } fn f() -> E { E::B }", "path", "E::B"),
            ("fn f() -> E { E::A }", "type", "E"),
            ("fn f() -> String { String::new() }", "path", "String::new"),
            (
                "enum E { A(u8) } fn f() -> E { E::A }",
                "number of fields for",
                "A",
            ),
            (
                "enum E { A(u8) } fn f() -> E { E::A(1, 2) }",
                "number of fields for",
                "A",
            ),
            (
                "enum E { A { a: u8 } } fn f() -> E { E::A { b: 1 } }",
                "field",
                "b",
            ),
            (
                "enum E { A { a: u8 } } fn f() -> E { E::A {} }",
                "missing field",
                "a",
            ),
            ("enum E { A } fn f() -> E { E {} }", "struct", "E"),
            (
                "enum E { A(u8) } fn f(a: E) -> u8 { match a { E::A => 1 } }",
                "number of fields for",
                "A",
            ),
            (
                "enum E { A(u8) } fn f(a: E) -> u8 { match a { E::A(b, .., c) => 1 } }",
                "number of fields for",
                "A",
            ),
            (
                "enum E { A(u8) } fn f(a: E) -> u8 { match a { E::A(b, c) => 1 } }",
                "number of fields for",
                "A",
            ),
            (
                "enum E { A { a: u8 } } fn f(a: E) -> u8 { match a { E::A { b } => 1 } }",
                "field",
                "b",
            ),
            (
                "enum E { A } fn f(a: E) -> u8 { match a { E::B => 1 } }",
                "path",
                "E::B",
            ),
            ("fn f(a: u8) -> u8 { match a { 1x => 1 } }", "type", "x"),
            ("fn f(a: u8) -> u8 { match b { _ => 1 } }", "name", "b"),
            ("fn f(a: u8) -> u8 { match a { _ => b } }", "name", "b"),
            (
                "fn f(a: u8) -> u8 { match a { b => 1, _ => b } }",
                "name",
                "b",
            ),
            (
                "enum E { A(bool) } fn f(a: &E) -> bool { match a { E::A(b) => b < b } }",
                "ordering of",
                "bool",
            ),
            (
                "enum E { A(&'static E) } fn f(a: &E) -> bool { match a { E::A(b) => b == b } }",
                "equality of",
                "E",
            ),
            (
                "enum E { A(&'static E) } fn f(a: &E) -> &E { match a { E::A(b) => &b } }",
                "operator on a reference",
                "&",
            ),
            (
                "enum E { A(bool) } fn f(a: &E) -> bool { match a { E::A(b) => b.c() } }",
                "method of a bool",
                "c",
            ),
            ("enum E { A(E) } fn f() -> E { E::A(b) }", "name", "b"),
            (
                "struct S {} fn s() -> bool { true }",
                "second item named in Go",
                "S",
            ),
            ("struct S {} struct S {}", "second item named in Go", "S"),
            (
                "struct S { a_b: u8, aB: u8 }",
                "second field named in Go",
                "AB",
            ),
            ("struct S { a: u8, a: u8 }", "second field named in Go", "A"),
            (
                "#[derive(Debug, Serialize)] struct S {}",
                "derive of",
                "Serialize",
            ),
            (
                "#[derive(Eq, PartialOrd)] struct S {} fn f(a: S) -> bool { a == a }",
                "equality of",
                "S",
            ),
            (
                "#[derive(PartialEq, PartialOrd)] struct S {} fn f(a: S) -> bool { a < a }",
                "ordering of",
                "S",
            ),
            ("struct S { a: T }", "type", "T"),
            ("struct S { a: &'static T }", "reference to", "T"),
            (
                "struct S {} fn f(a: S) -> bool { a == a }",
                "equality of",
                "S",
            ),
            (
                "struct S {} fn f(a: &S) -> bool { a != a }",
                "equality of",
                "S",
            ),
            (
                "struct S {} fn f(a: S) -> bool { a < a }",
                "ordering of",
                "S",
            ),
            (
                "struct S {} fn f(a: &S) -> bool { a >= a }",
                "ordering of",
                "S",
            ),
            ("struct S { a: u8 } fn f(s: S) -> u8 { s.b }", "field", "b"),
            ("struct S { a: u8 } fn f(s: &S) -> u8 { s.b }", "field", "b"),
            ("fn f(a: bool) -> bool { a.b }", "field of a bool", "b"),
            ("fn f(a: u8) -> bool { a.b }", "field of an integer", "b"),
            ("fn f() -> bool { 1.b }", "field of an integer", "b"),
            ("fn f(a: String) -> bool { a.b }", "field of a string", "b"),
            ("fn f(a: &str) -> bool { a.b }", "field of a string", "b"),
            ("fn f(a: &String) -> bool { a.b }", "field of a string", "b"),
            ("fn f() -> bool { a.b }", "name", "a"),
            (
                "struct S {} fn f(a: S) -> bool { a.b() }",
                "method of a struct",
                "b",
            ),
            (
                "struct S {} fn f(a: &S) -> usize { a.len() }",
                "method of a struct",
                "len",
            ),
            ("fn f() -> f64 { a }", "type", "f64"),
            ("fn f(a: str) -> bool { true }", "type", "str"),
            ("fn f(a: &u8) -> bool { true }", "reference to", "u8"),
            (
                "fn f() -> bool { let a: &bool = b; true }",
                "reference to",
                "bool",
            ),
            ("fn f() -> bool { let a: char = b; true }", "type", "char"),
            ("fn f() -> bool { 1u128 == 2 }", "type", "u128"),
            (
                "fn f() -> bool { let a = 1; true }",
                "type of the integer",
                "1",
            ),
            ("fn f() -> bool { 1 < 2 }", "type of the integer", "1"),
            ("fn f() -> bool { b }", "name", "b"),
            ("fn f() -> bool { let b = b; true }", "name", "b"),
            ("fn f() -> bool { !b }", "name", "b"),
            ("fn f() -> i8 { -b }", "name", "b"),
            ("fn f() -> bool { b && true }", "name", "b"),
            ("fn f() -> bool { b == true }", "name", "b"),
            ("fn f() -> bool { 1 < b }", "name", "b"),
            ("fn f(a: u8) -> u8 { f(b) }", "name", "b"),
            (
                "fn f() -> bool { if b { true } else { false } }",
                "name",
                "b",
            ),
            (
                "fn f() -> bool { if true { b } else { false } }",
                "name",
                "b",
            ),
            (
                "fn f() -> bool { if true { let a = true; a } else { a } }",
                "name",
                "a",
            ),
            ("fn f() -> bool { !{ let a = b; a } }", "name", "b"),
            ("fn f() -> bool { !{ let a = true; b } }", "name", "b"),
            ("fn f() -> bool { ({ let a = true; a }) == a }", "name", "a"),
            (
                "fn f() -> bool { ({ 1 } == if true { 2 } else { 3 }) }",
                "type of the integer",
                "1",
            ),
            ("fn f(a: u8) -> u8 { !a }", "operator on an integer", "!"),
            ("fn f() -> u8 { !1 }", "operator on an integer", "!"),
            ("fn f() -> bool { true < false }", "ordering of", "bool"),
            (
                "fn f(a: u8) -> bool { &a == b }",
                "operator on an integer",
                "&",
            ),
            ("fn f() -> bool { &1 == b }", "operator on an integer", "&"),
            ("fn f() -> bool { &true == b }", "operator on a bool", "&"),
            (
                r#"fn f() -> bool { &"a" == b }"#,
                "operator on a reference",
                "&",
            ),
            ("fn f() -> bool { &b == b }", "name", "b"),
            ("fn f() -> bool { *b == b }", "name", "b"),
            (
                "fn f(a: &str) -> bool { *a == *a }",
                "operator on a string",
                "*",
            ),
            (
                "fn f(a: String) -> String { a + b }",
                "operator on a string",
                "+",
            ),
            (
                "fn f(a: u8) -> u8 { a.pow(b) }",
                "method of an integer",
                "pow",
            ),
            (
                "fn f() -> String { 1.to_string() }",
                "method of an integer",
                "to_string",
            ),
            (
                "fn f(a: bool) -> bool { a.not() }",
                "method of a bool",
                "not",
            ),
            (
                "fn f(a: &str) -> bool { a.trim() }",
                "method of a string",
                "trim",
            ),
            (
                "fn f(a: String) -> bool { a.trim() }",
                "method of a string",
                "trim",
            ),
            (
                "fn f(a: &String) -> bool { a.trim() }",
                "method of a string",
                "trim",
            ),
            ("fn f(a: &str) -> bool { b.len() }", "name", "b"),
            (
                "fn f(a: &str) -> usize { a.len(1) }",
                "number of arguments for",
                "len",
            ),
            ("fn f() -> bool { g() }", "function", "g"),
            ("fn f(a: u8) -> u8 { f() }", "number of arguments for", "f"),
            (
                "fn f(a: u8) -> u8 { f(1, 2) }",
                "number of arguments for",
                "f",
            ),
        ];
        for (source, construct, name) in cases {
            let name = name.to_string();
            let expected = Error {
                line: 1,
                reason: Reason::Meaning { construct, name },
            };
            assert_eq!(resolve(&parse(source).unwrap()), Err(expected), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_arithmetic_then_returns_literal_of_the_other_type() {
        let ty = Type::Integer(Integer::I64);
        let local = || Expr {
            ty: ty.clone(),
            kind: Kind::Local(LocalId(0)),
        };
        let three = || Expr {
            ty: ty.clone(),
            kind: Kind::Integer {
                ty: Integer::I64,
                sign: Sign::Positive,
                magnitude: 3,
            },
        };
        for (body, left, right) in [("a * 3", local(), three()), ("3 * a", three(), local())] {
            let source = format!("fn f(a: i64) -> bool {{ let b = {body}; b == a }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let expected = Expr {
                ty: ty.clone(),
                kind: Kind::Arithmetic {
                    operator: Arithmetic::Multiply,
                    left: Box::new(left),
                    right: Box::new(right),
                },
            };
            assert_eq!(program.functions[0].body.lets[0].init, expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_minus_then_returns_literal_only_for_the_innermost() {
        let ty = Type::Integer(Integer::I8);
        let lowest = Kind::Integer {
            ty: Integer::I8,
            sign: Sign::Negative,
            magnitude: 128,
        };
        let cases = [("-(-128)", lowest), ("-a", Kind::Local(LocalId(0)))];
        for (body, operand) in cases {
            let source = format!("fn f(a: i8) -> i8 {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let operand = Box::new(Expr {
                ty: ty.clone(),
                kind: operand,
            });
            let kind = Kind::Negative(operand);
            let expected = Box::new(Expr {
                ty: ty.clone(),
                kind,
            });
            assert_eq!(program.functions[0].body.value, expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_if_of_integers_then_returns_one_type_for_all_branches() {
        let ty = Type::Integer(Integer::I64);
        let integer = |magnitude| {
            let sign = Sign::Positive;
            let kind = Kind::Integer {
                ty: Integer::I64,
                sign,
                magnitude,
            };
            Box::new(Expr {
                ty: ty.clone(),
                kind,
            })
        };
        let block = |magnitude| Block {
            lets: vec![],
            value: integer(magnitude),
        };
        let bool = |value| Expr {
            ty: Type::Bool,
            kind: Kind::Bool(value),
        };
        let source = "fn f(a: i64) -> bool { let b = if true { 1 } else { 2 }; a == b }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let kind = Kind::If {
            condition: Box::new(bool(true)),
            then: block(1),
            otherwise: block(2),
        };
        let expected = Expr {
            ty: ty.clone(),
            kind,
        };
        assert_eq!(program.functions[0].body.lets[0].init, expected);
    }

    #[test]
    fn when_resolve_with_block_then_returns_its_value_alone_without_lets() {
        let ty = Type::Integer(Integer::U8);
        let one = || Expr {
            ty: ty.clone(),
            kind: Kind::Integer {
                ty: Integer::U8,
                sign: Sign::Positive,
                magnitude: 1,
            },
        };
        let local = |id| Expr {
            ty: ty.clone(),
            kind: Kind::Local(LocalId(id)),
        };
        let block = Expr {
            ty: ty.clone(),
            kind: Kind::Block(Block {
                lets: vec![Let {
                    local: LocalId(0),
                    init: one(),
                }],
                value: Box::new(local(0)),
            }),
        };
        let cases = [("{ { 1 } }", one()), ("{ let a = 1; a }", block)];
        for (body, expected) in cases {
            let source = format!("fn f() -> u8 {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            assert_eq!(*program.functions[0].body.value, expected, "{body}");
        }
    }
}
