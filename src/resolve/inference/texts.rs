use crate::collections::{Reading, reading};
use crate::error::{Error, Reason};
use crate::primitive::Integer;
use crate::program::{Expr, Kind};
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Inferred, Origin, Value};
use crate::syntax;
use crate::texts::{self, Parameter, Receiver, Returned};

impl Inference<'_> {
    pub(super) fn method_of_text(
        &mut self,
        name: &syntax::Name,
        (receiver, of): (OpenExpr, Receiver),
        arguments: &[syntax::Expr],
    ) -> Result<OpenExpr, Error> {
        let line = name.line;
        let unsupported = |construct| {
            let name = name.text.clone();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let method = texts::method(&name.text, of);
        let (method, returned) = method.ok_or_else(|| unsupported("method of a string"))?;
        let method = method.given(arguments);
        let method = method.ok_or_else(|| unsupported("number of arguments for"))?;
        let method = method.map(|given| self.argument_of_text(given));
        let kind = Kind::Read {
            receiver: Box::new(receiver),
            method: method.transposed()?,
        };
        let bytes = |inference: &mut Self, of| {
            let byte = Inferred::Value(Value::Integer(Integer::U8));
            let origin = Origin { line, of };
            inference.unknowns.slot(origin, Some(byte))
        };
        let ty = match returned {
            Returned::Usize => Inferred::Value(Value::USIZE),
            Returned::Bool => Inferred::Value(Value::Bool),
            Returned::Str => {
                let text = Inferred::Value(Value::Str);
                self.unknowns.reference(line, text)
            }
            Returned::String => Inferred::Value(Value::String),
            Returned::Bytes => {
                let slice = Inferred::Value(Value::Slice(bytes(self, "[_]")));
                self.unknowns.reference(line, slice)
            }
            Returned::VecOfBytes => Inferred::Value(Value::Vec(bytes(self, "Vec"))),
        };
        Ok(Expr { ty, kind })
    }

    fn argument_of_text(
        &mut self,
        (parameter, argument): (Parameter, &syntax::Expr),
    ) -> Result<Box<OpenExpr>, Error> {
        let expected = match parameter {
            Parameter::Index | Parameter::Count => Inferred::Value(Value::USIZE),
        };
        self.typed(argument, expected).map(Box::new)
    }

    pub(super) fn owned(&mut self, line: usize, receiver: OpenExpr) -> OpenExpr {
        let owned = match self.unknowns.found(receiver.ty) {
            Inferred::Reference(to) => self.unknowns.found(Inferred::Value(Value::Open(to))),
            ty => ty,
        };
        let (method, value) = match owned {
            Inferred::Value(Value::Str) => {
                (reading::Alone::OfText(texts::Alone::Itself), Value::String)
            }
            Inferred::Value(Value::Slice(element)) => {
                (reading::Alone::ToVec, self.vec_of_clones(line, element))
            }
            _ => return self.cloned(line, receiver),
        };
        let receiver = Box::new(receiver);
        let method = Reading::Alone(method);
        let kind = Kind::Read { receiver, method };
        let ty = Inferred::Value(value);
        Expr { ty, kind }
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_method_of_text_with_each_method_then_returns_a_value_of_its_type() {
        let cases = [
            ("s.as_str()", "&str"),
            ("m.as_str()", "&str"),
            ("b.as_str()", "&str"),
            ("(*s).as_str()", "&str"),
            ("s.as_bytes()", "&[u8]"),
            ("t.as_bytes()", "&[u8]"),
            (
                "match q.first() { Some(u) => u.as_bytes(), None => (*t).as_bytes() }",
                "&[u8]",
            ),
            ("t[1..].as_bytes()", "&[u8]"),
            ("o.into_bytes()", "Vec<u8>"),
            ("s.clone().into_bytes()", "Vec<u8>"),
            ("t.trim()", "&str"),
            ("o.trim_start()", "&str"),
            ("m.trim_end()", "&str"),
            ("s.is_char_boundary(1)", "bool"),
            ("t.repeat(s.len())", "String"),
        ];
        for (value, ty) in cases {
            for (written, is_resolved) in [(ty, true), ("Option<Vec<bool>>", false)] {
                let written = written.replace('&', "&'a ");
                let source = format!(
                    "fn f<'a>(o: String, s: &'a String, m: &'a mut String, b: &'a Box<String>, t: &'a str, q: &'a [&'a str]) -> {written} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(
                    program.is_ok(),
                    is_resolved,
                    "{value} as {written}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_method_of_text_with_argument_of_other_type_then_returns_its_line() {
        let cases = ["s.is_char_boundary(\n1u8);", "s.repeat(\n-1i8);"];
        for body in cases {
            let source = format!("fn f(mut s: String) {{ {body} }}");
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_owned_with_each_receiver_then_returns_a_value_of_the_type_of_rust() {
        let types = [
            "String",
            "&str",
            "Vec<u8>",
            "&[u8]",
            "Box<String>",
            "Option<&str>",
            "HashMap<u8, u8>",
            "A",
            "T",
            "u8",
            "bool",
        ];
        let cases = [
            ("t.to_owned()", "String"),
            ("\"a\".to_owned()", "String"),
            ("t[1..].to_owned()", "String"),
            ("q[0].to_owned()", "String"),
            (
                "match q.first() { Some(u) => u.to_owned(), None => t }",
                "&str",
            ),
            (
                "match q.first() { Some(u) => (*u).to_owned(), None => s }",
                "String",
            ),
            ("{ let c = &mut t; c.to_owned() }", "String"),
            ("s.to_owned()", "String"),
            ("(&s).to_owned()", "String"),
            ("m.to_owned()", "String"),
            ("b.to_owned()", "Box<String>"),
            ("(&b).to_owned()", "Box<String>"),
            ("v.to_owned()", "Vec<u8>"),
            ("(&v).to_owned()", "Vec<u8>"),
            ("v[1..].to_owned()", "Vec<u8>"),
            ("e.to_owned()", "Vec<u8>"),
            (
                "match r.first() { Some(u) => u.to_owned(), None => e }",
                "&[u8]",
            ),
            ("o.to_owned()", "Option<&str>"),
            ("h.to_owned()", "HashMap<u8, u8>"),
            ("a.to_owned()", "A"),
            ("p.to_owned()", "T"),
            ("v[0].to_owned()", "u8"),
        ];
        for (value, expected) in cases {
            for ty in types {
                let ty = ty.replace('&', "&'a ");
                let source = format!(
                    "use std::collections::HashMap; #[derive(Clone)] struct A;
                    fn f<'a, T: Clone>(mut t: &'a str, q: &'a [&'a str], r: &'a [&'a [u8]], s: String, m: &'a mut String, b: Box<String>, v: Vec<u8>, e: &'a [u8], o: Option<&'a str>, h: HashMap<u8, u8>, a: &'a A, p: &'a T) -> {ty} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                let expected = expected.replace('&', "&'a ");
                assert_eq!(
                    program.is_ok(),
                    ty == expected,
                    "{value}: {ty}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_owned_with_method_of_the_program_then_returns_its_result() {
        let source = "trait T { fn to_owned(&self) -> u8; }
            #[derive(Clone)] struct A; impl A { fn to_owned(&self) -> u8 { 1 } }
            #[derive(Clone)] struct B; impl T for B { fn to_owned(&self) -> u8 { 1 } }
            fn f(a: A, b: &B) -> u8 { a.to_owned() + b.to_owned() }";
        let program = resolve(&parse(0, source).unwrap().items.into());
        assert!(program.is_ok(), "{program:?}");
    }

    #[test]
    fn when_method_of_text_with_unsupported_form_then_returns_it_with_its_line() {
        let of_text = "method of a string";
        let number = "number of arguments for";
        let cases = [
            ("t\n.as_str();", of_text, "as_str"),
            ("t\n.into_bytes();", of_text, "into_bytes"),
            ("s\n.split_off(1);", of_text, "split_off"),
            ("s\n.as_bytes(1);", number, "as_bytes"),
            ("t\n.trim(1);", number, "trim"),
            ("t\n.repeat();", number, "repeat"),
            ("n\n.to_owned();", "clone of", "N"),
        ];
        for (body, construct, name) in cases {
            let source = format!("struct N; fn f(s: String, t: &str, n: &N) {{ {body} }}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }
}
