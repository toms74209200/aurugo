use std::rc::Rc;

use crate::primitive::Integer;
use crate::program::{Type, TypeId};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Inferred {
    Reference(Slot),
    Value(Value),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Value {
    Bool,
    Integer(Integer),
    OpenInteger(Unknown),
    Str,
    String,
    Defined(TypeId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Unknown(usize);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Slot(usize);

#[derive(Default)]
pub(crate) struct Unknowns {
    findings: Vec<Finding>,
    slots: Vec<Inferred>,
}

#[derive(Clone, Copy)]
enum Finding {
    Nothing(Literal),
    SameAs(Unknown),
    Is(Integer),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Literal {
    pub(crate) line: usize,
    pub(crate) magnitude: u128,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Mismatch;

#[derive(Debug, PartialEq)]
pub(crate) struct Unsolved(pub(crate) Literal);

#[derive(Debug, PartialEq)]
pub(crate) struct Solution {
    integers: Vec<Integer>,
    slots: Vec<Rc<Type>>,
}

impl Unknowns {
    pub(crate) fn integer(&mut self, literal: Literal, suffix: Option<Integer>) -> Unknown {
        let unknown = Unknown(self.findings.len());
        let finding = suffix.map_or(Finding::Nothing(literal), Finding::Is);
        self.findings.push(finding);
        unknown
    }

    pub(crate) fn reference(&mut self, to: Inferred) -> Inferred {
        self.slots.push(to);
        Inferred::Reference(Slot(self.slots.len() - 1))
    }

    pub(crate) fn declared(&mut self, ty: &Type) -> Inferred {
        match ty {
            Type::Bool => Inferred::Value(Value::Bool),
            Type::Integer(integer) => Inferred::Value(Value::Integer(*integer)),
            Type::Str => Inferred::Value(Value::Str),
            Type::String => Inferred::Value(Value::String),
            Type::Defined(id) => Inferred::Value(Value::Defined(*id)),
            Type::Reference(to) => {
                let to = self.declared(to);
                self.reference(to)
            }
        }
    }

    pub(crate) fn inside(&self, slot: Slot) -> Inferred {
        self.slots[slot.0]
    }

    pub(crate) fn behind(&self, ty: Inferred) -> (usize, Value) {
        match ty {
            Inferred::Reference(to) => {
                let (references, value) = self.behind(self.inside(to));
                (references + 1, value)
            }
            Inferred::Value(Value::Str) => (1, Value::Str),
            Inferred::Value(value) => (0, self.found(value)),
        }
    }

    fn found(&self, value: Value) -> Value {
        match value {
            Value::OpenInteger(unknown) => match self.findings[unknown.0] {
                Finding::Nothing(_) => value,
                Finding::SameAs(other) => self.found(Value::OpenInteger(other)),
                Finding::Is(integer) => Value::Integer(integer),
            },
            value => value,
        }
    }

    pub(crate) fn equate(&mut self, left: Inferred, right: Inferred) -> Result<(), Mismatch> {
        let (left, right) = match (left, right) {
            (Inferred::Reference(left), Inferred::Reference(right)) => {
                return self.equate(self.inside(left), self.inside(right));
            }
            (Inferred::Value(left), Inferred::Value(right)) => {
                (self.found(left), self.found(right))
            }
            (Inferred::Reference(_), Inferred::Value(_))
            | (Inferred::Value(_), Inferred::Reference(_)) => return Err(Mismatch),
        };
        match (left, right) {
            (left, right) if left == right => Ok(()),
            (Value::OpenInteger(unknown), Value::OpenInteger(other)) => {
                self.findings[unknown.max(other).0] = Finding::SameAs(unknown.min(other));
                Ok(())
            }
            (Value::OpenInteger(unknown), Value::Integer(integer))
            | (Value::Integer(integer), Value::OpenInteger(unknown)) => {
                self.findings[unknown.0] = Finding::Is(integer);
                Ok(())
            }
            _ => Err(Mismatch),
        }
    }

    pub(crate) fn solve(&self) -> Result<Solution, Unsolved> {
        let integers = self.findings.iter().map(|finding| self.solved(*finding));
        let start = Solution {
            integers: integers.collect::<Result<_, _>>()?,
            slots: Vec::new(),
        };
        Ok(self.slots.iter().fold(start, |mut solution, slot| {
            let ty = solution.ty(*slot);
            solution.slots.push(Rc::new(ty));
            solution
        }))
    }

    fn solved(&self, finding: Finding) -> Result<Integer, Unsolved> {
        match finding {
            Finding::Nothing(literal) => Err(Unsolved(literal)),
            Finding::SameAs(other) => self.solved(self.findings[other.0]),
            Finding::Is(integer) => Ok(integer),
        }
    }
}

impl Solution {
    pub(crate) fn ty(&self, inferred: Inferred) -> Type {
        match inferred {
            Inferred::Reference(to) => Type::Reference(Rc::clone(&self.slots[to.0])),
            Inferred::Value(Value::Bool) => Type::Bool,
            Inferred::Value(Value::Integer(integer)) => Type::Integer(integer),
            Inferred::Value(Value::OpenInteger(unknown)) => Type::Integer(self.integer(unknown)),
            Inferred::Value(Value::Str) => Type::Str,
            Inferred::Value(Value::String) => Type::String,
            Inferred::Value(Value::Defined(id)) => Type::Defined(id),
        }
    }

    pub(crate) fn integer(&self, unknown: Unknown) -> Integer {
        self.integers[unknown.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_equate_with_known_types_then_returns_whether_they_are_equal() {
        let byte = Inferred::Value(Value::Integer(Integer::U8));
        let word = Inferred::Value(Value::Integer(Integer::I32));
        let bool = Inferred::Value(Value::Bool);
        let cases = [
            (bool, bool, Ok(())),
            (byte, byte, Ok(())),
            (byte, word, Err(Mismatch)),
            (byte, bool, Err(Mismatch)),
        ];
        for (left, right, expected) in cases {
            assert_eq!(Unknowns::default().equate(left, right), expected);
        }
    }

    #[test]
    fn when_equate_with_integer_and_bool_then_returns_mismatch() {
        let literal = Literal {
            line: RandomState::new().hash_one("line") as usize,
            magnitude: RandomState::new().hash_one("magnitude").into(),
        };
        let mut unknowns = Unknowns::default();
        let integer = Inferred::Value(Value::OpenInteger(unknowns.integer(literal, None)));
        let equated = unknowns.equate(integer, Inferred::Value(Value::Bool));
        assert_eq!(equated, Err(Mismatch));
    }

    #[test]
    fn when_solve_with_linked_integers_then_returns_one_type_for_all() {
        let literal = Literal {
            line: RandomState::new().hash_one("line") as usize,
            magnitude: RandomState::new().hash_one("magnitude").into(),
        };
        let known = Inferred::Value(Value::Integer(Integer::I64));
        let mut unknowns = Unknowns::default();
        let [first, second, third] =
            [(); 3].map(|()| Inferred::Value(Value::OpenInteger(unknowns.integer(literal, None))));

        for (left, right) in [(first, second), (second, third), (known, first)] {
            unknowns.equate(left, right).unwrap();
        }

        let solution = unknowns.solve().unwrap();

        for inferred in [first, second, third, known] {
            assert_eq!(solution.ty(inferred), Type::Integer(Integer::I64));
        }
    }

    #[test]
    fn when_equate_with_references_then_returns_whether_what_is_behind_is_equal() {
        let cases = [
            (
                Inferred::Value(Value::String),
                Inferred::Value(Value::String),
                Ok(()),
            ),
            (
                Inferred::Value(Value::String),
                Inferred::Value(Value::Bool),
                Err(Mismatch),
            ),
        ];
        for (left, right, expected) in cases {
            let mut unknowns = Unknowns::default();
            let [left, right] = [left, right].map(|to| unknowns.reference(to));
            assert_eq!(unknowns.equate(left, right), expected);
        }
    }

    #[test]
    fn when_solve_with_declared_type_then_returns_the_same() {
        let byte = Type::Integer(Integer::U8);
        let reference = |to: &Type| Type::Reference(Rc::new(to.clone()));
        for ty in [reference(&byte), reference(&reference(&byte))] {
            let mut unknowns = Unknowns::default();
            let declared = unknowns.declared(&ty);
            assert_eq!(unknowns.solve().unwrap().ty(declared), ty);
        }
    }

    #[test]
    fn when_behind_with_linked_integers_then_returns_their_known_type() {
        let literal = Literal {
            line: RandomState::new().hash_one("line") as usize,
            magnitude: RandomState::new().hash_one("magnitude").into(),
        };
        let known = Inferred::Value(Value::Integer(Integer::I64));
        let mut unknowns = Unknowns::default();
        let [first, second] =
            [(); 2].map(|()| Inferred::Value(Value::OpenInteger(unknowns.integer(literal, None))));
        unknowns.equate(first, second).unwrap();
        unknowns.equate(known, first).unwrap();
        let found = [first, second].map(|ty| unknowns.behind(ty));
        assert_eq!(found, [(0, Value::Integer(Integer::I64)); 2]);
    }

    #[test]
    fn when_behind_with_open_integer_then_returns_it() {
        let literal = Literal {
            line: RandomState::new().hash_one("line") as usize,
            magnitude: RandomState::new().hash_one("magnitude").into(),
        };
        let mut unknowns = Unknowns::default();
        let integer = Value::OpenInteger(unknowns.integer(literal, None));
        assert_eq!(unknowns.behind(Inferred::Value(integer)), (0, integer));
    }

    #[test]
    fn when_solve_with_suffix_then_returns_its_type() {
        let literal = Literal {
            line: RandomState::new().hash_one("line") as usize,
            magnitude: RandomState::new().hash_one("magnitude").into(),
        };
        let mut unknowns = Unknowns::default();
        let integer = unknowns.integer(literal, Some(Integer::U16));
        let solution = unknowns.solve().unwrap();
        assert_eq!(solution.integer(integer), Integer::U16);
    }

    #[test]
    fn when_solve_with_open_integer_then_returns_its_literal() {
        let literal = Literal {
            line: RandomState::new().hash_one("line") as usize,
            magnitude: RandomState::new().hash_one("magnitude").into(),
        };
        let mut unknowns = Unknowns::default();
        unknowns.integer(literal, None);
        assert_eq!(unknowns.solve(), Err(Unsolved(literal)));
    }
}
