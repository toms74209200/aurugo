use std::rc::Rc;

use crate::decimal::Decimal;
use crate::primitive::{Integer, Sign};
use crate::program::{
    Call, Callee, Constructed, DefaultId, Expr, FunctionId, Invoked, Kind, ParameterId, Type,
    TypeId,
};
use crate::resolve::generics::LibraryTrait;
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::Inferred;
use crate::resolve::{Belonging, DeclaredFunction, Inside, Items};

pub(super) struct Defaulted {
    pub(super) line: usize,
    pub(super) ty: Inferred,
}

impl Inference<'_> {
    pub(super) fn default(&mut self, line: usize, ty: Inferred) -> OpenExpr {
        let kind = Kind::Default(DefaultId(self.defaults.len()));
        self.defaults.push(Defaulted { line, ty });
        Expr { ty, kind }
    }
}

pub(super) fn called(default: &Expr<Type>) -> Vec<(FunctionId, &[Type])> {
    match &default.kind {
        Kind::Struct { fields, .. } => {
            let fields = fields.iter();
            fields.flat_map(|(_, value)| called(value)).collect()
        }
        Kind::Tuple(parts) => parts.iter().flat_map(called).collect(),
        Kind::Boxed(inside) => called(inside),
        Kind::Call(Call {
            callee:
                Callee::Function(Invoked::Generic {
                    function,
                    type_arguments,
                }),
            ..
        }) => vec![(*function, type_arguments)],
        _ => Vec::new(),
    }
}

