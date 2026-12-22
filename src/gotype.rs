use std::cell::RefCell;

use proc_macro2::Span;
use syn::spanned::Spanned;

use crate::TranspileError;

#[derive(Debug, Clone, PartialEq)]
pub enum GoType {
    String,
    Bool,
    Int,
    Byte,
    Rune,
    Uint64,
    Float64,
    Interface(String),
    Named(String),
    Struct(String),
    Pointer(Box<GoType>),
    Slice(Box<GoType>),
    Map(Box<GoType>, Box<GoType>),
    Tuple(Vec<GoType>),
    Func(Vec<GoType>, Box<GoType>),
    Unit,
}

pub fn tuple_go_name(elems: &[GoType]) -> String {
    let mut name = String::from("Tuple");
    for e in elems {
        name.push_str(&type_name_part(e));
    }
    name
}

pub(crate) fn type_name_part(t: &GoType) -> String {
    match t {
        GoType::String => "String".to_string(),
        GoType::Bool => "Bool".to_string(),
        GoType::Int => "Int".to_string(),
        GoType::Byte => "Byte".to_string(),
        GoType::Rune => "Rune".to_string(),
        GoType::Uint64 => "Uint64".to_string(),
        GoType::Float64 => "Float64".to_string(),
        GoType::Interface(n) | GoType::Named(n) | GoType::Struct(n) => n.clone(),
        GoType::Pointer(t) => format!("Opt{}", type_name_part(t)),
        GoType::Slice(t) => format!("{}Slice", type_name_part(t)),
        GoType::Map(k, v) => format!("Map{}{}", type_name_part(k), type_name_part(v)),
        GoType::Tuple(ts) => tuple_go_name(ts),
        GoType::Func(..) => "Func".to_string(),
        GoType::Unit => "Unit".to_string(),
    }
}

impl GoType {
    pub fn render(&self) -> String {
        match self {
            GoType::String => "string".to_string(),
            GoType::Bool => "bool".to_string(),
            GoType::Int => "int".to_string(),
            GoType::Byte => "byte".to_string(),
            GoType::Rune => "rune".to_string(),
            GoType::Uint64 => "uint64".to_string(),
            GoType::Float64 => "float64".to_string(),
            GoType::Interface(n) | GoType::Named(n) | GoType::Struct(n) => n.clone(),
            GoType::Pointer(t) => format!("*{}", t.render()),
            GoType::Slice(t) => format!("[]{}", t.render()),
            GoType::Map(k, v) => format!("map[{}]{}", k.render(), v.render()),
            GoType::Tuple(ts) => tuple_go_name(ts),
            GoType::Unit => "struct{}".to_string(),
            GoType::Func(ps, r) => format!(
                "func({}) {}",
                ps.iter().map(|p| p.render()).collect::<Vec<_>>().join(", "),
                r.render()
            ),
        }
    }

    pub fn is_nilable(&self) -> bool {
        matches!(
            self,
            GoType::Pointer(_) | GoType::Interface(_) | GoType::Slice(_) | GoType::Map(..)
        )
    }

    pub fn option_needs_pointer(&self) -> bool {
        !matches!(self, GoType::Interface(_))
    }

    pub fn zero(&self) -> String {
        match self {
            GoType::String => "\"\"".to_string(),
            GoType::Bool => "false".to_string(),
            GoType::Int | GoType::Byte | GoType::Rune | GoType::Uint64 => "0".to_string(),
            GoType::Float64 => "0".to_string(),
            GoType::Named(n) => format!("{n}(0)"),
            GoType::Struct(n) => format!("{n}{{}}"),
            GoType::Interface(_) | GoType::Pointer(_) | GoType::Slice(_) | GoType::Map(..) => {
                "nil".to_string()
            }
            GoType::Tuple(ts) => format!("{}{{}}", tuple_go_name(ts)),
            GoType::Func(..) => "nil".to_string(),
            GoType::Unit => "struct{}{}".to_string(),
        }
    }
}

#[derive(Default)]
pub struct TypeRegistry {
    pub enums: Vec<(String, String, bool)>,
    pub structs: Vec<(String, String)>,
    pub tuples: RefCell<Vec<Vec<GoType>>>,
}

