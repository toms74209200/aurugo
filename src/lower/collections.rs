use crate::collections::{Changing, Reading, Taking, changing, reading, taking};
use crate::go;
use crate::lower::chars::to_ascii;
use crate::lower::{Lifted, Lowering, ty};
use crate::method::Method;
use crate::names::{HelperName, Package};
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
        | Changing::Alone(changing::Alone::Reverse)
        | Changing::With(changing::With::Truncate, _)
        | Changing::WithTwo(
            changing::WithTwo::SetValue | changing::WithTwo::Insert | changing::WithTwo::Swap,
            _,
        ) => false,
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
            Changing::Alone(changing::Alone::Reverse) => {
                self.support.packages.insert(Package::Slices);
                go::Statement::Call {
                    callee: go::Callee::Reverse,
                    arguments: vec![read],
                }
            }
            Changing::With(changing::With::Truncate, (_, count)) => {
                self.called(HelperName::TruncateSlice, vec![read.address(), count])
            }
            Changing::WithTwo(changing::WithTwo::Insert, [(_, index), (ty, value)]) => {
                let arguments = vec![read.address(), index, self.generic(ty, value)];
                self.called(HelperName::InsertElement, arguments)
            }
            Changing::WithTwo(changing::WithTwo::Swap, [(_, first), (_, second)]) => {
                self.called(HelperName::SwapElements, vec![read, first, second])
            }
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
            Taking::With(taking::With::Element, (_, index)) => {
                (HelperName::RemoveElement, vec![read.address(), index])
            }
            Taking::With(taking::With::ElementBySwap, (_, index)) => {
                (HelperName::SwapRemove, vec![read.address(), index])
            }
            Taking::WithTwo(taking::WithTwo::Replaced, entry) => {
                let [key, value] = entry.map(|(ty, part)| self.generic(ty, part));
                (HelperName::InsertValue, vec![read, key, value])
            }
        };
        (self.helper(helper), arguments)
    }

    fn helper(&mut self, helper: HelperName) -> go::Callee {
        self.support.helpers.insert(helper);
        go::Callee::Helper {
            helper,
            type_argument: None,
        }
    }

    fn called(&mut self, helper: HelperName, arguments: Vec<go::Expr>) -> go::Statement {
        let callee = self.helper(helper);
        go::Statement::Call { callee, arguments }
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_changed_by_with_each_method_then_returns_the_statement_of_go() {
        let cases = [
            ("v.insert(1, 2);", "insertElement(&v, 1, 2)"),
            ("m.insert(i, 2);", "insertElement(m, i, 2)"),
            ("w[i].insert(0, 2);", "insertElement(&w[i], 0, 2)"),
            ("v.truncate(i);", "truncateSlice(&v, i)"),
            ("m.truncate(1);", "truncateSlice(m, 1)"),
            ("v.swap(i, 1);", "swapElements(v, i, 1)"),
            ("m.swap(0, i);", "swapElements(*m, 0, i)"),
            ("v.reverse();", "slices.Reverse(v)"),
            ("m.reverse();", "slices.Reverse(*m)"),
            ("w[g(i)].reverse();", "slices.Reverse(w[G(i)])"),
            (
                "w[g(i)].swap(g(0), 1);",
                "var index uint = G(i)
                _ = w[index]
                swapElements(w[index], G(0), 1)",
            ),
            (
                "v.insert(i, { i = 2; 3 });",
                "var value2 uint = i
                var value uint8
                {
                i = 2
                value = 3
                }
                insertElement(&v, value2, value)",
            ),
            ("s.insert(0, S::A);", "insertElement(&s, 0, S(SA{}))"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum S {{ A, B(u8) }} fn g(a: usize) -> usize {{ a }}
                fn f(mut v: Vec<u8>, m: &mut Vec<u8>, mut w: Vec<Vec<u8>>, mut s: Vec<S>, mut i: usize) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_taken_by_with_each_method_then_returns_the_helper_that_changes_the_vector() {
        let cases = [
            ("v.remove(i);", "removeElement(&v, i)"),
            ("m.remove(1);", "removeElement(m, 1)"),
            ("w[0].swap_remove(i);", "swapRemove(&w[0], i)"),
            ("i = m.swap_remove(1);", "i = swapRemove(m, 1)"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn f(mut v: Vec<u8>, m: &mut Vec<usize>, mut w: Vec<Vec<u8>>, mut i: usize) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let found: Vec<&str> = lines.skip(1).take_while(|line| *line != "}").collect();
            assert_eq!(found, [format!("\t{expected}")], "{body}");
        }
    }
}
