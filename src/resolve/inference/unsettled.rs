use crate::at_least_one::AtLeastOne;
use crate::error::Error;
use crate::program::{Expr, Kind, LocalId};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::Inferred;
use crate::syntax;

pub(super) struct Unsettled {
    itself: OpenExpr,
}

impl Unsettled {
    pub(super) fn local(local: LocalId, ty: Inferred) -> Self {
        let kind = Kind::Local(local);
        let itself = Expr { ty, kind };
        Unsettled { itself }
    }

    pub(super) fn expr(&self) -> &OpenExpr {
        &self.itself
    }

    pub(super) fn itself(self) -> OpenExpr {
        self.itself
    }

    pub(super) fn taken_apart(self) -> Result<AtLeastOne<Self>, Box<Self>> {
        let Expr { ty, kind } = self.itself;
        match kind {
            Kind::Tuple(parts) => Ok(parts.map(|itself| Unsettled { itself })),
            kind => {
                let itself = Expr { ty, kind };
                Err(Box::new(Unsettled { itself }))
            }
        }
    }
}

impl Inference<'_> {
    pub(super) fn unsettled(
        &mut self,
        source: &syntax::Expr,
        expected: Option<Inferred>,
    ) -> Result<Unsettled, Error> {
        let named = match &source.kind {
            syntax::Kind::Local(name) => self.local(name),
            _ => None,
        };
        let is_shared = expected.is_some_and(|expected| self.expects_shared(expected));
        let itself = match named {
            Some(local) if !is_shared => self.moved(source.line, local)?,
            _ => self.expr(source, expected)?,
        };
        Ok(Unsettled { itself })
    }
}
