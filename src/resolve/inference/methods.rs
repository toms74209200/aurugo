use std::cmp::Reverse;

use crate::at_least_one::AtLeastOne;
use crate::chars::{self, Case, CharOrByte};
use crate::collections::{Changing, changing};
use crate::error::{Error, Reason};
use crate::floats;
use crate::integers;
use crate::library::KIND;
use crate::maps;
use crate::parsed::ParseError;
use crate::primitive::{Arithmetic, Derived, Float, Integer, Presentation};
use crate::program::{
    ArgumentId, Call, Callee, Change, ChangingCall, Expr, Given, Invoked, Kind, Message, Piece,
    Position, Statement, Taking, TraitId, Type, TypeId, Walk,
};
use crate::resolve::generics::LibraryTrait;
use crate::resolve::inference::entries::{Lending, Over};
use crate::resolve::inference::fitting::Fit;
use crate::resolve::inference::maps::Entry;
use crate::resolve::inference::parts::Searched;
use crate::resolve::inference::postponed::Postponed;
use crate::resolve::inference::ranges::MethodOfRange;
use crate::resolve::inference::references::{OpenKind, dereference};
use crate::resolve::inference::statements::{End, Evaluated};
use crate::resolve::inference::unsettled::Unsettled;
use crate::resolve::inference::{Inference, MethodOf, Obligation, OpenExpr, field_of_library};
use crate::resolve::unknowns::{
    Inferred, Mismatch, Origin, Slot, SlotOf, Steps, Unknown, Value, Way,
};
use crate::resolve::{Associated, Belonging, CalledFunction, Inside, Method, Types};
use crate::syntax;
use crate::texts;
use crate::vectors;

