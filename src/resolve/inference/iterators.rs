use crate::at_least_one::AtLeastOne;
use crate::collections::{Reading, reading};
use crate::error::{Error, Reason};
use crate::primitive::Derived;
use crate::program::{Adapter, AdapterAlone, AdapterWith, Consumer, Effect, Expr, Kind, Walk};
use crate::resolve::inference::effects::Ran;
use crate::resolve::inference::postponed::{Gathered, Postponed};
use crate::resolve::inference::references::OpenKind;
use crate::resolve::inference::{Inference, Obligation, OpenExpr};
use crate::resolve::unknowns::{Inferred, Origin, Slot, Value};
use crate::syntax;
use crate::texts;

pub(super) fn consumed(iterator: OpenExpr, consumer: Consumer) -> OpenKind {
    match (consumer, iterator.kind) {
        (Consumer::Collect, Kind::Iterated(Walk::Elements, items))
            if let Kind::Read {
                method:
                    Reading::Alone(reading::Alone::OfText(_))
                    | Reading::With(reading::With::OfText(_), _),
                ..
            } = items.kind =>
        {
            items.kind
        }
        (Consumer::Collect, Kind::Iterated(Walk::Chars, receiver)) => {
            let method = Reading::Alone(reading::Alone::OfText(texts::Alone::Chars));
            Kind::Read { receiver, method }
        }
        (consumer, kind) => Kind::Consumed {
            iterator: Box::new(Expr { kind, ..iterator }),
            consumer,
        },
    }
}

pub(super) struct Asked {
    iterator: OpenExpr,
    item: Slot,
    runs: Vec<Inferred>,
}

