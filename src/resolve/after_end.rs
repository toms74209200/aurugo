use crate::resolve::unknowns::Way;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum AfterEnd {
    Unheard,
    Silent,
    Runs,
    Shortened,
    Goes,
    Numbered,
    Counted,
    Unequal,
}

impl AfterEnd {
    pub(crate) fn heard(self) -> Self {
        self.max(AfterEnd::Silent)
    }

    pub(crate) fn mapped(self) -> Self {
        match self {
            AfterEnd::Numbered => AfterEnd::Goes,
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Counted
            | AfterEnd::Unequal => self.heard(),
        }
    }

    pub(crate) fn mapped_while(self) -> Self {
        match self {
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Goes
            | AfterEnd::Numbered => AfterEnd::Goes,
            AfterEnd::Shortened | AfterEnd::Counted => AfterEnd::Counted,
            AfterEnd::Unequal => AfterEnd::Unequal,
        }
    }

    pub(crate) fn searched(self) -> Self {
        match self {
            AfterEnd::Counted => AfterEnd::Unequal,
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Unequal => self.mapped(),
        }
    }

    pub(crate) fn numbered(self) -> Self {
        match self {
            AfterEnd::Goes => AfterEnd::Numbered,
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Numbered
            | AfterEnd::Counted
            | AfterEnd::Unequal => self,
        }
    }

    pub(crate) fn skipped(self) -> Self {
        match self {
            AfterEnd::Goes | AfterEnd::Numbered | AfterEnd::Counted => AfterEnd::Unequal,
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Unequal => self,
        }
    }

    pub(crate) fn taken(self) -> Self {
        match self {
            AfterEnd::Runs => AfterEnd::Shortened,
            AfterEnd::Goes | AfterEnd::Numbered => AfterEnd::Counted,
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Shortened
            | AfterEnd::Counted
            | AfterEnd::Unequal => self,
        }
    }

    pub(crate) fn zipped(self, right: Self, way: Way) -> Self {
        match (self, self.max(right), way) {
            (_, AfterEnd::Unequal, _) => AfterEnd::Unequal,
            (_, AfterEnd::Goes | AfterEnd::Numbered | AfterEnd::Counted, _) => AfterEnd::Goes,
            (_, AfterEnd::Runs | AfterEnd::Shortened, _)
            | (AfterEnd::Silent, AfterEnd::Silent, Way::Stepped) => AfterEnd::Runs,
            (_, most @ (AfterEnd::Unheard | AfterEnd::Silent), _) => most,
        }
    }

    pub(crate) fn chained(self, second: Self) -> Self {
        match self {
            AfterEnd::Unequal => AfterEnd::Unequal,
            AfterEnd::Unheard => second,
            AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Counted => second.heard(),
        }
    }

