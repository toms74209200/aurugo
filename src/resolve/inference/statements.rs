use crate::error::{Error, Reason};
use crate::program::{Block, Control, Expr, Kind, Let, LocalId, Statement};
use crate::resolve::inference::{Inference, OpenExpr, common};
use crate::resolve::ty;
use crate::resolve::unknowns::{Inferred, Unknown, Value};
use crate::syntax;

type OpenStatement = Statement<Inferred, Unknown>;

#[derive(Clone, Copy)]
pub(super) enum End<V> {
    Value(V),
    Unit,
}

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
        }
    }

    pub(super) fn ty(&self) -> End<Inferred> {
        match &self.end {
            End::Value(value) => End::Value(value.ty),
            End::Unit => End::Unit,
        }
    }
}

impl From<Evaluated> for Block<Inferred, Unknown> {
    fn from(evaluated: Evaluated) -> Self {
        let value = match evaluated.end {
            End::Value(value) => Some(Box::new(value)),
            End::Unit => None,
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
        let mut statements = Vec::new();
        for statement in &source.statements {
            statements.extend(self.statement(statement)?);
        }
        let end = match &source.value {
            None => End::Unit,
            Some(value) => {
                let last = self.evaluated(value, expected)?;
                statements.extend(last.statements);
                last.end
            }
        };
        self.visible.truncate(outside);
        Ok(Evaluated { statements, end })
    }

    fn statement(&mut self, source: &syntax::Statement) -> Result<Vec<OpenStatement>, Error> {
        let (expr, end) = match source {
            syntax::Statement::Let(binding) => return Ok(vec![self.binding(binding)?]),
            syntax::Statement::Expression(expr) => (expr, None),
            syntax::Statement::Unit(expr) => (expr, Some(End::Unit)),
        };
        let evaluated = self.evaluated(expr, None)?;
        if let Some(end) = end {
            self.joined(expr.line, evaluated.ty(), end)?;
        }
        let is_let = |statement: &OpenStatement| matches!(statement, Statement::Let(_));
        if evaluated.statements.iter().any(is_let) {
            let block = Control::Block(evaluated.into());
            return Ok(vec![Statement::Control(block)]);
        }
        let value = match evaluated.end {
            End::Value(value) => Some(Statement::Evaluate(value)),
            End::Unit => None,
        };
        Ok(evaluated.statements.into_iter().chain(value).collect())
    }

    fn binding(&mut self, source: &syntax::Let) -> Result<OpenStatement, Error> {
        let (init, ty) = match &source.ty {
            Some(written) => {
                let ty = ty(&self.items.types, written)?;
                let ty = self.unknowns.declared(source.name.line, &ty);
                (self.typed(&source.init, ty)?, ty)
            }
            None => {
                let init = self.expr(&source.init, None)?;
                let ty = init.ty;
                (init, ty)
            }
        };
        let local = LocalId(self.locals.len());
        self.locals.push((source.name.text.clone(), ty));
        self.visible.push(local);
        Ok(Statement::Let(Let { local, init }))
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
            (End::Unit, End::Unit) => Ok(End::Unit),
            (End::Value(_), End::Unit) | (End::Unit, End::Value(_)) => {
                let reason = Reason::Types;
                Err(Error { line, reason })
            }
        }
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
    use crate::program::{Block, Control, Expr, Kind, Let, LocalId, Statement, Type};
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
            Statement::Let(Let { local, init })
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
            statements: vec![Statement::Let(Let { local, init })],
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