impl Inference<'_> {
    pub(super) fn asked_through(
        &mut self,
        line: usize,
        (iterator, item): (OpenExpr, Slot),
        layers: &[Inferred],
    ) -> Asked {
        let mut layers = layers.iter();
        let is_borrowed = layers.any(|layer| matches!(layer, Inferred::MutableReference(_)));
        let borrowed = is_borrowed.then(|| self.running(line, Ran::Borrowed));
        Asked {
            runs: [iterator.ty].into_iter().chain(borrowed).collect(),
            iterator,
            item,
        }
    }

    pub(super) fn method_of_iterator(
        &mut self,
        method: &syntax::Segment,
        Asked {
            iterator,
            item,
            runs,
        }: Asked,
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let line = method.name.line;
        let itself = iterator.ty;
        let iterator = Box::new(iterator);
        let open = |slot| Inferred::Value(Value::Open(slot));
        let name = method.name.text.as_str();
        let (ty, consumer) = match (name, method.arguments.as_slice(), arguments) {
            ("map" | "filter", [], [function]) => {
                let (parameter, result, made, adapter) = match name {
                    "filter" => {
                        let holds = Inferred::Value(Value::Bool);
                        let parameter = Inferred::Reference(item);
                        (parameter, holds, open(item), AdapterWith::Filter)
                    }
                    _ => {
                        let changed = open(self.unknowns.slot(Origin { line, of: "map" }, None));
                        (open(item), changed, changed, AdapterWith::Map)
                    }
                };
                let slots = self.unknowns.function(line, vec![parameter], Some(result));
                let expected = Value::Function(slots, Effect::Nothing);
                let function = self.typed(function, Inferred::Value(expected))?;
                let runs = [runs, vec![function.ty]].concat();
                let adapter = Adapter::With(adapter, Box::new(function));
                return Ok(Expr {
                    ty: self.unknowns.iterator(line, made, &runs),
                    kind: Kind::Adapted { iterator, adapter },
                });
            }
            ("copied" | "cloned", [], []) => {
                let to = self.unknowns.slot(Origin { line, of: "&" }, None);
                self.same(line, open(item), Inferred::Reference(to))?;
                if name == "copied" {
                    let ty = self.unknowns.iterator(line, open(to), &runs);
                    let kind = iterator.kind;
                    return Ok(Expr { ty, kind });
                }
                let from = self.acts.len();
                let (derived, ty) = (Derived::Clone, open(to));
                self.required(Obligation { line, derived, ty });
                let ran = Ran::Here {
                    effect: Effect::Nothing,
                    during: from..self.acts.len(),
                    calls: Vec::new(),
                };
                let clone = self.running(line, ran);
                let runs = [runs, vec![clone]].concat();
                let adapter = Adapter::Alone(AdapterAlone::Cloned);
                return Ok(Expr {
                    ty: self.unknowns.iterator(line, ty, &runs),
                    kind: Kind::Adapted { iterator, adapter },
                });
            }
            ("enumerate", [], []) => {
                let pair = self.pair(line, [Inferred::Value(Value::USIZE), open(item)]);
                let ty = self.unknowns.iterator(line, pair, &runs);
                let kind = match iterator.kind {
                    Kind::Iterated(Walk::Elements, items) => {
                        Kind::Iterated(Walk::Enumerated, items)
                    }
                    kind => {
                        let iterator = Box::new(Expr { ty: itself, kind });
                        let adapter = Adapter::Alone(AdapterAlone::Enumerate);
                        Kind::Adapted { iterator, adapter }
                    }
                };
                return Ok(Expr { ty, kind });
            }
            ("skip" | "take", [], [count]) => {
                let count = self.typed(count, Inferred::Value(Value::USIZE))?;
                let (runs, adapter) = match name {
                    "skip" => {
                        let ran = Ran::BeforeSkip(self.run_by_all(&runs));
                        let skip = self.running(line, ran);
                        ([runs, vec![skip]].concat(), AdapterWith::Skip)
                    }
                    _ => (runs, AdapterWith::Take),
                };
                let adapter = Adapter::With(adapter, Box::new(count));
                let ty = self.unknowns.iterator(line, open(item), &runs);
                let kind = Kind::Adapted { iterator, adapter };
                return Ok(Expr { ty, kind });
            }
            ("zip" | "chain", [], [other]) => {
                let line_of_other = other.line;
                let other = self.iterated(&method.name, other)?;
                let (item, adapter) = match name {
                    "zip" => {
                        self.zipped(line, &runs, &other.runs);
                        let pair = self.pair(line, [item, other.item].map(open));
                        (pair, AdapterWith::Zip)
                    }
                    _ => {
                        self.same(line_of_other, open(other.item), open(item))?;
                        (open(item), AdapterWith::Chain)
                    }
                };
                let runs = [runs, other.runs].concat();
                let adapter = Adapter::With(adapter, Box::new(other.iterator));
                let ty = self.unknowns.iterator(line, item, &runs);
                let kind = Kind::Adapted { iterator, adapter };
                return Ok(Expr { ty, kind });
            }
            ("next", [], []) => (Inferred::Value(Value::Option(item)), Consumer::Next),
            ("sum", written @ ([] | [_]), []) => {
                let into = self.gathered_into(line, "sum", written, expected)?;
                let item = open(item);
                self.asked(Postponed::Sum(Gathered { line, item, into }))?;
                (into, Consumer::Sum)
            }
            ("collect", written @ ([] | [_]), []) => {
                let into = self.gathered_into(line, "collect", written, expected)?;
                let item = open(item);
                self.asked(Postponed::Collected(Gathered { line, item, into }))?;
                (into, Consumer::Collect)
            }
            _ => {
                let construct = "method of an iterator";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
        };
        self.uses.push(itself);
        let kind = consumed(*iterator, consumer);
        Ok(Expr { ty, kind })
    }

    fn pair(&mut self, line: usize, [first, second]: [Inferred; 2]) -> Inferred {
        let parts = AtLeastOne {
            first: Some(first),
            more: vec![Some(second)],
        };
        Inferred::Value(Value::Tuple(self.unknowns.tuple(line, parts)))
    }

    fn iterated(&mut self, by: &syntax::Name, source: &syntax::Expr) -> Result<Asked, Error> {
        let line = source.line;
        let items = self.expr(source, None)?;
        let is_mutable = self.is_mutable(items.ty);
        let (construct, name) = match self.unknowns.behind(items.ty) {
            (_, Value::Iterator(item, _)) => {
                let layers = self.unknowns.steps(items.ty).layers;
                let iterator = self.behind(items.into());
                return Ok(self.asked_through(line, (iterator, item), &layers));
            }
            (0 | 1, Value::Vec(_) | Value::Slice(_)) if is_mutable => ("iterator over", "&mut"),
            (references @ (0 | 1), Value::Vec(element) | Value::Slice(element)) => {
                let item = match references {
                    0 => Inferred::Value(Value::Open(element)),
                    _ => Inferred::Reference(element),
                };
                let of = "Iterator";
                return Ok(Asked {
                    iterator: Expr {
                        ty: self.unknowns.iterator(line, item, &[]),
                        kind: Kind::Iterated(Walk::Elements, Box::new(items)),
                    },
                    item: self.unknowns.slot(Origin { line, of }, Some(item)),
                    runs: Vec::new(),
                });
            }
            (0 | 1, Value::HashMap(..)) => ("iterator over", "HashMap"),
            (0 | 1, Value::Option(_)) => ("iterator over", "Option"),
            (0 | 1, Value::Result(..)) => ("iterator over", "Result"),
            (_, Value::Open(_)) => ("argument without a known type of", by.text.as_str()),
            _ => {
                let reason = Reason::Types;
                return Err(Error { line, reason });
            }
        };
        let name = name.to_string();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    fn gathered_into(
        &mut self,
        line: usize,
        of: &'static str,
        written: &[syntax::Type],
        expected: Option<Inferred>,
    ) -> Result<Inferred, Error> {
        match (written.first(), expected) {
            (Some(written), _) => self.written_type(written),
            (None, Some(expected)) => Ok(expected),
            (None, None) => {
                let into = self.unknowns.slot(Origin { line, of }, None);
                Ok(Inferred::Value(Value::Open(into)))
            }
        }
    }

    pub(super) fn sum(&mut self, gathered: &Gathered) -> Result<(), Error> {
        let Gathered { line, item, into } = *gathered;
        match (self.unknowns.behind(item), self.unknowns.found(into)) {
            (
                (0 | 1, summed),
                into @ Inferred::Value(Value::Integer(_) | Value::OpenInteger(_)),
            ) => self.same(line, Inferred::Value(summed), into),
            (_, into) => Err(refused(line, "sum into", into)),
        }
    }

    pub(super) fn collected(&mut self, gathered: &Gathered) -> Result<(), Error> {
        let Gathered { line, item, into } = *gathered;
        match self.unknowns.found(into) {
            Inferred::Value(Value::Vec(element)) => {
                self.same(line, item, Inferred::Value(Value::Open(element)))
            }
            into => Err(refused(line, "collect into", into)),
        }
    }
}

fn refused(line: usize, construct: &'static str, into: Inferred) -> Error {
    let name = match into {
        Inferred::Value(Value::Float(_) | Value::OpenFloat(_)) => "float",
        Inferred::Value(Value::String) => "String",
        Inferred::Value(Value::Option(_)) => "Option",
        Inferred::Value(Value::Result(..)) => "Result",
        Inferred::Value(Value::HashMap(..)) => "HashMap",
        Inferred::Value(Value::Box(_)) => "Box",
        Inferred::Value(Value::Unit) => "()",
        _ => {
            let reason = Reason::Types;
            return Error { line, reason };
        }
    };
    let name = name.to_string();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::program::Type;
    use crate::resolve::{Integer, resolve};

    #[test]
    fn when_resolve_with_consumer_then_returns_the_type_that_rust_gives() {
        let (byte, int, long) = (Integer::U8, Integer::I32, Integer::U64);
        let size = Integer::Usize;
        let cases = [
            ("let b = v.iter().sum::<u8>();", byte),
            ("let b: u8 = v.iter().sum();", byte),
            ("let b = v.iter().sum(); k(b);", byte),
            ("let b = n(&v.iter().map(|a| 1).collect::<Vec<_>>());", long),
            ("let b = v.iter().sum::<_>(); k(b);", byte),
            (
                "let mut c = Vec::new(); let b: u8 = c.iter().copied().sum(); c.push(&b);",
                byte,
            ),
            ("let mut a: _ = v.iter(); let b = *a.next().unwrap();", byte),
            ("let mut a; a = v.iter(); let b = *a.next().unwrap();", byte),
            (
                "let mut a = v; let b = *(&mut a).iter().next().unwrap();",
                byte,
            ),
            ("let b = v.iter().map(|a| 1).sum::<i32>();", int),
            ("let b = v.iter().map(|a| *a as u64).sum::<u64>();", long),
            ("let b = vec![1, 2].iter().copied().sum(); l(b);", long),
            (
                "let c = vec![1, 2]; let b = c.iter().map(|a| a + 1).sum(); l(b);",
                long,
            ),
            (
                "let c = vec![1, 2]; let b = c[0]; let d: u64 = c.iter().sum();",
                long,
            ),
            (
                "let b = v.iter().map(|&a| a).filter(|a| *a > 1).next().unwrap();",
                byte,
            ),
            ("let b = v.iter().map(|a| 1).collect::<Vec<_>>()[0];", int),
            (
                "let c: Vec<u64> = v.iter().map(|a| 1).collect(); let b = c[0];",
                long,
            ),
            (
                "let c: Vec<_> = v.iter().map(|a| 1).collect(); let b = c[0]; l(b);",
                long,
            ),
            (
                "let c = v.iter().map(|a| 1).collect(); m(&c); let b = c[0];",
                long,
            ),
            (
                "let b = w.iter().filter(|(a, _)| *a).map(|(_, a)| *a).next().unwrap();",
                long,
            ),
            (
                "let b = w.into_iter().map(|(_, a)| a).next().unwrap();",
                long,
            ),
            ("let b = v.iter().enumerate().next().unwrap().0;", size),
            ("let b = *v.iter().enumerate().next().unwrap().1;", byte),
            (
                "let b = w.iter().enumerate().map(|(_, &(_, a))| a).next().unwrap();",
                long,
            ),
            ("let b = *v.iter().zip(&w).next().unwrap().0;", byte),
            (
                "let b = w.iter().zip(&v).map(|(&(_, a), _)| a).next().unwrap();",
                long,
            ),
            (
                "let b = v.iter().zip(vec![1]).zip(&w).map(|((_, a), _)| a).next().unwrap();",
                int,
            ),
            ("let b = 1; v.iter().skip(b);", size),
            ("let b = 1; v.iter().take(b);", size),
            (
                "let c = vec![1]; let b = c[0]; c.iter().chain(&v).next();",
                byte,
            ),
            (
                "let c = vec![1]; let b = c[0]; v.iter().chain(&c).next();",
                byte,
            ),
            (
                "let c = Vec::new(); v.iter().chain(&c).next(); let b = c[0];",
                byte,
            ),
            (
                "let c = vec![1]; let b = c[0]; l(c.into_iter().chain(vec![2]).sum());",
                long,
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn k(a: u8) {{}} fn l(a: u64) {{}} fn m(a: &Vec<u64>) {{}} fn n(a: &[u64]) -> u64 {{ 1 }}
                fn f(v: Vec<u8>, w: Vec<(bool, u64)>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[4].locals.iter();
            let b = locals.rfind(|local| local.name == "b").unwrap();
            assert_eq!(b.ty, Type::Integer(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_what_iterators_do_not_do_then_returns_its_name_with_its_line() {
        let of_iterator = "method of an iterator";
        let cases = [
            ("v.iter()\n.rev();", of_iterator, "rev"),
            ("v.iter()\n.clone();", of_iterator, "clone"),
            ("v.iter()\n.map();", of_iterator, "map"),
            ("v.iter()\n.map::<u8, u8>(|a| *a);", of_iterator, "map"),
            ("v.iter()\n.next(1);", of_iterator, "next"),
            ("v.iter()\n.sum::<u8, u8>();", of_iterator, "sum"),
            ("v.iter()\n.collect::<u8, u8>();", of_iterator, "collect"),
            ("v.iter()\n.enumerate(1);", of_iterator, "enumerate"),
            ("v.iter()\n.skip();", of_iterator, "skip"),
            ("v.iter()\n.chain::<u8>(1);", of_iterator, "chain"),
            ("v.iter()\n.zip();", of_iterator, "zip"),
            ("v.iter().zip(\n&mut w);", "iterator over", "&mut"),
            ("v.iter().chain(\n&mut w);", "iterator over", "&mut"),
            (
                "v.iter().chain(\nHashMap::new());",
                "iterator over",
                "HashMap",
            ),
            ("v.iter().chain(\nv.first());", "iterator over", "Option"),
            (
                "v.iter().chain(\nw.pop().ok_or(1));",
                "iterator over",
                "Result",
            ),
            (
                "let a = None; v.iter().chain(\na.unwrap());",
                "argument without a known type of",
                "chain",
            ),
            ("v\n.iter_mut();", "method of a Vec", "iter_mut"),
            ("(&mut v)\n.into_iter();", "method of a Vec", "into_iter"),
            ("v\n.len::<u8>();", "type arguments of the method", "len"),
            (
                "let a: f64 = v.iter().map(|a| 1.0)\n.sum();",
                "sum into",
                "float",
            ),
            (
                "let mut a = 1.0; a = v.iter().map(|a| 1.0)\n.sum();",
                "sum into",
                "float",
            ),
            (
                "let a: Option<u8> = v.iter().map(|a| Some(1))\n.sum();",
                "sum into",
                "Option",
            ),
            (
                "let a: String = v.iter().map(|a| 'a')\n.collect();",
                "collect into",
                "String",
            ),
            (
                "let a: Option<Vec<u8>> = v.iter().map(|a| Some(1))\n.collect();",
                "collect into",
                "Option",
            ),
            (
                "let a: Result<Vec<u8>, u8> = v.iter().map(|a| Ok(1))\n.collect();",
                "collect into",
                "Result",
            ),
            (
                "let a: HashMap<_, _> = v.iter().map(|a| (1, 2))\n.collect();",
                "collect into",
                "HashMap",
            ),
            (
                "let a: Box<Vec<u8>> = v.into_iter()\n.collect();",
                "collect into",
                "Box",
            ),
            (
                "let a: () = v.iter().map(|a| ())\n.collect();",
                "collect into",
                "()",
            ),
            ("let a = v.iter()\n.sum();", "type argument of", "sum"),
            (
                "let a = v.iter()\n.collect();",
                "type argument of",
                "collect",
            ),
            ("let a =\nSome(v.iter());", "iterator inside", "Some"),
            ("let a =\nvec![v.iter()];", "iterator inside", "Vec"),
            ("let a =\nv.iter() == v.iter();", "equality of", "Iterator"),
            ("let a =\nv.iter() < v.iter();", "", ""),
            ("let a = v.iter();\n!a;", "", ""),
            ("let a = v.iter(); a\n.b;", "field of an iterator", "b"),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "use std::collections::HashMap; fn f(mut v: Vec<u8>, mut w: Vec<u8>) {{ {body} }}"
            );
            let name = name.to_string();
            let reason = match construct {
                "" => Reason::Types,
                construct => Reason::Meaning { construct, name },
            };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 2, reason }), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_items_of_another_type_then_returns_error_with_its_line() {
        let cases = [
            "v.into_iter()\n.copied();",
            "v.into_iter()\n.cloned();",
            "v.iter().map(\n1);",
            "v.iter().filter(|a|\n1);",
            "let a: u16 = v.iter()\n.sum();",
            "let a: u8 =\nv.iter().map(|a| 1).sum::<u64>();",
            "let a: bool = v.iter()\n.sum();",
            "w.iter()\n.sum::<u8>();",
            "v.iter().skip(\n1u8);",
            "v.iter().take(\ntrue);",
            "v.iter().chain(\nv);",
            "v.iter().chain(\n&w);",
            "v.iter().chain(\n1);",
            "v.iter().zip(\n1);",
            "let a = vec![&v]; v.iter().chain(\na.iter().next().unwrap());",
            "let a: Vec<u8> = v.iter()\n.collect();",
            "let a: Vec<u8> = v.iter().map(|a| true)\n.collect();",
            "let a: bool = v.iter()\n.collect();",
        ];
        for body in cases {
            let source = format!("fn f(v: Vec<u8>, w: Vec<&u8>) {{ {body} }}");
            let (line, reason) = (2, Reason::Types);
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line, reason }), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_cloned_value_without_clone_then_returns_error_with_its_line() {
        let source = "struct S {} fn f(v: Vec<S>) { v.iter()\n.cloned(); }";
        let construct = "clone of";
        let name = "S".to_string();
        let reason = Reason::Meaning { construct, name };
        let found = resolve(&parse(0, source).unwrap().items.into());
        assert_eq!(found, Err(Error { line: 2, reason }));
    }

    #[test]
    fn when_resolve_with_item_named_iterator_then_returns_error_only_beside_iterators() {
        let construct = "second item named in Go";
        let name = "Iterator".to_string();
        let clash = Reason::Meaning { construct, name };
        let cases = [
            ("v.iter().next();", Some(clash)),
            ("for a in v.iter() {}", None),
            ("v.len();", None),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(v: Vec<u8>) {{ {body} }}\nstruct Iterator {{}}");
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let found = found.err().map(|error| (error.line, error.reason));
            assert_eq!(found, expected.map(|reason| (2, reason)), "{body}");
        }
    }
}
