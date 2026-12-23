use crate::error::{Error, Reason};
use crate::program::{Block, Control, Expr, Kind, Let, LocalId, Place, Statement};
use crate::resolve::inference::{Inference, OpenExpr, common};
use crate::resolve::ty;
use crate::resolve::unknowns::{Inferred, Unknown, Value};
use crate::syntax;

type OpenStatement = Statement<Inferred, Unknown>;

#[derive(Clone, Copy, Default)]
pub(super) enum End<V> {
    Value(V),
    #[default]
    Unit,
    Never,
}

#[derive(Default)]
pub(super) struct Evaluated {
    pub(super) statements: Vec<OpenStatement>,
    pub(super) end: End<OpenExpr>,
}

impl Evaluated {
    pub(super) fn of(control: Control<Inferred, Unknown>, end: End<Inferred>) -> Self {
        match end {
            End::Value(ty) => {
                let kind = Kind::Control(control);
                Evaluated {
                    statements: Vec::new(),
                    end: End::Value(Expr { ty, kind }),
                }
            }
            End::Unit => Evaluated {
                statements: vec![Statement::Control(control)],
                end: End::Unit,
            },
            End::Never => Evaluated {
                statements: vec![Statement::Control(control)],
                end: End::Never,
            },
        }
    }

    pub(super) fn ty(&self) -> End<Inferred> {
        match &self.end {
            End::Value(value) => End::Value(value.ty),
            End::Unit => End::Unit,
            End::Never => End::Never,
        }
    }
}

impl Place<Inferred> {
    fn new(source: OpenExpr) -> Option<Self> {
        match source.kind {
            Kind::Local(local) => Some(Place {
                local,
                fields: Vec::new(),
            }),
            Kind::Field { receiver, field } => {
                let mut place = Place::new(*receiver)?;
                place.fields.push((field, source.ty));
                Some(place)
            }
            _ => None,
        }
    }
}

impl From<Evaluated> for Block<Inferred, Unknown> {
    fn from(evaluated: Evaluated) -> Self {
        let value = match evaluated.end {
            End::Value(value) => Some(Box::new(value)),
            End::Unit | End::Never => None,
        };
        Block {
            statements: evaluated.statements,
            value,
        }
    }
}

