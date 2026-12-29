use crate::at_least_one::AtLeastOne;
use crate::error::{Error, Reason};
use crate::modules::ModuleId;
use crate::names::{ExportedName, MAIN};
use crate::primitive::{Ending, Layout, Presentation, Stream};
use crate::program::Type;
use crate::resolve::names::{FreeFunction, NamedItem, Names, Namespace};
use crate::resolve::{Header, Signature, SignatureParameter};
use crate::syntax::{self, Block, Expr, Fields, Kind, Pattern, PatternForm, Piece, Statement};

const ERROR: &str = "error";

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
    result: Option<&Type<SignatureParameter>>,
) -> Result<(Header, syntax::Function), Error> {
    let line = written.line();
    let at = Line(line);
    let main = at.call(&[], MAIN, Vec::new());
    let value = match result {
        Some(Type::ExitCode) => at.ended(main),
        Some(Type::Result(value, _)) if **value == Type::ExitCode => {
            let code = "code";
            let arm = |alternatives, value| syntax::Arm {
                alternatives,
                guard: None,
                value,
            };
            let ended = at.ended(at.expr(Kind::Local(code.to_string())));
            let reported = at.expr(Kind::Block(at.reported()));
            at.expr(Kind::Match {
                subject: Box::new(main),
                arms: vec![
                    arm(at.result("Ok", code), ended),
                    arm(at.result("Err", ERROR), reported),
                ],
            })
        }
        Some(Type::Result(value, _)) if **value == Type::Unit => {
            let matched = syntax::Matched {
                alternatives: at.result("Err", ERROR),
                value: main,
            };
            at.expr(Kind::If {
                conditions: Box::new(AtLeastOne {
                    first: syntax::Condition::Matches(Box::new(matched)),
                    more: Vec::new(),
                }),
                then: at.reported(),
                otherwise: block(Vec::new(), None),
            })
        }
        _ => return Err(refused(line, "result of", MAIN)),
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
            name: at.name(MAIN),
            generics: syntax::Generics::default(),
            parameters: Vec::new(),
            result: None,
        },
        body: block(Vec::new(), Some(value)),
    };
    Ok((header, function))
}

fn block(statements: Vec<Statement>, value: Option<Expr>) -> Block {
    Block {
        uses: Vec::new(),
        constants: Vec::new(),
        statements,
        value: value.map(Box::new),
    }
}

struct Line(usize);

impl Line {
    fn expr(&self, kind: Kind) -> Expr {
        Expr { line: self.0, kind }
    }

    fn name(&self, text: &str) -> syntax::Name {
        syntax::Name {
            line: self.0,
            text: text.to_string(),
        }
    }

    fn path(&self, of: &[&str], last: &str) -> syntax::Path {
        let of = of.split_last().map(|(name, qualifier)| {
            let qualifier = qualifier.iter().map(|part| part.to_string());
            let name = syntax::QualifiedName {
                line: self.0,
                qualifier: qualifier.collect(),
                name: name.to_string(),
            };
            let arguments = Vec::new();
            syntax::PathOwner::Named(syntax::NamedType { name, arguments })
        });
        let last = syntax::Segment {
            name: self.name(last),
            arguments: Vec::new(),
        };
        syntax::Path { of, last }
    }

    fn call(&self, of: &[&str], last: &str, arguments: Vec<Expr>) -> Expr {
        self.expr(Kind::Path {
            path: self.path(of, last),
            fields: Fields::Tuple(arguments),
        })
    }

    fn alternatives(&self, form: PatternForm) -> AtLeastOne<Pattern> {
        let first = Pattern { line: self.0, form };
        let more = Vec::new();
        AtLeastOne { first, more }
    }

    fn result(&self, constructor: &str, inside: &str) -> AtLeastOne<Pattern> {
        let inside = self.alternatives(PatternForm::Binding(inside.to_string()));
        self.alternatives(PatternForm::Path {
            path: self.path(&["", "std", "result", "Result"], constructor),
            fields: Fields::Tuple(vec![syntax::Listed::Field(inside)]),
        })
    }

    fn ended(&self, code: Expr) -> Expr {
        self.expr(Kind::Method {
            receiver: Box::new(code),
            method: self.path(&[], "exit_process").last,
            arguments: Vec::new(),
        })
    }

    fn reported(&self) -> Block {
        let error = syntax::Placeholder {
            line: self.0,
            argument: syntax::Reference::Named(ERROR.to_string()),
            form: syntax::PlaceholderForm::Supported {
                presentation: Presentation::Debug {
                    layout: Layout::Line,
                    has_sign: false,
                },
                padding: None,
                precision: None,
            },
        };
        let printed = syntax::Macro::Print {
            stream: Stream::Error,
            ending: Ending::Line,
            message: syntax::Message {
                pieces: vec![
                    Piece::Text("Error: ".to_string()),
                    Piece::Placeholder(error),
                ],
                arguments: Vec::new(),
            },
        };
        let status = self.expr(Kind::Integer {
            magnitude: 1,
            suffix: None,
        });
        let exit = self.call(&["", "std", "process"], "exit", vec![status]);
        let printed = Statement::Unit(self.expr(Kind::Macro(printed)));
        block(vec![printed], Some(exit))
    }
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
    fn when_resolve_with_result_of_main_then_returns_a_start_that_ends_with_it() {
        let failed = "eprintln!(\"Error: {error:?}\"); ::std::process::exit(1)";
        let cases = [
            (
                "Result<(), E>",
                format!("if let Err(error) = main() {{ {failed} }}"),
            ),
            (
                "::std::process::ExitCode",
                "main().exit_process()".to_string(),
            ),
            (
                "Result<::std::process::ExitCode, E>",
                format!(
                    "match main() {{ Ok(code) => code.exit_process(), Err(error) => {{ {failed} }} }}"
                ),
            ),
        ];
        for (result, expected) in cases {
            let source = format!(
                "#[derive(Debug)] struct E {{}} mod std {{}}
                fn expected() {{ {expected} }}
                fn main() -> {result} {{ main() }}"
            );
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            let program = resolve(&modules).unwrap();
            assert_eq!(program.main, Some(FunctionId(2)), "{result}");
            let [expected, start] = [0, 2].map(|id| &program.functions[id]);
            assert_eq!(start.body, expected.body, "{result}");
            assert_eq!(start.locals, expected.locals, "{result}");
        }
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
            ("fn main() ->\nOption<u8> { None }", 2, "result of"),
        ];
        for (source, line, construct) in cases {
            let name = "main".to_string();
            let reason = Reason::Meaning { construct, name };
            let error = resolve(&parse(0, source).unwrap().items.into()).unwrap_err();
            assert_eq!(error, Error { line, reason }, "{source}");
        }
    }
}
