mod matching;

use std::collections::HashSet;

use crate::error::{Error, Reason};
use crate::library::Constructor;
use crate::names::ExportedName;
use crate::primitive::{Arithmetic, Integer, Operator, Sign};
use crate::program::{
    Block, Constructed, Expr, Failure, Function, Kind, Let, Local, LocalId, StoredField, StrMethod,
    Type, Usage,
};
use crate::resolve::unknowns::{
    Inferred, Literal, Mismatch, Origin, Slot, Unknown, Unknowns, Unsolved, Value,
};
use crate::resolve::{
    Declaration, DerivedEquality, Field, Inside, Items, Signature, Variant, integer, ty,
};
use crate::syntax;

type OpenExpr = Expr<Inferred, Unknown>;

fn common(unknowns: &Unknowns, first: Inferred, second: Inferred) -> Inferred {
    match [first, second].map(|ty| unknowns.behind(ty)) {
        [(1.., Value::Str), (1.., Value::String)] | [(1.., Value::String), (1.., Value::Str)] => {
            Inferred::Value(Value::Str)
        }
        [(many, _), (few @ 1.., _)] if few < many => second,
        _ => first,
    }
}

struct OpenField {
    rust_name: String,
    stored: StoredField,
    ty: Inferred,
}

enum OpenVariant {
    Unit(ExportedName),
    WithFields(ExportedName, Vec<OpenField>),
    Constructed(Constructed<Slot, Slot>),
}

struct Comparison {
    line: usize,
    compared: Inferred,
}

fn without_equality<'a>(items: &'a Items<'_>, ty: &Type) -> Option<&'a Declaration<'a>> {
    match ty {
        Type::Defined(id) => {
            let declaration = &items.declarations[id.0];
            match declaration.equality {
                DerivedEquality::Missing => Some(declaration),
                DerivedEquality::Present => None,
            }
        }
        Type::Reference(inside) | Type::Option(inside) => without_equality(items, inside),
        Type::Result(value, error) => {
            without_equality(items, value).or_else(|| without_equality(items, error))
        }
        Type::Bool | Type::Integer(_) | Type::Str | Type::String => None,
    }
}

fn str_method(name: &str) -> Option<(StrMethod, Type)> {
    match name {
        "len" => Some((StrMethod::Len, Type::Integer(Integer::Usize))),
        "is_empty" => Some((StrMethod::IsEmpty, Type::Bool)),
        "to_string" => Some((StrMethod::ToString, Type::String)),
        _ => None,
    }
}

struct Inference<'a> {
    items: &'a Items<'a>,
    locals: Vec<(String, Inferred)>,
    reads: Vec<LocalId>,
    visible: Vec<LocalId>,
    unknowns: Unknowns,
    comparisons: Vec<Comparison>,
    result: Inferred,
}

pub(crate) fn function(
    items: &Items<'_>,
    signature: &Signature,
    source: &syntax::Function,
) -> Result<Function, Error> {
    let mut unknowns = Unknowns::default();
    let parameters = source.parameters.iter().zip(&signature.parameters);
    let locals = parameters.map(|(syntax::Parameter { name, .. }, ty)| {
        let ty = unknowns.declared(name.line, ty);
        (name.text.clone(), ty)
    });
    let locals: Vec<(String, Inferred)> = locals.collect();
    let parameters: Vec<LocalId> = (0..locals.len()).map(LocalId).collect();

    let line = source.name.line;
    let result = unknowns.declared(line, &signature.result);
    let mut inference = Inference {
        items,
        locals,
        reads: Vec::new(),
        visible: parameters.clone(),
        unknowns,
        comparisons: Vec::new(),
        result,
    };
    let body = inference.block(&source.body, Some(result))?;
    inference.coerce(source.body.value.line, body.value.ty, result)?;

    let solution = inference.unknowns.solve().map_err(|unsolved| {
        let (line, construct, name) = match unsolved {
            Unsolved::Integer(Literal { line, magnitude }) => {
                (line, "type of the integer", magnitude.to_string())
            }
            Unsolved::Argument(Origin { line, of }) => (line, "type argument of", of.to_string()),
            Unsolved::Size(Origin { line, of }) => {
                (line, "size of the type inside", of.to_string())
            }
        };
        let reason = Reason::Meaning { construct, name };
        Error { line, reason }
    })?;
    for Comparison { line, compared } in inference.comparisons {
        let missing = without_equality(items, &solution.ty(compared));
        if let Some(Declaration { rust_name, .. }) = missing {
            let construct = "equality of";
            let name = rust_name.text.clone();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
    }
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
        result: signature.result.clone(),
        body: body.map(
            &|ty| solution.ty(ty),
            &|integer| solution.integer(integer),
            &read,
        ),
    })
}

