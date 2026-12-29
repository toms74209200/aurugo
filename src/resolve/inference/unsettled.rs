use crate::at_least_one::AtLeastOne;
use crate::error::Error;
use crate::program::{Expr, Kind, LocalId};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::Inferred;
use crate::syntax;

pub(super) struct Unsettled {
    itself: OpenExpr,
}

impl From<OpenExpr> for Unsettled {
    fn from(itself: OpenExpr) -> Self {
        Unsettled { itself }
    }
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
        let named = named.filter(|local| {
            let ty = self.locals[local.0].1;
            let is_converted = |expected| {
                self.expects_shared(expected)
                    || self.is_behind_more_boxes(ty, expected)
                    || self.elements_lent(ty, expected).is_some()
                    || self.object_for_box(ty, expected).is_some()
            };
            !expected.is_some_and(is_converted)
        });
        let itself = match named {
            Some(local) => self.copied(source.line, local),
            _ => {
                let expr = self.as_written(source, expected)?;
                self.not_lent_inside(source.line, &expr)?;
                self.as_expected(source.line, expr, expected)?
            }
        };
        Ok(Unsettled { itself })
    }
}