impl TypeRegistry {
    pub fn enum_type(&self, rust_name: &str) -> Option<GoType> {
        self.enums
            .iter()
            .find(|(r, _, _)| r == rust_name)
            .map(|(_, go, has_data)| {
                if *has_data {
                    GoType::Interface(go.clone())
                } else {
                    GoType::Named(go.clone())
                }
            })
    }

    pub fn struct_type(&self, rust_name: &str) -> Option<GoType> {
        self.structs
            .iter()
            .find(|(r, _)| r == rust_name)
            .map(|(_, go)| GoType::Struct(go.clone()))
    }

    pub fn register_tuple(&self, elems: &[GoType]) {
        let mut tuples = self.tuples.borrow_mut();
        if !tuples.iter().any(|t| t.as_slice() == elems) {
            tuples.push(elems.to_vec());
        }
    }

    pub fn named_type(&self, rust_name: &str) -> Option<GoType> {
        self.enum_type(rust_name)
            .or_else(|| self.struct_type(rust_name))
    }
}

pub(crate) fn unsupported<T>(construct: &str, span: Span) -> Result<T, TranspileError> {
    Err(TranspileError::Unsupported {
        construct: construct.to_string(),
        line: span.start().line,
    })
}

pub(crate) fn generic_args(seg: &syn::PathSegment) -> Vec<&syn::Type> {
    match &seg.arguments {
        syn::PathArguments::AngleBracketed(a) => a
            .args
            .iter()
            .filter_map(|a| match a {
                syn::GenericArgument::Type(t) => Some(t),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub fn is_result(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Path(p) => p.path.segments.last().is_some_and(|s| s.ident == "Result"),
        syn::Type::Paren(p) => is_result(&p.elem),
        _ => false,
    }
}

pub fn map_type(
    ty: &syn::Type,
    self_target: Option<&str>,
    reg: &TypeRegistry,
) -> Result<GoType, TranspileError> {
    match ty {
        syn::Type::Reference(r) => {
            let inner = map_type(&r.elem, self_target, reg)?;
            if r.mutability.is_some() && !matches!(inner, GoType::Map(..)) {
                Ok(GoType::Pointer(Box::new(inner)))
            } else {
                Ok(inner)
            }
        }
        syn::Type::Paren(p) => map_type(&p.elem, self_target, reg),
        syn::Type::Slice(s) => Ok(GoType::Slice(Box::new(map_type(
            &s.elem,
            self_target,
            reg,
        )?))),
        syn::Type::Tuple(t) => {
            if t.elems.is_empty() {
                return unsupported("unit type", ty.span());
            }
            let elems = t
                .elems
                .iter()
                .map(|e| map_type(e, self_target, reg))
                .collect::<Result<Vec<_>, _>>()?;
            reg.register_tuple(&elems);
            Ok(GoType::Tuple(elems))
        }
        syn::Type::Path(p) => {
            let seg = match p.path.segments.last() {
                Some(seg) => seg,
                None => return unsupported("empty type path", ty.span()),
            };
            let name = seg.ident.to_string();
            match name.as_str() {
                "String" | "str" => Ok(GoType::String),
                "bool" => Ok(GoType::Bool),
                "u64" => Ok(GoType::Uint64),
                "u8" => Ok(GoType::Byte),
                "usize" | "isize" | "i32" | "u32" | "i64" => Ok(GoType::Int),
                "f64" | "f32" => Ok(GoType::Float64),
                "char" => Ok(GoType::Rune),
                "Path" | "PathBuf" => Ok(GoType::String),
                "Option" => {
                    let args = generic_args(seg);
                    let inner = match args.first() {
                        Some(t) => map_type(t, self_target, reg)?,
                        None => return unsupported("Option without type argument", ty.span()),
                    };
                    if inner.option_needs_pointer() {
                        Ok(GoType::Pointer(Box::new(inner)))
                    } else {
                        Ok(inner)
                    }
                }
                "Result" => {
                    let args = generic_args(seg);
                    match args.first() {
                        Some(syn::Type::Tuple(t)) if t.elems.is_empty() => Ok(GoType::Unit),
                        Some(t) => map_type(t, self_target, reg),
                        None => unsupported("Result without type argument", ty.span()),
                    }
                }
                "Vec" => {
                    let args = generic_args(seg);
                    match args.first() {
                        Some(t) => Ok(GoType::Slice(Box::new(map_type(t, self_target, reg)?))),
                        None => unsupported("Vec without type argument", ty.span()),
                    }
                }
                "HashMap" => {
                    let args = generic_args(seg);
                    match (args.first(), args.get(1)) {
                        (Some(k), Some(v)) => Ok(GoType::Map(
                            Box::new(map_type(k, self_target, reg)?),
                            Box::new(map_type(v, self_target, reg)?),
                        )),
                        _ => unsupported("HashMap without type arguments", ty.span()),
                    }
                }
                "Self" => match self_target.and_then(|t| reg.named_type(t)) {
                    Some(t) => Ok(t),
                    None => unsupported("Self outside enum impl", ty.span()),
                },
                other => match reg.named_type(other) {
                    Some(t) => Ok(t),
                    None => unsupported(&format!("type {other}"), ty.span()),
                },
            }
        }
        _ => unsupported("type form", ty.span()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_map_type_with_primitives_then_returns_go_primitives() {
        let reg = TypeRegistry {
            enums: vec![("Var".to_string(), "Var".to_string(), true)],
            structs: vec![("Cfg".to_string(), "Cfg".to_string())],
            tuples: Default::default(),
        };
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("String").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap()
            .render(),
            "string"
        );
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("&str").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap()
            .render(),
            "string"
        );
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("bool").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap()
            .render(),
            "bool"
        );
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("u64").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap()
            .render(),
            "uint64"
        );
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("u8").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap()
            .render(),
            "byte"
        );
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("usize").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap()
            .render(),
            "int"
        );
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("&Path").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap()
            .render(),
            "string"
        );
    }

    #[test]
    fn when_map_type_with_option_of_value_then_returns_pointer() {
        let reg = TypeRegistry {
            enums: vec![("Var".to_string(), "Var".to_string(), true)],
            structs: vec![("Cfg".to_string(), "Cfg".to_string())],
            tuples: Default::default(),
        };
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("Option<String>").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap()
            .render(),
            "*string"
        );
    }

    #[test]
    fn when_map_type_with_option_of_data_enum_then_returns_interface() {
        let reg = TypeRegistry {
            enums: vec![("Var".to_string(), "Var".to_string(), true)],
            structs: vec![("Cfg".to_string(), "Cfg".to_string())],
            tuples: Default::default(),
        };
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("Option<Self>").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap(),
            GoType::Interface("Var".to_string())
        );
    }

    #[test]
    fn when_map_type_with_hashmap_then_returns_map() {
        let reg = TypeRegistry {
            enums: vec![("Var".to_string(), "Var".to_string(), true)],
            structs: vec![("Cfg".to_string(), "Cfg".to_string())],
            tuples: Default::default(),
        };
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("&HashMap<String, String>").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap()
            .render(),
            "map[string]string"
        );
    }

    #[test]
    fn when_map_type_with_struct_then_returns_named_struct() {
        let reg = TypeRegistry {
            enums: vec![("Var".to_string(), "Var".to_string(), true)],
            structs: vec![("Cfg".to_string(), "Cfg".to_string())],
            tuples: Default::default(),
        };
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("&Cfg").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap(),
            GoType::Struct("Cfg".to_string())
        );
    }

    #[test]
    fn when_map_type_with_option_of_struct_then_returns_pointer() {
        let reg = TypeRegistry {
            enums: vec![("Var".to_string(), "Var".to_string(), true)],
            structs: vec![("Cfg".to_string(), "Cfg".to_string())],
            tuples: Default::default(),
        };
        assert_eq!(
            map_type(
                &syn::parse_str::<syn::Type>("Option<Cfg>").unwrap(),
                Some("Var"),
                &reg
            )
            .unwrap()
            .render(),
            "*Cfg"
        );
    }

    #[test]
    fn when_map_type_with_unknown_type_then_returns_error() {
        let reg = TypeRegistry {
            enums: vec![("Var".to_string(), "Var".to_string(), true)],
            structs: vec![("Cfg".to_string(), "Cfg".to_string())],
            tuples: Default::default(),
        };
        let ty: syn::Type = syn::parse_str("File").unwrap();
        assert!(map_type(&ty, None, &reg).is_err());
    }
}
