use std::collections::{BTreeSet, HashSet};
use std::ops::Range;

use crate::error::{Error, Reason};
use crate::program::Effect;
use crate::resolve::effects::Cause;
use crate::resolve::generics::{LibraryTrait, grouped, spread};
use crate::resolve::inference::{Inference, Obligation};
use crate::resolve::unknowns::{Identity, Inferred, Solution, Value};

pub(super) enum Ran {
    PassedIn,
    Borrowed,
    BeforeSkip(Vec<Identity>),
    Here {
        effect: Effect,
        during: Range<usize>,
        calls: Vec<Identity>,
    },
}

pub(super) enum Act {
    Caused(Cause),
    Library(LibraryTrait, Inferred),
}

#[derive(Clone, Copy)]
enum Place {
    Left,
    BeforeSkipOnTheRight,
}

enum Unequal {
    Effect,
    PassedIn,
    Borrowed,
}

pub(super) struct Zipped {
    line: usize,
    place: Place,
    run: Vec<Identity>,
}

pub(crate) struct RunByZip {
    line: usize,
    place: Place,
    causes: Vec<Cause>,
}

fn refused(line: usize, place: Place, unequal: Unequal) -> Error {
    let construct = match (place, unequal) {
        (Place::Left, Unequal::Effect) => "effect on the left side of",
        (Place::Left, Unequal::PassedIn) => "function passed in on the left side of",
        (Place::Left, Unequal::Borrowed) => "borrowed iterator on the left side of",
        (Place::BeforeSkipOnTheRight, Unequal::Effect) => {
            "effect before a skip on the right side of"
        }
        (Place::BeforeSkipOnTheRight, Unequal::PassedIn) => {
            "function passed in before a skip on the right side of"
        }
        (Place::BeforeSkipOnTheRight, Unequal::Borrowed) => {
            "borrowed iterator before a skip on the right side of"
        }
    };
    let name = "zip".to_string();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

impl RunByZip {
    pub(crate) fn without(&self, with_effect: &HashSet<Cause>) -> Result<(), Error> {
        let mut causes = self.causes.iter();
        match causes.any(|cause| with_effect.contains(cause)) {
            true => Err(refused(self.line, self.place, Unequal::Effect)),
            false => Ok(()),
        }
    }
}

impl Inference<'_> {
    pub(super) fn required(&mut self, obligation: Obligation) {
        let implemented = LibraryTrait::from(obligation.derived);
        self.acts.push(Act::Library(implemented, obligation.ty));
        self.obligations.push(obligation);
    }

    pub(super) fn ran_by_closure(
        &self,
        effect: Effect,
        started: usize,
        captured: &[Inferred],
    ) -> Ran {
        let mut values = captured.iter().map(|ty| self.unknowns.behind(*ty).1);
        if values.any(|value| matches!(value, Value::Iterator(..))) {
            return Ran::Borrowed;
        }
        Ran::Here {
            effect,
            during: started..self.acts.len(),
            calls: self.run_by_all(captured),
        }
    }

    pub(super) fn run_by_all(&self, types: &[Inferred]) -> Vec<Identity> {
        let types = types.iter();
        let run = types.flat_map(|ty| self.unknowns.functions_run_by(*ty));
        run.collect()
    }

    pub(super) fn running(&mut self, line: usize, ran: Ran) -> Inferred {
        let slots = self.unknowns.function(line, Vec::new(), None);
        self.ran.insert(slots.identity, ran);
        Inferred::Value(Value::Function(slots, Effect::Nothing))
    }

    pub(super) fn zipped(&mut self, line: usize, left: &[Inferred], right: &[Inferred]) {
        let right = self.run_by_all(right).into_iter();
        let before_skips = right.flat_map(|function| match self.ran.get(&function) {
            Some(Ran::BeforeSkip(functions)) => functions.clone(),
            _ => Vec::new(),
        });
        let sides = [
            (Place::Left, self.run_by_all(left)),
            (Place::BeforeSkipOnTheRight, before_skips.collect()),
        ];
        let sides = sides.map(|(place, run)| Zipped { line, place, run });
        self.zips.extend(sides);
    }

    pub(super) fn run_by_zips(&self, solution: &Solution) -> Result<Vec<RunByZip>, Error> {
        let called = self.ran.iter().flat_map(|(by, ran)| {
            let calls = match ran {
                Ran::PassedIn | Ran::Borrowed => &[][..],
                Ran::BeforeSkip(calls) | Ran::Here { calls, .. } => calls,
            };
            calls.iter().map(|called| (*by, *called))
        });
        let equated = self.unknowns.equated.iter();
        let equated = equated.flat_map(|[left, right]| [(*left, *right), (*right, *left)]);
        let next = grouped(called.chain(equated));
        let zips = self.zips.iter().map(|Zipped { line, place, run }| {
            let (line, place) = (*line, *place);
            let run = run.iter().copied();
            let run = run.fold(HashSet::new(), |run, first| spread(&next, run, first));
            let run: BTreeSet<Identity> = run.into_iter().collect();
            let causes = run.iter().map(|function| match self.ran.get(function) {
                Some(Ran::Here {
                    effect: Effect::Outside,
                    ..
                }) => Err(refused(line, place, Unequal::Effect)),
                Some(Ran::Here { during, .. }) => Ok(self.causes_during(solution, during.clone())),
                Some(Ran::PassedIn) => Err(refused(line, place, Unequal::PassedIn)),
                Some(Ran::Borrowed) => Err(refused(line, place, Unequal::Borrowed)),
                Some(Ran::BeforeSkip(_)) | None => Ok(Vec::new()),
            });
            let causes = causes.collect::<Result<Vec<_>, _>>()?.concat();
            Ok(RunByZip {
                line,
                place,
                causes,
            })
        });
        zips.collect()
    }

    pub(super) fn causes_during(&self, solution: &Solution, during: Range<usize>) -> Vec<Cause> {
        let causes = self.acts[during].iter().flat_map(|act| match act {
            Act::Caused(cause) => vec![cause.clone()],
            Act::Library(implemented, ty) => Cause::of_library(*implemented, &solution.ty(*ty)),
        });
        causes.collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_resolve_with_left_side_of_zip_from_elsewhere_then_returns_error_with_its_line() {
        let passed = "function passed in on the left side of";
        let borrowed = "borrowed iterator on the left side of";
        let cases = [
            ("a.iter().map(p)", passed),
            ("a.iter().map(|x| p(x))", passed),
            ("a.iter().map(q)", passed),
            ("a.iter().filter(|_| true).map(|x| q(x)).skip(1)", passed),
            ("(&mut i)", borrowed),
            ("(&mut i).take(1)", borrowed),
            ("r", borrowed),
            ("r.enumerate().skip(1)", borrowed),
            ("a.iter().chain(&mut i)", borrowed),
            ("a.iter().zip(&mut i)", borrowed),
            ("a.iter().map(|_| i.next())", borrowed),
            ("a.iter().map(move |_| i.next())", borrowed),
        ];
        for (left, construct) in cases {
            let source = format!(
                "fn f<F: Fn(&u8) -> u8>(a: &[u8], p: impl Fn(&u8) -> u8, q: F) {{
                    let mut i = a.iter();
                    let mut j = a.iter();
                    let r = &mut j;
                    {left}\n.zip(a).next();
                }}"
            );
            let name = "zip".to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 6, reason }), "{left}");
        }
    }

    #[test]
    fn when_resolve_with_effect_before_a_skip_on_the_right_side_of_zip_then_returns_error() {
        let effect = "effect before a skip on the right side of";
        let passed = "function passed in before a skip on the right side of";
        let borrowed = "borrowed iterator before a skip on the right side of";
        let cases = [
            ("a.iter().map(|x| { n += x; n }).skip(1)", effect),
            ("a.iter().map(|x| { println!(); x }).skip(1)", effect),
            (
                "a.iter().filter(|_| { println!(); true }).enumerate().skip(1).take(1)",
                effect,
            ),
            (
                "a.iter().chain(a.iter().map(|x| { println!(); x }).skip(1))",
                effect,
            ),
            ("a.iter().map(|x| p(x)).skip(1)", passed),
            ("a.iter().map(|_| i.next()).skip(1)", borrowed),
        ];
        for (right, construct) in cases {
            let source = format!(
                "fn f(a: &[u8], p: impl Fn(&u8) -> u8) {{
                    let mut n = 1;
                    let mut i = a.iter();
                    a.iter()\n.zip({right}).next();
                }}"
            );
            let name = "zip".to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 5, reason }), "{right}");
        }
    }

    #[test]
    fn when_resolve_with_right_side_of_zip_from_elsewhere_then_returns_program() {
        let cases = [
            "a.iter().zip(a.iter().map(p))",
            "a.iter().zip(&mut i)",
            "a.iter().zip(a.iter().map(|_| i.next()))",
            "i.zip(a)",
            "a.iter().zip(a.iter().skip(1).map(p))",
            "a.iter().zip(a.iter().map(|x| *x).skip(1).map(|x| { println!(); x }))",
        ];
        for zipped in cases {
            let source = format!(
                "fn f(a: &[u8], p: impl Fn(&u8) -> u8) {{
                    let mut i = a.iter();
                    {zipped}.next();
                }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), None, "{zipped}");
        }
    }
}
