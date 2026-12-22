mod matching;

use std::collections::HashSet;

use crate::error::{Error, Reason};
use crate::names::ExportedName;
use crate::primitive::{Arithmetic, Operator, Sign};
use crate::program::{
    Block, Expr, Function, Kind, Let, Local, LocalId, Referent, Type, TypeId, Usage,
};
use crate::resolve::library::str_method;
use crate::resolve::unknowns::{Inferred, Literal, Mismatch, Unknown, Unknowns, Unsolved};
use crate::resolve::{
    Declaration, DerivedEquality, Field, Inside, Items, Signature, Variant, integer, ty,
};
use crate::syntax;

const REFERENCE_TO_STR: Inferred = Inferred::Known(Type::Reference(Referent::Str));
const REFERENCE_TO_STRING: Inferred = Inferred::Known(Type::Reference(Referent::String));

type OpenExpr = Expr<Inferred, Unknown>;

fn common(first: Inferred, second: Inferred) -> Inferred {
    match (first, second) {
        (first, second) if first == second => first,
        (
            Inferred::Known(Type::Reference(first) | Type::ReferenceToReference(first)),
            Inferred::Known(Type::Reference(second) | Type::ReferenceToReference(second)),
        ) => Inferred::Known(Type::Reference(match (first, second) {
            (Referent::Str, Referent::String) | (Referent::String, Referent::Str) => Referent::Str,
            (first, _) => first,
        })),
        (first, _) => first,
    }
}

fn behind_references(ty: Inferred) -> Inferred {
    match ty {
        Inferred::Known(Type::Reference(referent) | Type::ReferenceToReference(referent)) => {
            Inferred::Known(referent.ty().unwrap_or(Type::Reference(referent)))
        }
        ty => ty,
    }
}

struct Inference<'a> {
    items: &'a Items<'a>,
    locals: Vec<(String, Inferred)>,
    reads: Vec<LocalId>,
    visible: Vec<LocalId>,
    unknowns: Unknowns,
}

pub(crate) fn function(
    items: &Items<'_>,
    signature: &Signature,
    source: &syntax::Function,
) -> Result<Function, Error> {
    let names = source.parameters.iter();
    let names = names.map(|parameter| parameter.name.text.clone());
    let types = signature.parameters.iter().map(|ty| Inferred::Known(*ty));
    let locals: Vec<(String, Inferred)> = names.zip(types).collect();
    let parameters: Vec<LocalId> = (0..locals.len()).map(LocalId).collect();

    let mut inference = Inference {
        items,
        locals,
        reads: Vec::new(),
        visible: parameters.clone(),
        unknowns: Unknowns::default(),
    };
    let body = inference.block(&source.body)?;
    let result = Inferred::Known(signature.result);
    inference.coerce(source.body.value.line, body.value.ty, result)?;

    let solution = inference
        .unknowns
        .solve()
        .map_err(|Unsolved(literal)| Error {
            line: literal.line,
            reason: Reason::Meaning {
                construct: "type of the integer",
                name: literal.magnitude.to_string(),
            },
        })?;
    let read: HashSet<LocalId> = inference.reads.into_iter().collect();
    let locals = (0..).map(LocalId).zip(inference.locals);
    let locals = locals.map(|(id, (name, ty))| Local {
        name,
        ty: solution.ty(ty),
        usage: match read.contains(&id) {
            true => Usage::Read,
            false => Usage::NeverRead,
        },
    });
    Ok(Function {
        name: signature.name.clone(),
        parameters,
        locals: locals.collect(),
        result: signature.result,
        body: body.map(
            &|ty| solution.ty(ty),
            &|integer| solution.integer(integer),
            &read,
        ),
    })
}

impl<'a> Inference<'a> {
    fn variant(&self, path: &syntax::Path) -> Result<(TypeId, Variant<'a>), Error> {
        let syntax::Path {
            definition,
            variant,
        } = path;
        let found = (definition.text.as_str(), variant.text.as_str());
        let found = self.items.variants.get(&found).copied();
        found.ok_or_else(|| Error {
            line: definition.line,
            reason: Reason::Meaning {
                construct: "path",
                name: format!("{}::{}", definition.text, variant.text),
            },
        })
    }

