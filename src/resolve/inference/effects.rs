use std::collections::{BTreeSet, HashSet};

use crate::error::{Error, Reason};
use crate::program::{Effect, Type};
use crate::resolve::effects::Cause;
use crate::resolve::generics::{LibraryTrait, grouped, spread};
use crate::resolve::inference::Inference;
use crate::resolve::unknowns::{Identity, Inferred, Solution, Value};
use crate::syntax;

pub(super) enum Ran {
    PassedIn,
    Borrowed,
    Here {
        from: Moment,
        to: Moment,
        calls: Vec<Identity>,
    },
}

#[derive(Clone, Copy)]
pub(super) struct Moment {
    causes: usize,
    obligations: usize,
    defaults: usize,
}

pub(super) struct Zipped {
    line: usize,
    run: Vec<Identity>,
}

pub(crate) struct RunByZip {
    pub(super) line: usize,
    pub(super) causes: Vec<Cause>,
}

fn refused(line: usize, construct: &'static str) -> Error {
    let name = "zip".to_string();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

impl RunByZip {
    pub(crate) fn without(&self, with_effect: &HashSet<Cause>) -> Result<(), Error> {
        let mut causes = self.causes.iter();
        match causes.any(|cause| with_effect.contains(cause)) {
            true => Err(refused(self.line, "effect on the left side of")),
            false => Ok(()),
        }
    }
}

impl Inference<'_> {
    pub(super) fn now(&self) -> Moment {
        Moment {
            causes: self.causes.len(),
            obligations: self.obligations.len(),
            defaults: self.defaults.len(),
        }
    }

    pub(super) fn ran_by_closure(&self, from: Moment, captured: &[Inferred]) -> Ran {
        let to = self.now();
        let mut values = captured.iter().map(|ty| self.unknowns.behind(*ty).1);
        if values.any(|value| matches!(value, Value::Iterator(..))) {
            return Ran::Borrowed;
        }
        let calls = captured.iter();
        let calls = calls.flat_map(|ty| self.unknowns.functions_run_by(*ty));
        let calls = calls.collect();
        Ran::Here { from, to, calls }
    }

    pub(super) fn running(&mut self, line: usize, ran: Ran) -> Inferred {
        let slots = self.unknowns.function(line, Vec::new(), None);
        self.ran.insert(slots.identity, ran);
        Inferred::Value(Value::Function(slots, Effect::Nothing))
    }

    pub(super) fn zipped(&mut self, name: &syntax::Name, left: &[Inferred]) -> Result<(), Error> {
        let line = name.line;
        let mut effects = left.iter().map(|ty| self.unknowns.effect(*ty));
        if effects.any(|effect| effect == Effect::Outside) {
            return Err(refused(line, "effect on the left side of"));
        }
        let run = left.iter();
        let run = run.flat_map(|ty| self.unknowns.functions_run_by(*ty));
        let run = run.collect();
        self.zips.push(Zipped { line, run });
        Ok(())
    }

    pub(super) fn run_by_zips(&self, solution: &Solution) -> Result<Vec<RunByZip>, Error> {
        let called = self.ran.iter().flat_map(|(by, ran)| {
            let calls = match ran {
                Ran::PassedIn | Ran::Borrowed => &[][..],
                Ran::Here { calls, .. } => calls,
            };
            calls.iter().map(|called| (*by, *called))
        });
        let equated = self.unknowns.equated.iter();
        let equated = equated.flat_map(|[left, right]| [(*left, *right), (*right, *left)]);
        let next = grouped(called.chain(equated));
        let zips = self.zips.iter().map(|Zipped { line, run }| {
            let line = *line;
            let run = run.iter().copied();
            let run = run.fold(HashSet::new(), |run, first| spread(&next, run, first));
            let run: BTreeSet<Identity> = run.into_iter().collect();
            let causes = run.iter().map(|function| match self.ran.get(function) {
                Some(Ran::Here { from, to, .. }) => Ok(self.causes_during(solution, *from, *to)),
                Some(Ran::PassedIn) => Err(refused(line, "function passed in on the left side of")),
                Some(Ran::Borrowed) => Err(refused(line, "borrowed iterator on the left side of")),
                None => Ok(Vec::new()),
            });
            let causes = causes.collect::<Result<Vec<_>, _>>()?.concat();
            Ok(RunByZip { line, causes })
        });
        zips.collect()
    }

    pub(super) fn causes_during(
        &self,
        solution: &Solution,
        from: Moment,
        to: Moment,
    ) -> Vec<Cause> {
        let of_library = |implemented, ty| {
            let ty: Type = solution.ty(ty);
            Cause::of_library(implemented, &ty)
        };
        let obligations = self.obligations.iter().enumerate();
        let obligations = obligations.filter(|(index, obligation)| {
            let implemented = LibraryTrait::from(obligation.derived);
            implemented == LibraryTrait::PartialEq
                || (from.obligations..to.obligations).contains(index)
        });
        let required = obligations
            .flat_map(|(_, obligation)| of_library(obligation.derived.into(), obligation.ty));
        let defaults = self.defaults[from.defaults..to.defaults].iter();
        let defaults = defaults.flat_map(|made| of_library(LibraryTrait::Default, made.ty));
        let causes = self.causes[from.causes..to.causes].iter().cloned();
        causes.chain(required).chain(defaults).collect()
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
    fn when_resolve_with_right_side_of_zip_from_elsewhere_then_returns_program() {
        let cases = [
            "a.iter().zip(a.iter().map(p))",
            "a.iter().zip(&mut i)",
            "a.iter().zip(a.iter().map(|_| i.next()))",
            "i.zip(a)",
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
