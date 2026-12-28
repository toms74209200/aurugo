use crate::error::{Error, Reason};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::Value;
use crate::syntax;

impl Inference<'_> {
    pub(super) fn counted(
        &mut self,
        start: &syntax::Expr,
        end: &syntax::Expr,
    ) -> Result<[OpenExpr; 2], Error> {
        let (first, last) = (self.expr(start, None)?, self.expr(end, None)?);
        self.coerce(end.line, last.ty, first.ty)?;
        let construct = match self.unknowns.behind(first.ty) {
            (0, Value::Integer(_) | Value::OpenInteger(_) | Value::Char) => {
                return Ok([first, last]);
            }
            (_, Value::Open(_)) => "range without a known type",
            _ => "range without integers or chars",
        };
        let line = start.line;
        let name = "..".to_string();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_counted_with_other_types_then_returns_error_with_the_line_of_the_start() {
        let without_a_type = "range without a known type";
        let of_others = "range without integers or chars";
        let cases = [
            ("for i in\ntrue..true {}", of_others),
            ("for i in\nb..=b {}", of_others),
            ("for i in\n0.5..a {}", of_others),
            ("for i in\n&'a'..&'b' {}", of_others),
            ("|c, d| { for i in\nc..d {} };", without_a_type),
        ];
        for (body, construct) in cases {
            let source = format!("fn f(a: f64, b: &u8) {{ {body} }}");
            let name = "..".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, expected, "{body}");
        }
    }
}