    fn block(&mut self, source: &syntax::Block) -> Result<Block<Inferred, Unknown>, Error> {
        let outside = self.visible.len();
        let lets = source
            .lets
            .iter()
            .map(|binding| {
                let (init, ty) = match &binding.ty {
                    Some(written) => {
                        let ty = Inferred::Known(ty(&self.items.types, written)?);
                        (self.typed(&binding.init, ty)?, ty)
                    }
                    None => {
                        let init = self.expr(&binding.init)?;
                        let ty = init.ty;
                        (init, ty)
                    }
                };
                let local = LocalId(self.locals.len());
                self.locals.push((binding.name.text.clone(), ty));
                self.visible.push(local);
                Ok(Let { local, init })
            })
            .collect::<Result<_, Error>>()?;
        let value = Box::new(self.expr(&source.value)?);
        self.visible.truncate(outside);
        Ok(Block { lets, value })
    }

    fn coerce(&mut self, line: usize, found: Inferred, expected: Inferred) -> Result<(), Error> {
        if (found, expected) == (REFERENCE_TO_STRING, REFERENCE_TO_STR) {
            return Ok(());
        }
        if let (
            Inferred::Known(Type::ReferenceToReference(referent)),
            Inferred::Known(Type::Reference(_)),
        ) = (found, expected)
        {
            let found = Inferred::Known(Type::Reference(referent));
            return self.coerce(line, found, expected);
        }
        let equated = self.unknowns.equate(found, expected);
        equated.map_err(|Mismatch| Error {
            line,
            reason: Reason::Types,
        })
    }

    fn typed(&mut self, source: &syntax::Expr, expected: Inferred) -> Result<OpenExpr, Error> {
        let expr = self.expr(source)?;
        self.coerce(source.line, expr.ty, expected)?;
        Ok(expr)
    }

    fn fields(
        &mut self,
        line: usize,
        declared: &[Field],
        source: &[(syntax::Name, syntax::Expr)],
    ) -> Result<Vec<(ExportedName, OpenExpr)>, Error> {
        let unsupported = |line, construct, name: &str| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let given = |fields: &[(syntax::Name, syntax::Expr)], name: &str| {
            fields.iter().any(|(field, _)| field.text == name)
        };
        let values = source.iter().enumerate().map(|(index, (name, value))| {
            let unsupported = |construct| unsupported(name.line, construct, &name.text);
            let mut declared = declared.iter();
            let field = declared.find(|field| field.rust_name == name.text);
            let field = field.ok_or_else(|| unsupported("field"))?;
            if given(&source[..index], &name.text) {
                return Err(unsupported("second value for field"));
            }
            let value = self.typed(value, Inferred::Known(field.ty))?;
            Ok((field.name.clone(), value))
        });
        let values = values.collect::<Result<_, _>>()?;
        let mut declared = declared.iter();
        match declared.find(|field| !given(source, &field.rust_name)) {
            Some(missing) => Err(unsupported(line, "missing field", &missing.rust_name)),
            None => Ok(values),
        }
    }

