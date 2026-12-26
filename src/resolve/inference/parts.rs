use crate::error::{Error, Reason};
use crate::primitive::{Extent, Integer, Range, Sign};
use crate::program::{Cut, Expr, Kind};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Value};
use crate::syntax;

impl Inference<'_> {
    pub(super) fn part(
        &mut self,
        line: usize,
        receiver: &syntax::Expr,
        extent: &Extent<Box<syntax::Expr>>,
    ) -> Result<OpenExpr, Error> {
        let receiver = self.receiver(receiver)?;
        let receiver = self.innermost(receiver.itself());
        let value = match self.unknowns.behind(receiver.ty).1 {
            Value::Vec(element) | Value::Slice(element) => Value::Slice(element),
            Value::Str | Value::String => {
                let construct = "part of a text";
                let name = "..".to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
            _ => {
                let reason = Reason::Types;
                return Err(Error { line, reason });
            }
        };
        let kind = match extent {
            Extent::Whole => receiver.kind,
            Extent::Within(range) => {
                let cut = self.cut(range)?;
                let receiver = Box::new(receiver);
                Kind::Part { receiver, cut }
            }
        };
        let ty = Inferred::Value(value);
        Ok(Expr { ty, kind })
    }

    fn cut(&mut self, range: &Range<Box<syntax::Expr>>) -> Result<Cut<Box<OpenExpr>>, Error> {
        let usize = Inferred::Value(Value::USIZE);
        Ok(match range.try_map(|end| self.typed(end, usize))? {
            Range::From(start) => Cut::From(Box::new(start)),
            Range::To { start, limit, end } => {
                let start = start.unwrap_or_else(|| self.zero());
                Cut::Between([start, end].map(Box::new), limit)
            }
        })
    }

    fn zero(&mut self) -> OpenExpr {
        let ty = Inferred::Value(Value::USIZE);
        let kind = Kind::Integer {
            ty: self.unknowns.integer(Some(Integer::Usize)),
            sign: Sign::Positive,
            magnitude: 0,
        };
        Expr { ty, kind }
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_part_with_each_receiver_then_returns_a_slice_of_its_elements() {
        let cases = [
            "&v[..]",
            "&v[1..]",
            "&v[..n]",
            "&v[n..=2]",
            "&m[1..]",
            "&(*m)[..]",
            "&b[1..]",
            "&r[0][..=1]",
            "match r.first() { Some(q) => &q[..=1], None => s }",
            "&s[1..]",
            "&s[1..][..][..2]",
            "&t.v[n - 1..n + 1]",
            "&t.w[0][n..]",
            "&t.w[1..][0]",
            "if n > 1 { &v[1..] } else { s }",
            "if n > 1 { v } else { &v[1..] }",
            "match n { 0 => &v[..], _ => &v[..1] }",
            "&v[w.len()..]",
            "{ let i = 0; let j = i; let k: usize = i; &v[j..] }",
        ];
        for value in cases {
            for (element, is_resolved) in [("u8", true), ("bool", false)] {
                let source = format!(
                    "struct T {{ v: Vec<u8>, w: Vec<Vec<u8>> }}
                    fn f<'a>(v: &'a Vec<u8>, m: &'a mut Vec<u8>, b: &'a Box<Vec<u8>>, r: &'a [&'a Vec<u8>], s: &'a [u8], t: &'a T, w: &[bool], n: usize) -> &'a [{element}] {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(
                    program.is_ok(),
                    is_resolved,
                    "{value} of {element}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_part_with_wrong_type_then_returns_its_line() {
        let cases = [
            "&v[\ntrue..];",
            "&v[..\n1u8];",
            "&v[0..=\n&n];",
            "\n&n[1..];",
            "\n&m[..];",
            "\n&m[1..];",
            "let a: &[bool] =\n&v[..];",
            "let a: Vec<u8> =\nv[..];",
            "v == v[..\n1.5];",
        ];
        for body in cases {
            let source = format!(
                "use std::collections::HashMap; fn f(v: Vec<u8>, m: HashMap<u8, u8>, n: usize) {{ {body} }}"
            );
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }
}