impl Inference<'_> {
    pub(super) fn block(
        &mut self,
        source: &syntax::Block,
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let outside = self.visible.len();
        let mut statements = source.statements.iter();
        let before = statements.try_fold(Evaluated::default(), |before, statement| {
            self.followed(before, |inference| inference.statement(statement))
        })?;
        let block = match &source.value {
            None => before,
            Some(value) => {
                self.followed(before, |inference| inference.evaluated(value, expected))?
            }
        };
        self.visible.truncate(outside);
        Ok(block)
    }

    fn followed(
        &mut self,
        mut before: Evaluated,
        next: impl FnOnce(&mut Self) -> Result<Evaluated, Error>,
    ) -> Result<Evaluated, Error> {
        if let End::Never = before.end {
            let reads = std::mem::take(&mut self.reads);
            next(self)?;
            self.reads = reads;
            return Ok(before);
        }
        let next = next(self)?;
        before.statements.extend(next.statements);
        before.end = next.end;
        Ok(before)
    }

    fn statement(&mut self, source: &syntax::Statement) -> Result<Evaluated, Error> {
        let (expr, end) = match source {
            syntax::Statement::Let(binding) => return self.binding(binding),
            syntax::Statement::Expression(expr) => (expr, None),
            syntax::Statement::Unit(expr) => (expr, Some(End::Unit)),
        };
        let evaluated = self.evaluated(expr, None)?;
        if let Some(end) = end {
            self.joined(expr.line, evaluated.ty(), end)?;
        }
        let end = match evaluated.end {
            End::Never => End::Never,
            End::Value(_) | End::Unit => End::Unit,
        };
        let is_let = |statement: &OpenStatement| matches!(statement, Statement::Let(_));
        let statements = if evaluated.statements.iter().any(is_let) {
            vec![Statement::Control(Control::Block(evaluated.into()))]
        } else {
            let value = match evaluated.end {
                End::Value(value) => Some(Statement::Evaluate(value)),
                End::Unit | End::Never => None,
            };
            evaluated.statements.into_iter().chain(value).collect()
        };
        Ok(Evaluated { statements, end })
    }

    fn binding(&mut self, source: &syntax::Let) -> Result<Evaluated, Error> {
        let line = source.name.line;
        let written = source.ty.as_ref();
        let written = written.map(|written| ty(&self.items.types, written));
        let written = written.transpose()?;
        let declared = written.map(|ty| self.unknowns.declared(line, &ty));
        let (init, ty) = match (&source.init, declared) {
            (Some(init), Some(ty)) => (Some(self.typed(init, ty)?), ty),
            (Some(init), None) => {
                let init = self.expr(init, None)?;
                let ty = init.ty;
                (Some(init), ty)
            }
            (None, Some(ty)) => (None, ty),
            (None, None) => (None, self.unknowns.open(line)),
        };
        let local = LocalId(self.locals.len());
        self.locals.push((source.name.text.clone(), ty));
        self.visible.push(local);
        Ok(Evaluated {
            statements: vec![Statement::Let(Let { local, init })],
            end: End::Unit,
        })
    }

    pub(super) fn joined(
        &mut self,
        line: usize,
        first: End<Inferred>,
        second: End<Inferred>,
    ) -> Result<End<Inferred>, Error> {
        match (first, second) {
            (End::Value(first), End::Value(second)) => {
                let ty = common(&self.unknowns, first, second);
                self.coerce(line, first, ty)?;
                self.coerce(line, second, ty)?;
                Ok(End::Value(ty))
            }
            (End::Never, end) | (end, End::Never) => Ok(end),
            (End::Unit, End::Unit) => Ok(End::Unit),
            (End::Value(_), End::Unit) | (End::Unit, End::Value(_)) => {
                let reason = Reason::Types;
                Err(Error { line, reason })
            }
        }
    }

    pub(super) fn returned(&mut self, line: usize, found: End<Inferred>) -> Result<(), Error> {
        match (found, self.result) {
            (End::Value(found), Some(expected)) => self.coerce(line, found, expected),
            (End::Unit, None) | (End::Never, _) => Ok(()),
            (End::Value(_), None) | (End::Unit, Some(_)) => {
                let reason = Reason::Types;
                Err(Error { line, reason })
            }
        }
    }

    fn place(&mut self, source: &syntax::Expr) -> Result<(Place<Inferred>, Inferred), Error> {
        let line = source.line;
        let reason = || Reason::Meaning {
            construct: "target of the operator",
            name: "=".to_string(),
        };
        let receivers = std::iter::successors(Some(source), |part| match &part.kind {
            syntax::Kind::Field { receiver, .. } => Some(receiver),
            _ => None,
        });
        let Some(syntax::Kind::Local(_)) = receivers.last().map(|root| &root.kind) else {
            let reason = reason();
            return Err(Error { line, reason });
        };
        let read_before = self.reads.len();
        let place = self.expr(source, None)?;
        self.reads.truncate(read_before);
        let ty = place.ty;
        let place = Place::new(place).ok_or_else(|| Error {
            line,
            reason: reason(),
        })?;
        Ok((place, ty))
    }

    pub(super) fn evaluated(
        &mut self,
        source: &syntax::Expr,
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let line = source.line;
        match &source.kind {
            syntax::Kind::If {
                condition,
                then,
                otherwise,
            } => {
                let bool = Inferred::Value(Value::Bool);
                let condition = Box::new(self.typed(condition, bool)?);
                let line = otherwise.value.as_ref().map_or(line, |value| value.line);
                let then = self.block(then, expected)?;
                let otherwise = self.block(otherwise, expected)?;
                let end = self.joined(line, then.ty(), otherwise.ty())?;
                let control = Control::If {
                    condition,
                    then: then.into(),
                    otherwise: otherwise.into(),
                };
                Ok(Evaluated::of(control, end))
            }
            syntax::Kind::Match { subject, arms } => self.matching(subject, arms, expected),
            syntax::Kind::Block(block) => self.block(block, expected),
            syntax::Kind::Call {
                function,
                arguments,
            } if let Some(signature) = self.items.functions.get(function.as_str())
                && signature.result.is_none() =>
            {
                let call = Statement::Call {
                    function: signature.name.clone(),
                    arguments: self.arguments(line, function, signature, arguments)?,
                };
                Ok(Evaluated {
                    statements: vec![call],
                    end: End::Unit,
                })
            }
            syntax::Kind::Return(value) => {
                let line = value.as_ref().map_or(line, |value| value.line);
                let mut returned = match value {
                    Some(value) => self.evaluated(value, self.result)?,
                    None => Evaluated::default(),
                };
                self.returned(line, returned.ty())?;
                let last = match returned.end {
                    End::Value(value) => Some(Statement::Return(Some(value))),
                    End::Unit => Some(Statement::Return(None)),
                    End::Never => None,
                };
                returned.statements.extend(last);
                let end = End::Never;
                Ok(Evaluated { end, ..returned })
            }
            syntax::Kind::Assign { place, value } => {
                let (place, ty) = self.place(place)?;
                let value = self.typed(value, ty)?;
                Ok(Evaluated {
                    statements: vec![Statement::Assign { place, value }],
                    end: End::Unit,
                })
            }
            syntax::Kind::Calculate {
                place,
                operator,
                value,
            } => {
                let (place, ty) = self.place(place)?;
                let (_, value) = self.calculated(line, "+=", (*operator, ty), value)?;
                let operator = *operator;
                Ok(Evaluated {
                    statements: vec![Statement::Calculate {
                        place,
                        operator,
                        value,
                    }],
                    end: End::Unit,
                })
            }
            _ => Ok(Evaluated {
                statements: Vec::new(),
                end: End::Value(self.expr(source, expected)?),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::primitive::Integer;
    use crate::program::{
        Block, Control, Expr, Function, Kind, Let, LocalId, Place, Statement, Storage, StoredField,
        Type, TypeId, Usage,
    };
    use crate::resolve::resolve;

    #[test]
    fn when_block_with_block_at_its_end_then_returns_both_as_one() {
        let source = "fn f(a: u8) -> u8 { let b = a; { let c = b; { c } } }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let read = |local| Expr {
            ty: Type::Integer(Integer::U8),
            kind: Kind::Local(LocalId(local)),
        };
        let binding = |local, init| {
            let local = LocalId(local);
            Statement::Let(Let {
                local,
                init: Some(init),
            })
        };
        let expected = Block {
            statements: vec![binding(1, read(0)), binding(2, read(1))],
            value: Some(Box::new(read(2))),
        };
        assert_eq!(program.functions[0].body, expected);
    }

    #[test]
    fn when_statement_with_block_then_returns_a_block_only_around_a_let() {
        let source = "fn g() {} fn f(a: u8) { { let b = a; } { g(); { g() } } }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let init = Expr {
            ty: Type::Integer(Integer::U8),
            kind: Kind::Local(LocalId(0)),
        };
        let local = LocalId(1);
        let block = Control::Block(Block {
            statements: vec![Statement::Let(Let {
                local,
                init: Some(init),
            })],
            value: None,
        });
        let call = || Statement::Call {
            function: ExportedName::from("g"),
            arguments: vec![],
        };
        let expected = Block {
            statements: vec![Statement::Control(block), call(), call()],
            value: None,
        };
        assert_eq!(program.functions[1].body, expected);
    }

    #[test]
    fn when_block_with_statements_after_return_then_returns_none_of_them() {
        let cases = [
            "return a; g(a); b",
            "{ return a } b",
            "return a; { let c = b; c }",
            "return { return a };",
            "return a; return b",
            "if true { return a } else { return a } b",
        ];
        for body in cases {
            let source = format!("fn g(a: u8) {{}} fn f(a: u8, b: u8) -> u8 {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let Function { body: found, .. } = &program.functions[1];
            assert_eq!((found.statements.len(), &found.value), (1, &None), "{body}");
        }
    }

    #[test]
    fn when_block_with_local_read_only_after_return_then_returns_it_as_never_read() {
        let source = "fn f(a: u8, b: u8) -> u8 { return a; b }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let locals = program.functions[0].locals.iter();
        let usages: Vec<&Usage> = locals.map(|local| &local.usage).collect();
        assert_eq!(usages, [&Usage::Read, &Usage::NeverRead]);
    }

    #[test]
    fn when_joined_with_branch_that_returns_then_returns_the_type_of_the_other() {
        let cases = [
            "if a { 1 } else { return true }",
            "if a { return true } else { 1 }",
            "match a { true => return false, false => 1 }",
            "match a { true => 1, false => { return a; } }",
        ];
        for value in cases {
            let source =
                format!("fn g(a: u8) {{}} fn f(a: bool) -> bool {{ let b = {value}; g(b); a }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let ty = &program.functions[1].locals[1].ty;
            assert_eq!(*ty, Type::Integer(Integer::U8), "{value}");
        }
    }

    #[test]
    fn when_returned_with_other_type_than_the_result_then_returns_its_line() {
        let cases = [
            "fn f() -> u8 { return\ntrue; }",
            "fn f(a: bool) -> u8 { if a {\nreturn; } 1 }",
            "fn f() {\nreturn 1u8; }",
        ];
        for source in cases {
            let line = 2;
            let reason = Reason::Types;
            let expected = Err(Error { line, reason });
            assert_eq!(resolve(&parse(source).unwrap()), expected, "{source}");
        }
    }

    #[test]
    fn when_evaluated_with_return_where_a_value_is_needed_then_returns_its_line() {
        for value in [
            "return a",
            "{ return a }",
            "if a == 1 { return 1 } else { return 2 }",
        ] {
            let source = format!("fn f(a: u8) -> u8 {{ a +\n {value} }}");
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "value of type",
                    name: "!".to_string(),
                },
            };
            assert_eq!(resolve(&parse(&source).unwrap()), Err(expected), "{value}");
        }
    }

    #[test]
    fn when_place_with_fields_then_returns_each_with_its_type() {
        let source = "struct A { b: B } struct B { c: u8 } fn f(a: A) { a.b.c = 1; }";
        let program = resolve(&parse(source).unwrap()).unwrap();
        let field = |name| StoredField {
            name: ExportedName::from(name),
            storage: Storage::Direct,
        };
        let expected = Place {
            local: LocalId(0),
            fields: vec![
                (field("b"), Type::Defined(TypeId(1))),
                (field("c"), Type::Integer(Integer::U8)),
            ],
        };
        let found = &program.functions[0].body.statements[..];
        let is_expected = matches!(found, [Statement::Assign { place, .. }] if *place == expected);
        assert!(is_expected, "{found:?}");
    }

    #[test]
    fn when_place_with_other_expression_then_returns_the_operator_with_its_line() {
        for place in ["g()", "*b", "1", "({ a }).c", "None"] {
            let source = format!(
                "struct S {{ c: u8 }} fn g() -> u8 {{ 1 }} fn f(a: S, b: &S) {{\n{place} = 1; }}"
            );
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "target of the operator",
                    name: "=".to_string(),
                },
            };
            assert_eq!(resolve(&parse(&source).unwrap()), Err(expected), "{place}");
        }
    }

    #[test]
    fn when_place_with_local_then_returns_it_as_never_read_without_another_use() {
        let cases = [
            ("a = b", [Usage::NeverRead, Usage::Read]),
            ("a = a", [Usage::Read, Usage::NeverRead]),
            ("a = 1; b = a", [Usage::Read, Usage::NeverRead]),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: u8, b: u8) {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let locals = program.functions[0].locals.iter();
            let usages = locals.map(|local| &local.usage);
            assert!(usages.eq(&expected), "{body}");
        }
    }

    #[test]
    fn when_binding_with_type_known_later_then_returns_it() {
        let cases = [
            "let a = 0; a = b;",
            "let a; a = b;",
            "let a; if b == 1 { a = 1 } else { a = b }",
            "let a; let c = Some(a); c = Some(b);",
            "let a: u8;",
        ];
        for body in cases {
            let source = format!("fn f(b: u8) {{ {body} }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let ty = &program.functions[0].locals[1].ty;
            assert_eq!(*ty, Type::Integer(Integer::U8), "{body}");
        }
    }

    #[test]
    fn when_evaluated_with_assignment_of_other_type_then_returns_the_line_of_the_value() {
        for statement in ["a =\n true", "a = 1 +\n true", "a = return", "a = a = 1"] {
            let source = format!("fn f(a: u8) {{ {statement}; }}");
            let error = resolve(&parse(&source).unwrap()).unwrap_err();
            let line = 1 + statement.matches('\n').count();
            assert_eq!(error.line, line, "{statement}");
        }
    }

    #[test]
    fn when_evaluated_with_compound_assignment_then_returns_the_type_of_both() {
        for body in [
            "let a = 1; a += b",
            "let a = 2; b *= a",
            "let a = 1; a -= a + b",
        ] {
            let source = format!("fn f(b: u8) {{ {body}; }}");
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let ty = &program.functions[0].locals[1].ty;
            assert_eq!(*ty, Type::Integer(Integer::U8), "{body}");
        }
    }

    #[test]
    fn when_evaluated_with_compound_assignment_of_other_type_then_returns_error() {
        let string = Reason::Meaning {
            construct: "operator on a string",
            name: "+=".to_string(),
        };
        let cases = [
            ("a: String", "a += \"b\"", string),
            ("a: String", "a -= \"b\"", Reason::Types),
            ("a: bool", "a += 1", Reason::Types),
            ("a: u8", "a += true", Reason::Types),
        ];
        for (parameter, statement, reason) in cases {
            let source = format!("fn f({parameter}) {{ {statement}; }}");
            let line = 1;
            let expected = Err(Error { line, reason });
            assert_eq!(resolve(&parse(&source).unwrap()), expected, "{statement}");
        }
    }

    #[test]
    fn when_evaluated_with_unit_where_a_value_is_needed_then_returns_its_line() {
        let cases = [
            "let a =\n g(); a",
            "let a =\n if true {}; a",
            "h(\n{ 1u8; })",
            "h(1) +\n match true { _ => {} }",
        ];
        for body in cases {
            let source = format!("fn g() {{}} fn h(a: u8) -> u8 {{ a }} fn f() -> u8 {{ {body} }}");
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "value of type",
                    name: "()".to_string(),
                },
            };
            assert_eq!(resolve(&parse(&source).unwrap()), Err(expected), "{body}");
        }
    }

    #[test]
    fn when_joined_with_unit_and_value_then_returns_the_line_of_the_second() {
        let cases = [
            "fn f(a: bool) -> u8 {\n if a { 1 } }",
            "fn f(a: bool) { if a {} else {\n 1u8 } }",
            "fn f(a: bool) { match a { true => {}\n false => 1u8 } }",
            "fn f(a: bool) { \n if a { 1u8 } else { 2 } a; }",
            "fn f() -> u8 { 1u8; }\n",
            "fn f() {\n 1u8 }",
        ];
        for source in cases {
            let line = 1 + source.matches("\n ").count();
            let reason = Reason::Types;
            let expected = Err(Error { line, reason });
            assert_eq!(resolve(&parse(source).unwrap()), expected, "{source}");
        }
    }
}
