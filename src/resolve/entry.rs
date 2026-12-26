use crate::at_least_one::AtLeastOne;
use crate::error::{Error, Reason};
use crate::modules::ModuleId;
use crate::names::{ExportedName, MAIN};
use crate::primitive::{Ending, Layout, Presentation, Stream};
use crate::program::Type;
use crate::resolve::names::{FreeFunction, NamedItem, Names, Namespace};
use crate::resolve::{Header, Signature};
use crate::syntax::{self, Block, Expr, Fields, Kind, PatternForm, Piece, Statement};

#[derive(Clone, Copy)]
pub(super) enum Entry<'a> {
    Itself(FreeFunction),
    Reported(FreeFunction, &'a syntax::Type),
}

impl<'a> Entry<'a> {
    pub(super) fn find(
        names: &Names<'_>,
        functions: &[(ModuleId, &'a syntax::Function)],
    ) -> Result<Option<Self>, Error> {
        let named = names.item(ModuleId::ROOT.into(), Namespace::Values, &[MAIN]);
        let NamedItem::Function(function) = named else {
            return Ok(None);
        };
        let (_, syntax::Function { signature, .. }) = functions[function.0];
        let syntax::Signature {
            name,
            generics,
            parameters,
            result,
        } = signature;
        if !parameters.is_empty() || !generics.parameters.is_empty() {
            let construct = "function of a program with parameters";
            return Err(refused(name.line, construct, MAIN));
        }
        Ok(Some(match result {
            None | Some(syntax::Type::Unit { .. }) => Entry::Itself(function),
            Some(result) => Entry::Reported(function, result),
        }))
    }
}

pub(super) fn reporter(
    written: &syntax::Type,
    result: Option<&Type>,
) -> Result<(Header, syntax::Function), Error> {
    let line = written.line();
    match result {
        Some(Type::Result(value, _)) if **value == Type::Unit => {}
        _ => return Err(refused(line, "result of", MAIN)),
    }
    let name = |text: &str| syntax::Name {
        line,
        text: text.to_string(),
    };
    let path = |of: &[&str], last| syntax::Path {
        of: of.split_last().map(|(name, qualifier)| {
            let qualifier = qualifier.iter().map(|part| part.to_string());
            let name = syntax::QualifiedName {
                line,
                qualifier: qualifier.collect(),
                name: name.to_string(),
            };
            let arguments = Vec::new();
            syntax::PathOwner::Named(syntax::NamedType { name, arguments })
        }),
        last: syntax::Segment {
            name: name(last),
            arguments: Vec::new(),
        },
    };
    let expr = |kind| Expr { line, kind };
    let call = |of: &[&str], last, arguments| {
        let path = path(of, last);
        let fields = Fields::Tuple(arguments);
        expr(Kind::Path { path, fields })
    };
    let pattern = |form| syntax::Pattern { line, form };
    let alternatives = |form| AtLeastOne {
        first: pattern(form),
        more: Vec::new(),
    };
    let error = "error".to_string();
    let failed = PatternForm::Path {
        path: path(&["", "std", "result", "Result"], "Err"),
        fields: Fields::Tuple(vec![syntax::Listed::Field(alternatives(
            PatternForm::Binding(error.clone()),
        ))]),
    };
    let presentation = Presentation::Debug {
        layout: Layout::Line,
        has_sign: false,
    };
    let text = syntax::Placeholder {
        line,
        argument: syntax::Reference::Named(error),
        form: syntax::PlaceholderForm::Supported {
            presentation,
            padding: None,
            precision: None,
        },
    };
    let printed = syntax::Macro::Print {
        stream: Stream::Error,
        ending: Ending::Line,
        message: syntax::Message {
            pieces: vec![Piece::Text("Error: ".to_string()), Piece::Placeholder(text)],
            arguments: Vec::new(),
        },
    };
    let status = expr(Kind::Integer {
        magnitude: 1,
        suffix: None,
    });
    let exit = call(&["", "std", "process"], "exit", vec![status]);
    let block = |statements, value: Option<Expr>| Block {
        uses: Vec::new(),
        statements,
        value: value.map(Box::new),
    };
    let condition = syntax::Condition::Matches(Box::new(syntax::Matched {
        alternatives: alternatives(failed),
        value: call(&[], MAIN, Vec::new()),
    }));
    let reported = Kind::If {
        conditions: Box::new(AtLeastOne {
            first: condition,
            more: Vec::new(),
        }),
        then: block(
            vec![Statement::Unit(expr(Kind::Macro(printed)))],
            Some(exit),
        ),
        otherwise: block(Vec::new(), None),
    };
    let header = Header {
        module: ModuleId::ROOT,
        name: ExportedName::from(MAIN),
        parameters: Vec::new(),
        signature: Signature {
            parameters: Vec::new(),
            result: None,
        },
    };
    let function = syntax::Function {
        signature: syntax::Signature {
            name: name(MAIN),
            generics: syntax::Generics::default(),
            parameters: Vec::new(),
            result: None,
        },
        body: block(Vec::new(), Some(expr(reported))),
    };
    Ok((header, function))
}

fn refused(line: usize, construct: &'static str, name: &str) -> Error {
    let name = name.to_string();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::program::FunctionId;
    use crate::resolve::resolve;
    use crate::sources::{Refusal, load};
    use std::path::Path;

    #[test]
    fn when_resolve_with_function_main_of_the_crate_then_returns_it_as_the_start() {
        let cases = [
            ("fn main() {}", Some("Main")),
            ("fn f() {} pub fn main() -> () {}", Some("Main")),
            (
                "struct S {} impl S { fn main() {} } fn main() {}",
                Some("Main"),
            ),
            (
                "fn f() {} use a::main; mod a { pub fn main() {} }",
                Some("Main"),
            ),
            (
                "use a::f as main; mod a { pub fn main() {} pub fn f() {} }",
                Some("F"),
            ),
            ("struct Main {} fn main() {}", Some("Main")),
            ("struct S {} impl S { fn main() {} }", None),
            ("mod a { pub fn main() {} } use a::main as f;", None),
            ("struct main {}", None),
        ];
        for (source, expected) in cases {
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, source, &|_| Ok(None)).unwrap();
            let program = resolve(&modules).unwrap();
            let main = program.main.map(|FunctionId(id)| &program.functions[id]);
            let found = main.map(|function| (function.name.clone(), function.of()));
            let expected = expected.map(|name| (ExportedName::from(name), None));
            assert_eq!(found, expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_main_that_fails_then_returns_a_start_that_prints_its_error() {
        let expected = "if let Err(error) = main() {
            eprintln!(\"Error: {error:?}\"); std::process::exit(1) }";
        let source = format!(
            "#[derive(Debug)] struct E {{}} mod std {{}}
            fn expected() {{ {expected} }}
            fn main() -> Result<(), E> {{ Err(E {{}}) }}"
        );
        let source = source.replace("std::process", "::std::process");
        let file = Path::new("a.rs");
        let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
        let program = resolve(&modules).unwrap();
        assert_eq!(program.main, Some(FunctionId(2)));
        let [expected, start] = [0, 2].map(|id| &program.functions[id]);
        assert_eq!(start.body, expected.body);
        assert_eq!(start.locals, expected.locals);
    }

    #[test]
    fn when_resolve_with_other_signature_of_main_then_returns_its_line() {
        let cases = [
            (
                "fn main(\na: u8) {}",
                1,
                "function of a program with parameters",
            ),
            (
                "fn main<T>(\n) {}",
                1,
                "function of a program with parameters",
            ),
            ("fn main() ->\nu8 { 1 }", 2, "result of"),
            ("fn main() ->\nResult<u8, u8> { Ok(1) }", 2, "result of"),
        ];
        for (source, line, construct) in cases {
            let name = "main".to_string();
            let reason = Reason::Meaning { construct, name };
            let error = resolve(&parse(0, source).unwrap().items.into()).unwrap_err();
            assert_eq!(error, Error { line, reason }, "{source}");
        }
    }
}
