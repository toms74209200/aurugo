pub(super) mod values;

use crate::error::{Error, Reason};
use crate::modules::ModuleId;
use crate::names::ExportedName;
use crate::primitive::{Integer, Units};
use crate::program::{Function, Held, NamedConstant, PassedFunctions, Type};
use crate::resolve::constants::values::{Initializer, Values};
use crate::resolve::inference::{Body, Itself, Resolved, Written, function};
use crate::resolve::{Header, Items, Own, Signature, Types, WrittenImplementation, ty};
use crate::syntax::{self, Name};

#[derive(Clone, PartialEq)]
pub(super) struct DeclaredConstant {
    pub(super) name: ExportedName,
    pub(super) ty: Type,
}

pub(super) struct WrittenConstant<'a> {
    pub(super) module: ModuleId,
    pub(super) own: Option<Own<'a>>,
    pub(super) source: &'a syntax::Constant,
}

impl<'a> WrittenConstant<'a> {
    pub(super) fn of_type(
        implementation: &'a WrittenImplementation<'a>,
    ) -> impl Iterator<Item = Self> {
        let WrittenImplementation {
            module, source, of, ..
        } = implementation;
        let arguments = match of.parameters.is_empty() {
            true => &of.arguments[..],
            false => &[],
        };
        let own = Some(Own {
            ty: of.ty,
            arguments,
        });
        let module = *module;
        let constants = source.constants.iter();
        constants.map(move |source| WrittenConstant {
            module,
            own,
            source,
        })
    }

    pub(super) fn declared(&self, types: Types<'_>) -> Result<DeclaredConstant, Error> {
        let types = Types {
            own: self.own,
            ..types.at(self.module)
        };
        let name = ExportedName::of_constant(&self.source.name.text);
        let of = self.own.map(|own| {
            let definition = types.definitions[own.ty.0].1;
            ExportedName::from(definition.name.text.as_str())
        });
        let name = match of {
            None => name,
            Some(of) => of.before(&name),
        };
        DeclaredConstant::new(types, name, self.source)
    }
}

pub(super) struct Discriminant<'a> {
    pub(super) name: &'a ExportedName,
    pub(super) initializer: Initializer<'a, Function>,
}

type WrittenUnits<'a> = Units<(&'a Name, ExportedName), Option<&'a syntax::Expr>>;

pub(super) fn discriminants<'a>(
    items: &Items<'_>,
    module: ModuleId,
    units: &'a WrittenUnits<'_>,
) -> Result<Vec<Discriminant<'a>>, Error> {
    let written = match units {
        Units::InOrder(names) => {
            let names = names.iter();
            names.map(|name| (name, None)).collect()
        }
        Units::Numbered(_, units) => {
            let units = units.iter();
            units
                .map(|(name, written)| (name, *written))
                .collect::<Vec<_>>()
        }
    };
    let of = match units {
        Units::InOrder(_) => Integer::Isize,
        Units::Numbered(of, _) => *of,
    };
    let names = written.iter().map(|((_, name), _)| name);
    let lasts = std::iter::once(None).chain(names.map(Some));
    let written = written.iter().zip(lasts);
    let discriminants = written.map(|(&((source, name), value), last)| {
        let initializer = match value {
            None => Initializer::After { last, of },
            Some(value) => {
                let values = Values::default();
                let declared = DeclaredConstant {
                    name: name.clone(),
                    ty: Type::Integer(of),
                };
                let written = Written {
                    scope: module.into(),
                    values: &values,
                    name: source,
                    body: Body::Value(value),
                };
                let initialized = declared.initialized(items, Itself::Nothing, written)?;
                Initializer::Written(initialized.initializer)
            }
        };
        Ok(Discriminant { name, initializer })
    });
    discriminants.collect()
}

pub(super) struct Initialized {
    line: usize,
    ty: Type,
    pub(super) initializer: Function,
    pub(super) held: Vec<(Held, usize)>,
    inside: Vec<(NamedConstant, usize)>,
}

impl Initialized {
    pub(super) fn with(self, values: &Values<'_>) -> impl Iterator<Item = (NamedConstant, usize)> {
        let value = values.get(&self.initializer.name).cloned();
        let itself = NamedConstant {
            ty: self.ty,
            initializer: self.initializer,
            value,
        };
        self.inside.into_iter().chain([(itself, self.line)])
    }
}

