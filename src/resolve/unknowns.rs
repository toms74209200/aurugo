use crate::primitive::Integer;
use crate::program::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Inferred {
    Known(Type),
    Integer(Unknown),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Unknown(usize);

#[derive(Debug, Default)]
pub(crate) struct Unknowns {
    findings: Vec<Finding>,
}

#[derive(Debug, Clone, Copy)]
enum Finding {
    Nothing(Literal),
    SameAs(Unknown),
    Is(Integer),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Literal {
    pub(crate) line: usize,
    pub(crate) magnitude: u128,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Mismatch;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Unsolved(pub(crate) Literal);

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Solution(Vec<Integer>);

impl Unknowns {
    pub(crate) fn integer(&mut self, literal: Literal, suffix: Option<Integer>) -> Unknown {
        let unknown = Unknown(self.findings.len());
        let finding = suffix.map_or(Finding::Nothing(literal), Finding::Is);
        self.findings.push(finding);
        unknown
    }

    fn found(&self, ty: Inferred) -> Inferred {
        match ty {
            Inferred::Known(_) => ty,
            Inferred::Integer(unknown) => match self.findings[unknown.0] {
                Finding::Nothing(_) => ty,
                Finding::SameAs(other) => self.found(Inferred::Integer(other)),
                Finding::Is(integer) => Inferred::Known(Type::Integer(integer)),
            },
        }
    }

    pub(crate) fn equate(&mut self, left: Inferred, right: Inferred) -> Result<(), Mismatch> {
        match (self.found(left), self.found(right)) {
            (left, right) if left == right => Ok(()),
            (Inferred::Integer(unknown), Inferred::Integer(other)) => {
                self.findings[unknown.max(other).0] = Finding::SameAs(unknown.min(other));
                Ok(())
            }
            (Inferred::Integer(unknown), Inferred::Known(Type::Integer(integer)))
            | (Inferred::Known(Type::Integer(integer)), Inferred::Integer(unknown)) => {
                self.findings[unknown.0] = Finding::Is(integer);
                Ok(())
            }
            _ => Err(Mismatch),
        }
    }

    pub(crate) fn solve(&self) -> Result<Solution, Unsolved> {
        let integers = self.findings.iter().map(|finding| self.solved(*finding));
        Ok(Solution(integers.collect::<Result<_, _>>()?))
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
            Inferred::Known(ty) => ty,
            Inferred::Integer(unknown) => Type::Integer(self.integer(unknown)),
        }
    }

    pub(crate) fn integer(&self, unknown: Unknown) -> Integer {
        self.0[unknown.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_equate_with_known_types_then_returns_whether_they_are_equal() {
        let byte = Inferred::Known(Type::Integer(Integer::U8));
        let word = Inferred::Known(Type::Integer(Integer::I32));
        let bool = Inferred::Known(Type::Bool);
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
        let integer = Inferred::Integer(unknowns.integer(literal, None));
        let equated = unknowns.equate(integer, Inferred::Known(Type::Bool));
        assert_eq!(equated, Err(Mismatch));
    }

    #[test]
    fn when_solve_with_linked_integers_then_returns_one_type_for_all() {
        let literal = Literal {
            line: RandomState::new().hash_one("line") as usize,
            magnitude: RandomState::new().hash_one("magnitude").into(),
        };
        let known = Inferred::Known(Type::Integer(Integer::I64));
        let mut unknowns = Unknowns::default();
        let [first, second, third] =
            [(); 3].map(|()| Inferred::Integer(unknowns.integer(literal, None)));

        for (left, right) in [(first, second), (second, third), (known, first)] {
            unknowns.equate(left, right).unwrap();
        }

        let solution = unknowns.solve().unwrap();

        for inferred in [first, second, third, known] {
            assert_eq!(solution.ty(inferred), Type::Integer(Integer::I64));
        }
    }

    #[test]
    fn when_found_with_linked_integers_then_returns_their_known_type() {
        let literal = Literal {
            line: RandomState::new().hash_one("line") as usize,
            magnitude: RandomState::new().hash_one("magnitude").into(),
        };
        let known = Inferred::Known(Type::Integer(Integer::I64));
        let mut unknowns = Unknowns::default();
        let [first, second] = [(); 2].map(|()| Inferred::Integer(unknowns.integer(literal, None)));
        unknowns.equate(first, second).unwrap();
        unknowns.equate(known, first).unwrap();
        assert_eq!([first, second].map(|ty| unknowns.found(ty)), [known; 2]);
    }

    #[test]
    fn when_found_with_open_integer_then_returns_it() {
        let literal = Literal {
            line: RandomState::new().hash_one("line") as usize,
            magnitude: RandomState::new().hash_one("magnitude").into(),
        };
        let mut unknowns = Unknowns::default();
        let integer = Inferred::Integer(unknowns.integer(literal, None));
        assert_eq!(unknowns.found(integer), integer);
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
