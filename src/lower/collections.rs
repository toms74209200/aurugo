use crate::collections::{Changing, Reading, Taking, changing, reading, taking};
use crate::go;
use crate::lower::chars::to_ascii;
use crate::lower::{Lifted, Lowering, ty};
use crate::method::Method;
use crate::names::HelperName;
use crate::primitive::{Equality, Integer, Operator, Sign};
use crate::program::{Expr, Type};

pub(super) type Argument<'a> = (&'a Type, go::Expr);

pub(super) fn values<'a, Alone, With, WithTwo>(
    method: &'a Method<Alone, With, WithTwo, Argument<'_>>,
) -> impl Iterator<Item = &'a go::Expr> {
    method.arguments().iter().map(|(_, value)| value)
}

pub(super) fn names_place_twice<A>(method: &Changing<A>) -> bool {
    match method {
        Changing::Alone(changing::Alone::ToAscii(_)) | Changing::With(changing::With::Push, _) => {
            true
        }
        Changing::With(changing::With::DeleteKey, _)
        | Changing::WithTwo(changing::WithTwo::SetValue, _) => false,
    }
}

impl Lowering<'_, '_> {
    pub(super) fn read_by(
        &mut self,
        receiver: &Expr<Type>,
        method: &Reading<Box<Expr<Type>>>,
    ) -> Lifted {
        match method.borrowed() {
            Reading::Alone(method) => {
                let Lifted { before, value } = self.value(receiver);
                let value = self.read_alone(&receiver.ty, method, value);
                Lifted { before, value }
            }
            Reading::With(method, argument) => {
                let (before, [receiver, value]) = self.pair(receiver, argument);
                let argument = self.generic(&argument.ty, value);
                let helper = match method {
                    reading::With::Element => HelperName::GetElement,
                    reading::With::Value => HelperName::GetValue,
                    reading::With::HasKey => HelperName::HasKey,
                };
                let value = self.helped(helper, None, vec![receiver, argument]);
                Lifted { before, value }
            }
        }
    }

    fn read_alone(&self, of: &Type, method: reading::Alone, value: go::Expr) -> go::Expr {
        let callee = match ty(self.support.named, of) {
            go::Type::Map(..) => go::Callee::LenOfMap,
            _ => go::Callee::Len,
        };
        let arguments = vec![value];
        let length = go::Expr::Call { callee, arguments };
        match method {
            reading::Alone::Len => go::Expr::Call {
                callee: go::Callee::Conversion(go::Type::Integer(Integer::Usize)),
                arguments: vec![length],
            },
            reading::Alone::IsEmpty => go::Expr::Binary {
                operator: Operator::Equality(Equality::Equal),
                left: Box::new(length),
                right: Box::new(go::Expr::Integer {
                    sign: Sign::Positive,
                    magnitude: 0,
                }),
            },
        }
    }

    pub(super) fn arguments<'s, Alone: Copy, With: Copy, WithTwo: Copy>(
        &mut self,
        method: &'s Method<Alone, With, WithTwo, Box<Expr<Type>>>,
    ) -> (
        Vec<go::Statement>,
        Method<Alone, With, WithTwo, Argument<'s>>,
    ) {
        match method.borrowed() {
            Method::Alone(method) => (Vec::new(), Method::Alone(method)),
            Method::With(method, source) => {
                let Lifted { before, value } = self.value(source);
                (before, Method::With(method, (&source.ty, value)))
            }
            Method::WithTwo(method, [first, second]) => {
                let (before, [one, other]) = self.pair(first, second);
                let arguments = [(&first.ty, one), (&second.ty, other)];
                (before, Method::WithTwo(method, arguments))
            }
        }
    }

    pub(super) fn changed_by(
        &mut self,
        method: Changing<Argument<'_>>,
        place: go::Target,
    ) -> go::Statement {
        let read = go::Expr::from(&place);
        match method {
            Changing::Alone(changing::Alone::ToAscii(case)) => go::Statement::Assign {
                place,
                value: self.helped(to_ascii(case), None, vec![read]),
            },
            Changing::With(changing::With::Push, (_, value)) => go::Statement::Assign {
                place,
                value: go::Expr::Call {
                    callee: go::Callee::Append,
                    arguments: vec![read, value],
                },
            },
            Changing::With(changing::With::DeleteKey, (_, key)) => go::Statement::Call {
                callee: go::Callee::Delete,
                arguments: vec![read, key],
            },
            Changing::WithTwo(changing::WithTwo::SetValue, [(_, index), (_, value)]) => {
                let of = Box::new(place);
                let place = go::Target::Element { of, index };
                go::Statement::Assign { place, value }
            }
        }
    }

    pub(super) fn taken_by(
        &mut self,
        method: Taking<Argument<'_>>,
        place: &go::Target,
    ) -> (go::Callee, Vec<go::Expr>) {
        let read = go::Expr::from(place);
        let (helper, arguments) = match method {
            Taking::Alone(taking::Alone::Last) => (HelperName::PopLast, vec![read.address()]),
            Taking::With(taking::With::Entry, (ty, key)) => {
                (HelperName::RemoveKey, vec![read, self.generic(ty, key)])
            }
            Taking::WithTwo(taking::WithTwo::Replaced, entry) => {
                let [key, value] = entry.map(|(ty, part)| self.generic(ty, part));
                (HelperName::InsertValue, vec![read, key, value])
            }
        };
        self.support.helpers.insert(helper);
        let type_argument = None;
        let callee = go::Callee::Helper {
            helper,
            type_argument,
        };
        (callee, arguments)
    }
}
