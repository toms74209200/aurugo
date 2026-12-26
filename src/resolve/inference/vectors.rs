use crate::collections::Called;
use crate::error::{Error, Reason};
use crate::program::{Change, Expr, Kind, Statement, Taking};
use crate::resolve::inference::statements::Evaluated;
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Origin, Slot, Value};
use crate::syntax;
use crate::vectors::{self, Parameter, Receiver, Returned};

impl Inference<'_> {
    pub(super) fn method_of_vector(
        &mut self,
        name: &syntax::Name,
        (receiver, of, element): (OpenExpr, Receiver, Slot),
        arguments: &[syntax::Expr],
    ) -> Result<Evaluated, Error> {
        let line = name.line;
        let unsupported = |construct| {
            let name = name.text.clone();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let called = vectors::method(&name.text, of);
        let called = called.and_then(|called| called.given(arguments));
        let called = called.ok_or_else(|| {
            unsupported(match of {
                Receiver::Vec => "method of a Vec",
                Receiver::Slice => "method of a slice",
            })
        })?;
        let changed = |inference: &mut Self, receiver| {
            let place = inference.changed_inside(receiver);
            place.ok_or_else(|| unsupported("target of the method"))
        };
        let (kind, returned) = match called {
            Called::Reading(method, returned) => {
                let receiver = Box::new(receiver);
                let method = method.map(|given| self.argument_of_vector(element, given));
                let method = method.transposed()?;
                (Kind::Read { receiver, method }, returned)
            }
            Called::Changing(method) => {
                let place = changed(self, receiver)?;
                let method = method.map(|given| self.argument_of_vector(element, given));
                let change = Change::Library(method.transposed()?);
                return Ok(Statement::Change { place, change }.into());
            }
            Called::Taking(method, returned) => {
                let place = changed(self, receiver)?;
                let method = method.map(|given| self.argument_of_vector(element, given));
                let taking = Taking::Library(method.transposed()?);
                (Kind::Taking { place, taking }, returned)
            }
        };
        let mut option = |inside| {
            let origin = Origin { line, of: "Option" };
            Value::Option(self.unknowns.slot(origin, Some(inside)))
        };
        let ty = Inferred::Value(match returned {
            Returned::Usize => Value::USIZE,
            Returned::Bool => Value::Bool,
            Returned::OptionOfElement => option(Inferred::Value(Value::Open(element))),
            Returned::OptionOfReference => option(Inferred::Reference(element)),
        });
        Ok(Expr { ty, kind }.into())
    }

    fn argument_of_vector(
        &mut self,
        element: Slot,
        (parameter, argument): (Parameter, &syntax::Expr),
    ) -> Result<Box<OpenExpr>, Error> {
        let expected = Inferred::Value(match parameter {
            Parameter::Index => Value::USIZE,
            Parameter::Element => Value::Open(element),
        });
        self.typed(argument, expected).map(Box::new)
    }
}
