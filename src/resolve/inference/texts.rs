use crate::at_least_one::AtLeastOne;
use crate::collections::{Called, Reading, reading};
use crate::error::{Error, Reason};
use crate::primitive::Integer;
use crate::program::{Change, Expr, Given, Kind, Statement, Taking, Walk};
use crate::resolve::from_end::FromEnd;
use crate::resolve::inference::methods::shown;
use crate::resolve::inference::references::OpenKind;
use crate::resolve::inference::statements::Evaluated;
use crate::resolve::inference::{Inference, OpenExpr};
use crate::resolve::unknowns::{Asking, Inferred, Origin, SlotOf, Value, Way};
use crate::syntax;
use crate::texts::{
    self, Iterated, Parameter, Patterned, Receiver, Returned, Separator, Sought, Split,
};

impl Inference<'_> {
    pub(super) fn method_of_text(
        &mut self,
        name: &syntax::Name,
        (receiver, of): (OpenExpr, Receiver),
        arguments: &[syntax::Expr],
    ) -> Result<Evaluated, Error> {
        let line = name.line;
        let unsupported = |construct| {
            let name = name.text.clone();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        if let Some(patterned) = Patterned::named(&name.text) {
            let (method, returned) = match (patterned, arguments) {
                (Patterned::Searching(searching, returned), [source]) => {
                    let (sought, argument) = self.sought_in_text(name, source)?;
                    let method = searching.by(sought).ok_or_else(|| {
                        let line = source.line;
                        let reason = Reason::Types;
                        Error { line, reason }
                    })?;
                    let method = reading::With::OfText(method);
                    (Reading::With(method, argument), returned)
                }
                (Patterned::Replacing, [source, with]) => {
                    let (sought, argument) = self.sought_in_text(name, source)?;
                    let with = self.argument_of_text((Parameter::Text, with))?;
                    self.uses.push(argument.ty);
                    let method = reading::WithTwo::ReplacedText(sought.into());
                    (Reading::WithTwo(method, [argument, with]), Returned::String)
                }
                (Patterned::Splitting, [source]) => {
                    let (sought, argument) = self.sought_in_text(name, source)?;
                    return Ok(self.split_text(line, receiver, (sought, argument)).into());
                }
                (Patterned::Searching(..) | Patterned::Replacing | Patterned::Splitting, _) => {
                    return Err(unsupported("number of arguments for"));
                }
            };
            let receiver = Box::new(receiver);
            let ty = self.returned_by_text(line, returned);
            let kind = Kind::Read { receiver, method };
            return Ok(Expr { ty, kind }.into());
        }
        if let Some(iterated) = Iterated::named(&name.text) {
            let [] = arguments else {
                return Err(unsupported("number of arguments for"));
            };
            return Ok(self.iterated_text(line, receiver, iterated).into());
        }
        let called = texts::method(&name.text, of);
        let called = called.ok_or_else(|| unsupported("method of a string"))?;
        let called = called.given(arguments);
        let called = called.ok_or_else(|| unsupported("number of arguments for"))?;
        let changed = |inference: &mut Self, receiver| {
            let place = inference.changed_inside(receiver);
            place.ok_or_else(|| unsupported("target of the method"))
        };
        let (kind, returned) = match called {
            Called::Reading(method, returned) => {
                let receiver = Box::new(receiver);
                let method = method.map(|given| self.argument_of_text(given));
                let method = method.transposed()?;
                (Kind::Read { receiver, method }, returned)
            }
            Called::Changing(method) => {
                let place = changed(self, receiver)?;
                let method = method.map(|given| self.argument_of_text(given));
                let change = Change::Library(method.transposed()?);
                return Ok(Statement::Change { place, change }.into());
            }
            Called::Taking(method, returned) => {
                let place = changed(self, receiver)?;
                let method = method.map(|given| self.argument_of_text(given));
                let taking = Taking::Library(method.transposed()?);
                (Kind::Taking { place, taking }, returned)
            }
        };
        let ty = self.returned_by_text(line, returned);
        Ok(Expr { ty, kind }.into())
    }

    fn iterated_text(&mut self, line: usize, receiver: OpenExpr, iterated: Iterated) -> OpenExpr {
        let (item, way, method) = match iterated {
            Iterated::Words => {
                let word = self.unknowns.reference(line, Inferred::Value(Value::Str));
                (word, Way::Stepped, texts::Alone::Words)
            }
            Iterated::Lines => {
                let text = self.unknowns.reference(line, Inferred::Value(Value::Str));
                (text, Way::Stepped, texts::Alone::Lines)
            }
            Iterated::Bytes => {
                let byte = Inferred::Value(Value::Integer(Integer::U8));
                (byte, Way::ByIndex, texts::Alone::Bytes)
            }
            Iterated::Chars => {
                let character = Inferred::Value(Value::Char);
                let ty = self
                    .unknowns
                    .iterator(line, character, &[], Way::Stepped.into());
                let kind = Kind::Iterated(Walk::Chars, Box::new(receiver));
                return Expr { ty, kind };
            }
            Iterated::CharIndices => {
                let parts = AtLeastOne {
                    first: Some(Inferred::Value(Value::USIZE)),
                    more: vec![Some(Inferred::Value(Value::Char))],
                };
                let pair = Inferred::Value(Value::Tuple(self.unknowns.tuple(line, parts)));
                let ty = self.unknowns.iterator(line, pair, &[], Way::Stepped.into());
                let kind = Kind::Iterated(Walk::CharIndices, Box::new(receiver));
                return Expr { ty, kind };
            }
        };
        let method = Reading::Alone(reading::Alone::OfText(method));
        let receiver = Box::new(receiver);
        self.each_part(line, (item, way.into()), Kind::Read { receiver, method })
    }

    fn split_text(
        &mut self,
        line: usize,
        receiver: OpenExpr,
        (sought, argument): (Sought, Box<OpenExpr>),
    ) -> OpenExpr {
        let part = self.unknowns.reference(line, Inferred::Value(Value::Str));
        let split = Split::from(sought);
        let pattern = argument.ty;
        let receiver = Box::new(receiver);
        let method = Reading::With(reading::With::OfText(texts::With::Split(split)), argument);
        let kind = Kind::Read { receiver, method };
        match split {
            Split::At(separator) => {
                let asking = Asking::from(Way::Stepped);
                let asking = match separator {
                    Separator::Character => asking,
                    Separator::Text => Asking {
                        from_end: FromEnd::Never,
                        ..asking
                    },
                };
                self.each_part(line, (part, asking), kind)
            }
            Split::By(_) => {
                let ty = self
                    .unknowns
                    .iterator(line, part, &[pattern], Way::Stepped.into());
                Expr { ty, kind }
            }
        }
    }

    pub(super) fn each_part(
        &mut self,
        line: usize,
        (item, asking): (Inferred, Asking),
        kind: OpenKind,
    ) -> OpenExpr {
        let parts = Box::new(self.listed(line, item, kind));
        let kind = Kind::Iterated(Walk::Elements(Given::ByValue), parts);
        let ty = self.unknowns.iterator(line, item, &[], asking);
        Expr { ty, kind }
    }

    pub(super) fn listed(&mut self, line: usize, item: Inferred, kind: OpenKind) -> OpenExpr {
        let of = SlotOf::BuiltIn("Vec");
        let element = self.unknowns.slot(Origin { line, of }, Some(item));
        let ty = Inferred::Value(Value::Vec(element));
        Expr { ty, kind }
    }

    fn returned_by_text(&mut self, line: usize, returned: Returned) -> Inferred {
        let bytes = |inference: &mut Self, of| {
            let byte = Inferred::Value(Value::Integer(Integer::U8));
            let origin = Origin { line, of };
            inference.unknowns.slot(origin, Some(byte))
        };
        let option = |inference: &mut Self, inside| {
            let origin = Origin {
                line,
                of: SlotOf::BuiltIn("Option"),
            };
            Inferred::Value(Value::Option(inference.unknowns.slot(origin, Some(inside))))
        };
        match returned {
            Returned::Usize => Inferred::Value(Value::USIZE),
            Returned::Bool => Inferred::Value(Value::Bool),
            Returned::Str => {
                let text = Inferred::Value(Value::Str);
                self.unknowns.reference(line, text)
            }
            Returned::String => Inferred::Value(Value::String),
            Returned::Bytes => {
                let slice = Inferred::Value(Value::Slice(bytes(self, SlotOf::BuiltIn("[_]"))));
                self.unknowns.reference(line, slice)
            }
            Returned::VecOfBytes => {
                Inferred::Value(Value::Vec(bytes(self, SlotOf::BuiltIn("Vec"))))
            }
            Returned::Char => Inferred::Value(Value::Char),
            Returned::OptionOfChar => option(self, Inferred::Value(Value::Char)),
            Returned::OptionOfUsize => option(self, Inferred::Value(Value::USIZE)),
            Returned::OptionOfStr => {
                let text = self.unknowns.reference(line, Inferred::Value(Value::Str));
                option(self, text)
            }
            Returned::OptionOfPair => {
                let text = self.unknowns.reference(line, Inferred::Value(Value::Str));
                let parts = AtLeastOne {
                    first: Some(text),
                    more: vec![Some(text)],
                };
                let pair = Value::Tuple(self.unknowns.tuple(line, parts));
                option(self, Inferred::Value(pair))
            }
        }
    }

    fn sought_in_text(
        &mut self,
        name: &syntax::Name,
        source: &syntax::Expr,
    ) -> Result<(Sought, Box<OpenExpr>), Error> {
        let line = source.line;
        let character = Inferred::Value(Value::Char);
        let bool = Some(Inferred::Value(Value::Bool));
        let slots = self.unknowns.function(line, vec![character], bool);
        let function = Inferred::Value(Value::Function(slots));
        let argument = self.value_or_function(source, slots)?;
        let is_mutable = self.is_mutable(argument.ty);
        let (sought, kind) = match self.unknowns.behind(argument.ty) {
            (0, Value::Char) => (Sought::Character, shown(argument)),
            (1 | 2, Value::Str) | (1, Value::String) if !is_mutable => {
                return Ok((Sought::Text, Box::new(argument)));
            }
            (1, Value::Slice(element)) if !is_mutable => {
                self.same(line, Inferred::Value(Value::Open(element)), character)?;
                let receiver = Box::new(argument);
                let method = Reading::Alone(reading::Alone::ConcatChars);
                (Sought::Characters, Kind::Read { receiver, method })
            }
            (_, Value::Function(..)) => {
                self.coerce(line, argument.ty, function)?;
                return Ok((Sought::Holding, Box::new(argument)));
            }
            (_, Value::Open(_)) => {
                let construct = "pattern without a known type";
                let name = name.text.clone();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
            _ => {
                let reason = Reason::Types;
                return Err(Error { line, reason });
            }
        };
        let ty = Inferred::Value(Value::String);
        Ok((sought, Box::new(Expr { ty, kind })))
    }

    fn argument_of_text(
        &mut self,
        (parameter, argument): (Parameter, &syntax::Expr),
    ) -> Result<Box<OpenExpr>, Error> {
        let expected = match parameter {
            Parameter::Usize => Inferred::Value(Value::USIZE),
            Parameter::Text => {
                let text = Inferred::Value(Value::Str);
                self.unknowns.reference(argument.line, text)
            }
            Parameter::Character => {
                let kind = shown(self.typed(argument, Inferred::Value(Value::Char))?);
                let ty = Inferred::Value(Value::String);
                return Ok(Box::new(Expr { ty, kind }));
            }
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
            ("m.pop()", "Option<char>"),
            ("s.is_ascii()", "bool"),
            ("t.to_ascii_uppercase()", "String"),
            ("s.to_ascii_lowercase()", "String"),
            ("t.eq_ignore_ascii_case(s)", "bool"),
            ("t.eq_ignore_ascii_case(\"a\")", "bool"),
            ("m.make_ascii_uppercase()", "()"),
            ("m.remove(0)", "char"),
            ("m.insert(m.len(), 'a')", "()"),
            ("m.insert_str(0, s)", "()"),
            ("m.insert_str(0, &t.to_owned())", "()"),
            ("m.truncate(m.len() - 1)", "()"),
            ("t.contains('a')", "bool"),
            ("m.find(s)", "Option<usize>"),
            ("s.rfind(t)", "Option<usize>"),
            ("o.starts_with(\"a\")", "bool"),
            ("b.ends_with('a')", "bool"),
            ("t.strip_prefix('a')", "Option<&str>"),
            ("s.strip_suffix(t)", "Option<&str>"),
            ("o.split_once(s)", "Option<(&str, &str)>"),
            ("m.rsplit_once('a')", "Option<(&str, &str)>"),
            ("t.trim_matches('a')", "&str"),
            ("o.trim_start_matches(s)", "&str"),
            ("s.trim_end_matches(\"a\")", "&str"),
            ("s.replace('a', &o)", "String"),
            ("t.split_whitespace().next()", "Option<&str>"),
            ("m.lines().next()", "Option<&str>"),
            ("b.bytes().next()", "Option<u8>"),
            ("s.lines().collect()", "Vec<&str>"),
            ("m.chars().next()", "Option<char>"),
            ("s.char_indices().next()", "Option<(usize, char)>"),
            ("s.char_indices().collect()", "Vec<(usize, char)>"),
            ("t[1..].chars().collect()", "Vec<char>"),
            ("t.split('a').next()", "Option<&str>"),
            ("o.split(s).next()", "Option<&str>"),
            ("m.split(|a| a == 'a').next()", "Option<&str>"),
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
    fn when_sought_in_text_with_pattern_that_rust_takes_then_returns_a_program() {
        let patterns = [
            "'a'",
            "c",
            "C",
            "{ const D: char = 'a'; D }",
            "char::MAX",
            "if b { C } else { c }",
            "pick(&c)",
            "if b { pick(&c) } else { c }",
            "match b { true => pick(&c), false => c }",
            "if b { pick(&c) } else { C }",
            "if b { C } else { pick(&c) }",
            "if b { if b { c } else { pick(&c) } } else { char::MAX }",
            "{ let holds = 'a'; if b { pick(&holds) } else { holds } }",
            "loop { if b { break pick(&c); } break c; }",
            "if b { same(t) } else { t }",
            "&pick(&o)",
            "&if b { pick(&o) } else { o }",
            "&if b { pick(&o) } else { Default::default() }",
            "if b { same(p) } else { p }",
            "&*o",
            "&*t",
            "&*s",
            "&*p",
            "&*v",
            "&*x",
            "&**y",
            "&*m",
            "(&*o)",
            "&(*o)",
            "{ &*o }",
            "if b { &*o } else { t }",
            "match b { true => &*p, false => &v[1..] }",
            "loop { break &*o; }",
            "if b { t } else { &*y }",
            "if b { &*y } else { &o }",
            "match c { 'a' => K, 'b' => &*y, _ => &*y }",
            "match b { true => &*y, false => t }",
            "&o[1..]",
            "&(*o)[..1]",
            "&p[1..]",
            "\"a\"",
            "t",
            "s",
            "&s[1..]",
            "&o",
            "match q.first() { Some(u) => u, None => panic!() }",
            "p",
            "&v[..]",
            "|a| a == 'a'",
            "|a| t.contains(a)",
            "|a: char| a.is_alphabetic()",
            "holds",
            "&holds",
            "char::is_alphabetic",
            "{ holds }",
            "if b { holds } else { panic!() }",
            "if b { panic!() } else { holds }",
            "match c { 'a' => panic!(), _ => holds }",
            "h",
            "&h",
            "loop { break holds; }",
            "loop { if b { break h; } }",
        ];
        for pattern in patterns {
            let source = format!(
                "const C: char = 'a'; const K: &str = \"k\"; fn holds(a: char) -> bool {{ true }} fn pick<T: Clone>(a: &T) -> T {{ a.clone() }} fn same<T>(a: T) -> T {{ a }}
                fn f(s: &String, t: &str, o: String, c: char, p: &[char], v: Vec<char>, b: bool, q: &[&str], x: Box<String>, y: &Box<String>, m: &mut String, h: impl Fn(char) -> bool) -> bool {{ t.contains({pattern}) }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{pattern}: {program:?}");
        }
    }

    #[test]
    fn when_sought_in_text_with_pattern_that_rust_refuses_then_returns_its_line() {
        let patterns = [
            "1",
            "true",
            "&'a'",
            "o",
            "&mut o",
            "match r.first() { Some(u) => u, None => panic!() }",
            "&v",
            "match w.first() { Some(u) => u, None => panic!() }",
            "n",
            "m",
            "|a| 1",
            "|a: u8| true",
            "|a: char| {}",
            "char::is_ascii_digit",
            "'a'); z.iter().filter(|u| t.contains(u)",
            "loop { break |a: u8| true }",
            "{ let g = |a: u8| true; g }",
            "&*y",
            "if b { &*y } else { c }",
        ];
        for pattern in patterns {
            let source = format!(
                "fn f(t: &str, mut o: String, p: &[char], v: Vec<char>, n: &[u8], m: &mut [char], r: &[&String], w: &[&[char]], z: &[&str], y: &Box<String>, b: bool, c: char) {{ t.contains(\n{pattern}); }}"
            );
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{pattern}");
        }
    }

    #[test]
    fn when_method_of_text_with_argument_of_other_type_then_returns_its_line() {
        let cases = [
            "s.is_char_boundary(\n1u8);",
            "s.repeat(\n-1i8);",
            "s.remove(\n'a');",
            "s.insert(\n'a', 'a');",
            "s.insert(0,\n\"a\");",
            "s.insert_str(0,\n'a');",
            "s.insert_str(0,\ns);",
            "s.truncate(\n1u8);",
            "s.eq_ignore_ascii_case(\n'a');",
            "s.trim_matches(\n\"a\");",
            "s.replace(\n1, \"a\");",
            "s.replace('a',\n'b');",
        ];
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
        let target = "target of the method";
        let unknown = "pattern without a known type";
        let cases = [
            ("t\n.as_str();", of_text, "as_str"),
            ("t\n.into_bytes();", of_text, "into_bytes"),
            ("s\n.split_off(1);", of_text, "split_off"),
            ("s\n.drain(..1);", of_text, "drain"),
            ("s\n.replace_range(1..=2, t);", of_text, "replace_range"),
            ("s\n.get_mut(1..);", of_text, "get_mut"),
            ("t\n.get_unchecked(..);", of_text, "get_unchecked"),
            ("s\n.as_bytes(1);", number, "as_bytes"),
            ("t\n.trim(1);", number, "trim"),
            ("t\n.repeat();", number, "repeat"),
            ("t\n.split();", number, "split"),
            ("t\n.splitn(2, 'a');", of_text, "splitn"),
            ("let g = |a| t.split(\na); g('a');", unknown, "split"),
            ("t\n.lines(1);", number, "lines"),
            ("s\n.insert(1);", number, "insert"),
            ("t\n.pop();", of_text, "pop"),
            ("s.clone()\n.pop();", target, "pop"),
            (
                "s[1..]\n.make_ascii_lowercase();",
                of_text,
                "make_ascii_lowercase",
            ),
            ("s.clone()\n.truncate(1);", target, "truncate"),
            ("n\n.to_owned();", "clone of", "N"),
            ("t\n.find();", number, "find"),
            ("t\n.replace('a');", number, "replace"),
            ("t.replace(\"a\", \"b\")\n.pop();", target, "pop"),
            ("t\n.contains('a', 'b');", number, "contains"),
            ("t\n.replacen('a', \"b\", 1);", of_text, "replacen"),
            ("let g = |a| t.find(\na); g('a');", unknown, "find"),
            ("let g = |a| t.rfind(\n&a); g(s);", unknown, "rfind"),
        ];
        for (body, construct, name) in cases {
            let source = format!("struct N; fn f(mut s: String, t: &str, n: &N) {{ {body} }}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }
}