    fn expr(&mut self, source: &syntax::Expr) -> Result<OpenExpr, Error> {
        let line = source.line;
        let unsupported = |construct, name: &str| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        };
        let mistyped = || {
            let reason = Reason::Types;
            Err(Error { line, reason })
        };
        let bool = Inferred::Known(Type::Bool);
        match &source.kind {
            syntax::Kind::Bool(value) => Ok(Expr {
                ty: bool,
                kind: Kind::Bool(*value),
            }),
            syntax::Kind::Integer { magnitude, suffix } => {
                let magnitude = *magnitude;
                let suffix = match suffix {
                    None => None,
                    Some(suffix) => match integer(suffix) {
                        Some(integer) => Some(integer),
                        None => return unsupported("type", suffix),
                    },
                };
                let ty = self.unknowns.integer(Literal { line, magnitude }, suffix);
                let sign = Sign::Positive;
                Ok(Expr {
                    ty: Inferred::Integer(ty),
                    kind: Kind::Integer {
                        ty,
                        sign,
                        magnitude,
                    },
                })
            }
            syntax::Kind::Text(value) => Ok(Expr {
                ty: REFERENCE_TO_STR,
                kind: Kind::Text(value.clone()),
            }),
            syntax::Kind::Local(name) => {
                let mut visible = self.visible.iter().rev();
                let Some(id) = visible.find(|id| &self.locals[id.0].0 == name) else {
                    return unsupported("name", name);
                };
                self.reads.push(*id);
                Ok(Expr {
                    ty: self.locals[id.0].1,
                    kind: Kind::Local(*id),
                })
            }
            syntax::Kind::Borrow(operand) => {
                let operand = self.expr(operand)?;
                match operand.ty {
                    Inferred::Known(Type::String) => Ok(Expr {
                        ty: REFERENCE_TO_STRING,
                        kind: Kind::Borrow(Box::new(operand)),
                    }),
                    Inferred::Known(Type::Defined(id)) => Ok(Expr {
                        ty: Inferred::Known(Type::Reference(Referent::Defined(id))),
                        kind: Kind::Borrow(Box::new(operand)),
                    }),
                    Inferred::Known(Type::Reference(_) | Type::ReferenceToReference(_)) => {
                        unsupported("operator on a reference", "&")
                    }
                    Inferred::Known(Type::Bool) => unsupported("operator on a bool", "&"),
                    Inferred::Known(Type::Integer(_)) | Inferred::Integer(_) => {
                        unsupported("operator on an integer", "&")
                    }
                }
            }
            syntax::Kind::Dereference(operand) => {
                let operand = self.expr(operand)?;
                let ty = match operand.ty {
                    Inferred::Known(Type::Reference(referent)) => referent.ty(),
                    Inferred::Known(Type::ReferenceToReference(referent)) => {
                        Some(Type::Reference(referent))
                    }
                    _ => return mistyped(),
                };
                match ty {
                    Some(ty) => Ok(Expr {
                        ty: Inferred::Known(ty),
                        kind: Kind::Dereference(Box::new(operand)),
                    }),
                    None => unsupported("operator on a string", "*"),
                }
            }
            syntax::Kind::Not(operand) => {
                let operand = self.expr(operand)?;
                match behind_references(operand.ty) {
                    Inferred::Known(Type::Bool) => Ok(Expr {
                        ty: bool,
                        kind: Kind::Not(Box::new(operand)),
                    }),
                    Inferred::Known(Type::Integer(_)) | Inferred::Integer(_) => {
                        unsupported("operator on an integer", "!")
                    }
                    Inferred::Known(
                        Type::String
                        | Type::Defined(_)
                        | Type::Reference(_)
                        | Type::ReferenceToReference(_),
                    ) => mistyped(),
                }
            }
            syntax::Kind::Negative(operand) => {
                let operand = self.expr(operand)?;
                let ty = behind_references(operand.ty);
                let (Inferred::Known(Type::Integer(_)) | Inferred::Integer(_)) = ty else {
                    return mistyped();
                };
                let kind = match operand.kind {
                    Kind::Integer {
                        ty,
                        sign: Sign::Positive,
                        magnitude,
                    } => Kind::Integer {
                        ty,
                        sign: Sign::Negative,
                        magnitude,
                    },
                    _ => Kind::Negative(Box::new(operand)),
                };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Arithmetic {
                operator,
                left,
                right,
            } => {
                let left = self.expr(left)?;
                let ty = behind_references(left.ty);
                match (operator, ty) {
                    (Arithmetic::Add, Inferred::Known(Type::String)) => {
                        return unsupported("operator on a string", "+");
                    }
                    (
                        _,
                        Inferred::Known(
                            Type::Bool
                            | Type::String
                            | Type::Defined(_)
                            | Type::Reference(_)
                            | Type::ReferenceToReference(_),
                        ),
                    ) => {
                        return mistyped();
                    }
                    (_, Inferred::Known(Type::Integer(_)) | Inferred::Integer(_)) => {}
                }
                let line = right.line;
                let right = self.expr(right)?;
                self.coerce(line, behind_references(right.ty), ty)?;
                let kind = Kind::Arithmetic {
                    operator: *operator,
                    left: Box::new(left),
                    right: Box::new(right),
                };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Binary {
                operator,
                left,
                right,
            } => {
                let left = match operator {
                    Operator::Logical(_) => self.typed(left, bool)?,
                    Operator::Equality(_) | Operator::Ordering(_) => self.expr(left)?,
                };
                let line = right.line;
                let right = self.expr(right)?;
                match (operator, left.ty, right.ty) {
                    (
                        Operator::Equality(_),
                        REFERENCE_TO_STR,
                        Inferred::Known(Type::String) | REFERENCE_TO_STRING,
                    )
                    | (
                        Operator::Equality(_),
                        Inferred::Known(Type::String) | REFERENCE_TO_STRING,
                        REFERENCE_TO_STR,
                    )
                    | (
                        Operator::Equality(_),
                        REFERENCE_TO_STRING,
                        Inferred::Known(Type::ReferenceToReference(Referent::Str)),
                    )
                    | (
                        Operator::Equality(_),
                        Inferred::Known(Type::ReferenceToReference(Referent::Str)),
                        REFERENCE_TO_STRING,
                    )
                    | (
                        Operator::Equality(_),
                        Inferred::Known(Type::ReferenceToReference(
                            Referent::Str | Referent::String,
                        )),
                        Inferred::Known(Type::ReferenceToReference(
                            Referent::Str | Referent::String,
                        )),
                    ) => {}
                    _ => self.coerce(line, right.ty, left.ty)?,
                }
                let compared = match behind_references(left.ty) {
                    Inferred::Known(Type::Defined(id)) => Some(&self.items.declarations[id.0]),
                    _ => None,
                };
                match (operator, compared) {
                    (Operator::Ordering(_), None) if behind_references(left.ty) == bool => {
                        return unsupported("ordering of", "bool");
                    }
                    (Operator::Ordering(_), Some(declaration)) => {
                        return unsupported("ordering of", &declaration.rust_name.text);
                    }
                    (
                        Operator::Equality(_),
                        Some(Declaration {
                            rust_name,
                            equality: DerivedEquality::Missing,
                            ..
                        }),
                    ) => return unsupported("equality of", &rust_name.text),
                    _ => {}
                }
                let kind = Kind::Binary {
                    operator: *operator,
                    left: Box::new(left),
                    right: Box::new(right),
                };
                Ok(Expr { ty: bool, kind })
            }
            syntax::Kind::Call {
                function,
                arguments,
            } => {
                let Some(signature) = self.items.functions.get(function.as_str()) else {
                    return unsupported("function", function);
                };
                if arguments.len() != signature.parameters.len() {
                    return unsupported("number of arguments for", function);
                }
                let arguments = arguments
                    .iter()
                    .zip(&signature.parameters)
                    .map(|(argument, ty)| self.typed(argument, Inferred::Known(*ty)))
                    .collect::<Result<_, _>>()?;
                let function = signature.name.clone();
                Ok(Expr {
                    ty: Inferred::Known(signature.result),
                    kind: Kind::Call {
                        function,
                        arguments,
                    },
                })
            }
            syntax::Kind::Struct { name, fields } => {
                let id = self.items.types.get(name.as_str());
                let found = id.map(|id| (*id, &self.items.declarations[id.0]));
                let Some((
                    id,
                    Declaration {
                        name,
                        inside: Inside::Struct(declared),
                        ..
                    },
                )) = found
                else {
                    return unsupported("struct", name);
                };
                let ty = Inferred::Known(Type::Defined(id));
                let fields = self.fields(line, declared, fields)?;
                let name = name.clone();
                let kind = Kind::Struct { name, fields };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Variant { path, fields } => {
                let (id, variant) = self.variant(path)?;
                let declared = match variant {
                    Variant::Unit(_) => &[],
                    Variant::WithFields(_, declared) => declared,
                };
                let fields = match fields {
                    syntax::Fields::Named(values) => self.fields(line, declared, values)?,
                    syntax::Fields::Tuple(values) if values.len() == declared.len() => {
                        let values = declared.iter().zip(values).map(|(field, value)| {
                            let value = self.typed(value, Inferred::Known(field.ty))?;
                            Ok((field.name.clone(), value))
                        });
                        values.collect::<Result<_, _>>()?
                    }
                    syntax::Fields::Unit if declared.is_empty() => Vec::new(),
                    syntax::Fields::Unit | syntax::Fields::Tuple(_) => {
                        return unsupported("number of fields for", &path.variant.text);
                    }
                };
                let kind = match variant {
                    Variant::Unit(name) => Kind::Unit(name.clone()),
                    Variant::WithFields(name, _) => {
                        let name = name.clone();
                        Kind::Struct { name, fields }
                    }
                };
                let ty = Inferred::Known(Type::Defined(id));
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Method {
                receiver,
                method,
                arguments,
            } => {
                let receiver = self.expr(receiver)?;
                let line = method.line;
                let unsupported = |construct| {
                    let name = method.text.clone();
                    let reason = Reason::Meaning { construct, name };
                    Err(Error { line, reason })
                };
                let found = match behind_references(receiver.ty) {
                    Inferred::Known(
                        Type::String | Type::Reference(_) | Type::ReferenceToReference(_),
                    ) => str_method(&method.text),
                    Inferred::Known(Type::Defined(id)) => {
                        return unsupported(match self.items.declarations[id.0].inside {
                            Inside::Struct(_) => "method of a struct",
                            Inside::Units(_) | Inside::Variants(_) => "method of an enum",
                        });
                    }
                    Inferred::Known(Type::Bool) => {
                        return unsupported("method of a bool");
                    }
                    Inferred::Known(Type::Integer(_)) | Inferred::Integer(_) => {
                        return unsupported("method of an integer");
                    }
                };
                let Some((method, result)) = found else {
                    return unsupported("method of a string");
                };
                if !arguments.is_empty() {
                    return unsupported("number of arguments for");
                }
                let receiver = Box::new(receiver);
                Ok(Expr {
                    ty: Inferred::Known(result),
                    kind: Kind::StrMethod { method, receiver },
                })
            }
            syntax::Kind::Field { receiver, field } => {
                let receiver = self.expr(receiver)?;
                let construct = match behind_references(receiver.ty) {
                    Inferred::Known(Type::Defined(id)) => {
                        match &self.items.declarations[id.0].inside {
                            Inside::Struct(declared) => {
                                let mut declared = declared.iter();
                                let found = declared.find(|found| found.rust_name == field.text);
                                if let Some(field) = found {
                                    let ty = Inferred::Known(field.ty);
                                    let receiver = Box::new(receiver);
                                    let field = field.name.clone();
                                    let kind = Kind::Field { receiver, field };
                                    return Ok(Expr { ty, kind });
                                }
                                "field"
                            }
                            Inside::Units(_) | Inside::Variants(_) => "field of an enum",
                        }
                    }
                    Inferred::Known(Type::Bool) => "field of a bool",
                    Inferred::Known(Type::Integer(_)) | Inferred::Integer(_) => {
                        "field of an integer"
                    }
                    Inferred::Known(
                        Type::String | Type::Reference(_) | Type::ReferenceToReference(_),
                    ) => "field of a string",
                };
                let name = field.text.clone();
                let reason = Reason::Meaning { construct, name };
                Err(Error {
                    line: field.line,
                    reason,
                })
            }
            syntax::Kind::If {
                condition,
                then,
                otherwise,
            } => {
                let condition = Box::new(self.typed(condition, bool)?);
                let line = otherwise.value.line;
                let then = self.block(then)?;
                let otherwise = self.block(otherwise)?;
                let ty = common(then.value.ty, otherwise.value.ty);
                self.coerce(line, then.value.ty, ty)?;
                self.coerce(line, otherwise.value.ty, ty)?;
                let kind = Kind::If {
                    condition,
                    then,
                    otherwise,
                };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Match { subject, arms } => self.matching(subject, arms),
            syntax::Kind::Block(block) => {
                let block = self.block(block)?;
                if block.lets.is_empty() {
                    return Ok(*block.value);
                }
                let ty = block.value.ty;
                let kind = Kind::Block(block);
                Ok(Expr { ty, kind })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::hash::{BuildHasher, RandomState};

    use super::*;
    use crate::parse::parse;
    use crate::primitive::Integer;
    use crate::resolve::resolve;

    #[test]
    fn when_common_with_two_references_then_returns_the_type_both_become_in_either_order() {
        let [one, two] = [Type::Reference, Type::ReferenceToReference];
        let [text, string] = [Referent::Str, Referent::String];
        let others = [
            Referent::Bool,
            Referent::Integer(Integer::U8),
            Referent::Defined(TypeId(RandomState::new().hash_one(0) as usize)),
        ];
        let others = others.map(|other| (one(other), two(other), one(other)));
        let cases = [
            (one(text), two(text), one(text)),
            (one(text), one(string), one(text)),
            (one(text), two(string), one(text)),
            (two(text), one(string), one(text)),
            (two(text), two(string), one(text)),
            (one(string), two(string), one(string)),
            (two(text), two(text), two(text)),
            (two(string), two(string), two(string)),
        ];
        for (first, second, expected) in cases.into_iter().chain(others) {
            let [first, second, expected] = [first, second, expected].map(Inferred::Known);
            assert_eq!(common(first, second), expected, "{first:?} {second:?}");
            assert_eq!(common(second, first), expected, "{second:?} {first:?}");
        }
    }

    #[test]
    fn when_resolve_with_branches_of_mixed_references_then_returns_program() {
        let cases = [
            ("bool", "g(IF b1 ELSE b2)"),
            ("bool", "let c = IF b1 ELSE b2; g(c)"),
            ("bool", "IF b1 ELSE b2.is_empty()"),
            ("bool", "IF b1 ELSE b2 == a1"),
            ("&str", "IF b1 ELSE b2"),
            ("&str", "IF a2 ELSE b1"),
            ("&str", "IF a2 ELSE b2"),
            ("bool", "let c: &str = IF a2 ELSE b1; true"),
            ("bool", "h(IF a2 ELSE b2)"),
            ("&str", "let c = IF a1 ELSE a2; c"),
            ("&str", "let c = IF a1 ELSE b1; c"),
            ("&str", "let c = IF a1 ELSE b2; c"),
            ("&S", "let c = IF s1 ELSE s2; c"),
            ("bool", "let c = IF s1 ELSE s2; *c == *s1"),
        ];
        for (result, body) in cases {
            let (start, rest) = body.split_once("IF ").unwrap();
            let (first, rest) = rest.split_once(" ELSE ").unwrap();
            let (second, end) = rest.split_at(2);
            for (first, second) in [(first, second), (second, first)] {
                let branches = [
                    format!("(if d {{ {first} }} else {{ {second} }})"),
                    format!("(match d {{ true => {first}, false => {second} }})"),
                    format!("(match d {{ true => {first}, _ => {{ let e = 1u8; {second} }} }})"),
                ];
                for value in branches {
                    let source = format!(
                        "#[derive(PartialEq)] struct S {{ x: u8 }}
                        enum E {{ E(&'static str, String, &'static String, S, &'static S) }}
                        fn g(a: &String) -> bool {{ true }} fn h(a: &str) -> bool {{ true }}
                        fn f(d: bool, e: &E) -> {result} {{
                            match e {{ E::E(a2, b1, b2, s1, s2) => {{
                                let a1 = *a2;
                                {start}{value}{end}
                            }} }}
                        }}"
                    );
                    let program = resolve(&parse(&source).unwrap());
                    assert!(program.is_ok(), "{start}{value}{end}: {program:?}");
                }
            }
        }
    }
}