impl Items<'_> {
    pub(super) fn default(&self, ty: Type, outside: &[Type]) -> Result<Expr<Type>, Type> {
        if outside.contains(&ty) {
            return Err(ty);
        }
        let kind = match &ty {
            Type::Bool => Kind::Bool(false),
            Type::Integer(integer) => Kind::Integer {
                ty: *integer,
                sign: Sign::Positive,
                magnitude: 0,
            },
            Type::Float(_) => Kind::Float(Decimal::zero()),
            Type::Char => Kind::Character('\0'),
            Type::ExitCode => {
                let success = self.default(Type::Integer(Integer::U8), outside)?;
                Kind::ExitCode(Box::new(success))
            }
            Type::String => Kind::Text(String::new()),
            Type::Reference(to) if let Type::Str = **to => Kind::Text(String::new()),
            Type::Reference(to) if let Type::Slice(_) = **to => Kind::List(Vec::new()),
            Type::Unit => Kind::Done(Vec::new()),
            Type::Box(inside) => {
                let inside = self.default(inside.as_ref().clone(), outside)?;
                Kind::Boxed(Box::new(inside))
            }
            Type::Option(inside) => Kind::Constructed(Constructed::None(inside.as_ref().clone())),
            Type::Vec(_) => Kind::List(Vec::new()),
            Type::HashMap(..) | Type::HashSet(_) => Kind::EmptyMap,
            Type::Tuple(parts) => {
                let parts = parts.borrowed();
                let parts = parts.map(|part| self.default(part.as_ref().clone(), outside));
                Kind::Tuple(Box::new(parts.transposed()?))
            }
            Type::Defined(id, arguments) => {
                let declaration = &self.declarations[id.0];
                if let Some(call) = self.default_by_hand(*id, arguments) {
                    call
                } else if let Inside::Struct(fields) = &declaration.inside
                    && declaration.derives.contains(&LibraryTrait::Default)
                {
                    let itself = std::iter::once(ty.clone());
                    let outside: Vec<_> = outside.iter().cloned().chain(itself).collect();
                    let fields = fields.iter().map(|field| {
                        let value = self.default(
                            field.ty.given(&|id| arguments[id.0].as_ref().clone()),
                            &outside,
                        )?;
                        Ok((field.stored.clone(), value))
                    });
                    Kind::Struct {
                        name: declaration.name.clone(),
                        fields: fields.collect::<Result<_, _>>()?,
                    }
                } else {
                    return Err(ty);
                }
            }
            Type::Str
            | Type::ParseError(_)
            | Type::IntErrorKind
            | Type::Slice(_)
            | Type::Object(_)
            | Type::Parameter(_)
            | Type::Reference(_)
            | Type::MutableReference(_)
            | Type::Result(..)
            | Type::Function { .. }
            | Type::Iterator(..)
            | Type::Range(..) => return Err(ty),
        };
        Ok(Expr { ty, kind })
    }

    fn default_by_hand(&self, of: TypeId, arguments: &[Rc<Type>]) -> Option<Kind<Type>> {
        let functions = self.associated.get(&(of, "default"))?;
        let mut functions = functions.iter();
        let by_hand = functions.find(|associated| {
            matches!(
                associated.owner.belonging,
                Belonging::Library(LibraryTrait::Default)
            )
        })?;
        let DeclaredFunction { id, header } = &by_hand.function;
        let given = by_hand.owner.of.arguments.iter().zip(arguments);
        let given = |sought: usize| {
            let mut given = given.clone();
            given.find_map(|(declared, given)| {
                (**declared == Type::Parameter(ParameterId(sought))).then(|| given.as_ref().clone())
            })
        };
        let method = match header.parameters.len() {
            0 => Invoked::Plain(header.name.clone()),
            count => Invoked::Generic {
                function: *id,
                type_arguments: (0..count).filter_map(given).collect(),
            },
        };
        Some(Kind::Call(Call {
            callee: Callee::Function(method),
            arguments: Vec::new(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_default_with_each_type_then_returns_the_value_of_rust() {
        let cases = [
            ("bool", "bool::default()", "false"),
            ("u8", "Default::default()", "0"),
            ("f64", "f64::default()", "0.0"),
            ("char", "std::default::Default::default()", "'\\u0000'"),
            ("X", "Default::default()", "X{A: 0}"),
            ("&str", "Default::default()", "\"\""),
            ("String", "String::default()", "\"\""),
            (
                "(u8, ())",
                "Default::default()",
                "Tuple2[uint8, struct{}]{Field0: 0, Field1: struct{}{}}",
            ),
            ("Option<u8>", "Option::<u8>::default()", "None[uint8]()"),
            ("Box<u8>", "Default::default()", "new(uint8(0))"),
            ("Box<H>", "Box::<H>::default()", "new(HDefault())"),
            ("Box<N>", "Default::default()", "new(N{N: None[*N]()})"),
            ("Vec<u8>", "Vec::default()", "[]uint8{}"),
            ("&[u8]", "Default::default()", "[]uint8{}"),
            ("HashMap<u8, u8>", "Default::default()", "map[uint8]uint8{}"),
            (
                "(u8, H)",
                "Default::default()",
                "Tuple2[uint8, H]{Field0: 0, Field1: HDefault()}",
            ),
            ("H", "H::default()", "HDefault()"),
            ("E", "Default::default()", "EDefault()"),
            ("Y", "Default::default()", "YDefault()"),
            ("O", "O::default()", "ODefault()"),
            (
                "usize",
                "G::<u8, bool>::default().a.len()",
                "uint(len(GDefault[bool, uint8]().A))",
            ),
            (
                "S<bool>",
                "S::default()",
                "S[bool]{A: false, B: []bool{}, H: HDefault(), N: NewBox(None[S[uint8]]())}",
            ),
            ("G<u8, bool>", "G::default()", "GDefault[bool, uint8]()"),
            (
                "G<u8, bool>",
                "G::<u8, bool>::default()",
                "GDefault[bool, uint8]()",
            ),
        ];
        for (ty, value, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; struct H; impl Default for H {{ fn default() -> Self {{ H }} }}
                trait D {{ fn default(&self); }} struct Y; impl D for Y {{ fn default(&self) {{}} }}
                impl Default for Y {{ fn default() -> Self {{ Y }} }}
                enum E {{ A(u8) }} impl std::default::Default for E {{ fn default() -> E {{ E::A(1) }} }}
                struct O; impl O {{ fn default() -> O {{ O }} }}
                #[derive(Default)] struct X {{ a: std::process::ExitCode }}
                #[derive(Default)] struct N {{ n: Option<Box<N>> }}
                #[derive(Default)] struct S<T> {{ a: T, b: Vec<T>, h: H, n: Option<&'static S<u8>> }}
                struct G<A, B> {{ a: Vec<A>, b: Vec<B> }}
                impl<X, Y> Default for G<Y, X> {{ fn default() -> Self {{ loop {{}} }} }}
                fn f() -> {ty} {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let mut lines = file.lines().rev();
            let line = lines.find(|line| line.starts_with("	return "));
            let expected = format!("\treturn {expected}");
            assert_eq!(line, Some(expected.as_str()), "{ty} {value}");
        }
    }

    #[test]
    fn when_default_with_a_generic_impl_that_clones_then_returns_the_function_of_the_caller() {
        let source = "struct G<T> { v: Vec<T> } #[derive(Default)] struct S<T> { a: u8, g: G<T> }
            impl<T: Clone> Default for G<T> {
                fn default() -> Self { let v: Vec<T> = Vec::new(); G { v: v.clone() } }
            }
            fn f<T: Clone>() -> G<T> { G::default() }
            fn h<T: Clone>() -> (Box<S<T>>, u8) { Default::default() }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let calls = file
            .lines()
            .filter(|line| line.contains("GDefault[T](cloneT)"));
        assert_eq!(calls.count(), 2, "{file}");
    }

    #[test]
    fn when_default_with_a_type_without_one_then_returns_it_with_its_line() {
        let cases = [
            ("let a: S = Default::default();", "default of", "S"),
            ("let a: E = Default::default();", "default of", "E"),
            ("let a: &u8 = Default::default();", "default of", "integer"),
            (
                "let a: &mut [u8] = Default::default();",
                "default of",
                "[_]",
            ),
            ("let a: (u8, S) = Default::default();", "default of", "S"),
            ("let a: H<S> = Default::default();", "default of", "S"),
            ("let a: Box<S> = Default::default();", "default of", "S"),
            ("let a: B = Default::default();", "default of", "B"),
            ("let a: C = Default::default();", "default of", "C"),
            (
                "let a: Result<u8, u8> = Default::default();",
                "default of",
                "Result",
            ),
            ("let a = Default::default();", "type argument of", "Default"),
            (
                "let a: std::ops::Range<u8> = Default::default();",
                "default of",
                "Range",
            ),
            ("S::default();", "path", "S::default"),
            ("Rc::default();", "path", "Rc::default"),
        ];
        for (statement, construct, name) in cases {
            let source = format!(
                "struct S; #[derive(Default)] enum E {{ A }} #[derive(Default)] struct B {{ a: (u8, Box<B>) }} #[derive(Default)] struct H<T> {{ a: T }}
                #[derive(Default)] struct C {{ a: Box<H<C>> }}
                fn f() {{\n{statement} }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line: 4, reason }), "{statement}");
        }
    }
}