impl DeclaredConstant {
    pub(super) fn new(
        types: Types<'_>,
        name: ExportedName,
        written: &syntax::Constant,
    ) -> Result<Self, Error> {
        let ty = ty(types, &written.ty)?;
        if ty == Type::Unit {
            let construct = "constant of type";
            let line = written.ty.line();
            let name = "()".to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        Ok(DeclaredConstant { name, ty })
    }

    pub(super) fn initialized(
        &self,
        items: &Items<'_>,
        itself: Itself<'_>,
        written: Written<'_>,
    ) -> Result<Initialized, Error> {
        let header = Header {
            module: written.scope.module,
            name: self.name.clone(),
            parameters: Vec::new(),
            signature: Signature {
                parameters: Vec::new(),
                result: Some(self.ty.given(&|id| Type::Parameter((*id).into()))),
            },
        };
        let Resolved {
            line,
            build,
            held,
            constants,
            ..
        } = function(items, itself, &header, written)?;
        Ok(Initialized {
            line,
            ty: self.ty.clone(),
            initializer: build(PassedFunctions::new()),
            held,
            inside: constants,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::error::Error;
    use crate::parse::parse;
    use crate::primitive::Units;
    use crate::program::{Constant, Content, Number};
    use crate::resolve::resolve;

    #[test]
    fn when_resolve_with_constants_then_returns_a_name_for_each_place() {
        let cases = [
            ("const MAX_SIZE: u8 = 1;", vec!["MaxSize"]),
            ("static MAX_SIZE: u8 = 1;", vec!["MaxSize"]),
            ("impl S { const MAX_SIZE: u8 = 1; }", vec!["SMaxSize"]),
            ("fn f_g() { const A: u8 = 1; }", vec!["FGA"]),
            (
                "fn f() { const A: u8 = { const B: u8 = 1; B }; }",
                vec!["FAB", "FA"],
            ),
            ("const A: u8 = { const B: u8 = 1; B };", vec!["AB", "A"]),
            ("impl S { fn g(&self) { const A: u8 = 1; } }", vec!["SGA"]),
            ("impl S { fn g() { static A: u8 = 1; } }", vec!["SGA"]),
            (
                "impl From<u8> for S { fn from(a: u8) -> S { const B: S = S; B } }",
                vec!["SFromU8B"],
            ),
            (
                "trait T { fn t(&self) { const A: u8 = 1; } } impl T for S {}",
                vec!["STA"],
            ),
        ];
        for (items, expected) in cases {
            let source = format!("struct S; {items}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let names = program.constants.iter();
            let names = names.map(|constant| constant.initializer.name.to_string());
            assert_eq!(names.collect::<Vec<_>>(), expected, "{items}");
        }
    }

    #[test]
    fn when_resolve_with_constant_in_a_block_then_returns_the_innermost_one() {
        let cases = [
            ("A", 1),
            ("{ const A: i32 = 2; A }", 2),
            ("{ const A: i32 = B + 1; const B: i32 = 2; A }", 3),
            ("{ const B: i32 = A + 1; { const C: i32 = B + 1; C } }", 3),
            ("{ let b = 5; { const B: i32 = 2; B } }", 2),
            (
                "{ let b = 5; { const B: i32 = 2; const C: i32 = B; C } }",
                2,
            ),
        ];
        for (value, expected) in cases {
            let source = format!("const A: i32 = 1; fn f() -> i32 {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = Constant::Integer(Number::from(expected));
            let used = format!("{:?}", program.functions[0].body);
            let mut constants = program.constants.iter().rev();
            let used = constants.find(|constant| {
                used.contains(&format!("Constant({:?})", constant.initializer.name))
            });
            assert_eq!(used.unwrap().value, Some(expected), "{value}");
        }
    }

    #[test]
    fn when_resolve_with_discriminants_then_returns_their_numbers() {
        let cases = [
            ("enum E { A = 1 << 1, B, C = 2 + 3 }", vec![2, 3, 5]),
            ("enum E { A = (1), B = -1, C }", vec![1, -1, 0]),
            ("enum E { A, B = isize::MAX }", vec![0, isize::MAX as i128]),
            ("enum E { A = N, B = N * 2 }", vec![4, 8]),
            ("enum E { A = F::C as isize, B }", vec![9, 10]),
            (
                "#[repr(u8)] enum E { A = b'a', B, C = u8::MAX }",
                vec![97, 98, 255],
            ),
            ("#[repr(i8)] enum E { A = i8::MIN, B }", vec![-128, -127]),
        ];
        for (item, expected) in cases {
            let source = format!("{item} const N: isize = 4; enum F {{ B = 8, C }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let content = &program.definitions[0].content;
            let is_expected = matches!(content, Content::Units(Units::Numbered(_, units))
                if units.iter().map(|(_, number)| *number).eq(expected));
            assert!(is_expected, "{item}: {content:?}");
        }
    }

    #[test]
    fn when_resolve_with_unsupported_constant_then_returns_it_with_its_line() {
        let cases = [
            ("const A:\n() = ();", "constant of type", "()"),
            ("impl S { const A:\n() = (); }", "constant of type", "()"),
            ("fn f() { const A:\n() = (); }", "constant of type", "()"),
            ("impl<T> W<T> { const A:\nOption<T> = None; }", "type", "T"),
            (
                "impl<T> W<T> { const A:\nOption<Self> = None; }",
                "number of type arguments for",
                "Self",
            ),
            (
                "impl<T> W<T> { const A: u8 =\nSelf::b(); const fn b() -> u8 { 1 } }",
                "number of type arguments for",
                "Self",
            ),
            (
                "enum E {\nA = b(), B } const fn b() -> isize { 1 }",
                "discriminant of",
                "A",
            ),
            ("#[repr(u8)] enum E { A = 255,\nB }", "discriminant of", "B"),
            (
                "const B: u8 = 1; fn\nb() {}",
                "second item named in Go",
                "B",
            ),
            (
                "fn f() { { const A: u8 = 1; } {\nconst A: u8 = 1; } }",
                "second item named in Go",
                "FA",
            ),
        ];
        for (items, construct, name) in cases {
            let source = format!("struct S; struct W<T> {{ v: T }} {items}");
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let error = found.unwrap_err();
            assert_eq!(error.line, 2, "{items}");
            let text = error.reason.to_string();
            assert!(
                text.contains(&format!("{construct} `{name}`")),
                "{items}: {text}"
            );
        }
    }

    #[test]
    fn when_resolve_with_variant_named_like_a_constant_then_returns_the_variant() {
        let source = "enum E { MAX } impl E { const MAX: u8 = 1; } fn f() -> E { E::MAX }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let body = format!("{:?}", program.functions[0].body);
        assert!(body.contains("Unit(ExportedName(\"EMAX\"))"), "{body}");
    }

    #[test]
    fn when_resolve_with_constant_of_an_instance_then_returns_itself_with_the_arguments() {
        let source = "struct W<T> { v: T } impl W<u8> { const A: Self = W { v: 1 }; }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let ty = format!("{:?}", program.constants[0].ty);
        assert!(ty.contains("Integer(U8)"), "{ty}");
    }

    #[test]
    fn when_resolve_with_constant_that_holds_a_trait_object_then_returns_its_holder() {
        let cases = [
            "const A: &dyn T = &S::B(1);",
            "fn f() { const A: &dyn T = &S::B(1); }",
            "impl S { const A: &dyn T = &S::B(1); }",
        ];
        for constant in cases {
            let source = format!(
                "trait T {{ fn t(&self); }} enum S {{ B(u8) }} impl T for S {{ fn t(&self) {{}} }} {constant}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.holders.len(), 1, "{constant}");
        }
    }

    #[test]
    fn when_resolve_with_constant_of_generic_type_then_returns_it_for_every_instance() {
        let cases = ["W { v: 1 }.a()", "W::<bool>::A", "W::<u8>::A"];
        for value in cases {
            let source = format!(
                "struct W<T> {{ v: T }} impl<T> W<T> {{ const A: u8 = 1; fn a(&self) -> u8 {{ Self::A }} }}
                fn f() -> u8 {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            let expected: Result<usize, Error> = Ok(1);
            let found = program.map(|program| program.constants.len());
            assert_eq!(found, expected, "{value}");
        }
    }
}