pub(super) struct Sought {
    line: usize,
    found: Inferred,
    pub(super) expected: Inferred,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Passed {
    Whole,
    Borrowed,
    MutablyBorrowed,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Declared {
    Type,
    Trait,
    Library,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Turn {
    steps: usize,
    passed: Passed,
    declared: Declared,
}

fn turn(before: &[Inferred], receiver: syntax::Receiver, declared: Declared) -> Turn {
    let (references, passed) = match (receiver, before.split_last()) {
        (syntax::Receiver::Reference, Some((Inferred::Reference(_), references)))
        | (syntax::Receiver::Changing, Some((Inferred::MutableReference(_), references))) => {
            (references, Passed::Whole)
        }
        (syntax::Receiver::Value, _) => (before, Passed::Whole),
        (syntax::Receiver::Reference, _) => (before, Passed::Borrowed),
        (syntax::Receiver::Changing, _) => (before, Passed::MutablyBorrowed),
    };
    Turn {
        steps: references.len(),
        passed,
        declared,
    }
}

fn of_library(name: &str) -> Option<(syntax::Receiver, LibraryTrait)> {
    use syntax::Receiver::{Changing, Reference, Value};
    match name {
        "into" | "try_into" => Some((Value, LibraryTrait::Sized)),
        "clone" | "to_owned" => Some((Reference, LibraryTrait::Clone)),
        "clone_from" => Some((Changing, LibraryTrait::Clone)),
        "eq" | "ne" => Some((Reference, LibraryTrait::PartialEq)),
        "partial_cmp" | "lt" | "le" | "gt" | "ge" => Some((Reference, LibraryTrait::PartialOrd)),
        "cmp" => Some((Reference, LibraryTrait::Ord)),
        "max" | "min" | "clamp" => Some((Value, LibraryTrait::Ord)),
        "hash" => Some((Reference, LibraryTrait::Hash)),
        "fmt" => Some((Reference, LibraryTrait::Debug)),
        "add" | "sub" | "mul" | "div" | "rem" => Some((Value, LibraryTrait::Calculated)),
        _ => None,
    }
}

pub(super) enum Returned {
    Value(Value),
    OptionOf(Inferred),
}

struct Candidate<O, F> {
    fit: Fit,
    order: O,
    found: F,
}

fn first<O: Ord + Copy, F>(
    line: usize,
    name: &str,
    candidates: impl IntoIterator<Item = Candidate<O, F>>,
) -> Result<Option<F>, Error> {
    let candidates = candidates.into_iter();
    let possible = candidates.filter(|candidate| candidate.fit > Fit::No);
    let possible: Vec<Candidate<O, F>> = possible.collect();
    let count = possible.len();
    let possible = possible.into_iter();
    let first = possible.min_by_key(|candidate| (candidate.order, Reverse(candidate.fit)));
    match first {
        Some(first) if first.fit == Fit::Open && count > 1 => {
            let construct = "choice between impls with the method";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        }
        first => Ok(first.map(|first| first.found)),
    }
}

enum MethodOfPrimitive {
    Integer(integers::Declared, Unknown<Integer>),
    Float(floats::Declared, Option<Float>),
    Char(chars::Declared),
}

pub(super) fn shown(value: OpenExpr) -> OpenKind {
    Kind::Formatted(Message {
        arguments: vec![value],
        pieces: vec![Piece::Argument {
            id: ArgumentId(0),
            presentation: Presentation::Display,
            padding: None,
            precision: None,
        }],
    })
}

impl From<OpenExpr> for Evaluated {
    fn from(value: OpenExpr) -> Self {
        Evaluated {
            statements: Vec::new(),
            end: End::Value(value),
        }
    }
}

impl<'a> Inference<'a> {
    pub(super) fn method(
        &mut self,
        receiver: &syntax::Expr,
        method: &syntax::Segment,
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let name = method.name.text.as_str();
        if let Some(found) = self.contained_before_an_end(receiver, method, arguments)? {
            return Ok(found.into());
        }
        let read_before = self.reads.len();
        let receiver = match (&receiver.kind, MethodOfRange::named(name)) {
            (syntax::Kind::Range(_), None) => self.source(receiver)?.into(),
            _ if let Some(entry) = Entry::new(receiver, Some(method)) => {
                let of = self.receiver(entry.of)?;
                if let Some(slots) = self.in_map(&of) {
                    let lent = self.value_lent((of, slots), &entry, method, arguments)?;
                    return Ok(lent.into());
                }
                self.called_in_turn((of, read_before), &entry)?
            }
            _ if name == "for_each"
                && let Some(lending) = Lending::new(receiver) =>
            {
                match self.lent_in_turn(receiver.line, lending)? {
                    Over::Map(map) => {
                        return self.each_changed(method, map, arguments);
                    }
                    Over::Items(items) => items.into(),
                }
            }
            _ => self.receiver(receiver)?,
        };
        self.method_on((receiver, read_before), method, arguments, expected)
    }

    pub(super) fn method_on(
        &mut self,
        (receiver, read_before): (Unsettled, usize),
        method: &syntax::Segment,
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let line = method.name.line;
        let name = method.name.text.as_str();
        let steps = self.unknowns.steps(receiver.expr().ty);
        let written_types = method.arguments.as_slice();
        if let ("as_ref" | "as_mut", [], [], boxes @ 1..) =
            (name, written_types, arguments, steps.boxes())
        {
            let inside = self.behind_boxes(boxes - 1, receiver.itself());
            return self.on(line, inside, |inference, inside| {
                let borrowed = match name {
                    "as_ref" => inference.shared(line, inside),
                    _ => inference.borrow((line, name), inside)?,
                };
                Ok(borrowed.into())
            });
        }
        let is_lent = self.element_lent(receiver.expr().ty).is_some();
        let mut layers = steps.layers.iter();
        let is_shared = layers.any(|layer| matches!(layer, Inferred::Reference(_)));
        let lends = match (name, steps.value, arguments) {
            ("iter_mut", Value::Vec(_) | Value::Slice(_), []) => !is_shared,
            ("into_iter", _, []) => is_lent,
            _ => false,
        };
        let is_place = matches!(receiver.expr().kind, Kind::Local(_)) || !is_lent;
        match (lends, is_place) {
            (true, false) => return Ok(self.iterable(line, receiver.itself())?.into()),
            (true, true) => {
                let receiver = self.innermost(receiver.itself());
                return self.on(line, receiver, |inference, receiver| {
                    let lent = inference.borrow((line, name), receiver)?;
                    Ok(inference.iterable(line, lent)?.into())
                });
            }
            (false, _) => {}
        }
        let written = self.method_by_name(line, &steps, name)?;
        let character = match self.unknowns.found(Inferred::Value(steps.value)) {
            Inferred::Value(Value::Char) => Some(CharOrByte::Char),
            Inferred::Value(Value::Integer(Integer::U8)) => Some(CharOrByte::Byte),
            _ => None,
        };
        let of_char = character.and_then(|of| chars::Declared::method(name, of));
        let of_primitive = match (steps.value, written_types) {
            (_, []) if let Some(declared) = of_char => Some(MethodOfPrimitive::Char(declared)),
            (Value::Integer(integer), []) => integers::Declared::named(name).map(|declared| {
                MethodOfPrimitive::Integer(declared, self.unknowns.integer(Some(integer)))
            }),
            (Value::OpenInteger(of), []) => integers::Declared::named(name)
                .map(|declared| MethodOfPrimitive::Integer(declared, of)),
            (Value::Float(of), []) => floats::Declared::named(name)
                .map(|declared| MethodOfPrimitive::Float(declared, Some(of))),
            (Value::OpenFloat(_), []) => floats::Declared::named(name)
                .map(|declared| MethodOfPrimitive::Float(declared, None)),
            _ => None,
        };
        if let (Some(MethodOfPrimitive::Integer(integers::Declared::Ord(_), _)), [_, ..]) =
            (&of_primitive, steps.layers.as_slice())
        {
            let construct = "method of a reference or a Box";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        if let (None, "clone" | "to_owned", []) = (&written, name, arguments)
            && let Inferred::Reference(to) = self.unknowns.found(receiver.expr().ty)
            && self.unknowns.is_lent(receiver.expr().ty)
        {
            let shown = receiver.itself();
            return Ok(match self.is_mutable(Inferred::Value(Value::Open(to))) {
                true => shown,
                false => dereference(to, shown),
            }
            .into());
        }
        let receiver = match (&written, name, arguments) {
            (None, "clone" | "to_owned" | "into", []) => self.behind(receiver),
            (None, "into_iter", []) => self.behind_boxes(0, receiver.itself()),
            _ => self.innermost(receiver.itself()),
        };
        self.on(line, receiver, |inference, receiver| {
            match (written, of_primitive) {
                (Some(written), _) => {
                    inference.called_on(line, method, receiver, written, arguments, expected)
                }
                (None, Some(MethodOfPrimitive::Integer(declared, of))) => {
                    let method = (declared, &method.name);
                    let called = inference.method_of_integer(method, (receiver, of), arguments)?;
                    Ok(called.into())
                }
                (None, Some(MethodOfPrimitive::Float(declared, of))) => {
                    let method = (declared, &method.name);
                    let called = inference.method_of_float(method, (receiver, of), arguments)?;
                    Ok(called.into())
                }
                (None, Some(MethodOfPrimitive::Char(declared))) => {
                    let method = (declared, &method.name);
                    let called = inference.method_of_char(method, receiver, arguments)?;
                    Ok(called.into())
                }
                (None, None) => {
                    let receiver = (receiver, steps.layers, read_before);
                    inference.method_of(receiver, method, arguments, expected)
                }
            }
        })
    }

    fn method_of(
        &mut self,
        (receiver, layers, read_before): (OpenExpr, Vec<Inferred>, usize),
        method: &syntax::Segment,
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let line = method.name.line;
        let unsupported = |construct| {
            let name = method.name.text.clone();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let (_, value) = self.unknowns.behind(receiver.ty);
        if let (Value::Str | Value::String, "parse") = (value, method.name.text.as_str()) {
            return Ok(self.parsed(method, receiver, arguments, expected)?.into());
        }
        let of_range = MethodOfRange::named(&method.name.text);
        match (method.arguments.as_slice(), value, of_range) {
            ([], _, _) | (_, Value::Iterator(..), _) | (_, Value::Range(..), None) => {}
            _ => return Err(unsupported("type arguments of the method")),
        }
        let changed = |inference: &mut Self, receiver| {
            let place = inference.changed_inside(receiver);
            place.ok_or_else(|| unsupported("target of the method"))
        };
        let open = |slot| Inferred::Value(Value::Open(slot));
        let name = method.name.text.as_str();
        if let ("into", [], Some(expected)) = (name, arguments, expected)
            && let Inferred::Value(Value::Defined(id, _)) = self.unknowns.found(expected)
            && let Some(name) = self.conversion(line, id, receiver.ty, ("conversion by", "into"))
        {
            let callee = Callee::Function(Invoked::Plain(name));
            let arguments = vec![receiver];
            let kind = Kind::Call(Call { callee, arguments });
            return Ok(Expr { ty: expected, kind }.into());
        }
        let (returned, kind) = match (value, method.name.text.as_str(), arguments) {
            (Value::Open(_), _, _) => {
                return Err(unsupported("method of a value without a known type"));
            }
            (Value::Iterator(..), "by_ref", []) if method.arguments.is_empty() => {
                return Ok(self.borrow((line, name), receiver)?.into());
            }
            (Value::Iterator(item, running), _, _) => {
                let unasked = self.unasked(&layers, running);
                let iterator = (receiver, item);
                return self.method_of_iterator(method, iterator, unasked, arguments, expected);
            }
            (_, "clone", []) => return Ok(self.cloned(line, receiver).into()),
            (_, "to_owned", []) => return Ok(self.owned(line, receiver).into()),
            (Value::String, "push_str", [text]) => {
                let place = changed(self, receiver)?;
                let expected = self.unknowns.reference(line, Inferred::Value(Value::Str));
                let change = Statement::Calculate {
                    place,
                    ty: Inferred::Value(value),
                    operator: Arithmetic::Add,
                    value: self.typed(text, expected)?,
                };
                return Ok(change.into());
            }
            (Value::String, "push", [character]) => {
                let place = changed(self, receiver)?;
                let kind = shown(self.typed(character, Inferred::Value(Value::Char))?);
                let ty = Inferred::Value(value);
                let change = Statement::Calculate {
                    place,
                    ty,
                    operator: Arithmetic::Add,
                    value: Expr { ty, kind },
                };
                return Ok(change.into());
            }
            (Value::String, "extend", [source]) => {
                let place = changed(self, receiver)?;
                let change = Statement::Calculate {
                    place,
                    ty: Inferred::Value(value),
                    operator: Arithmetic::Add,
                    value: self.text_of(&method.name, source)?,
                };
                return Ok(change.into());
            }
            (Value::Vec(element) | Value::Slice(element), "get", [sought]) => {
                let searched = Searched::Elements(element);
                return self.found_at(line, (receiver, searched), sought);
            }
            (Value::String | Value::Str, "get", [sought]) => {
                return self.found_at(line, (receiver, Searched::Text), sought);
            }
            (
                Value::Vec(_) | Value::HashMap(..) | Value::HashSet(_) | Value::String,
                "clear",
                [],
            ) => {
                let ty = receiver.ty;
                let kind = match value {
                    Value::HashMap(..) | Value::HashSet(_) => Kind::EmptyMap,
                    Value::String => Kind::Text(String::new()),
                    _ => Kind::List(Vec::new()),
                };
                let place = changed(self, receiver)?;
                self.assigned(&place, read_before);
                let value = Expr { ty, kind };
                return Ok(Statement::Assign { place, value }.into());
            }
            (Value::String, _, _) => {
                let receiver = (receiver, texts::Receiver::String);
                return self.method_of_text(&method.name, receiver, arguments);
            }
            (Value::Str, _, _) => {
                let receiver = (receiver, texts::Receiver::Str);
                return self.method_of_text(&method.name, receiver, arguments);
            }
            (Value::Char | Value::Integer(Integer::U8), name, [])
                if let Some(case) = Case::made(name) =>
            {
                let place = changed(self, receiver)?;
                let method = Changing::Alone(changing::Alone::ToAscii(case));
                let change = Change::Library(method);
                return Ok(Statement::Change { place, change }.into());
            }
            (Value::HashMap(key, value), _, _) => {
                let receiver = (receiver, maps::Receiver::MapTo(value), key);
                return self.method_of_map(&method.name, receiver, arguments);
            }
            (Value::HashSet(member), _, _) => {
                let receiver = (receiver, maps::Receiver::Set, member);
                return self.method_of_map(&method.name, receiver, arguments);
            }
            (Value::Vec(element) | Value::Slice(element), "iter" | "into_iter", []) => {
                let (item, way) = match (name, self.unknowns.behind(receiver.ty)) {
                    ("into_iter", (0, _)) => (open(element), Way::Owned),
                    _ => (Inferred::Reference(element), Way::ByIndex),
                };
                let ty = self
                    .unknowns
                    .iterator(line, item, &[receiver.ty], way.into());
                let kind = Kind::Iterated(Walk::Elements(Given::ByValue), Box::new(receiver));
                return Ok(Expr { ty, kind }.into());
            }
            (Value::Vec(element), _, _) => {
                let receiver = (receiver, vectors::Receiver::Vec, element);
                return self.method_of_vector(&method.name, receiver, arguments);
            }
            (Value::Slice(element), _, _) => {
                let receiver = (receiver, vectors::Receiver::Slice, element);
                return self.method_of_vector(&method.name, receiver, arguments);
            }
            (Value::Defined(id, _), _, _) => {
                let construct = match self.items.declarations[id.0].inside {
                    Inside::Struct(_) => "method of a struct",
                    Inside::Units(_) | Inside::Variants(_) => "method of an enum",
                };
                return Err(unsupported(construct));
            }
            (Value::Box(_), _, _) => return Err(unsupported("method of a Box")),
            (Value::Object(_), _, _) => return Err(unsupported("method of a dyn value")),
            (Value::Parameter(_), _, _) => {
                return Err(unsupported("method of a type parameter"));
            }
            (
                Value::Bool
                | Value::Integer(_)
                | Value::OpenInteger(_)
                | Value::Float(_)
                | Value::OpenFloat(_)
                | Value::Char
                | Value::ParseError(_),
                "to_string",
                [],
            ) => (Returned::Value(Value::String), shown(receiver)),
            (Value::Bool, _, _) => return Err(unsupported("method of a bool")),
            (Value::Integer(_) | Value::OpenInteger(_), _, _) => {
                return Err(unsupported("method of an integer"));
            }
            (Value::Float(_) | Value::OpenFloat(_), _, _) => {
                return Err(unsupported("method of a float"));
            }
            (Value::Char, _, _) => return Err(unsupported("method of a char")),
            (Value::ExitCode, "exit_process", []) => {
                let left = self.flow.stops();
                return Ok(Evaluated {
                    statements: vec![Statement::Exit(receiver)],
                    end: End::Never(left),
                });
            }
            (Value::ExitCode, _, _) => return Err(unsupported("method of an ExitCode")),
            (Value::ParseError(ParseError::Integer), "kind", []) => {
                let ty = Inferred::Value(Value::IntErrorKind);
                let kind = field_of_library(receiver, KIND, ty);
                let ty = self.unknowns.reference(line, ty);
                let kind = Kind::Borrow(Box::new(kind));
                return Ok(Expr { ty, kind }.into());
            }
            (Value::ParseError(_), _, _) => {
                return Err(unsupported("method of an error of `parse`"));
            }
            (Value::IntErrorKind, _, _) => return Err(unsupported("method of an enum")),
            (Value::Range(kind, end), name, _) => {
                let range = (receiver, (kind, end));
                if let Some(of_range) = of_range {
                    return self.method_of_range((line, of_range), range, arguments);
                }
                return self.numbers_asked((line, name), range, &layers, |inference, numbers| {
                    let receiver = (numbers, Vec::new(), read_before);
                    inference.method_of(receiver, method, arguments, expected)
                });
            }
            (Value::Function(..), _, _) => return Err(unsupported("method of a closure")),
            (Value::Unit | Value::Tuple(_), _, _) => return Err(unsupported("method of a tuple")),
            (Value::Option(inside), _, arguments) => {
                self.method_of_option(&method.name, receiver, inside, arguments, expected)?
            }
            (Value::Result(done, failed), _, arguments) => {
                let inside = [done, failed];
                self.method_of_result(&method.name, receiver, inside, arguments)?
            }
        };
        let value = match returned {
            Returned::Value(value) => value,
            Returned::OptionOf(inside) => {
                let origin = Origin {
                    line,
                    of: SlotOf::BuiltIn("Option"),
                };
                Value::Option(self.unknowns.slot(origin, Some(inside)))
            }
        };
        let ty = Inferred::Value(value);
        Ok(Expr { ty, kind }.into())
    }

    fn method_by_name(
        &self,
        line: usize,
        steps: &Steps,
        name: &str,
    ) -> Result<Option<Method<'a>>, Error> {
        let of_program = self.candidates(line, steps, name)?;
        if of_program.is_empty() {
            return Ok(None);
        }
        let every = steps.every();
        let of_library = of_library(name).into_iter().flat_map(|(receiver, of)| {
            let every = every.iter().enumerate();
            every.map(move |(index, ty)| (index, receiver, self.has(*ty, of)))
        });
        let of_library = of_library.map(|(index, receiver, fit)| Candidate {
            fit,
            order: turn(&every[..index], receiver, Declared::Library),
            found: None,
        });
        let of_program = of_program.into_iter();
        let of_program = of_program.map(|Candidate { fit, order, found }| Candidate {
            fit,
            order,
            found: Some(found),
        });
        Ok(first(line, name, of_program.chain(of_library))?.flatten())
    }

    fn candidates(
        &self,
        line: usize,
        steps: &Steps,
        name: &str,
    ) -> Result<Vec<Candidate<Turn, Method<'a>>>, Error> {
        let Steps {
            layers: before,
            value,
        } = steps;
        let of_traits = |traits: &[TraitId]| {
            let methods = traits.iter();
            let methods = methods.map(|id| self.method_of_trait(line, *value, (*id, name)));
            let methods = methods.filter_map(Result::transpose);
            let candidates = methods.map(|method| {
                let found = method?;
                let ((receiver, _), _) = found;
                Ok(Candidate {
                    fit: Fit::Yes,
                    order: turn(before, receiver, Declared::Trait),
                    found,
                })
            });
            candidates.collect()
        };
        match value {
            Value::Defined(id, _) => {
                let functions = self.functions_of_type(*id, name).into_iter();
                let candidates = functions.filter_map(|associated| {
                    let found = associated.method()?;
                    let ((receiver, _), _) = found;
                    let declared = match associated.owner.belonging.implemented() {
                        None => Declared::Type,
                        Some(_) => Declared::Trait,
                    };
                    Some(Candidate {
                        fit: self.fit_of(*value, &associated.owner.of),
                        order: turn(before, receiver, declared),
                        found,
                    })
                });
                Ok(candidates.collect())
            }
            Value::Object(id) => of_traits(&[*id]),
            Value::Parameter(id) => {
                let traits = self.parameters[id.0].constraint.traits.iter();
                of_traits(&traits.copied().collect::<Vec<_>>())
            }
            _ => Ok(Vec::new()),
        }
    }

    pub(super) fn function_of_type(
        &self,
        line: usize,
        (functions, written): (AtLeastOne<&'a Associated>, Option<Inferred>),
        name: &str,
    ) -> Result<&'a Associated, Error> {
        let written = written.map(|written| self.unknowns.behind(written));
        let candidates = functions.map(|associated| Candidate {
            fit: written.map_or(Fit::Yes, |(_, of)| self.fit_of(of, &associated.owner.of)),
            order: associated.owner.belonging.implemented().is_some(),
            found: associated,
        });
        let found = first(line, name, candidates)?;
        let reason = Reason::Types;
        found.ok_or(Error { line, reason })
    }

    pub(super) fn functions_of_type(&self, id: TypeId, name: &str) -> Vec<&'a Associated> {
        let functions = self.items.associated.get(&(id, name));
        let functions = functions.map_or(&[][..], Vec::as_slice);
        let Types { names, scope, .. } = self.types();
        let is_visible = |associated: &&&Associated| match associated.owner.belonging {
            Belonging::Type(of, visibility) => names.reaches(scope.module, (of, visibility)),
            Belonging::Trait(id) => names.has_in_scope(scope, id),
            Belonging::Library(_) => false,
        };
        functions.iter().filter(is_visible).copied().collect()
    }

    fn method_of_trait(
        &self,
        line: usize,
        value: Value,
        (of, name): (TraitId, &str),
    ) -> Result<Option<Method<'a>>, Error> {
        match (value, self.provided_for) {
            (Value::Defined(ty, _), _) => {
                let functions = self.items.associated.get(&(ty, name));
                let functions = functions.into_iter().flatten().copied();
                let functions = functions
                    .filter(|associated| associated.owner.belonging.implemented() == Some(of));
                let candidates = functions.map(|associated| Candidate {
                    fit: self.fit_of(value, &associated.owner.of),
                    order: (),
                    found: associated,
                });
                let found = first(line, name, candidates)?;
                Ok(found.and_then(Associated::method))
            }
            (Value::Parameter(_), Some(itself)) => self.method_of_trait(line, itself, (of, name)),
            (Value::Object(_) | Value::Parameter(_), _) => {
                let declared = self.items.methods.get(&(of, name));
                Ok(declared.map(|declared| {
                    let receiver = (declared.receiver, Position::BeforeName);
                    (receiver, CalledFunction::OfTrait(declared))
                }))
            }
            _ => Ok(None),
        }
    }

    pub(super) fn method_by_path(
        &mut self,
        line: usize,
        called: &syntax::Segment,
        (method, written): (MethodOf<'a>, Option<Inferred>),
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let name = called.name.text.as_str();
        let unsupported = |construct| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let [receiver, arguments @ ..] = arguments else {
            return Err(unsupported("number of arguments for"));
        };
        let receiver = self.unsettled(receiver, None)?;
        let receiver = self.innermost(receiver.itself());
        let (_, of) = self.unknowns.behind(receiver.ty);
        if let Some(written) = written {
            self.same(line, Inferred::Value(of), written)?;
        }
        let (_, of) = self.unknowns.behind(receiver.ty);
        let method = match (method, of) {
            (MethodOf::Trait(_), Value::Open(_)) => {
                return Err(unsupported("method of a value without a known type"));
            }
            (MethodOf::Type(method), _) => Some(method),
            (MethodOf::Trait(id), of) => self.method_of_trait(line, of, (id, name))?,
            (MethodOf::Parameter, of) => {
                let steps = Steps {
                    layers: Vec::new(),
                    value: of,
                };
                first(line, name, self.candidates(line, &steps, name)?)?
            }
        };
        let reason = Reason::Types;
        let method = method.ok_or(Error { line, reason })?;
        self.on(line, receiver, |inference, receiver| {
            inference.called_on(line, called, receiver, method, arguments, expected)
        })
    }

    pub(super) fn called_on(
        &mut self,
        line: usize,
        called: &syntax::Segment,
        receiver: OpenExpr,
        ((passed, position), target): Method<'a>,
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let signature = target.signature();
        let (_, of) = self.unknowns.behind(receiver.ty);
        let of = match (of, self.provided_for) {
            (Value::Parameter(_), Some(itself)) => itself,
            _ => of,
        };
        let of = Some(Inferred::Value(of));
        let (within, method) = self.invoked(line, called, (target, of))?;
        let rust_name = called.name.text.as_str();
        let called = (signature, within);
        if passed == syntax::Receiver::Changing {
            let place = self.changed_inside(receiver).ok_or_else(|| {
                let construct = "target of the method";
                let name = rust_name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line, reason }
            })?;
            let arguments = self.arguments(line, rust_name, called, arguments, expected)?;
            if let Some(Type::MutableReference(_)) = signature.result {
                self.provenance_of_place(&place).holding.in_place(line)?;
            }
            self.replaced(&place);
            self.uses
                .extend(arguments.iter().map(|argument| argument.ty));
            let call = ChangingCall {
                position,
                method,
                arguments,
            };
            return Ok(match &signature.result {
                None => {
                    let change = Change::Call(call);
                    Statement::Change { place, change }.into()
                }
                Some(result) => {
                    let ty = self.unknowns.declared(line, result, within);
                    let taking = Taking::Call(call);
                    let kind = Kind::Taking { place, taking };
                    Expr { ty, kind }.into()
                }
            });
        }
        let receiver = match (passed, self.unknowns.found(receiver.ty)) {
            (syntax::Receiver::Reference, Inferred::Value(_)) => self.shared(line, receiver),
            (
                syntax::Receiver::Reference,
                Inferred::Reference(_) | Inferred::MutableReference(_),
            )
            | (syntax::Receiver::Value | syntax::Receiver::Changing, _) => receiver,
        };
        let arguments = self.arguments(line, rust_name, called, arguments, expected)?;
        let call = match position {
            Position::BeforeName => {
                let receiver = Box::new(receiver);
                let callee = Callee::Method { receiver, method };
                Call { callee, arguments }
            }
            Position::FirstParameter => Call {
                callee: Callee::Function(method),
                arguments: std::iter::once(receiver).chain(arguments).collect(),
            },
        };
        Ok(self.called(line, signature, within, call))
    }

    pub(super) fn receiver(&mut self, source: &syntax::Expr) -> Result<Unsettled, Error> {
        let operand = match &source.kind {
            syntax::Kind::Dereference(operand) => operand,
            _ => return self.unsettled(source, None),
        };
        let operand = self.unsettled(operand, None)?;
        match self.unknowns.found(operand.expr().ty) {
            Inferred::Value(Value::String) => Ok(operand),
            Inferred::Reference(to)
                if let Inferred::Value(Value::Str) =
                    self.unknowns.found(Inferred::Value(Value::Open(to))) =>
            {
                Ok(operand)
            }
            _ => self.dereferenced(source.line, operand).map(Unsettled::from),
        }
    }

    pub(super) fn cloned(&mut self, line: usize, receiver: OpenExpr) -> OpenExpr {
        let ty = match self.unknowns.found(receiver.ty) {
            Inferred::Reference(to) if let Some(to) = self.unknowns.sized(to) => {
                let Steps { value, .. } = self.unknowns.steps(to);
                if let (Value::Object(_), Fit::No) = (value, self.has(to, LibraryTrait::Clone)) {
                    return receiver;
                }
                to
            }
            ty => ty,
        };
        self.obligations.push(Obligation {
            line,
            derived: Derived::Clone,
            ty,
        });
        let kind = Kind::Clone(Box::new(receiver));
        Expr { ty, kind }
    }

    pub(super) fn key(&mut self, source: &syntax::Expr, key: Slot) -> Result<OpenExpr, Error> {
        let line = source.line;
        let ty = Inferred::Value(Value::Open(key));
        let expr = match &source.kind {
            syntax::Kind::Borrow(sought) => self.expr(sought, Some(ty))?,
            _ => {
                let expr = self.unsettled(source, None)?;
                let expr = self.as_shared(line, expr);
                let (1.., _) = self.unknowns.behind(expr.ty) else {
                    let reason = Reason::Types;
                    return Err(Error { line, reason });
                };
                expr
            }
        };
        self.asked(Postponed::Key(Sought {
            line,
            found: expr.ty,
            expected: ty,
        }))?;
        Ok(expr)
    }

    pub(super) fn found_by(&mut self, sought: &Sought) -> Result<(), Error> {
        let types = [sought.found, sought.expected];
        if let [Value::Str, Value::String] | [Value::String, Value::Str] =
            types.map(|ty| self.unknowns.behind(ty).1)
        {
            return Ok(());
        }
        let [found, expected] = types.map(|ty| self.unknowns.sized_behind(ty));
        let equated = self.unknowns.equate(found, expected);
        equated.map_err(|Mismatch| Error {
            line: sought.line,
            reason: Reason::Types,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::rc::Rc;

    use crate::error::{Error, Reason};
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::primitive::Integer;
    use crate::program::{
        Call, Callee, Change, ChangingCall, Expr, FunctionId, Invoked, Kind, LocalId, Place,
        Position, Root, Statement, Type, TypeId,
    };
    use crate::resolve::resolve;
    use crate::sources::{Refusal, load};

    #[test]
    fn when_method_with_collections_then_returns_a_value_of_its_type() {
        let cases = [
            ("v.len()", "usize"),
            ("v.is_empty()", "bool"),
            ("v.get(1)", "Option<&String>"),
            ("v.pop()", "Option<String>"),
            ("v.clone()", "Vec<String>"),
            ("s.len()", "usize"),
            ("s.is_empty()", "bool"),
            ("s.get(1)", "Option<&String>"),
            ("s.clone()", "&[String]"),
            ("m.len()", "usize"),
            ("m.is_empty()", "bool"),
            ("m.get(\"a\")", "Option<&String>"),
            ("m.get(&k)", "Option<&String>"),
            ("m.get(k)", "Option<&String>"),
            ("m.contains_key(&(k.to_string()))", "bool"),
            ("m.insert(\"a\".to_string(), k.clone())", "Option<String>"),
            ("m.remove(\"a\")", "Option<String>"),
            ("m.clone()", "HashMap<String, String>"),
            ("h.len()", "usize"),
            ("h.is_empty()", "bool"),
            ("h.contains(\"a\")", "bool"),
            ("h.contains(&k)", "bool"),
            ("h.contains(k)", "bool"),
            ("h.insert(\"a\".to_string())", "bool"),
            ("h.remove(\"a\")", "bool"),
            ("h.remove(k)", "bool"),
            ("h.clone()", "HashSet<String>"),
            ("HashSet::new()", "HashSet<String>"),
            ("HashSet::default()", "HashSet<String>"),
            ("HashSet::<String>::new()", "HashSet<String>"),
            (
                "{ let a: HashSet<String> = Default::default(); a }",
                "HashSet<String>",
            ),
            ("k.clone()", "String"),
            ("1u8.clone()", "u8"),
            ("1.to_string()", "String"),
            ("(-1i64).to_string()", "String"),
            ("v[0].to_string()", "String"),
            ("(&v.len()).to_string()", "String"),
            ("v.is_empty().to_string()", "String"),
        ];
        for (value, ty) in cases {
            for (written, is_resolved) in [(ty, true), ("Option<Vec<bool>>", false)] {
                let source = format!(
                    "use std::collections::{{HashMap, HashSet}};
                    fn f(v: Vec<String>, s: &[String], m: HashMap<String, String>, h: HashSet<String>, k: &String) -> {written} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(
                    program.is_ok(),
                    is_resolved,
                    "{value} as {written}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_method_with_dereferenced_text_then_returns_a_value_of_its_type() {
        let cases = [
            ("(*a).len()", "usize"),
            ("(*a).is_empty()", "bool"),
            ("(*a).to_string()", "String"),
            ("(*b).len()", "usize"),
            ("(**b).len()", "usize"),
            ("(*c).len()", "usize"),
        ];
        for (value, ty) in cases {
            let source = format!("fn f(a: &str, b: &String, c: String) -> {ty} {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{value}: {program:?}");
        }
    }

    #[test]
    fn when_method_with_own_function_then_returns_program_only_with_its_types() {
        let cases = [
            ("s.g(1)", true),
            ("(&s).g(1)", true),
            ("S::g(&s, 1)", true),
            ("S::g(s, 1)", true),
            ("S::new().g(1)", true),
            ("s.g(true)", false),
            ("s.g()", false),
            ("s.new()", false),
            ("S::g()", false),
            ("S::g(&s)", false),
            ("S::new(s)", false),
            ("S::other()", false),
            ("S::g", false),
            ("s.nothing()", false),
        ];
        for (value, is_resolved) in cases {
            let source = format!(
                "struct S {{}}
                impl S {{ fn new() -> Self {{ S {{}} }} fn g(&self, a: u8) -> u8 {{ a }} fn nothing(&self) {{}} }}
                fn f(s: S) -> u8 {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_resolved, "{value}: {program:?}");
        }
    }

    #[test]
    fn when_method_by_name_with_equal_names_then_returns_the_first_that_rust_tries() {
        let of_type = "impl S { pub fn f(&self) {} }";
        let hidden = "impl S { fn f(&self) {} }";
        let changing = "impl S { pub fn f(&mut self) {} }";
        let cases = [
            ("&self", of_type, "use a::T;", "a: S", "a.f()", "F"),
            ("&self", of_type, "use a::T;", "a: S", "S::f(&a)", "F"),
            ("&self", of_type, "use a::T;", "a: S", "T::f(&a)", "TF"),
            ("&self", hidden, "use a::T;", "a: S", "a.f()", "TF"),
            ("&self", hidden, "use a::T;", "a: S", "S::f(&a)", "TF"),
            ("&self", hidden, "use a::T as _;", "a: S", "a.f()", "TF"),
            ("self", of_type, "use a::T;", "a: S", "a.f()", "TF"),
            ("self", of_type, "use a::T as V;", "a: S", "a.f()", "TF"),
            ("self", of_type, "use a::T as _;", "a: S", "a.f()", "TF"),
            ("self", of_type, "use a::*;", "a: S", "a.f()", "TF"),
            ("self", of_type, "use b::*;", "a: S", "a.f()", "TF"),
            ("self", of_type, "use c::*;", "a: S", "a.f()", "F"),
            ("self", of_type, "", "a: S", "a.f()", "F"),
            ("self", of_type, "use a::T;", "a: &S", "a.f()", "F"),
            ("self", of_type, "use a::T;", "a: &S", "(*a).f()", "TF"),
            ("self", of_type, "use a::T;", "a: &mut S", "a.f()", "TF"),
            ("self", changing, "use a::T;", "a: &S", "a.f()", "TF"),
            ("self", changing, "use a::T;", "a: &mut S", "a.f()", "F"),
            ("&mut self", of_type, "use a::T;", "mut a: S", "a.f()", "F"),
            (
                "&mut self",
                of_type,
                "use a::T;",
                "a: &mut S",
                "a.f()",
                "TF",
            ),
            (
                "&mut self",
                of_type,
                "use a::T;",
                "a: &mut S",
                "(*a).f()",
                "F",
            ),
        ];
        for (receiver, implementation, used, parameter, body, expected) in cases {
            let source = format!(
                "mod a {{ #[derive(Clone, Copy)] pub struct S; pub trait T {{ fn f({receiver}); }}
                impl T for S {{ fn f({receiver}) {{}} }} {implementation} }}
                mod b {{ pub use super::a::T as _; }} mod c {{ use super::a::T as _; }}
                use a::S; {used} fn h({parameter}) {{ {body}; }}"
            );
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            let program = resolve(&modules).unwrap();
            let statement = program.functions[2].body.statements.first();
            let expected = Invoked::Plain(ExportedName::from(expected));
            assert!(
                matches!(statement, Some(
                    Statement::Call(Call { callee: Callee::Method { method, .. }, .. })
                    | Statement::Change { change: Change::Call(ChangingCall { method, .. }), .. }
                ) if *method == expected),
                "{source}: {statement:?}"
            );
        }
    }

    #[test]
    fn when_method_by_name_with_equal_names_of_instances_then_returns_the_one_of_the_type() {
        let plain = |name: &str| Invoked::Plain(ExportedName::from(name));
        let of_strings = |id| Invoked::Generic {
            function: FunctionId(id),
            type_arguments: vec![Type::String],
        };
        let cases = [
            ("a: P<u8>", plain("PF")),
            ("a: P<bool>", plain("PTF")),
            ("a: P<S>", plain("PVF")),
            ("a: P<Option<String>>", of_strings(3)),
            ("a: P<Option<S>>", plain("PWF")),
            ("a: P<Vec<String>>", of_strings(5)),
            ("a: P<Vec<S>>", plain("PXF")),
        ];
        for (parameter, expected) in cases {
            let source = format!(
                "struct S; struct P<X> {{ a: X }}
                trait T {{ fn f(&self); }} trait V {{ fn f(&self); }} trait W {{ fn f(&self); }}
                trait X {{ fn f(&self); }} trait Y {{ fn f(&self); }} trait Z {{ fn f(&self); }}
                impl P<u8> {{ fn f(&self) {{}} }} impl T for P<bool> {{ fn f(&self) {{}} }}
                impl V for P<S> {{ fn f(&self) {{}} }}
                impl<A: Clone> Y for P<Option<A>> {{ fn f(&self) {{}} }}
                impl W for P<Option<S>> {{ fn f(&self) {{}} }}
                impl<A> Z for P<Vec<A>> where A: Clone {{ fn f(&self) {{}} }}
                impl X for P<Vec<S>> {{ fn f(&self) {{}} }}
                fn h({parameter}) {{ a.f(); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let body = &program.functions.last().unwrap().body;
            assert!(
                matches!(body.statements.first(), Some(Statement::Call(call))
                    if call.callee == Callee::Function(expected)),
                "{parameter}: {body:?}"
            );
        }
    }

    #[test]
    fn when_method_by_name_with_equal_name_in_a_generic_impl_then_returns_that_of_the_type() {
        let source = "struct P<X> { a: X } trait T { fn f(&self); }
            impl P<bool> { fn f(&self) {} } impl<X> T for P<X> { fn f(&self) {} }
            fn h(a: P<u8>) { a.f(); }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let body = &program.functions[2].body;
        let called = FunctionId(1);
        assert!(
            matches!(body.statements.first(), Some(Statement::Call(Call {
                callee: Callee::Method { method: Invoked::Generic { function, .. }, .. },
                ..
            })) if *function == called),
            "{body:?}"
        );
    }

    #[test]
    fn when_method_by_name_with_equal_names_of_bounds_then_returns_the_first_that_rust_tries() {
        let cases = [("a: U", "TF"), ("a: &U", "VF")];
        for (parameter, expected) in cases {
            let source = format!(
                "struct S; trait T {{ fn f(self); }} trait V {{ fn f(&self); }}
                impl T for S {{ fn f(self) {{}} }} impl V for S {{ fn f(&self) {{}} }}
                fn h<U: T + V>({parameter}) {{ a.f(); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let statement = program.functions[2].body.statements.first();
            let expected = Invoked::Plain(ExportedName::from(expected));
            assert!(
                matches!(statement, Some(Statement::Call(call))
                    if matches!(&call.callee, Callee::Method { method, .. } if *method == expected)),
                "{parameter}: {statement:?}"
            );
        }
    }

    #[test]
    fn when_method_by_path_with_its_trait_then_returns_the_same_as_with_the_method() {
        let cases = [
            (
                "fn h(mut a: S)",
                "(&a).f() + (&mut a).g(1)",
                "T::f(&a) + T::g(&mut a, 1)",
            ),
            (
                "fn h(mut a: E)",
                "(&a).f() + (&mut a).g(1)",
                "T::f(&a) + T::g(&mut a, 1)",
            ),
            (
                "fn h(mut a: P<bool>)",
                "(&a).f() + (&mut a).g(1)",
                "T::f(&a) + T::g(&mut a, 1)",
            ),
            (
                "fn h(mut a: S)",
                "(&a).f() + (&mut a).g(1)",
                "<S as T>::f(&a) + <S as T>::g(&mut a, 1)",
            ),
            ("fn h(a: &mut E)", "a.f() + a.g(1)", "T::f(a) + T::g(a, 1)"),
            ("fn h(a: S)", "a.e()", "V::e(a)"),
            ("fn h(a: &dyn T)", "a.f()", "T::f(a)"),
            ("fn h<U: V>(a: U)", "a.e()", "V::e(a)"),
            ("fn h<U: V>(a: U)", "a.e()", "U::e(a)"),
            ("fn h<U: V + W>(a: &U)", "a.i()", "U::i(a)"),
            ("fn h<S: V>(a: S)", "a.e()", "S::e(a)"),
            (
                "fn h()",
                "let a = P { a: 1u8 }; (&a).f()",
                "let a = P { a: 1 }; <P<u8> as T>::f(&a)",
            ),
            (
                "fn h()",
                "let g = |a: S| (&a).f(); g(S)",
                "let g = |a| <S as T>::f(&a); g(S)",
            ),
            (
                "fn h()",
                "let a: Box<dyn T> = Box::new(P { a: 1u8 }); a.f()",
                "let a: Box<dyn T> = Box::<P<u8>>::new(P { a: 1 }); a.f()",
            ),
            (
                "fn h()",
                "let b = P { a: 1u8 }; let a: Box<dyn T> = Box::new(b); a.f()",
                "let b = P { a: 1 }; let a: Box<dyn T> = Box::<P<u8>>::new(b); a.f()",
            ),
        ];
        for (function, by_name, by_path) in cases {
            let [expected, found] = [by_name, by_path].map(|body| {
                let source = format!(
                    "trait T {{ fn f(&self) -> u8; fn g(&mut self, b: u8) -> u8 {{ b }} }}
                    trait V {{ fn e(self) -> u8; }} trait W {{ fn i(&self) -> u8; }}
                    struct S; enum E {{ A(u8) }} struct P<X> {{ a: X }}
                    impl T for S {{ fn f(&self) -> u8 {{ 1 }} }} impl V for S {{ fn e(self) -> u8 {{ 1 }} }}
                    impl T for E {{ fn f(&self) -> u8 {{ 1 }} }}
                    impl<X> T for P<X> {{ fn f(&self) -> u8 {{ 1 }} }}
                    {function} -> u8 {{ {body} }}"
                );
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            });
            assert_eq!(found, expected, "{by_path}");
        }
    }

    #[test]
    fn when_method_by_path_with_several_impls_then_returns_the_one_of_the_type() {
        let own = Invoked::Plain(ExportedName::from("PF"));
        let of_the_type = Invoked::Plain(ExportedName::from("PTF"));
        let of_every_other = Invoked::Generic {
            function: FunctionId(1),
            type_arguments: vec![Type::Char],
        };
        let of_flags = Invoked::Generic {
            function: FunctionId(1),
            type_arguments: vec![Type::Bool],
        };
        let of_other_trait = Invoked::Plain(ExportedName::from("PVF"));
        let cases = [
            ("a: P<S>", "T::f(&a)", &of_the_type),
            ("a: P<S>", "<P<S> as T>::f(&a)", &of_the_type),
            ("a: P<S>", "P::<S>::f(&a)", &of_the_type),
            ("a: P<char>", "T::f(&a)", &of_every_other),
            ("a: P<char>", "<P<char> as T>::f(&a)", &of_every_other),
            ("a: P<char>", "P::<char>::f(&a)", &of_every_other),
            ("a: P<bool>", "P::<bool>::f(&a)", &own),
            ("a: P<bool>", "P::f(&a)", &own),
            ("a: P<bool>", "T::f(&a)", &of_flags),
            ("a: P<bool>", "V::f(&a)", &of_other_trait),
        ];
        for (parameter, called, expected) in cases {
            let source = format!(
                "struct S; struct P<X> {{ a: X }} trait T {{ fn f(&self); }} trait V {{ fn f(&self); }}
                impl P<bool> {{ fn f(&self) {{}} }} impl<X: Copy> T for P<X> {{ fn f(&self) {{}} }}
                impl T for P<S> {{ fn f(&self) {{}} }} impl V for P<bool> {{ fn f(&self) {{}} }}
                fn h({parameter}) {{ {called}; }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let statement = program.functions[4].body.statements.first();
            assert!(
                matches!(statement, Some(Statement::Call(Call {
                    callee: Callee::Function(invoked) | Callee::Method { method: invoked, .. },
                    ..
                })) if invoked == expected),
                "{called}: {statement:?}"
            );
        }
    }

    #[test]
    fn when_method_by_path_with_only_the_name_of_the_type_then_returns_that_of_the_argument() {
        for (parameter, expected) in [
            ("a: P<S, u8>", FunctionId(0)),
            ("a: P<char, u8>", FunctionId(1)),
        ] {
            let source = format!(
                "struct S; struct P<X, Y> {{ a: X, b: Y }} trait T {{ fn f(&self); }}
                impl<Y> T for P<S, Y> {{ fn f(&self) {{}} }}
                impl<X: Copy, Y> T for P<X, Y> {{ fn f(&self) {{}} }}
                fn h({parameter}) {{ P::f(&a); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let statement = program.functions[2].body.statements.first();
            assert!(
                matches!(statement, Some(Statement::Call(Call {
                    callee: Callee::Function(Invoked::Generic { function, .. })
                        | Callee::Method { method: Invoked::Generic { function, .. }, .. },
                    ..
                })) if *function == expected),
                "{parameter}: {statement:?}"
            );
        }
    }

    #[test]
    fn when_method_by_name_with_an_impl_that_does_not_fit_then_returns_that_of_the_library() {
        let local = || Expr {
            ty: Type::Defined(TypeId(1), vec![Rc::new(Type::Integer(Integer::U32))]),
            kind: Kind::Local(LocalId(0)),
        };
        let converted = Kind::Call(Call {
            callee: Callee::Function(Invoked::Plain(ExportedName::from("GFromK_u32"))),
            arguments: vec![local()],
        });
        let cases = [
            ("K<u32> { a.clone() }", Kind::Clone(Box::new(local()))),
            ("G { a.into() }", converted),
        ];
        for (rest, expected) in cases {
            let source = format!(
                "trait T {{ fn clone(&self) -> u8; fn into(&self) -> u8; }} struct G;
                #[derive(Clone)] struct K<X> {{ k: X }}
                impl T for K<u8> {{ fn clone(&self) -> u8 {{ 1 }} fn into(&self) -> u8 {{ 1 }} }}
                impl From<K<u32>> for G {{ fn from(a: K<u32>) -> G {{ G }} }}
                fn f(a: K<u32>) -> {rest}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let value = program.functions.last().unwrap().body.value.as_ref();
            assert_eq!(value.unwrap().kind, expected, "{rest}");
        }
    }

    #[test]
    fn when_method_by_name_with_clone_of_the_library_then_returns_the_first_that_rust_tries() {
        let cases = [
            ("self", "a: S", "a.clone()", true),
            ("self", "a: &S", "a.clone()", false),
            ("self", "a: &S", "(*a).clone()", true),
            ("self", "a: S", "(&a).clone()", false),
            ("self", "a: &mut S", "a.clone()", true),
            ("&self", "a: &mut S", "a.clone()", true),
            ("&mut self", "mut a: S", "a.clone()", false),
            ("&mut self", "a: &mut S", "a.clone()", true),
            ("&mut self", "a: &mut S", "(*a).clone()", false),
            ("self", "a: Vec<&S>", "a[0].clone()", false),
            (
                "&self",
                "a: Vec<Option<&S>>",
                "match a[0].as_ref() { Some(b) => { b.clone(); } None => {} }",
                false,
            ),
            ("&mut self", "mut a: R", "a.clone()", true),
        ];
        let names = ["clone", "to_owned"].into_iter();
        let cases = names.flat_map(|name| cases.iter().map(move |case| (name, case)));
        for (name, (receiver, parameter, body, is_of_program)) in cases {
            let expected = is_of_program.then(|| Invoked::Plain(ExportedName::from(name)));
            let body = body.replace("clone", name);
            let source = format!(
                "#[derive(Clone)] struct S; struct R; trait T {{ fn {name}({receiver}); }}
                impl T for S {{ fn {name}({receiver}) {{}} }} impl T for R {{ fn {name}({receiver}) {{}} }}
                fn f({parameter}) {{ {body}; }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let statement = program.functions[2].body.statements.first();
            let found = match statement {
                Some(
                    Statement::Call(Call {
                        callee: Callee::Method { method, .. },
                        ..
                    })
                    | Statement::Change {
                        change: Change::Call(ChangingCall { method, .. }),
                        ..
                    },
                ) => Some(method),
                _ => None,
            };
            assert_eq!(found, expected.as_ref(), "{source}");
        }
    }

    #[test]
    fn when_method_by_name_with_each_name_of_the_library_then_returns_it_only_before_the_program() {
        let (compared, ordered) = ("PartialEq", "PartialEq, PartialOrd");
        let every = "PartialEq, Eq, PartialOrd, Ord";
        let cases = [
            ("eq", compared, ["&mut self", "&self"]),
            ("ne", compared, ["&mut self", "&self"]),
            ("partial_cmp", ordered, ["&mut self", "&self"]),
            ("lt", ordered, ["&mut self", "&self"]),
            ("le", ordered, ["&mut self", "&self"]),
            ("gt", ordered, ["&mut self", "&self"]),
            ("ge", ordered, ["&mut self", "&self"]),
            ("cmp", every, ["&mut self", "&self"]),
            ("max", every, ["&self", "self"]),
            ("min", every, ["&self", "self"]),
            ("clamp", every, ["&self", "self"]),
            ("hash", "Hash", ["&mut self", "&self"]),
            ("fmt", "Debug", ["&mut self", "&self"]),
        ];
        for (name, derived, [after, beside]) in cases {
            let found = |receiver: &str, derive: &str| {
                let source = format!(
                    "{derive} struct S; impl S {{ fn {name}({receiver}) {{}} }}
                    fn f(mut a: S) {{\na.{name}(); }}"
                );
                resolve(&parse(0, &source).unwrap().items.into()).err()
            };
            let construct = "method of a struct";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let derive = format!("#[derive({derived})]");
            assert_eq!(found(after, &derive), Some(Error { line: 3, reason }));
            assert_eq!(found(beside, &derive), None, "{derive} {beside}");
            assert_eq!(found(after, ""), None, "{derive} {after}");
        }
    }

    #[test]
    fn when_method_by_name_with_the_library_beside_a_trait_then_returns_what_is_not_supported() {
        let choice = Some("choice between impls with the method");
        let of_struct = Some("method of a struct");
        let cases = [
            ("clone_from", "a: &mut S", of_struct),
            ("clone_from", "a: S", None),
            ("into", "a: S", of_struct),
            ("try_into", "a: S", of_struct),
            ("clone", "a: &dyn T", None),
            ("to_owned", "a: &dyn T", None),
            ("to_owned", "a: &Box<dyn T>", None),
            ("clone", "a: Box<dyn T>", None),
            ("into", "a: &dyn T", None),
            ("into", "a: Box<dyn T>", Some("method of a Box")),
            ("into", "a: Box<S>", Some("method of a Box")),
            ("eq", "a: Box<S>", None),
            ("eq", "a: &dyn T", None),
            ("add", "a: N", choice),
            ("sub", "a: N", choice),
            ("mul", "a: N", choice),
            ("div", "a: N", choice),
            ("rem", "a: N", choice),
            ("add", "a: &N", None),
            ("other", "a: N", None),
        ];
        for (name, parameter, construct) in cases {
            let source = format!(
                "use std::ops::Add; #[derive(Clone)] struct S; trait T {{ fn {name}(&self); }}
                impl T for S {{ fn {name}(&self) {{}} }}
                fn f<N: T + Add<Output = N>>({parameter}) {{\na.{name}(); }}"
            );
            let expected = construct.map(|construct| {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 4, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{name} {parameter}");
        }
    }

    #[test]
    fn when_method_by_name_with_an_impl_that_may_fit_beside_the_library_then_returns_the_choice() {
        let cases = [
            ("#[derive(Clone)]", "clone", true),
            ("", "clone", false),
            ("", "into", true),
            ("#[derive(Clone)]", "f", false),
        ];
        for (derive, name, is_refused) in cases {
            let source = format!(
                "trait T {{ fn clone(&self); fn into(self); fn f(&self); }} {derive} struct K<X> {{ k: X }}
                impl T for K<u8> {{ fn clone(&self) {{}} fn into(self) {{}} fn f(&self) {{}} }}
                fn f() {{ let a = K {{ k: 1 }};\na.{name}(); }}"
            );
            let refused = is_refused.then(|| {
                let construct = "choice between impls with the method";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 4, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), refused, "{derive} {name}");
        }
    }

    #[test]
    fn when_method_by_name_with_an_impl_that_may_fit_then_returns_it_only_without_a_better_one() {
        let of_pairs = "impl<X> T for P<X, X> { fn f(&self) {} }";
        let of_both = "impl U for P<u8, bool> { fn f(&self) {} }";
        let own = Invoked::Plain(ExportedName::from("PUF"));
        let of_every_pair = Invoked::Generic {
            function: FunctionId(0),
            type_arguments: vec![Type::Char],
        };
        let cases = [
            ([of_pairs, of_both], "a: P<u8, bool>", own),
            ([of_pairs, ""], "a: P<char, char>", of_every_pair),
        ];
        for (impls, parameter, expected) in cases {
            let impls = impls.concat();
            let source = format!(
                "struct P<X, Y> {{ a: X, b: Y }} trait T {{ fn f(&self); }} trait U {{ fn f(&self); }}
                {impls} fn h({parameter}) {{ a.f(); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let statement = program.functions.last().unwrap().body.statements.first();
            assert!(
                matches!(statement, Some(Statement::Call(call))
                    if call.callee == Callee::Function(expected)),
                "{source}: {statement:?}"
            );
        }
    }

    #[test]
    fn when_method_by_path_with_self_in_a_provided_one_then_returns_the_function_of_the_type() {
        for body in ["Self::f(self)", "T::f(self)", "<Self as T>::f(self)"] {
            let source = format!(
                "enum E {{ A(u8) }} impl T for E {{ fn f(&self) -> u8 {{ 1 }} }}
                trait T {{ fn f(&self) -> u8; fn g(&self) -> u8 {{ {body} }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let value = program.functions[1].body.value.as_deref().unwrap();
            let itself = Expr {
                ty: Type::Reference(Rc::new(Type::Defined(TypeId(0), Vec::new()))),
                kind: Kind::Local(LocalId(0)),
            };
            let expected = Kind::Call(Call {
                callee: Callee::Function(Invoked::Plain(ExportedName::from("EF"))),
                arguments: vec![itself],
            });
            assert_eq!(value.kind, expected, "{body}");
        }
    }

    #[test]
    fn when_method_by_path_with_other_arguments_then_returns_its_line() {
        let meaning = |construct, name: &str| {
            let name = name.to_string();
            Reason::Meaning { construct, name }
        };
        let count = "number of arguments for";
        let open = "method of a value without a known type";
        let cases = [
            ("T::f()", meaning(count, "f")),
            ("S::f()", meaning(count, "f")),
            ("U::f()", meaning(count, "f")),
            ("T::f(b, 1)", meaning(count, "f")),
            ("T::g(b)", meaning("path", "T::g")),
            ("<S as T>::g(b)", meaning("path", "T::g")),
            ("U::g(b)", meaning("path", "U::g")),
            ("U::A", meaning("path", "U::A")),
            (
                "{ let c = None; if let Some(d) = c { T::f(d); } c = Some(b); 1 }",
                meaning(open, "f"),
            ),
            ("U::f(b)", Reason::Types),
            ("S::f(a)", Reason::Types),
            ("T::f(1u8)", Reason::Types),
            ("T::f(p)", Reason::Types),
        ];
        for (body, reason) in cases {
            let source = format!(
                "struct P; struct S; trait T {{ fn f(&self) -> u8; }} impl T for S {{ fn f(&self) -> u8 {{ 1 }} }}
                fn h<U: T>(a: &U, b: &S, p: &P) -> u8 {{
                {body} }}"
            );
            let expected = Err(Error { line: 3, reason });
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(resolved, expected, "{body}");
        }
    }

    #[test]
    fn when_method_with_changing_receiver_then_returns_program_only_for_a_place() {
        let cases = [
            ("s.g();", true),
            ("v[0].g();", true),
            ("s.v[0].g();", true),
            ("let mut a = s; a.g();", true),
            ("S::new().g();", false),
            ("m.get(&1).g();", false),
            ("r.g();", false),
            ("r.v[0].g();", false),
            ("(*r).g();", false),
            ("{ s }.g();", false),
            ("match v.pop() { Some(a) => a.g(), None => {} }", true),
            ("for a in r.v { a.g(); }", true),
        ];
        for (body, is_resolved) in cases {
            let source = format!(
                "use std::collections::HashMap;
                struct S {{ v: Vec<S> }}
                impl S {{ fn new() -> Self {{ S {{ v: vec![] }} }} fn g(&mut self) {{ self.g(); }} }}
                fn f(mut s: S, mut v: Vec<S>, m: HashMap<u8, S>, r: &S) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_resolved, "{body}: {program:?}");
        }
    }

    #[test]
    fn when_method_with_dyn_receiver_then_returns_program_only_for_methods_of_the_trait() {
        let cases = [
            ("b.g()", None),
            ("b.h()", None),
            ("(*b).g()", None),
            ("s.b.h()", None),
            ("m.g()", Some(("method of a dyn value", "g"))),
            ("b.clear()", Some(("method of a dyn value", "clear"))),
            ("b.as_ref(1)", Some(("method of a dyn value", "as_ref"))),
            ("m.into()", Some(("method of a dyn value", "into"))),
            ("r.h()", Some(("target of the method", "h"))),
            ("b.g", Some(("field of a dyn value", "g"))),
            ("let c: Box<dyn T> = b; c.g()", None),
            ("Some(b).clone()", Some(("clone of", "dyn"))),
            ("let c: &dyn T = r; c.g()", None),
            ("let c: &dyn T = &*b; c.g()", None),
            ("let c: &dyn T = &s; c.g()", None),
            ("let c: Box<dyn T> = Box::new(E::A(1))", None),
            ("let c = Box::new(s); c.g()", None),
            (
                "let c = &mut *b; c.h()",
                Some(("mutable reference to", "dyn")),
            ),
        ];
        for (body, refused) in cases {
            let source = format!(
                "trait T {{ fn g(&self); fn h(&mut self); }} trait M {{}} enum E {{ A(u8) }} struct S {{ b: Box<dyn T> }}
                impl T for S {{ fn g(&self) {{}} fn h(&mut self) {{}} }} impl T for E {{ fn g(&self) {{}} fn h(&mut self) {{}} }}
                fn f(mut b: Box<dyn T>, m: &dyn M, r: &dyn T, mut s: S) {{\n{body}; }}"
            );
            let expected = refused.map(|(construct, name)| {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 4, reason }
            });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()).err(),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_method_with_dyn_value_of_other_type_then_returns_types() {
        let cases = [
            "let c: &dyn T = s;",
            "let c: Box<dyn T> = Box::new(1);",
            "let c = !b;",
        ];
        for body in cases {
            let source = format!(
                "trait T {{}} struct S {{}} impl T for S {{}} fn f(b: Box<dyn T>, s: S) {{\n{body} }}"
            );
            let expected = Err(Error {
                line: 2,
                reason: Reason::Types,
            });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_method_with_change_behind_a_binding_then_returns_what_cannot_change() {
        let method = "target of the method";
        let operator = "target of the operator";
        let cases = [
            ("let a = self;\na.g();", method, "g"),
            ("let a = self;\na.v.push(1);", method, "push"),
            ("let a = self;\na.n = 1;", operator, "="),
            ("let a = self;\n*a = S::B;", operator, "="),
            (
                "match self { S::B => {}, S::A(a) =>\n*a = 1, }",
                operator,
                "=",
            ),
            (
                "match self { S::B => {}, S::A(a) =>\n*a += 1, }",
                operator,
                "+=",
            ),
            ("if let S::A(a) = self {\n*a += 1; }", operator, "+="),
            ("while let S::A(a) = self {\n*a += 1; }", operator, "+="),
            (
                "let S::A(a) = self else { return };\n*a += 1;",
                operator,
                "+=",
            ),
            (
                "if let S::A(a) = self { let mut c = ||\n*a += 1; c(); }",
                operator,
                "+=",
            ),
        ];
        for (body, construct, name) in cases {
            let definition = match body.contains("S::") || body.contains("g()") {
                true => "enum S { A(u8), B }",
                false => "struct S { n: u8, v: Vec<u8> }",
            };
            let source =
                format!("{definition} impl S {{ fn g(&mut self) {{}} fn h(&self) {{ {body} }} }}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_method_with_changes_then_returns_nothing() {
        let cases = [
            "v.push(1)",
            "v.clear()",
            "m.clear()",
            "w[0].push(1)",
            "w[0].clear()",
            "t.push_str(\"a\")",
            "t.push_str(&t.clone())",
            "t.clear()",
        ];
        for value in cases {
            let source = format!(
                "use std::collections::HashMap;
                fn f(v: Vec<u8>, w: Vec<Vec<u8>>, m: HashMap<u8, bool>, t: String) {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{value}: {program:?}");
        }
    }

    #[test]
    fn when_method_with_types_known_later_then_returns_program() {
        let cases = [
            (
                "&str",
                "let mut a = Vec::new(); a.push(k); let b: &str = a[0]; b",
            ),
            (
                "&str",
                "let mut a = Vec::new(); a.push(Vec::new()); a[0].push(k); a[0][0]",
            ),
            ("Vec<bool>", "let a = Vec::new(); a"),
            ("&str", "let a = vec![None, Some(k)]; k"),
            (
                "&str",
                "let mut a = HashMap::new(); let b = a.get(k).clone(); a.insert(k.to_string(), 1u8); k",
            ),
            (
                "&str",
                "let mut a = HashMap::new(); let b = a.remove(&1); a.insert(1u8, k); k",
            ),
            (
                "&str",
                "let mut a = HashMap::new(); a.insert(1u8, Vec::new()); let mut b = Vec::new(); b.push(true); a.insert(2, b); k",
            ),
        ];
        for (result, body) in cases {
            let source =
                format!("use std::collections::HashMap; fn f(k: &str) -> {result} {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{body}: {program:?}");
        }
    }

    #[test]
    fn when_method_with_other_types_then_returns_the_line_of_the_argument() {
        let cases = [
            "v.push(\ntrue);",
            "t.push(\n1);",
            "t.push_str(\n1);",
            "t.push_str(\nt);",
            "v.get(\ntrue);",
            "m.insert(\ntrue, 1);",
            "m.insert(1, \ntrue);",
            "m.get(\n&true);",
            "m.get(\n1);",
            "m.remove(\n&true);",
            "m.contains_key(\nv);",
            "h.contains(\n&true);",
            "h.contains(\n1);",
            "h.insert(\ntrue);",
            "h.insert(\n&1);",
            "h.remove(\n1);",
            "{ let mut a = HashMap::new(); a.get(\n&true); a.insert(1u8, 1u8); }",
        ];
        for body in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn f(v: Vec<u8>, m: HashMap<u8, u8>, h: HashSet<u8>, t: String) {{ {body} }}"
            );
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_changed_with_value_that_is_no_place_then_returns_the_method() {
        let cases = [
            ("v.clone().push(1);", "push"),
            ("v.clone().pop();", "pop"),
            ("v.clone().clear();", "clear"),
            ("m.clone().insert(1, 1);", "insert"),
            ("m.clone().remove(&1);", "remove"),
            ("m.clone().clear();", "clear"),
            ("h.clone().insert(1);", "insert"),
            ("h.clone().remove(&1);", "remove"),
            ("h.clone().clear();", "clear"),
            ("t.clone().push_str(\"a\");", "push_str"),
            ("t.clone().push('a');", "push"),
            ("t.clone().clear();", "clear"),
            ("r.push_str(\"a\");", "push_str"),
            ("t.clone().extend(vec!['a']);", "extend"),
        ];
        for (body, name) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn f(v: Vec<u8>, m: HashMap<u8, u8>, h: HashSet<u8>, t: String, r: &String) {{ {body} }}"
            );
            let construct = "target of the method";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 1, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_called_on_with_each_position_then_returns_the_receiver_there() {
        let name = |name| Invoked::Plain(ExportedName::from(name));
        let receiver = || {
            let ty = Type::Defined(TypeId(0), Vec::new());
            Expr {
                ty: Type::Reference(Rc::new(ty.clone())),
                kind: Kind::Borrow(Box::new(Expr {
                    ty,
                    kind: Kind::Local(LocalId(0)),
                })),
            }
        };
        let argument = || Expr {
            ty: Type::Bool,
            kind: Kind::Local(LocalId(1)),
        };
        let place = || Place {
            root: Root::Itself(LocalId(0)),
            steps: vec![],
        };
        let changing = |position, go_name| {
            let call = ChangingCall {
                position,
                method: name(go_name),
                arguments: vec![argument()],
            };
            let change = Change::Call(call);
            Statement::Change {
                place: place(),
                change,
            }
        };
        let cases = [
            (
                "struct S {}",
                "s.read(a);",
                Statement::Call(Call {
                    callee: Callee::Method {
                        receiver: Box::new(receiver()),
                        method: name("Read"),
                    },
                    arguments: vec![argument()],
                }),
            ),
            (
                "enum S { A(u8) }",
                "s.read(a);",
                Statement::Call(Call {
                    callee: Callee::Function(name("SRead")),
                    arguments: vec![receiver(), argument()],
                }),
            ),
            (
                "struct S {}",
                "s.write(a);",
                changing(Position::BeforeName, "Write"),
            ),
            (
                "enum S { A(u8) }",
                "s.write(a);",
                changing(Position::FirstParameter, "SWrite"),
            ),
        ];
        for (definition, body, expected) in cases {
            let source = format!(
                "{definition} impl S {{ fn read(&self, a: bool) {{}} fn write(&mut self, a: bool) {{}} }} fn f(mut s: S, a: bool) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let function = program.functions.last().unwrap();
            assert_eq!(function.body.statements, [expected], "{source}");
        }
    }

    #[test]
    fn when_method_by_name_with_box_then_returns_the_first_that_rust_tries() {
        let cases = [
            ("a: Box<S>", "a.clone()", "Box<S>"),
            ("a: &Box<S>", "a.clone()", "Box<S>"),
            ("a: Box<D>", "(*a).clone()", "D"),
            ("a: &Box<D>", "(**a).clone()", "D"),
            ("a: Box<R>", "a.clone()", "u8"),
            ("a: &mut Box<R>", "a.clone()", "u8"),
            ("a: &Box<R>", "(*a).clone()", "u8"),
            ("a: Box<dyn T>", "a.clone()", "u8"),
            ("a: &Box<dyn T>", "a.clone()", "&Box<dyn T>"),
            ("a: &Box<dyn T>", "(*a).clone()", "u8"),
            ("a: &Box<dyn T>", "(**a).clone()", "u8"),
            ("a: &mut Box<dyn T>", "a.clone()", "u8"),
            ("a: &dyn T", "a.clone()", "u8"),
            ("a: &Box<dyn U>", "a.clone()", "&Box<dyn U>"),
            ("a: &dyn U", "a.clone()", "&dyn U"),
            ("a: Vec<&dyn U>", "a.get(0).unwrap().clone()", "&dyn U"),
            (
                "a: Vec<&Box<dyn U>>",
                "a.get(0).unwrap().clone()",
                "&Box<dyn U>",
            ),
            ("a: Box<S>", "a.as_ref()", "&S"),
            ("a: &Box<Box<S>>", "a.as_ref()", "&Box<S>"),
            ("mut a: Box<S>", "a.as_mut()", "&mut S"),
            ("a: Box<Q>", "a.as_ref()", "&Q"),
            ("a: Box<Vec<u8>>", "a.len()", "usize"),
            ("a: Box<Box<S>>", "a.i()", "u8"),
            ("a: Box<S>", "S::i(&a)", "u8"),
        ];
        for (parameter, body, expected) in cases {
            let source = format!(
                "trait T {{ fn clone(&self) -> u8; }} trait U {{}} struct R; #[derive(Clone)] struct S; struct Q; #[derive(Clone)] struct D;
                impl T for S {{ fn clone(&self) -> u8 {{ 1 }} }} impl T for R {{ fn clone(&self) -> u8 {{ 1 }} }}
                impl S {{ fn i(&self) -> u8 {{ 1 }} }} impl Q {{ fn as_ref(&self, a: u8) -> u8 {{ 1 }} }}
                fn f({parameter}) {{ let found = {body}; }} fn g(found: {expected}) {{}}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let locals = program
                .functions
                .iter()
                .flat_map(|function| &function.locals);
            let found = locals.filter(|local| local.name == "found");
            let types: Vec<&Type> = found.map(|local| &local.ty).collect();
            assert_eq!(types[0], types[1], "{parameter} {body}");
        }
    }
}
