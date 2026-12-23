use crate::error::{Error, Reason};
use crate::primitive::Integer;
use crate::program::Type;
use crate::resolve::inference::Inference;
use crate::resolve::unknowns::{Inferred, Within};

pub(super) struct Assumed {
    pub(super) line: usize,
    pub(super) found: Inferred,
    pub(super) expected: Type,
    pub(super) construct: &'static str,
    pub(super) name: &'static str,
}

impl Inference<'_> {
    pub(super) fn confirmed(&mut self, assumed: Assumed) -> Result<(), Error> {
        let Assumed {
            line,
            found,
            expected,
            construct,
            name,
        } = assumed;
        let fits = self
            .unknowns
            .fits(found, &expected, &|open| open == Integer::I32);
        let expected = self.unknowns.declared(line, &expected, Within::Function);
        match (fits, self.unknowns.equate(found, expected)) {
            (true, Ok(())) => Ok(()),
            _ => {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Err(Error { line, reason })
            }
        }
    }
}