impl<'a> Inference<'a> {
    fn opened(&mut self, line: usize, fields: &[Field]) -> Vec<OpenField> {
        let fields = fields.iter().map(|field| OpenField {
            rust_name: field.rust_name.clone(),
            stored: field.stored.clone(),
            ty: self.unknowns.declared(line, &field.ty),
        });
        fields.collect()
    }

    fn constructed(
        &mut self,
        line: usize,
        constructor: Constructor,
        expected: Option<Inferred>,
    ) -> (Value, Constructed<Slot, Slot>) {
        let of = constructor.name();
        let origin = Origin { line, of };
        match constructor {
            Constructor::Some => {
                let value = self.unknowns.option(origin, expected);
                (Value::Option(value), Constructed::Some(value))
            }
            Constructor::None => {
                let value = self.unknowns.option(origin, expected);
                (Value::Option(value), Constructed::None(value))
            }
            Constructor::Ok => {
                let (value, error) = self.unknowns.result(origin, expected);
                (Value::Result(value, error), Constructed::Ok(value, error))
            }
            Constructor::Err => {
                let (value, error) = self.unknowns.result(origin, expected);
                (Value::Result(value, error), Constructed::Err(error, value))
            }
        }
    }

    fn variant(
        &mut self,
        path: &syntax::Path,
        expected: Option<Inferred>,
    ) -> Result<(Value, OpenVariant), Error> {
        let syntax::Path {
            definition,
            variant,
        } = path;
        let line = definition.line;
        let (definition, variant) = (definition.text.as_str(), variant.text.as_str());
        if !self.items.types.contains_key(definition)
            && let Some(constructor) = Constructor::new(variant)
            && constructor.library().name() == definition
        {
            let (ty, constructed) = self.constructed(line, constructor, expected);
            return Ok((ty, OpenVariant::Constructed(constructed)));
        }
        let Some((id, found)) = self.items.variants.get(&(definition, variant)).copied() else {
            let construct = "path";
            let name = format!("{definition}::{variant}");
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        };
        let variant = match found {
            Variant::Unit(name) => OpenVariant::Unit(name.clone()),
            Variant::WithFields(name, fields) => {
                OpenVariant::WithFields(name.clone(), self.opened(line, fields))
            }
        };
        Ok((Value::Defined(id), variant))
    }