    pub(crate) fn refused_by(self, method: &str) -> Option<&'static str> {
        match self {
            AfterEnd::Unequal => (method == "next")
                .then_some("skip or take over map_while that is asked after its end by"),
            AfterEnd::Shortened => ["filter_map", "skip_while"]
                .contains(&method)
                .then_some("take over a zip before"),
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Goes
            | AfterEnd::Numbered
            | AfterEnd::Counted => None,
        }
    }

    pub(crate) fn refused_when_borrowed_by(self, method: &str) -> Option<&'static str> {
        match self {
            AfterEnd::Unequal => Some("&mut of a skip or take over map_while before"),
            AfterEnd::Numbered | AfterEnd::Counted => {
                let is_asked_in_steps = ["next", "collect", "for"].contains(&method);
                (!is_asked_in_steps).then_some("&mut of a take or enumerate over map_while before")
            }
            AfterEnd::Unheard
            | AfterEnd::Silent
            | AfterEnd::Runs
            | AfterEnd::Shortened
            | AfterEnd::Goes => self.refused_by(method),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_resolve_with_next_after_the_end_of_map_while_then_returns_error_if_rust_counts_otherwise()
     {
        let unequal = Some("skip or take over map_while that is asked after its end by");
        let cases = [
            ("w", None),
            ("w.map(|x| x)", None),
            ("w.filter(|x| true)", None),
            ("w.filter_map(|x| Some(x))", None),
            ("w.skip_while(|x| true)", None),
            ("w.take_while(|x| true)", None),
            ("w.inspect(|x| {})", None),
            ("w.enumerate()", None),
            ("w.take(2)", None),
            ("w.map(|x| &v).flatten().skip(1)", None),
            ("w.skip(1).flat_map(|x| &v)", None),
            ("w.chain(&v).flat_map(|x| Some(x)).skip(1)", None),
            ("std::env::args().flat_map(|x| Some(x)).skip(1)", None),
            ("s.chars().flat_map(|x| v.iter().chain(w)).skip(1)", None),
            ("w.take(2).map(|x| x)", None),
            ("w.enumerate().filter(|x| true)", None),
            ("w.enumerate().map(|x| x).filter(|x| true)", None),
            ("w.take(2).zip(s.chars()).filter(|x| true)", None),
            ("w.take(2).chain(&v).filter(|x| true)", None),
            ("w.chain(&v).skip(1)", None),
            ("w.skip(1)", unequal),
            ("w.enumerate().skip(1)", unequal),
            ("w.take(2).skip(1)", unequal),
            ("w.map_while(|x| Some(x)).skip(1)", unequal),
            ("w.filter(|x| true).skip(1)", unequal),
            ("w.map(|x| x).skip(1)", unequal),
            ("w.enumerate().enumerate().skip(1)", unequal),
            ("w.enumerate().map(|x| x).skip(1)", unequal),
            ("w.enumerate().map_while(|x| Some(x)).skip(1)", unequal),
            ("w.zip(s.chars()).skip(1)", unequal),
            ("w.take(2).zip(s.chars()).skip(1)", unequal),
            ("s.chars().zip(w).skip(1)", unequal),
            ("s.chars().zip(w.enumerate()).skip(1)", unequal),
            ("v.iter().chain(w).skip(1)", unequal),
            ("w.take(2).filter(|x| true)", unequal),
            ("w.take(2).filter_map(|x| Some(x))", unequal),
            ("w.take(2).skip_while(|x| true)", unequal),
            ("w.take(2).take(1).filter(|x| true)", unequal),
            ("w.take(2).map(|x| x).filter(|x| true)", unequal),
            ("w.take(2).enumerate().filter(|x| true)", unequal),
            ("w.enumerate().take(2).filter(|x| true)", unequal),
            ("w.take(2).map_while(|x| Some(x)).filter(|x| true)", unequal),
            ("v.iter().chain(w.take(2)).filter(|x| true)", unequal),
            (
                "v.iter().map(|x| x).zip(s.chars()).take(2).map_while(|x| Some(x)).filter(|x| true)",
                unequal,
            ),
            ("w.skip(1).map(|x| x)", unequal),
            ("w.skip(1).filter(|x| true)", unequal),
            ("w.skip(1).map_while(|x| Some(x))", unequal),
            ("w.skip(1).enumerate()", unequal),
            ("w.skip(1).skip(1)", unequal),
            ("w.skip(1).take(1)", unequal),
            ("w.skip(1).zip(s.chars())", unequal),
            ("s.chars().zip(w.skip(1))", unequal),
            ("w.skip(1).chain(&v)", unequal),
            ("v.iter().chain(w.skip(1))", unequal),
        ];
        for (chain, refused) in cases {
            let source = format!(
                "fn f(v: Vec<u8>, s: &str) {{ let w = v.iter().map_while(|x| Some(x)); let mut a = {chain};\na.next(); }}"
            );
            let expected = refused.map(|construct| {
                let name = "next".to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}");
        }
    }

    #[test]
    fn when_resolve_with_every_value_of_an_iterator_that_ends_once_then_returns_program() {
        let cases = [
            "w.skip(1).collect::<Vec<_>>();",
            "w.take(2).filter(|x| true).sum::<u8>();",
            "for a in w.enumerate().skip(1) {}",
            "v.clone().into_iter().chain(w.skip(1).copied()).sum::<u8>();",
        ];
        for body in cases {
            let source =
                format!("fn f(v: Vec<u8>) {{ let w = v.iter().map_while(|x| Some(x)); {body} }}");
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), None, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_search_in_a_take_over_zip_then_returns_error_if_rust_counts_otherwise() {
        let refused = Some("take over a zip before");
        let cases = [
            ("Z", None),
            ("Z.enumerate().skip(1)", None),
            ("Z.take(2).zip(s.chars())", None),
            ("Z.take(2).chain(Z)", None),
            ("v.iter().zip(s.chars()).take(2)", None),
            ("v.iter().map(|x| x).zip(&v).take(2)", None),
            ("v.iter().map(|x| x).chain(&v).take(2)", None),
            ("s.chars().zip(v.iter().map(|x| x)).take(2)", None),
            ("Z.take(2)", refused),
            ("Z.enumerate().take(2)", refused),
            ("Z.skip(1).take(2)", refused),
            ("Z.map(|x| x).take(2)", refused),
            ("Z.map(|x| x).take(2).inspect(|x| {})", refused),
            ("Z.take(2).take(1)", refused),
            ("Z.take(2).skip(1)", refused),
            ("Z.take(2).enumerate()", refused),
            ("Z.take(2).flat_map(|x| &v)", refused),
            ("Z.take(2).filter(|x| true)", refused),
            ("Z.take(2).zip(s.chars()).take(1)", refused),
            ("v.iter().zip(Z).take(1)", refused),
            ("Z.chain(Z).take(2)", refused),
            (
                "v.iter().map(|x| x).chain(&v).zip(s.chars()).take(2)",
                refused,
            ),
            ("v.iter().filter(|x| true).zip(s.chars()).take(2)", refused),
            ("v.iter().cloned().zip(s.chars()).take(2)", refused),
            ("(&mut i).zip(s.chars()).take(2)", refused),
        ];
        for method in ["filter_map(|x| Some(x))", "skip_while(|x| true)"] {
            let name = method.split('(').next().unwrap();
            for (chain, refused) in cases {
                let zip = "v.iter().map(|x| x).zip(s.chars())";
                let chain = chain.replace('Z', zip);
                let source = format!(
                    "fn f(v: Vec<u8>, s: &str) {{ let mut i = v.iter(); {chain}\n.{method}; }}"
                );
                let expected = refused.map(|construct| {
                    let name = name.to_string();
                    let reason = Reason::Meaning { construct, name };
                    Error { line: 2, reason }
                });
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), expected, "{chain}.{method}");
            }
        }
    }

    #[test]
    fn when_resolve_with_borrowed_iterator_over_map_while_then_returns_error_if_rust_counts_otherwise()
     {
        let counted = "&mut of a take or enumerate over map_while before";
        let unequal = "&mut of a skip or take over map_while before";
        let cases = [
            ("w", "(&mut i)\n.filter(|x| true);", None),
            ("w", "(&mut i)\n.sum::<u8>();", None),
            ("w.enumerate().map(|x| x)", "(&mut i)\n.skip(1);", None),
            ("w.take(2)", "(&mut i)\n.next();", None),
            ("w.take(2)", "(&mut i)\n.collect::<Vec<_>>();", None),
            ("w.take(2)", "for a in\n&mut i {}", None),
            ("w.take(2)", "i.map(|x| x)\n.sum::<u8>();", None),
            (
                "w.take(2)",
                "(&mut i)\n.map(|x| x);",
                Some((counted, "map")),
            ),
            (
                "w.take(2)",
                "(&mut i)\n.sum::<u8>();",
                Some((counted, "sum")),
            ),
            (
                "w.take(2)",
                "v.iter()\n.chain(&mut i);",
                Some((counted, "chain")),
            ),
            (
                "w.enumerate()",
                "(&mut i)\n.skip(1);",
                Some((counted, "skip")),
            ),
            ("w.skip(1)", "(&mut i)\n.next();", Some((unequal, "next"))),
            (
                "w.skip(1)",
                "(&mut i)\n.collect::<Vec<_>>();",
                Some((unequal, "collect")),
            ),
            ("w.skip(1)", "for a in\n&mut i {}", Some((unequal, "for"))),
        ];
        for (chain, body, refused) in cases {
            let source = format!(
                "fn f(v: Vec<u8>) {{ let w = v.iter().map_while(|x| Some(x)); let mut i = {chain}; {body} }}"
            );
            let expected = refused.map(|(construct, name)| {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain}: {body}");
        }
    }
}