    fn block(
        &mut self,
        source: &syntax::Block,
        expected: Option<Inferred>,
    ) -> Result<Block<Inferred, Unknown>, Error> {
        let outside = self.visible.len();
        let lets = source
            .lets
            .iter()
            .map(|binding| {
                let (init, ty) = match &binding.ty {
                    Some(written) => {
                        let ty = ty(&self.items.types, written)?;
                        let ty = self.unknowns.declared(binding.name.line, &ty);
                        (self.typed(&binding.init, ty)?, ty)
                    }
                    None => {
                        let init = self.expr(&binding.init, None)?;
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
        let value = Box::new(self.expr(&source.value, expected)?);
        self.visible.truncate(outside);
        Ok(Block { lets, value })
    }

    fn coerce(&mut self, line: usize, found: Inferred, expected: Inferred) -> Result<(), Error> {
        let (found, expected) = match [found, expected].map(|ty| self.unknowns.behind(ty)) {
            [(1.., Value::String), (_, Value::Str)] => return Ok(()),
            [(_, _), (_, Value::Open(_))] => (found, expected),
            [(many, found), (few @ 1.., expected)] if few < many => {
                (Inferred::Value(found), Inferred::Value(expected))
            }
            _ => (found, expected),
        };
        let equated = self.unknowns.equate(found, expected);
        equated.map_err(|Mismatch| Error {
            line,
            reason: Reason::Types,
        })
    }

    fn typed(&mut self, source: &syntax::Expr, expected: Inferred) -> Result<OpenExpr, Error> {
        let expr = self.expr(source, Some(expected))?;
        self.coerce(source.line, expr.ty, expected)?;
        Ok(expr)
    }

    fn fields(
        &mut self,
        line: usize,
        declared: &[OpenField],
        source: &[(syntax::Name, syntax::Expr)],
    ) -> Result<Vec<(StoredField, OpenExpr)>, Error> {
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
            let value = self.typed(value, field.ty)?;
            Ok((field.stored.clone(), value))
        });
        let values = values.collect::<Result<_, _>>()?;
        let mut declared = declared.iter();
        match declared.find(|field| !given(source, &field.rust_name)) {
            Some(missing) => Err(unsupported(line, "missing field", &missing.rust_name)),
            None => Ok(values),
        }
    }

    fn in_order(
        &mut self,
        line: usize,
        variant: &str,
        declared: &[OpenField],
        values: &[syntax::Expr],
    ) -> Result<Vec<(StoredField, OpenExpr)>, Error> {
        if values.len() != declared.len() {
            let construct = "number of fields for";
            let name = variant.to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        let values = declared.iter().zip(values).map(|(field, value)| {
            let value = self.typed(value, field.ty)?;
            Ok((field.stored.clone(), value))
        });
        values.collect()
    }

    fn given(
        &mut self,
        line: usize,
        path: &syntax::Path,
        declared: &[OpenField],
        values: &syntax::Fields<syntax::Expr, (syntax::Name, syntax::Expr)>,
    ) -> Result<Vec<(StoredField, OpenExpr)>, Error> {
        let variant = &path.variant.text;
        match values {
            syntax::Fields::Named(values) => self.fields(line, declared, values),
            syntax::Fields::Tuple(values) => self.in_order(line, variant, declared, values),
            syntax::Fields::Unit => self.in_order(line, variant, declared, &[]),
        }
    }

    fn constructor(
        &mut self,
        line: usize,
        constructor: Constructor,
        values: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let (ty, constructed) = self.constructed(line, constructor, expected);
        let kind = self.construction(line, constructed, values)?;
        let ty = Inferred::Value(ty);
        Ok(Expr { ty, kind })
    }

    fn construction(
        &mut self,
        line: usize,
        constructed: Constructed<Slot, Slot>,
        values: &[syntax::Expr],
    ) -> Result<Kind<Inferred, Unknown>, Error> {
        let open = |slot| Inferred::Value(Value::Open(slot));
        let mut boxed = |value, slot| Ok(Box::new(self.typed(value, open(slot))?));
        let constructed = match (constructed, values) {
            (Constructed::Some(slot), [value]) => Constructed::Some(boxed(value, slot)?),
            (Constructed::None(missing), []) => Constructed::None(open(missing)),
            (Constructed::Ok(slot, missing), [value]) => {
                Constructed::Ok(boxed(value, slot)?, open(missing))
            }
            (Constructed::Err(slot, missing), [value]) => {
                Constructed::Err(boxed(value, slot)?, open(missing))
            }
            (constructed, _) => {
                let construct = "number of fields for";
                let name = constructed.constructor().name().to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
        };
        Ok(Kind::Constructed(constructed))
    }

    fn same_error(&mut self, line: usize, found: Slot, expected: Slot) -> Result<(), Error> {
        let types = [found, expected].map(|slot| Inferred::Value(Value::Open(slot)));
        let [found, expected] = types.map(|ty| self.unknowns.found(ty));
        let from_i32 = matches!(
            (found, expected),
            (
                Inferred::Value(Value::OpenInteger(_)),
                Inferred::Value(Value::Integer(Integer::I64)),
            )
        );
        match (from_i32, self.unknowns.equate(found, expected)) {
            (false, Ok(())) => Ok(()),
            (true, _) | (_, Err(Mismatch)) => Err(Error {
                line,
                reason: Reason::Meaning {
                    construct: "conversion of the error by",
                    name: "?".to_string(),
                },
            }),
        }
    }

    fn expr(
        &mut self,
        source: &syntax::Expr,
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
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
        let bool = Inferred::Value(Value::Bool);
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
                    ty: Inferred::Value(Value::OpenInteger(ty)),
                    kind: Kind::Integer {
                        ty,
                        sign,
                        magnitude,
                    },
                })
            }
            syntax::Kind::Text(value) => Ok(Expr {
                ty: Inferred::Value(Value::Str),
                kind: Kind::Text(value.clone()),
            }),
            syntax::Kind::Local(name) => {
                if !self.items.functions.contains_key(name.as_str())
                    && let Some(constructor) = Constructor::new(name)
                {
                    return self.constructor(line, constructor, &[], expected);
                }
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
                let expected = match expected.map(|ty| self.unknowns.found(ty)) {
                    Some(Inferred::Reference(to)) => Some(Inferred::Value(Value::Open(to))),
                    _ => None,
                };
                let operand = self.expr(operand, expected)?;
                match self.unknowns.behind(operand.ty) {
                    (
                        0,
                        Value::String | Value::Defined(_) | Value::Option(_) | Value::Result(..),
                    ) => Ok(Expr {
                        ty: self.unknowns.reference(line, operand.ty),
                        kind: Kind::Borrow(Box::new(operand)),
                    }),
                    (0, Value::Bool) => unsupported("operator on a bool", "&"),
                    (0, Value::Integer(_) | Value::OpenInteger(_)) => {
                        unsupported("operator on an integer", "&")
                    }
                    (0, Value::Open(_)) => {
                        unsupported("operator on a value without a known type", "&")
                    }
                    _ => unsupported("operator on a reference", "&"),
                }
            }
            syntax::Kind::Dereference(operand) => {
                let operand = self.expr(operand, None)?;
                match self.unknowns.found(operand.ty) {
                    Inferred::Reference(to) => Ok(Expr {
                        ty: Inferred::Value(Value::Open(to)),
                        kind: Kind::Dereference(Box::new(operand)),
                    }),
                    Inferred::Value(Value::Str) => unsupported("operator on a string", "*"),
                    Inferred::Value(_) => mistyped(),
                }
            }
            syntax::Kind::Not(operand) => {
                let operand = self.expr(operand, None)?;
                match self.unknowns.behind(operand.ty).1 {
                    Value::Bool => Ok(Expr {
                        ty: bool,
                        kind: Kind::Not(Box::new(operand)),
                    }),
                    Value::Integer(_) | Value::OpenInteger(_) => {
                        unsupported("operator on an integer", "!")
                    }
                    Value::Str
                    | Value::String
                    | Value::Defined(_)
                    | Value::Option(_)
                    | Value::Result(..)
                    | Value::Open(_) => mistyped(),
                }
            }
            syntax::Kind::Negative(operand) => {
                let operand = self.expr(operand, None)?;
                let (_, value) = self.unknowns.behind(operand.ty);
                let (Value::Integer(_) | Value::OpenInteger(_)) = value else {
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
                let ty = Inferred::Value(value);
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Arithmetic {
                operator,
                left,
                right,
            } => {
                let left = self.expr(left, None)?;
                let (_, value) = self.unknowns.behind(left.ty);
                match (operator, value) {
                    (Arithmetic::Add, Value::String) => {
                        return unsupported("operator on a string", "+");
                    }
                    (_, Value::Integer(_) | Value::OpenInteger(_)) => {}
                    _ => return mistyped(),
                }
                let line = right.line;
                let right = self.expr(right, None)?;
                let ty = Inferred::Value(value);
                let (_, operand) = self.unknowns.behind(right.ty);
                self.coerce(line, Inferred::Value(operand), ty)?;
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
                    Operator::Equality(_) | Operator::Ordering(_) => self.expr(left, None)?,
                };
                let line_of_right = right.line;
                let right = self.expr(right, Some(left.ty))?;
                let sides = [left.ty, right.ty].map(|ty| self.unknowns.behind(ty));
                match (operator, sides) {
                    (
                        Operator::Equality(_),
                        [(of_str, Value::Str), (of_string, Value::String)]
                        | [(of_string, Value::String), (of_str, Value::Str)],
                    ) if of_str == of_string || of_str == of_string + 1 => {}
                    _ => self.coerce(line_of_right, right.ty, left.ty)?,
                }
                let (_, compared) = self.unknowns.behind(left.ty);
                match (operator, compared) {
                    (Operator::Ordering(_), Value::Bool) => {
                        return unsupported("ordering of", "bool");
                    }
                    (Operator::Ordering(_), Value::Defined(id)) => {
                        let declaration = &self.items.declarations[id.0];
                        return unsupported("ordering of", &declaration.rust_name.text);
                    }
                    (Operator::Ordering(_), Value::Option(_)) => {
                        return unsupported("ordering of", "Option");
                    }
                    (Operator::Ordering(_), Value::Result(..)) => {
                        return unsupported("ordering of", "Result");
                    }
                    (Operator::Ordering(_), Value::Open(_)) => return mistyped(),
                    (Operator::Equality(_), _) => self.comparisons.push(Comparison {
                        line,
                        compared: Inferred::Value(compared),
                    }),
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
                    return match Constructor::new(function) {
                        Some(constructor) => {
                            self.constructor(line, constructor, arguments, expected)
                        }
                        None => unsupported("function", function),
                    };
                };
                if arguments.len() != signature.parameters.len() {
                    return unsupported("number of arguments for", function);
                }
                let arguments = arguments
                    .iter()
                    .zip(&signature.parameters)
                    .map(|(argument, ty)| {
                        let ty = self.unknowns.declared(argument.line, ty);
                        self.typed(argument, ty)
                    })
                    .collect::<Result<_, _>>()?;
                let function = signature.name.clone();
                Ok(Expr {
                    ty: self.unknowns.declared(line, &signature.result),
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
                let ty = Inferred::Value(Value::Defined(id));
                let declared = self.opened(line, declared);
                let fields = self.fields(line, &declared, fields)?;
                let name = name.clone();
                let kind = Kind::Struct { name, fields };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Variant { path, fields } => {
                let (ty, variant) = self.variant(path, expected)?;
                let kind = match variant {
                    OpenVariant::Unit(name) => {
                        self.given(line, path, &[], fields)?;
                        Kind::Unit(name)
                    }
                    OpenVariant::WithFields(name, declared) => {
                        let fields = self.given(line, path, &declared, fields)?;
                        Kind::Struct { name, fields }
                    }
                    OpenVariant::Constructed(constructed) => {
                        let values = match fields {
                            syntax::Fields::Unit => &[][..],
                            syntax::Fields::Tuple(values) => values,
                            syntax::Fields::Named(values) => match values.first() {
                                None => &[],
                                Some((name, _)) => {
                                    let line = name.line;
                                    let construct = "field";
                                    let name = name.text.clone();
                                    let reason = Reason::Meaning { construct, name };
                                    return Err(Error { line, reason });
                                }
                            },
                        };
                        self.construction(line, constructed, values)?
                    }
                };
                let ty = Inferred::Value(ty);
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Method {
                receiver,
                method,
                arguments,
            } => {
                let receiver = self.expr(receiver, None)?;
                let line = method.line;
                let unsupported = |construct| {
                    let name = method.text.clone();
                    let reason = Reason::Meaning { construct, name };
                    Err(Error { line, reason })
                };
                let found = match self.unknowns.behind(receiver.ty).1 {
                    Value::Str | Value::String => str_method(&method.text),
                    Value::Defined(id) => {
                        return unsupported(match self.items.declarations[id.0].inside {
                            Inside::Struct(_) => "method of a struct",
                            Inside::Units(_) | Inside::Variants(_) => "method of an enum",
                        });
                    }
                    Value::Bool => {
                        return unsupported("method of a bool");
                    }
                    Value::Integer(_) | Value::OpenInteger(_) => {
                        return unsupported("method of an integer");
                    }
                    Value::Option(_) => return unsupported("method of an Option"),
                    Value::Result(..) => return unsupported("method of a Result"),
                    Value::Open(_) => {
                        return unsupported("method of a value without a known type");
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
                    ty: self.unknowns.declared(line, &result),
                    kind: Kind::StrMethod { method, receiver },
                })
            }
            syntax::Kind::Field { receiver, field } => {
                let receiver = self.expr(receiver, None)?;
                let construct = match self.unknowns.behind(receiver.ty).1 {
                    Value::Defined(id) => match &self.items.declarations[id.0].inside {
                        Inside::Struct(declared) => {
                            let mut declared = declared.iter();
                            let found = declared.find(|found| found.rust_name == field.text);
                            if let Some(field) = found {
                                let ty = self.unknowns.declared(line, &field.ty);
                                let receiver = Box::new(receiver);
                                let kind = Kind::Field {
                                    receiver,
                                    field: field.stored.clone(),
                                };
                                return Ok(Expr { ty, kind });
                            }
                            "field"
                        }
                        Inside::Units(_) | Inside::Variants(_) => "field of an enum",
                    },
                    Value::Bool => "field of a bool",
                    Value::Integer(_) | Value::OpenInteger(_) => "field of an integer",
                    Value::Str | Value::String => "field of a string",
                    Value::Option(_) => "field of an Option",
                    Value::Result(..) => "field of a Result",
                    Value::Open(_) => "field of a value without a known type",
                };
                let name = field.text.clone();
                let reason = Reason::Meaning { construct, name };
                Err(Error {
                    line: field.line,
                    reason,
                })
            }
            syntax::Kind::Try { operand, line } => {
                let operand = Box::new(self.expr(operand, None)?);
                let types = [operand.ty, self.result].map(|ty| self.unknowns.found(ty));
                let (inside, failure) = match types {
                    [
                        Inferred::Value(Value::Option(inside)),
                        Inferred::Value(Value::Option(missing)),
                    ] => {
                        let missing = Inferred::Value(Value::Open(missing));
                        (inside, Failure::None(missing))
                    }
                    [
                        Inferred::Value(Value::Result(value, error)),
                        Inferred::Value(Value::Result(missing, expected)),
                    ] => {
                        self.same_error(*line, error, expected)?;
                        let missing = Inferred::Value(Value::Open(missing));
                        (value, Failure::Err(missing))
                    }
                    _ => {
                        let line = *line;
                        let reason = Reason::Types;
                        return Err(Error { line, reason });
                    }
                };
                let ty = Inferred::Value(Value::Open(inside));
                let kind = Kind::Try { operand, failure };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::If {
                condition,
                then,
                otherwise,
            } => {
                let condition = Box::new(self.typed(condition, bool)?);
                let line = otherwise.value.line;
                let then = self.block(then, expected)?;
                let otherwise = self.block(otherwise, expected)?;
                let ty = common(&self.unknowns, then.value.ty, otherwise.value.ty);
                self.coerce(line, then.value.ty, ty)?;
                self.coerce(line, otherwise.value.ty, ty)?;
                let kind = Kind::If {
                    condition,
                    then,
                    otherwise,
                };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Match { subject, arms } => self.matching(subject, arms, expected),
            syntax::Kind::Block(block) => {
                let block = self.block(block, expected)?;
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
    use crate::program::TypeId;
    use crate::resolve::resolve;

    #[test]
    fn when_common_with_two_references_then_returns_the_type_both_become_in_either_order() {
        let mut unknowns = Unknowns::default();
        let line = RandomState::new().hash_one("line") as usize;
        let id = TypeId(RandomState::new().hash_one(0) as usize);
        let others = [Value::Integer(Integer::U8), Value::Defined(id)];
        let others = others.map(|other| {
            let one = unknowns.reference(line, Inferred::Value(other));
            (one, unknowns.reference(line, one), one)
        });
        let (text, string) = (
            Inferred::Value(Value::Str),
            unknowns.reference(line, Inferred::Value(Value::String)),
        );
        let two_to_text = unknowns.reference(line, text);
        let two_to_string = unknowns.reference(line, string);
        let cases = [
            (text, two_to_text, text),
            (text, string, text),
            (text, two_to_string, text),
            (two_to_text, string, text),
            (two_to_text, two_to_string, text),
            (string, two_to_string, string),
            (two_to_text, two_to_text, two_to_text),
            (two_to_string, two_to_string, two_to_string),
        ];
        for (first, second, expected) in cases.into_iter().chain(others) {
            for (first, second) in [(first, second), (second, first)] {
                let found = common(&unknowns, first, second);
                assert_eq!(found, expected, "{first:?} {second:?}");
            }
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
