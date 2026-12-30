use std::collections::HashMap;

use crate::at_least_one::AtLeastOne;
use crate::collections::{changing, taking};
use crate::error::{Error, Reason};
use crate::method::Method;
use crate::names::ExportedName;
use crate::primitive::{
    Arithmetic, Bitwise, Counting, Direction, Division, Extent, Integer, Limit, PartOf, Range,
};
use crate::program::{
    Block, Call, Callee, Change, Control, Expr, Given, Kind, Lent, Let, Listed, LocalId, Lookup,
    LoopForm, LoopId, Parts, Pattern, Place, Reached, Root, Statement, Step, StoredField, Taking,
    Walk,
};
use crate::resolve::at_end::Asks;
use crate::resolve::constants::values::Initializer;
use crate::resolve::constants::{DeclaredConstant, Initialized};
use crate::resolve::flow::{Left, Point};
use crate::resolve::from_end::{FromEnd, Order};
use crate::resolve::inference::closures::Due;
use crate::resolve::inference::conditions::Tested;
use crate::resolve::inference::entries::{LentMap, Over, Turns};
use crate::resolve::inference::iterators::{Walked, walked};
use crate::resolve::inference::matching::{Matched, Whole, in_order};
use crate::resolve::inference::references::{OpenPlace, dereference};
use crate::resolve::inference::unsettled::Unsettled;
use crate::resolve::inference::{
    Body, ByPath, Inference, Itself, MethodOf, OpenExpr, OpenField, Written, common, positions,
};
use crate::resolve::names::{BlockNames, LibraryFunction};
use crate::resolve::unknowns::{
    Asking, Back, Fused, Inferred, Origin, Size, SlotOf, Unknown, Value, Way,
};
use crate::resolve::{CalledFunction, Types, written_tuple};
use crate::syntax;

pub(super) type OpenStatement = Statement<Inferred, Unknown>;

fn assigning(operator: Arithmetic) -> &'static str {
    match operator {
        Arithmetic::Add => "+=",
        Arithmetic::Subtract => "-=",
        Arithmetic::Multiply => "*=",
        Arithmetic::Divide(Division::Quotient) => "/=",
        Arithmetic::Divide(Division::Remainder) => "%=",
        Arithmetic::Bitwise(Bitwise::And) => "&=",
        Arithmetic::Bitwise(Bitwise::Or) => "|=",
        Arithmetic::Bitwise(Bitwise::ExclusiveOr) => "^=",
        Arithmetic::Shift(Direction::Left) => "<<=",
        Arithmetic::Shift(Direction::Right) => ">>=",
    }
}

pub(super) fn discarded(value: OpenExpr) -> OpenStatement {
    let ty = value.ty;
    match value.kind {
        Kind::Taking {
            place,
            taking: Taking::Library(Method::WithTwo(taking::WithTwo::Replaced, entry)),
        } => {
            let method = Method::WithTwo(changing::WithTwo::SetValue, entry);
            let change = Change::Library(method);
            Statement::Change { place, change }
        }
        Kind::Taking {
            place,
            taking: Taking::Library(Method::With(taking::With::Added, member)),
        } => {
            let change = Change::Library(Method::With(changing::With::AddMember, member));
            Statement::Change { place, change }
        }
        Kind::Taking {
            place,
            taking: Taking::Library(Method::With(taking::With::Entry | taking::With::Member, key)),
        } => {
            let change = Change::Library(Method::With(changing::With::DeleteKey, key));
            Statement::Change { place, change }
        }
        kind => match (ty, Expr { ty, kind }) {
            (Inferred::MutableReference(to), value) if value.lent_by_map().is_some() => {
                Statement::Evaluate(dereference(to, value))
            }
            (_, value) => Statement::Evaluate(value),
        },
    }
}

enum Target {
    Place(OpenPlace),
    Parts(Vec<(OpenField, Target)>),
}

struct Stored {
    local: LocalId,
    init: OpenExpr,
    target: Target,
}

impl Target {
    fn assigned(
        self,
        (local, ty): (LocalId, Inferred),
        path: &[(StoredField, Inferred)],
    ) -> Vec<(OpenPlace, OpenExpr)> {
        match self {
            Target::Place(place) => {
                let kind = Kind::Local(local);
                let value = path
                    .iter()
                    .fold(Expr { ty, kind }, |receiver, (field, ty)| Expr {
                        ty: *ty,
                        kind: Kind::Field {
                            receiver: Box::new(receiver),
                            field: field.clone(),
                        },
                    });
                vec![(place, value)]
            }
            Target::Parts(targets) => {
                let targets = targets.into_iter().flat_map(|(field, target)| {
                    let path = path.iter().cloned().chain([(field.stored, field.ty)]);
                    target.assigned((local, ty), &path.collect::<Vec<_>>())
                });
                targets.collect()
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) enum End<V> {
    Value(V),
    #[default]
    Unit,
    Never(Left),
}

enum Repeated {
    Endless {
        label: Option<String>,
        expected: Option<Inferred>,
        broken: Option<End<Inferred>>,
    },
    UntilDone {
        label: Option<String>,
    },
    Called,
}

pub(super) struct Enclosing {
    repeated: Repeated,
    pub(super) again: Point,
    pub(super) after: Point,
    pub(super) used_before: usize,
}

#[derive(Clone, Copy)]
struct Around {
    outside: usize,
    depth: usize,
    again: Point,
    after: Point,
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
            End::Never(left) => Evaluated {
                statements: vec![Statement::Leaving(control)],
                end: End::Never(left),
            },
        }
    }

    pub(super) fn in_block(self) -> Self {
        let is_let = |statement: &OpenStatement| {
            matches!(
                statement,
                Statement::Let(_) | Statement::Destructure { .. } | Statement::Unless { .. }
            )
        };
        if !self.statements.iter().any(is_let) {
            return self;
        }
        let end = match self.end {
            End::Never(left) => End::Never(left),
            End::Value(_) | End::Unit => End::Unit,
        };
        Evaluated {
            statements: vec![Statement::Control(Control::Block(self.into()))],
            end,
        }
    }

    pub(super) fn without_value(self) -> Self {
        let (value, end) = match self.end {
            End::Value(value) => (Some(discarded(value)), End::Unit),
            End::Unit => (None, End::Unit),
            End::Never(left) => (None, End::Never(left)),
        };
        Evaluated {
            statements: self.statements.into_iter().chain(value).collect(),
            end,
        }
    }

    fn leaving(self, leave: impl FnOnce(Option<OpenExpr>) -> OpenStatement, left: Left) -> Self {
        let last = match self.end {
            End::Value(value) => Some(leave(Some(value))),
            End::Unit => Some(leave(None)),
            End::Never(_) => None,
        };
        Evaluated {
            statements: self.statements.into_iter().chain(last).collect(),
            end: End::Never(left),
        }
    }

    pub(super) fn changed(&self) -> Option<&OpenPlace> {
        match (self.statements.last(), &self.end) {
            (
                _,
                End::Value(Expr {
                    kind: Kind::Taking { place, .. },
                    ..
                }),
            )
            | (
                Some(Statement::Change { place, .. } | Statement::Calculate { place, .. }),
                End::Unit,
            ) => Some(place),
            (_, End::Value(_) | End::Unit | End::Never(_)) => None,
        }
    }

    pub(super) fn ty(&self) -> End<Inferred> {
        match &self.end {
            End::Value(value) => End::Value(value.ty),
            End::Unit => End::Unit,
            End::Never(left) => End::Never(*left),
        }
    }
}

impl From<OpenStatement> for Evaluated {
    fn from(statement: OpenStatement) -> Self {
        Evaluated {
            statements: vec![statement],
            end: End::Unit,
        }
    }
}

impl From<Evaluated> for Block<Inferred, Unknown> {
    fn from(evaluated: Evaluated) -> Self {
        let value = match evaluated.end {
            End::Value(value) => Some(Box::new(value)),
            End::Unit | End::Never(_) => None,
        };
        Block {
            statements: evaluated.statements,
            value,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum First {
    Target,
    Value,
}

struct CountedRange<'a> {
    counting: Counting,
    start: &'a syntax::Expr,
    limit: Limit,
    end: &'a syntax::Expr,
}

fn counted_range(over: &syntax::Expr) -> Option<CountedRange<'_>> {
    let (counting, over) = if let syntax::Kind::Method {
        receiver,
        method,
        arguments,
    } = &over.kind
        && method.name.text == "rev"
        && arguments.is_empty()
    {
        (Counting::Down, &**receiver)
    } else {
        (Counting::Up, over)
    };
    let syntax::Kind::Range(Extent::Within(Range::To {
        start: Some(start),
        limit,
        end,
    })) = &over.kind
    else {
        return None;
    };
    Some(CountedRange {
        counting,
        start,
        limit: *limit,
        end,
    })
}

fn read_out(block: Evaluated) -> Evaluated {
    match block.end {
        End::Value(place)
            if block.statements.is_empty() && !matches!(place.reached(), Reached::Value) =>
        {
            let ty = place.ty;
            let kind = Kind::ReadOut(Box::new(place));
            Expr { ty, kind }.into()
        }
        _ => block,
    }
}

impl<'a> Inference<'a> {
    pub(super) fn bound(&mut self, pattern: Pattern<Inferred>, value: OpenExpr) -> OpenStatement {
        match pattern.whole() {
            Whole::Unnamed => discarded(value),
            Whole::Named(local) => Statement::Let(self.named(local, value)),
            Whole::TakenApart => Statement::Destructure { pattern, value },
        }
    }

    pub(super) fn named(&mut self, local: LocalId, value: OpenExpr) -> Let<Inferred, Unknown> {
        let Expr { ty, kind } = value;
        let init = Some(match kind {
            Kind::Dereference(operand) if self.is_mutable(self.locals[local.0].1) => {
                self.changes.push(Root::Behind(local));
                self.replaced_behind.insert(local);
                match operand.kind {
                    Kind::Local(local) => self.reborrowed(local, operand.ty),
                    _ => *operand,
                }
            }
            Kind::Dereference(operand) if self.unknowns.is_lent(self.locals[local.0].1) => *operand,
            kind => Expr { ty, kind },
        });
        Let { local, init }
    }

    pub(super) fn block(
        &mut self,
        source: &syntax::Block,
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let outside = self.visible.len();
        let blocks = self.blocks.len();
        if !source.uses.is_empty() || !source.constants.is_empty() {
            let Types { names, scope, .. } = self.types();
            let names = names.block(scope, &source.uses, outside)?;
            self.constants_of_block(names, &source.constants)?;
        }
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
        self.blocks.truncate(blocks);
        Ok(block)
    }

    fn constants_of_block(
        &mut self,
        names: BlockNames,
        written: &[syntax::Constant],
    ) -> Result<(), Error> {
        let module = self.types.scope.module;
        self.blocks.push(names.clone());
        let types = Types {
            scope: self.types().scope,
            ..self.items.types
        };
        let declared = written.iter().map(|written| {
            let name = ExportedName::of_constant(&written.name.text);
            DeclaredConstant::new(types, self.around_constants.before(&name), written)
        });
        let declared: Vec<DeclaredConstant> = declared.collect::<Result<_, _>>()?;
        self.blocks.pop();
        let constants = written.iter().zip(declared.iter().cloned());
        self.blocks.push(names.with_constants(module, constants));
        let initialized = written.iter().zip(&declared).map(|(written, declared)| {
            let body = Written {
                scope: self.types().scope,
                values: &self.values,
                name: &written.name,
                body: Body::Value(&written.value),
            };
            declared.initialized(self.items, Itself::Nothing, body)
        });
        let initialized: Vec<Initialized> = initialized.collect::<Result<_, _>>()?;
        let initializers = initialized.iter().map(|Initialized { initializer, .. }| {
            (&initializer.name, Initializer::Written(initializer))
        });
        self.values.evaluate(initializers.collect());
        for constant in initialized {
            self.held_by_constants.extend(&constant.held);
            self.constants.extend(constant.with(&self.values));
        }
        Ok(())
    }

    fn followed(
        &mut self,
        mut before: Evaluated,
        next: impl FnOnce(&mut Self) -> Result<Evaluated, Error>,
    ) -> Result<Evaluated, Error> {
        if let End::Never(_) = before.end {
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
        let evaluated = match self.modified_alone(expr)? {
            Some(modified) => modified,
            None => self.evaluated(expr, None)?,
        };
        if let End::Value(value) = &evaluated.end {
            self.not_lent_inside(expr.line, value)?;
        }
        if let Some(end) = end {
            self.joined(expr.line, evaluated.ty(), end)?;
        }
        Ok(evaluated.in_block().without_value())
    }

    fn binding(&mut self, source: &syntax::Let) -> Result<Evaluated, Error> {
        let line = source.pattern.line;
        let written = source.ty.as_ref();
        let declared = written.map(|written| self.written_type(written));
        let declared = declared.transpose()?;
        let outside = self.visible.len();
        let ty = match (&source.init, declared) {
            (Some(syntax::Init { value, otherwise }), declared) => {
                if let Some(otherwise) = otherwise {
                    let subject = self.subject_of(value, declared)?;
                    return self.unless(&source.pattern, subject, otherwise);
                }
                let line_of_value = value.line;
                let value = self.unsettled(value, declared)?;
                let ty = declared.unwrap_or(value.expr().ty);
                self.coerce(line_of_value, value.expr().ty, ty)?;
                return Ok(Evaluated {
                    statements: self.bound_to(&source.pattern, (value, ty), outside)?,
                    end: End::Unit,
                });
            }
            (None, Some(ty)) => ty,
            (None, None) => self.unknowns.open(line),
        };
        let pattern = self.alternative(&source.pattern, Matched::new(ty), outside)?;
        let statement = match pattern.whole() {
            Whole::Named(local) => {
                self.replaced_behind.insert(local);
                Statement::Let(Let { local, init: None })
            }
            Whole::Unnamed | Whole::TakenApart => {
                let construct = "pattern without a value after";
                let name = "let".to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
        };
        Ok(statement.into())
    }

    fn bound_to(
        &mut self,
        source: &syntax::Pattern,
        (value, ty): (Unsettled, Inferred),
        outside: usize,
    ) -> Result<Vec<OpenStatement>, Error> {
        let apart = match (&source.form, self.unknowns.found(ty)) {
            (syntax::PatternForm::Tuple(written), Inferred::Value(Value::Tuple(slots))) => {
                let parts = value.taken_apart();
                parts.map(|parts| (written, parts, slots))
            }
            _ => Err(Box::new(value)),
        };
        let (written, parts, slots) = match apart {
            Ok(apart) => apart,
            Err(value) => {
                let line = source.line;
                let (value, matched) = self.subject(line, *value, ty)?;
                let pattern = self.alternative(source, matched, outside)?;
                let value = self.opened_by(line, value, &pattern.bindings())?;
                return Ok(vec![self.bound(pattern, value)]);
            }
        };
        let positions: Vec<usize> = (0..=parts.more.len()).collect();
        let name = written_tuple(positions.len());
        let written = in_order(source.line, &name, &positions, written)?;
        let written: HashMap<_, _> = written.into_iter().collect();
        let parts = parts.into_iter().zip(slots.types()).zip(&positions);
        let parts = parts.map(|((value, ty), position)| match written.get(position) {
            None => Ok(vec![discarded(value.itself())]),
            Some(AtLeastOne { first, more }) if more.is_empty() => {
                self.bound_to(first, (value, ty), outside)
            }
            Some(alternatives) => {
                let matched = Matched::new(ty);
                let pattern = self.pattern(alternatives, matched, outside)?;
                Ok(vec![self.bound(pattern, value.itself())])
            }
        });
        let parts = parts.collect::<Result<Vec<_>, _>>()?;
        Ok(parts.into_iter().flatten().collect())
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
            (End::Never(_), end) | (end, End::Never(_)) => Ok(end),
            (End::Unit, End::Unit) => Ok(End::Unit),
            (End::Value(ty), End::Unit) | (End::Unit, End::Value(ty)) => {
                self.coerce(line, ty, Inferred::UNIT)?;
                Ok(End::Unit)
            }
        }
    }

    pub(super) fn returned(&mut self, line: usize, found: Evaluated) -> Result<Evaluated, Error> {
        self.due = match (self.due, found.ty()) {
            (Due::Undecided, End::Unit) => Due::Nothing,
            (Due::Undecided, End::Value(ty)) => Due::Value(ty),
            (due, _) => due,
        };
        let expected = match self.due {
            Due::Value(expected) => expected,
            Due::Nothing | Due::Undecided => {
                self.joined(line, found.ty(), End::Unit)?;
                return Ok(found.without_value());
            }
        };
        let found = match found.end {
            End::Unit => Expr {
                ty: Inferred::UNIT,
                kind: Kind::Done(found.in_block().statements),
            }
            .into(),
            End::Value(_) | End::Never(_) => found,
        };
        if let End::Value(value) = &found.end {
            self.leaving(line, value)?;
            self.coerce(line, value.ty, expected)?;
        }
        Ok(found)
    }

    fn looping(
        &mut self,
        line: usize,
        label: Option<&syntax::Name>,
        form: &syntax::LoopForm,
        body: &syntax::Block,
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let label = label.map(|label| label.text.clone());
        let around = self.around();
        let Around {
            outside,
            again,
            after,
            ..
        } = around;
        let used_before = self.uses.len();
        let enclosing = |repeated| Enclosing {
            repeated,
            again,
            after,
            used_before,
        };
        let turns = match form {
            syntax::LoopForm::Endless => {
                self.loops.push(enclosing(Repeated::Endless {
                    label,
                    expected,
                    broken: None,
                }));
                self.flow.goes_to(again);
                Turns::of(LoopForm::Endless, Vec::new())
            }
            syntax::LoopForm::While(conditions) => {
                self.loops.push(enclosing(Repeated::UntilDone { label }));
                self.flow.goes_to(again);
                let Tested { conditions, bound } = self.conditions(conditions, after)?;
                let form = match conditions {
                    Some(conditions) => LoopForm::While(Box::new(conditions)),
                    None => LoopForm::Endless,
                };
                Turns::of(form, bound)
            }
            syntax::LoopForm::For { pattern, over } if let Some(counted) = counted_range(over) => {
                let CountedRange {
                    counting,
                    start,
                    limit,
                    end,
                } = counted;
                let (_, [first, last]) = self.counted((start, limit, end))?;
                self.loops.push(enclosing(Repeated::UntilDone { label }));
                self.flow.goes_to(again);
                self.flow.may_go_to(after);
                let pattern = self.pattern(pattern, Matched::new(first.ty), outside)?;
                let (variable, taken_apart) = self.introduced(pattern, first.ty);
                let form = LoopForm::For {
                    variable,
                    counting,
                    start: Box::new(first),
                    limit,
                    end: Box::new(last),
                };
                Turns::of(form, taken_apart.into_iter().collect())
            }
            syntax::LoopForm::For { pattern, over } => {
                let items = self.in_turn(over)?;
                self.loops.push(enclosing(Repeated::UntilDone { label }));
                self.flow.goes_to(again);
                self.flow.may_go_to(after);
                match items {
                    Over::Map(map) => self.turns(over.line, map, pattern.borrowed())?,
                    Over::Items(items) => {
                        let (form, taken_apart) = self.over(over.line, items, pattern)?;
                        Turns::of(form, taken_apart)
                    }
                }
            }
        };
        let line = body.value.as_ref().map_or(line, |value| value.line);
        let body = self.block(body, None)?;
        self.turned(line, around, turns, body)
    }

    fn around(&mut self) -> Around {
        let [again, after] = [(); 2].map(|()| self.flow.point());
        Around {
            outside: self.visible.len(),
            depth: self.loops.len(),
            again,
            after,
        }
    }

    pub(super) fn for_each(
        &mut self,
        line: usize,
        map: LentMap,
        (pattern, body): (&syntax::Pattern, &syntax::Expr),
    ) -> Result<Evaluated, Error> {
        let around = self.around();
        let Around { again, after, .. } = around;
        self.loops.push(Enclosing {
            repeated: Repeated::Called,
            again,
            after,
            used_before: self.uses.len(),
        });
        self.flow.goes_to(again);
        self.flow.may_go_to(after);
        let turns = self.turns(line, map, AtLeastOne::only(pattern))?;
        let due = std::mem::replace(&mut self.due, Due::Nothing);
        let evaluated = self.evaluated(body, None)?;
        self.due = due;
        self.turned(body.line, around, turns, evaluated)
    }

    fn turned(
        &mut self,
        line: usize,
        Around {
            outside,
            depth,
            again,
            after,
        }: Around,
        Turns {
            before,
            form,
            taken_apart,
        }: Turns,
        body: Evaluated,
    ) -> Result<Evaluated, Error> {
        let left = self.flow.leaves_to(again);
        self.flow.goes_on_at(after);
        self.joined(line, body.ty(), End::Unit)?;
        if let LoopForm::Values { iterator, .. } = &form {
            self.uses.push(iterator.ty);
        }
        self.visible.truncate(outside);
        let (label, end) = match &self.loops[depth].repeated {
            Repeated::Endless { label, broken, .. } => {
                (label.clone(), broken.unwrap_or(End::Never(left)))
            }
            Repeated::UntilDone { label } => (label.clone(), End::Unit),
            Repeated::Called => (None, End::Unit),
        };
        self.loops.truncate(depth);
        let body = body.without_value().statements;
        let body = taken_apart.into_iter().chain(body).collect();
        let turned = Evaluated::of(Control::Loop { label, form, body }, end);
        Ok(Evaluated {
            statements: before.into_iter().chain(turned.statements).collect(),
            end: turned.end,
        })
    }

    fn over(
        &mut self,
        line: usize,
        items: OpenExpr,
        pattern: &AtLeastOne<syntax::Pattern>,
    ) -> Result<(LoopForm<Inferred, Unknown>, Vec<OpenStatement>), Error> {
        let items = self.iterable(line, items)?;
        let (_, Value::Iterator(item, running)) = self.unknowns.behind(items.ty) else {
            let (parts, taken_apart) = self.parts(line, items.ty, pattern)?;
            let items = Box::new(items);
            return Ok((LoopForm::Each { parts, items }, taken_apart));
        };
        let layers = self.unknowns.steps(items.ty).layers;
        let unasked = self.unasked(&layers, running);
        unasked.by((line, "for"), Asks::InSteps)?;
        let iterator = self.behind(items.into());
        let outside = self.visible.len();
        let ty = Some(Inferred::Value(Value::Open(item)));
        let slot = self.unknowns.slot(
            Origin {
                line,
                of: SlotOf::For,
            },
            ty,
        );
        let item = Inferred::Value(Value::Open(slot));
        let element = |inference: &mut Self| {
            let pattern = inference.pattern(pattern, Matched::new(item), outside)?;
            let (variable, taken_apart) = inference.introduced(pattern, item);
            Ok((variable, taken_apart.into_iter().collect()))
        };
        let (order, walk, items) = match walked(&self.unknowns, iterator, slot) {
            Walked::Listed(order, walk, items) => (order, walk, items),
            Walked::Entries(entry, items) => {
                let ([key, value], taken_apart) =
                    self.entry(SlotOf::BuiltIn("(..)"), entry, pattern, outside)?;
                let parts = Parts::Entry { key, value };
                return Ok((LoopForm::Each { parts, items }, taken_apart));
            }
            Walked::Values(iterator) => {
                let (variable, taken_apart) = element(self)?;
                return Ok((LoopForm::Values { variable, iterator }, taken_apart));
            }
        };
        let (listed, taken_apart) = match (walk, self.unknowns.found(item)) {
            (Walk::CharIndices | Walk::Enumerated(_), Inferred::Value(Value::Tuple(parts)))
                if let Ok(part) = parts.types().into_iter().collect::<Vec<_>>().try_into() =>
            {
                let of = SlotOf::Enumerate;
                let ([index, element], taken_apart) = self.entry(of, part, pattern, outside)?;
                (Listed::Indexed { index, element }, taken_apart)
            }
            (Walk::Elements(_) | Walk::Chars | Walk::CharIndices | Walk::Enumerated(_), _) => {
                let (element, taken_apart) = element(self)?;
                (Listed::Element(element), taken_apart)
            }
        };
        let form = match (walk, order) {
            (Walk::Elements(Given::ByPointer) | Walk::Enumerated(Given::ByPointer), order) => {
                LoopForm::Lent {
                    counting: match order {
                        Order::FromStart => Counting::Up,
                        Order::FromEnd => Counting::Down,
                    },
                    parts: listed,
                    items,
                }
            }
            (_, Order::FromStart) => LoopForm::Each {
                parts: Parts::Listed(listed),
                items,
            },
            (_, Order::FromEnd) => LoopForm::Backward {
                parts: listed,
                items,
            },
        };
        Ok((form, taken_apart))
    }

    fn parts(
        &mut self,
        line: usize,
        items: Inferred,
        pattern: &AtLeastOne<syntax::Pattern>,
    ) -> Result<(Parts, Vec<OpenStatement>), Error> {
        let outside = self.visible.len();
        let is_mutable = self.is_mutable(items);
        let (references, value) = self.unknowns.behind(items);
        let part = |slot| match references {
            0 => Inferred::Value(Value::Open(slot)),
            _ => Inferred::Reference(slot),
        };
        let mut variable = |alternatives, ty| {
            let pattern = self.pattern(alternatives, Matched::new(ty), outside)?;
            Ok(self.introduced(pattern, ty))
        };
        let name = match (value, references, pattern) {
            (Value::Vec(element) | Value::Slice(element), 0 | 1, pattern) => {
                let (local, taken_apart) = variable(pattern, part(element))?;
                let parts = Parts::Listed(Listed::Element(local));
                return Ok((parts, taken_apart.into_iter().collect()));
            }
            (Value::HashSet(member), 0 | 1, pattern) => {
                let (local, taken_apart) = variable(pattern, part(member))?;
                return Ok((Parts::Member(local), taken_apart.into_iter().collect()));
            }
            (Value::HashMap(..), ..) if is_mutable => "&mut HashMap",
            (Value::HashMap(key, value), 0 | 1, pattern) => {
                let entry = [key, value].map(part);
                let of = SlotOf::BuiltIn("(..)");
                let ([key, value], taken_apart) = self.entry(of, entry, pattern, outside)?;
                return Ok((Parts::Entry { key, value }, taken_apart));
            }
            (Value::Option(_), ..) => "Option",
            (Value::Result(..), ..) => "Result",
            _ => {
                let reason = Reason::Types;
                return Err(Error { line, reason });
            }
        };
        let construct = "loop over";
        let name = name.to_string();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    fn entry(
        &mut self,
        of: SlotOf<'a>,
        [key, value]: [Inferred; 2],
        pattern: &AtLeastOne<syntax::Pattern>,
        outside: usize,
    ) -> Result<([Option<LocalId>; 2], Vec<OpenStatement>), Error> {
        let AtLeastOne { first, more } = pattern;
        if let syntax::PatternForm::Tuple(parts) = &first.form
            && let [syntax::Listed::Field(first), syntax::Listed::Field(second)] = &parts[..]
            && more.is_empty()
        {
            let first = self.pattern(first, Matched::new(key), outside)?;
            let (key, first) = self.introduced(first, key);
            let second = self.pattern(second, Matched::new(value), outside)?;
            let (value, second) = self.introduced(second, value);
            let taken_apart = first.into_iter().chain(second);
            return Ok(([key, value], taken_apart.collect()));
        }
        let line = first.line;
        let ty = self.unknowns.pair(Origin { line, of }, [key, value]);
        let pattern = self.pattern(pattern, Matched::new(ty), outside)?;
        let locals = [key, value].map(|ty| (self.hidden(ty), ty));
        let read = locals.map(|(local, ty)| {
            self.reads.push(local);
            let kind = Kind::Local(local);
            Expr { ty, kind }
        });
        let [first, second] = read;
        let kind = Kind::Tuple(Box::new(AtLeastOne {
            first,
            more: vec![second],
        }));
        let entry = Expr { ty, kind };
        if let Whole::Unnamed = pattern.whole() {
            return Ok(([None, None], Vec::new()));
        }
        let statement = self.bound(pattern, entry);
        let parts = locals.map(|(local, _)| Some(local));
        Ok((parts, vec![statement]))
    }

    pub(super) fn hidden(&mut self, ty: Inferred) -> LocalId {
        let local = LocalId(self.locals.len());
        self.locals.push(("value".to_string(), ty));
        local
    }

    pub(super) fn introduced(
        &mut self,
        pattern: Pattern<Inferred>,
        ty: Inferred,
    ) -> (Option<LocalId>, Option<OpenStatement>) {
        match pattern.whole() {
            Whole::Unnamed => (None, None),
            Whole::Named(local)
                if self.unknowns.is_lent(ty) == self.unknowns.is_lent(self.locals[local.0].1) =>
            {
                if self.is_mutable(self.locals[local.0].1) {
                    self.changes.push(Root::Behind(local));
                    self.replaced_behind.insert(local);
                }
                (Some(local), None)
            }
            Whole::Named(_) | Whole::TakenApart => {
                let local = self.hidden(ty);
                self.reads.push(local);
                let value = self.behind(Unsettled::local(local, ty));
                (Some(local), Some(self.bound(pattern, value)))
            }
        }
    }

    fn target(
        &self,
        line: usize,
        keyword: &str,
        label: Option<&syntax::Name>,
    ) -> Result<(LoopId, Option<Inferred>), Error> {
        let loops = self.loops.iter().enumerate().rev();
        let mut written = loops.map_while(|(id, enclosing)| match &enclosing.repeated {
            Repeated::Endless {
                label, expected, ..
            } => Some((label, (LoopId(id), *expected))),
            Repeated::UntilDone { label } => Some((label, (LoopId(id), None))),
            Repeated::Called => None,
        });
        let target = match label {
            None => written.next(),
            Some(label) => written.find(|(of, _)| of.as_ref() == Some(&label.text)),
        };
        target.map(|(_, target)| target).ok_or_else(|| {
            let (construct, name) = match label {
                None => ("place of", keyword.to_string()),
                Some(label) => ("label", format!("'{}", label.text)),
            };
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        })
    }

    pub(super) fn changing(&mut self, place: &OpenPlace) {
        self.changes.push(place.root);
        if let (Root::Behind(local), false) = (place.root, place.is_in_box()) {
            self.replaced_behind.insert(local);
        }
    }

    fn reached(&self, target: OpenExpr) -> Option<OpenPlace> {
        let inside = |receiver, step| {
            let Place { root, mut steps } = self.reached_inside(receiver)?;
            steps.push(step);
            Some(Place { root, steps })
        };
        match target.kind {
            Kind::Local(local) => {
                let root = Root::Itself(local);
                let steps = Vec::new();
                Some(Place { root, steps })
            }
            Kind::Dereference(operand) if self.is_mutable(operand.ty) => match operand.kind {
                Kind::Local(local) => {
                    let root = Root::Behind(local);
                    let steps = Vec::new();
                    Some(Place { root, steps })
                }
                Kind::MutableBorrow(Lent::Place(place)) => Some(place),
                _ => None,
            },
            Kind::Unboxed(operand) => inside(*operand, Step::Unboxed(target.ty)),
            Kind::Field { receiver, field } => inside(*receiver, Step::Field(field, target.ty)),
            Kind::Lookup {
                lookup: Lookup::Element,
                receiver,
                sought,
            } => inside(*receiver, Step::Element(*sought)),
            Kind::Part {
                of: PartOf::Elements,
                receiver,
                cut,
            } => inside(*receiver, Step::Part(cut)),
            _ => None,
        }
    }

    fn reached_inside(&self, target: OpenExpr) -> Option<OpenPlace> {
        match self.unknowns.found(target.ty) {
            Inferred::Reference(_) => None,
            _ => self.reached(target),
        }
    }

    pub(super) fn changed(&mut self, target: OpenExpr) -> Option<OpenPlace> {
        let place = self.reached(target)?;
        self.changing(&place);
        Some(place)
    }

    pub(super) fn changed_inside(&mut self, target: OpenExpr) -> Option<OpenPlace> {
        let place = self.reached_inside(target)?;
        self.changing(&place);
        Some(place)
    }

    fn place(
        &mut self,
        source: &syntax::Expr,
        operator: &str,
    ) -> Result<(Vec<OpenStatement>, OpenPlace, Inferred), Error> {
        let line = source.line;
        let reason = || Reason::Meaning {
            construct: "target of the operator",
            name: operator.to_string(),
        };
        let read_before = self.reads.len();
        let local = match &source.kind {
            syntax::Kind::Local(name) => self.local(name),
            _ => None,
        };
        let place = match local {
            Some(local) => self.used(local),
            None => self.unsettled(source, None)?.itself(),
        };
        let (before, place) = self.rooted(line, place)?;
        let ty = place.ty;
        let place = self
            .changed(place)
            .filter(|place| !before.is_empty() || place.is_in_map() || source.is_inside_a_local());
        let place = place.ok_or_else(|| Error {
            line,
            reason: reason(),
        })?;
        self.assigned(&place, read_before);
        Ok((before, place, ty))
    }

    fn first_by(&self, types: [Inferred; 2]) -> First {
        match types.map(|ty| self.unknowns.found(ty)) {
            [Inferred::Value(Value::String), _]
            | [
                _,
                Inferred::Reference(_) | Inferred::Value(Value::Parameter(_)),
            ] => First::Target,
            _ => First::Value,
        }
    }

    fn first_of(&mut self, types: [Inferred; 2]) -> First {
        let foreseen = self.foreseen_first.get(self.first.len()).copied();
        let first = foreseen.unwrap_or_else(|| self.first_by(types));
        self.first.push((types, first));
        first
    }

    pub(super) fn first_known_later(&self) -> Option<Vec<First>> {
        let by_types = self.first.iter().map(|(types, _)| self.first_by(*types));
        let taken = self.first.iter().map(|(_, first)| *first);
        let is_as_taken = by_types.clone().eq(taken);
        (!is_as_taken).then(|| by_types.collect())
    }

    fn value_first(
        &mut self,
        before: Vec<OpenStatement>,
        value: OpenExpr,
    ) -> (Vec<OpenStatement>, OpenExpr) {
        if before.is_empty() {
            return (before, value);
        }
        let ty = value.ty;
        let (stored, kind) = self.stored(value);
        let statements = std::iter::once(stored).chain(before);
        (statements.collect(), Expr { ty, kind })
    }

    fn target_of(&mut self, source: &syntax::Expr) -> Result<(Target, Inferred), Error> {
        if let syntax::Kind::Range(Extent::Whole) = source.kind {
            let line = source.line;
            let construct = "rest in the target of an assignment";
            let name = "..".to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        let syntax::Kind::Tuple(parts) = &source.kind else {
            let (before, place, ty) = self.place(source, "=")?;
            if !before.is_empty() {
                let line = source.line;
                let construct = "target of the operator";
                let name = "=".to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
            return Ok((Target::Place(place), ty));
        };
        let parts = parts.borrowed().map(|part| self.target_of(part));
        let parts = parts.transposed()?;
        let types = parts.borrowed().map(|(_, ty)| Some(*ty));
        let slots = self.unknowns.tuple(source.line, types);
        let targets = parts.into_iter().map(|(target, _)| target);
        let fields = positions(slots).into_iter().zip(targets).collect();
        Ok((Target::Parts(fields), Inferred::Value(Value::Tuple(slots))))
    }

    fn destructured(&mut self, source: &syntax::Expr, ty: Inferred) -> Result<OpenExpr, Error> {
        let line = source.line;
        match &source.kind {
            syntax::Kind::Tuple(sources) => {
                let value = self.tuple(line, sources, Some(ty), Self::destructured)?;
                self.coerce(line, value.ty, ty)?;
                Ok(value)
            }
            syntax::Kind::Path { .. } | syntax::Kind::Method { .. } if self.expects_shared(ty) => {
                let value = self.expr(source, None)?;
                let value = self.as_expected(line, value, Some(ty))?;
                self.coerce(line, value.ty, ty)?;
                Ok(value)
            }
            _ => self.typed(source, ty),
        }
    }

    fn parted(&mut self, target: Target, init: OpenExpr) -> Vec<Stored> {
        let Expr { ty, kind } = init;
        match (target, kind) {
            (Target::Parts(targets), Kind::Tuple(parts)) => {
                let stored = targets.into_iter().zip(*parts);
                let stored = stored.flat_map(|((_, target), part)| self.parted(target, part));
                stored.collect()
            }
            (target, kind) => {
                let local = self.hidden(ty);
                self.reads.push(local);
                let init = Expr { ty, kind };
                vec![Stored {
                    local,
                    init,
                    target,
                }]
            }
        }
    }

    pub(super) fn assigned(&mut self, place: &OpenPlace, read_before: usize) {
        let mut steps = place.steps.iter();
        if let Root::Itself(_) = place.root
            && steps.all(|step| matches!(step, Step::Field(..)))
        {
            self.reads.truncate(read_before);
        }
    }

    pub(super) fn evaluated(
        &mut self,
        source: &syntax::Expr,
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let evaluated = self.evaluated_as_written(source, expected)?;
        Ok(Evaluated {
            statements: evaluated.statements,
            end: match evaluated.end {
                End::Value(value) => End::Value(self.as_expected(source.line, value, expected)?),
                end => end,
            },
        })
    }

    fn called_with(
        &mut self,
        line: usize,
        called: &syntax::Segment,
        (target, of): (CalledFunction<'a>, Option<Inferred>),
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let signature = target.signature();
        let (within, function) = self.invoked(line, called, (target, of))?;
        let name = called.name.text.as_str();
        let called = (signature, within);
        let arguments = self.arguments(line, name, called, arguments, expected)?;
        let callee = match target {
            CalledFunction::Function(called) if self.items.main == Some(called.id) => Callee::Main,
            _ => Callee::Function(function),
        };
        Ok(self.called(line, signature, within, Call { callee, arguments }))
    }

    fn called_by_path(
        &mut self,
        line: usize,
        called: &syntax::Segment,
        reached: ByPath<'a, '_>,
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        match reached {
            ByPath::Function(function) => {
                let target = (CalledFunction::Function(function), None);
                self.called_with(line, called, target, arguments, expected)
            }
            ByPath::Library(function) => match (function, arguments) {
                (LibraryFunction::Arguments, []) => {
                    let text = Inferred::Value(Value::String);
                    let asking = Asking {
                        from_end: FromEnd::Asked(Back::new(Size::Exact)),
                        fused: Fused::Never,
                        ..Way::Stepped.into()
                    };
                    let ty = self.unknowns.iterator(line, text, &[], asking);
                    let kind = Kind::Arguments;
                    Ok(Expr { ty, kind }.into())
                }
                (LibraryFunction::Exit, [status]) => {
                    let i32 = Value::Integer(Integer::I32);
                    let status = self.typed(status, Inferred::Value(i32))?;
                    let left = self.flow.stops();
                    Ok(Evaluated {
                        statements: vec![Statement::Exit(status)],
                        end: End::Never(left),
                    })
                }
                (LibraryFunction::Arguments | LibraryFunction::Exit, _) => {
                    let construct = "number of arguments for";
                    let name = called.name.text.clone();
                    let reason = Reason::Meaning { construct, name };
                    Err(Error { line, reason })
                }
            },
            ByPath::OfType(id, functions, of) => {
                let item = self.types().item(&of.name);
                let written = self.written((&item, &of.name), &of.arguments)?;
                let found = (functions, written);
                let associated = self.function_of_type(line, found, &called.name.text)?;
                let of = Value::Defined(id, self.instance(line, id, written));
                let of = Some(Inferred::Value(of));
                let method = match (
                    associated.method(),
                    associated.owner.belonging.implemented(),
                ) {
                    (None, _) => {
                        let target = (CalledFunction::Associated(associated), of);
                        return self.called_with(line, called, target, arguments, expected);
                    }
                    (Some(_), Some(id)) => MethodOf::Trait(id),
                    (Some(method), None) => MethodOf::Type(method),
                };
                self.method_by_path(line, called, (method, of), arguments, expected)
            }
            ByPath::OfParameter(id) => {
                let of = Some(Inferred::Value(Value::Parameter(id)));
                self.method_by_path(line, called, (MethodOf::Parameter, of), arguments, expected)
            }
            ByPath::OfTrait(id, written) => {
                let of = written.map(|written| self.written_type(written));
                let of = of.transpose()?;
                self.method_by_path(line, called, (MethodOf::Trait(id), of), arguments, expected)
            }
        }
    }

    fn evaluated_before<P>(
        &mut self,
        place: impl FnOnce(&mut Self) -> Result<P, Error>,
        value: impl FnOnce(&mut Self, &P) -> Result<OpenExpr, Error>,
    ) -> Result<(P, OpenExpr), Error> {
        let apart = self.flow.begins_apart();
        let place = place(self)?;
        let part = self.flow.ends_apart(apart);
        let value = value(self, &place)?;
        self.flow.goes_through(part);
        Ok((place, value))
    }

    fn evaluated_as_written(
        &mut self,
        source: &syntax::Expr,
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let line = source.line;
        match &source.kind {
            syntax::Kind::Unit => Ok(Evaluated::default()),
            syntax::Kind::If {
                conditions,
                then,
                otherwise,
            } => {
                let line = otherwise.value.as_ref().map_or(line, |value| value.line);
                self.branches(line, conditions, [then, otherwise], expected)
            }
            syntax::Kind::Method {
                receiver,
                method,
                arguments,
            } => self.method(receiver, method, arguments, expected),
            syntax::Kind::Match { subject, arms } => self.matching(line, subject, arms, expected),
            syntax::Kind::Block(block) => self.block(block, expected).map(read_out),
            syntax::Kind::Path { path, fields }
                if let Some((id, arguments)) = self.called_local(path, fields) =>
            {
                let callee = self.read(line, id);
                self.called_value(line, &path.last.name.text, callee, arguments)
            }
            syntax::Kind::Call { callee, arguments } => {
                let local = match &callee.kind {
                    syntax::Kind::Local(name) => self.local(name),
                    _ => None,
                };
                let callee = match local {
                    Some(id) => self.read(line, id),
                    None => self.expr(callee, None)?,
                };
                self.called_value(line, "closure", callee, arguments)
            }
            syntax::Kind::Path { path, fields }
                if let Some((reached, arguments)) = self.called_function(path, fields) =>
            {
                self.called_by_path(line, &path.last, reached, arguments, expected)
            }
            syntax::Kind::Return(value) => {
                let line = value.as_ref().map_or(line, |value| value.line);
                let returned = match value {
                    Some(value) => self.evaluated(value, self.due.value())?,
                    None => Evaluated::default(),
                };
                let returned = self.returned(line, returned)?;
                let mut turns = self.loops.iter();
                Ok(
                    match turns.rposition(|turn| matches!(turn.repeated, Repeated::Called)) {
                        Some(turn) => {
                            let left = self.flow.leaves_to(self.loops[turn].again);
                            returned.leaving(|_| Statement::Continue(LoopId(turn)), left)
                        }
                        None => {
                            let left = self.flow.returns();
                            returned.leaving(Statement::Return, left)
                        }
                    },
                )
            }
            syntax::Kind::Assign { place, value } if let syntax::Kind::Tuple(_) = place.kind => {
                let ((target, _), value) = self.evaluated_before(
                    |inference| inference.target_of(place),
                    |inference, (_, ty)| inference.destructured(value, *ty),
                )?;
                let stored = self.parted(target, value).into_iter();
                let stored = stored.map(
                    |Stored {
                         local,
                         init,
                         target,
                     }| {
                        let assigned = target.assigned((local, init.ty), &[]);
                        let init = Some(init);
                        (Statement::Let(Let { local, init }), assigned)
                    },
                );
                let (before, assigned): (Vec<_>, Vec<_>) = stored.unzip();
                let assigned: Vec<_> = assigned.into_iter().flatten().collect();
                for (place, _) in &assigned {
                    self.replaced(place);
                }
                let assigned = assigned.into_iter();
                let assigned = assigned.map(|(place, value)| Statement::Assign { place, value });
                Ok(Evaluated {
                    statements: before.into_iter().chain(assigned).collect(),
                    end: End::Unit,
                })
            }
            syntax::Kind::Assign { place, value } => {
                let ((before, place, _), value) = self.evaluated_before(
                    |inference| inference.place(place, "="),
                    |inference, (.., ty)| inference.typed(value, *ty),
                )?;
                self.reassigned(line, &place, &value)?;
                self.replaced(&place);
                let (statements, value) = self.value_first(before, value);
                let assign = Statement::Assign { place, value };
                Ok(Evaluated {
                    statements: statements.into_iter().chain([assign]).collect(),
                    end: End::Unit,
                })
            }
            syntax::Kind::Calculate {
                place,
                operator,
                value,
            } => {
                let written = assigning(*operator);
                let apart = self.flow.begins_apart();
                let (before, place, ty) = self.place(place, written)?;
                let of_place = self.flow.ends_apart(apart);
                let line_of_value = value.line;
                let changes_before = self.changes.len();
                let apart = self.flow.begins_apart();
                let (_, value) = self.calculated(line, written, (*operator, ty), value)?;
                let of_value = self.flow.ends_apart(apart);
                let first = self.first_of([ty, value.ty]);
                let in_order = match first {
                    First::Target => [of_place, of_value],
                    First::Value => [of_value, of_place],
                };
                for part in in_order {
                    self.flow.goes_through(part);
                }
                let (statements, value) = match first {
                    First::Target => {
                        if let Root::Behind(local) = place.root {
                            let construct = "value that replaces the reference";
                            self.still_behind((line_of_value, construct), local, changes_before)?;
                        }
                        (before, value)
                    }
                    First::Value => self.value_first(before, value),
                };
                self.changes.push(place.root);
                let operator = *operator;
                let calculate = Statement::Calculate {
                    place,
                    ty,
                    operator,
                    value,
                };
                Ok(Evaluated {
                    statements: statements.into_iter().chain([calculate]).collect(),
                    end: End::Unit,
                })
            }
            syntax::Kind::Loop { label, form, body } => {
                self.looping(line, label.as_ref(), form, body, expected)
            }
            syntax::Kind::Break { label, value } => {
                let (target, expected) = self.target(line, "break", label.as_ref())?;
                let broken = match value {
                    Some(value) => self.evaluated(value, expected)?,
                    None => Evaluated::default(),
                };
                let line = value.as_ref().map_or(line, |value| value.line);
                if let End::Value(value) = &broken.end {
                    self.leaving(line, value)?;
                }
                let end = match self.loops[target.0].repeated {
                    Repeated::Endless { broken: None, .. } => broken.ty(),
                    Repeated::Endless {
                        broken: Some(end), ..
                    } => self.joined(line, end, broken.ty())?,
                    Repeated::UntilDone { .. } | Repeated::Called => {
                        self.joined(line, End::Unit, broken.ty())?
                    }
                };
                if let Repeated::Endless { broken, .. } = &mut self.loops[target.0].repeated {
                    *broken = Some(end);
                }
                let left = self.flow.leaves_to(self.loops[target.0].after);
                Ok(broken.leaving(|value| Statement::Break { target, value }, left))
            }
            syntax::Kind::Macro(syntax::Macro::Print {
                stream,
                ending,
                message,
            }) => {
                let message = self.message(message)?;
                let (stream, ending) = (*stream, *ending);
                let print = Statement::Print {
                    stream,
                    ending,
                    message,
                };
                Ok(print.into())
            }
            syntax::Kind::Macro(syntax::Macro::Panic(message)) => {
                let message = self.message(message)?;
                let left = self.flow.stops();
                Ok(Evaluated {
                    statements: vec![Statement::Panic(message)],
                    end: End::Never(left),
                })
            }
            syntax::Kind::Continue { label } => {
                let (target, _) = self.target(line, "continue", label.as_ref())?;
                let left = self.flow.leaves_to(self.loops[target.0].again);
                Ok(Evaluated {
                    statements: vec![Statement::Continue(target)],
                    end: End::Never(left),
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
    use crate::at_least_one::AtLeastOne;
    use crate::collections::changing;
    use crate::error::{Error, Reason};
    use crate::method::Method;
    use crate::names::ExportedName;
    use crate::parse::parse;
    use crate::primitive::{Counting, Integer, Limit};
    use crate::program::Invoked;
    use crate::program::{
        Block, Call, Callee, Change, Control, Expr, Function, Kind, Let, LocalId, LoopForm, LoopId,
        Place, Root, Statement, Step, Storage, StoredField, Type, TypeId, Usage,
    };
    use crate::resolve::resolve;
    use std::rc::Rc;

    #[test]
    fn when_block_with_block_at_its_end_then_returns_both_as_one() {
        let source = "fn f(a: u8) -> u8 { let b = a; { let c = b; { c } } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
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
            value: Some(Box::new(Expr {
                ty: Type::Integer(Integer::U8),
                kind: Kind::ReadOut(Box::new(read(2))),
            })),
        };
        assert_eq!(program.functions[0].body, expected);
    }

    #[test]
    fn when_statement_with_block_then_returns_a_block_only_around_a_let() {
        let source = "fn g() {} fn f(a: u8) { { let b = a; } { g(); { g() } } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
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
        let call = || {
            Statement::Call(Call {
                callee: Callee::Function(Invoked::Plain(ExportedName::from("g"))),
                arguments: vec![],
            })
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
            "{ let c = a; return c } b",
        ];
        for body in cases {
            let source = format!("fn g(a: u8) {{}} fn f(a: u8, b: u8) -> u8 {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let Function { body: found, .. } = &program.functions[1];
            assert_eq!((found.statements.len(), &found.value), (1, &None), "{body}");
        }
    }

    #[test]
    fn when_block_with_local_read_only_after_return_then_returns_it_as_never_read() {
        let source = "fn f(a: u8, b: u8) -> u8 { return a; b }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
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
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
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
            assert_eq!(
                resolve(&parse(0, source).unwrap().items.into()),
                expected,
                "{source}"
            );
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
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{value}"
            );
        }
    }

    #[test]
    fn when_called_by_path_with_exit_then_returns_nothing_after_it() {
        let cases = [
            ("use std::process::exit;", "exit(a)"),
            ("use std::process;", "process::exit(a)"),
            ("use std::process::exit as leave;", "leave(a)"),
            ("", "std::process::exit(a)"),
            ("", "{ use std::process::exit; exit(a) }"),
            ("fn exit() {}", "std::process::exit(a); exit()"),
        ];
        for (used, body) in cases {
            let source = format!("{used} fn f(a: i32) -> bool {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let kind = Kind::Local(LocalId(0));
            let ty = Type::Integer(Integer::I32);
            let functions = &program.functions;
            let expected = Block {
                statements: vec![Statement::Exit(Expr { ty, kind })],
                value: None,
            };
            assert_eq!(
                functions[functions.len() - 1].body,
                expected,
                "{used} {body}"
            );
        }
    }

    #[test]
    fn when_called_by_path_with_wrong_arguments_for_the_library_then_returns_its_line() {
        let number = |name: &str| Reason::Meaning {
            construct: "number of arguments for",
            name: name.to_string(),
        };
        let cases = [
            ("std::process::exit()", 1, number("exit")),
            ("std::process::exit(1, 2)", 1, number("exit")),
            ("std::process::exit(\ntrue)", 2, Reason::Types),
            ("std::env::args(1)", 1, number("args")),
            (
                "std::env::exit(1)",
                1,
                Reason::Meaning {
                    construct: "path",
                    name: "std::env::exit".to_string(),
                },
            ),
        ];
        for (call, line, reason) in cases {
            let source = format!("fn f() {{ {call}; }}");
            let error = resolve(&parse(0, &source).unwrap().items.into()).unwrap_err();
            assert_eq!(error, Error { line, reason }, "{call}");
        }
    }

    #[test]
    fn when_place_with_fields_then_returns_each_with_its_type() {
        let source = "struct A { b: B } struct B { c: u8 } fn f(a: A) { a.b.c = 1; }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let field = |name| StoredField {
            name: ExportedName::from(name),
            storage: Storage::Direct,
        };
        let expected = Place {
            root: Root::Itself(LocalId(0)),
            steps: vec![
                Step::Field(field("b"), Type::Defined(TypeId(1), Vec::new())),
                Step::Field(field("c"), Type::Integer(Integer::U8)),
            ],
        };
        let found = &program.functions[0].body.statements[..];
        let is_expected = matches!(found, [Statement::Assign { place, .. }] if *place == expected);
        assert!(is_expected, "{found:?}");
    }

    #[test]
    fn when_assigned_with_tuple_of_places_then_returns_their_types_for_the_value() {
        let source =
            "fn f(mut a: u8, mut b: (i64, char)) { let c = 1; (a, (b.0, b.1)) = (c, (2, 'd')); }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let locals = program.functions[0].locals[2..].iter();
        let found: Vec<Type> = locals.map(|local| local.ty.clone()).collect();
        let expected = [
            Type::Integer(Integer::U8),
            Type::Integer(Integer::U8),
            Type::Integer(Integer::I64),
            Type::Char,
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn when_place_with_other_expression_then_returns_the_operator_with_its_line() {
        for place in ["g()", "*b", "1", "({ a }).c", "None", "(a.c, *b)"] {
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
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{place}"
            );
        }
    }

    #[test]
    fn when_target_of_with_a_rest_then_returns_its_line() {
        for place in ["(a,\n..)", "(\n.., a)", "(a, (\n..))"] {
            let source = format!("fn f(mut a: u8) {{ {place} = (1, (2, 3)); }}");
            let construct = "rest in the target of an assignment";
            let name = "..".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{place}");
        }
    }

    #[test]
    fn when_evaluated_with_a_value_that_replaces_a_reference_then_returns_its_line_if_it_is_later()
    {
        let cases = [
            ("*s +=\n{ s = t; \"a\" };", Some("s")),
            ("*s +=\n&{ s = t; String::new() };", Some("s")),
            (
                "let mut p = String::new(); *s +=\n{ s = t; &mut p };",
                Some("s"),
            ),
            ("*n +=\n&{ n = o; 1 };", Some("n")),
            ("*n <<=\n&{ n = o; 1 };", Some("n")),
            ("v[0] -=\n&{ v = w; 1 };", Some("v")),
            (
                "let mut q = Vec::new(); *n +=\n{ n = o; q[0] }; q.push(&1);",
                Some("n"),
            ),
            ("*x +=\n{ x = y; z };", Some("x")),
            ("*n +=\n{ n = o; 1 };", None),
            ("v[0] -=\n{ v = w; 1 };", None),
            (
                "let mut q = Vec::new(); *n +=\n{ n = o; q[0] }; q.push(1);",
                None,
            ),
            ("*n +=\n&{ s = t; 1 };", None),
            ("let mut a = 1; a +=\n&{ n = o; 1 };", None),
        ];
        for (body, name) in cases {
            let source = format!(
                "fn f<'a, T: std::ops::AddAssign>(mut x: &'a mut T, y: &'a mut T, z: T, mut s: &'a mut String, t: &'a mut String, mut n: &'a mut u8, o: &'a mut u8, mut v: &'a mut Vec<u8>, w: &'a mut Vec<u8>) {{ {body} }}"
            );
            let expected = name.map(|name| {
                let construct = "value that replaces the reference";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_evaluated_with_a_value_whose_type_is_known_later_then_returns_it_as_if_known_before() {
        let cases = [
            ("let mut q: Vec<u8>", "*g(a) += q[0]; q.push(1);"),
            ("let mut q: Vec<&u8>", "*g(a) += q[0]; q.push(&1);"),
            ("let mut q: Vec<&str>", "*h(s) += q[0]; q.push(\"a\");"),
            ("let mut q: Vec<T>", "*k(x) += q[0]; q.push(z);"),
            ("let mut q: Vec<&u8>", "a[0] += q[0]; q.push(&1);"),
            (
                "let mut q: Vec<&u8>",
                "*g(a) += { n = o; q[0] }; q.push(&1);",
            ),
            (
                "let mut q: Vec<&u8>",
                "*g(a) += 1; *g(a) += q[0]; *g(a) += &1; *g(a) += 2; q.push(&1);",
            ),
            (
                "let mut q: Vec<u8>",
                "*g(a) += q[0]; let mut r = Vec::new(); *g(a) += r[0]; r.push(&2); q.push(1);",
            ),
            (
                "let mut q: Vec<&u8>",
                "let mut i = w.iter().flat_map(d).take(2); for _ in 0..2 { i.next(); } i = w.iter().flat_map(d).take(r); i.next(); *g(a) += q[0]; q.push(&1);",
            ),
        ];
        for (written, rest) in cases {
            let resolved = |declared: &str| {
                let source = format!(
                    "fn g(a: &mut Vec<u8>) -> &mut u8 {{ &mut a[0] }} fn h(s: &mut String) -> &mut String {{ s }} fn k<T>(x: &mut T) -> &mut T {{ x }} fn d(b: &u8) -> Vec<u8> {{ vec![*b] }}
                    fn f<'a, T: Copy + std::ops::AddAssign>(a: &mut Vec<u8>, s: &mut String, x: &mut T, z: T, mut n: &'a mut u8, o: &'a mut u8, w: &[u8], r: usize) {{ {declared} = Vec::new(); {rest} }}"
                );
                resolve(&parse(0, &source).unwrap().items.into())
            };
            let known_later = resolved("let mut q");
            assert!(known_later.is_ok(), "{rest}: {known_later:?}");
            assert_eq!(known_later, resolved(written), "{rest}");
        }
    }

    #[test]
    fn when_place_with_each_operator_then_returns_error_with_the_one_written() {
        for operator in [
            "=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>=",
        ] {
            let source = format!("fn g() -> u8 {{ 1 }} fn f() {{\ng() {operator} 1; }}");
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "target of the operator",
                    name: operator.to_string(),
                },
            };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{operator}"
            );
        }
    }

    #[test]
    fn when_evaluated_with_break_of_other_type_then_returns_the_line_of_its_value() {
        let source = "fn f() { let a = loop { if true { break 1u8 } break\ntrue }; }";
        let line = 2;
        let reason = Reason::Types;
        let expected = Err(Error { line, reason });
        assert_eq!(resolve(&parse(0, source).unwrap().items.into()), expected);
    }

    #[test]
    fn when_place_with_local_then_returns_it_as_only_changed_without_another_use() {
        let cases = [
            ("a = b", [Usage::OnlyChanged, Usage::Read]),
            ("a = a", [Usage::Read, Usage::NeverRead]),
            ("a = 1; b = a", [Usage::Read, Usage::OnlyChanged]),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: u8, b: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let locals = program.functions[0].locals.iter();
            let usages = locals.map(|local| &local.usage);
            assert!(usages.eq(&expected), "{body}");
        }
    }

    #[test]
    fn when_introduced_with_name_of_unit_struct_then_returns_no_local_named_after_it() {
        let cases = [
            "fn f(\nS: S) {}",
            "fn f(a: S) { let\nS = a; }",
            "fn f(a: Vec<S>) { for\nS in a {} }",
            "fn f(a: HashMap<S, u8>) { for (\nS, b) in a {} }",
            "fn f(a: HashSet<S>) { for\nS in a {} }",
            "fn f(a: HashMap<u8, S>) { for (b,\nS) in a {} }",
        ];
        for function in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; #[derive(PartialEq, Eq, Hash)] struct S; {function}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let locals = &program.functions[0].locals;
            assert!(locals.iter().all(|local| local.name != "S"), "{function}");
        }
    }

    #[test]
    fn when_introduced_with_pattern_of_another_type_then_returns_its_line() {
        let cases = [
            "fn f(\nS: u8) {}",
            "fn f() { let\nS = 1; }",
            "fn f() { for\nS in 0..1 {} }",
            "fn f(a: Vec<u8>) { for\nS in a {} }",
            "fn f(a: HashMap<u8, u8>) { for (b,\nS) in a {} }",
            "fn f(a: HashSet<u8>) { for\nS in a {} }",
        ];
        for function in cases {
            let source =
                format!("use std::collections::{{HashMap, HashSet}}; struct S; {function}");
            let line = 2;
            let reason = Reason::Types;
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(Error { line, reason }),
                "{function}"
            );
        }
    }

    #[test]
    fn when_introduced_with_mut_then_returns_the_same_as_without() {
        let source = "struct S { c: u8 } fn f(mut a: u8, d: &S) -> u8 {
            let mut b: u8 = a; for mut e in 0..a { b += e; } let S { mut c } = S { c: b }; c
        }";
        let [with, without] = [source, &source.replace("mut ", "")]
            .map(|source| resolve(&parse(0, source).unwrap().items.into()));
        assert!(with.is_ok());
        assert_eq!(with, without);
    }

    #[test]
    fn when_introduced_with_parts_then_returns_them_at_the_start_of_the_body() {
        let cases = [
            ("fn f(S(a): S) -> u8 { a }", "value", 1),
            ("fn f(S(_): S) -> u8 { 1 }", "value", 0),
            ("fn f(a @ S(b): S) -> S { a }", "value", 1),
            ("fn f(mut a: S) -> S { a }", "a", 0),
            ("fn f(&(a): &u8) -> u8 { a }", "a", 0),
        ];
        for (function, name, statements) in cases {
            let source = format!("struct S(u8); {function}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[0];
            let parameters = found.parameters.iter();
            let names = parameters.map(|local| &found.locals[local.0].name[..]);
            assert!(names.eq([name]), "{function}");
            assert_eq!(found.body.statements.len(), statements, "{function}");
        }
    }

    #[test]
    fn when_binding_with_pattern_then_returns_the_statement_for_it() {
        let cases = [
            ("let a = b;", Some("Let")),
            ("let _ = g();", Some("Evaluate")),
            ("let S(..) = g();", Some("Evaluate")),
            ("let S(a) = g();", Some("Destructure")),
            ("let S(a);", None),
        ];
        for (statement, expected) in cases {
            let source =
                format!("struct S(u8); fn g() -> S {{ S(1) }} fn f(b: u8) {{\n{statement} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            let found = program.map(|program| {
                let statement = format!("{:?}", program.functions[1].body.statements[0]);
                let end_of_name = statement.find(|c: char| !c.is_alphabetic());
                statement[..end_of_name.unwrap()].to_string()
            });
            let expected = expected.map(str::to_string).ok_or_else(|| Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "pattern without a value after",
                    name: "let".to_string(),
                },
            });
            assert_eq!(found, expected, "{statement}");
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
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let ty = &program.functions[0].locals[1].ty;
            assert_eq!(*ty, Type::Integer(Integer::U8), "{body}");
        }
    }

    #[test]
    fn when_evaluated_with_assignment_of_other_type_then_returns_the_line_of_the_value() {
        for statement in ["a =\n true", "a = 1 +\n true", "a = return", "a = a = 1"] {
            let source = format!("fn f(a: u8) {{ {statement}; }}");
            let error = resolve(&parse(0, &source).unwrap().items.into()).unwrap_err();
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
            "let a = 1; a |= b & 1",
        ] {
            let source = format!("fn f(b: u8) {{ {body}; }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let ty = &program.functions[0].locals[1].ty;
            assert_eq!(*ty, Type::Integer(Integer::U8), "{body}");
        }
    }

    #[test]
    fn when_evaluated_with_text_after_a_string_then_returns_the_same_as_push_str() {
        let cases = [
            ("a += \"b\"", "a.push_str(\"b\")"),
            ("a += &a.clone()", "a.push_str(&a.clone())"),
            ("s.t += &a", "s.t.push_str(&a)"),
            ("v[0] += b", "v[0].push_str(b)"),
        ];
        for (operator, method) in cases {
            let [operator, method] = [operator, method].map(|body| {
                let source = format!(
                    "struct S {{ t: String }} fn f(a: String, b: &str, s: S, v: Vec<String>) {{ {body} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
                program.functions.into_iter().next().unwrap().body
            });
            assert_eq!(operator, method);
        }
    }

    #[test]
    fn when_evaluated_with_compound_assignment_of_other_type_then_returns_error() {
        let cases = [
            ("a: String", "a += 1", Reason::Types),
            ("a: String", "a += a", Reason::Types),
            ("a: String", "a -= \"b\"", Reason::Types),
            ("a: bool", "a += 1", Reason::Types),
            ("a: u8", "a += true", Reason::Types),
            ("a: u8", "a &= true", Reason::Types),
            ("a: u8", "a <<= true", Reason::Types),
            ("a: bool", "a >>= 1", Reason::Types),
            ("a: bool", "a |= 1", Reason::Types),
            ("a: String", "a ^= a", Reason::Types),
        ];
        for (parameter, statement, reason) in cases {
            let source = format!("fn f({parameter}) {{ {statement}; }}");
            let line = 1;
            let expected = Err(Error { line, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{statement}"
            );
        }
    }

    #[test]
    fn when_evaluated_with_loop_then_returns_the_type_of_its_breaks() {
        let cases = [
            "loop { break 1 }",
            "loop { if a == 1 { break 2 } break a }",
            "loop { while true { break } break 1 }",
            "'c: loop { loop { break 'c 1 } }",
            "loop { return true; break 1 }",
            "loop { break { if a == 1 { break 2; } a } }",
            "loop { break { if a == 1 { break a; } return true } }",
            "'c: loop { loop { break { if a == 1 { break 'c 1; } } } }",
        ];
        for value in cases {
            let source =
                format!("fn g(a: u8) {{}} fn f(a: u8) -> bool {{ let b = {value}; g(b); true }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let ty = &program.functions[1].locals[1].ty;
            assert_eq!(*ty, Type::Integer(Integer::U8), "{value}");
        }
    }

    #[test]
    fn when_evaluated_with_loop_without_break_then_returns_nothing_after_it() {
        for (body, count) in [
            ("loop {} a", 1),
            ("loop { loop { break } } a", 1),
            ("while true {} return a", 2),
        ] {
            let source = format!("fn f(a: u8) -> u8 {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let statements = &program.functions[0].body.statements;
            assert_eq!(statements.len(), count, "{body}");
        }
    }

    #[test]
    fn when_target_with_labels_then_returns_the_innermost_loop_with_it() {
        let cases = [
            ("break", 1),
            ("break 'a", 0),
            ("break 'b", 1),
            ("while true { break 'a }", 0),
        ];
        for (body, expected) in cases {
            let source = format!("fn f() {{ 'a: loop {{ 'b: loop {{ {body} }} }} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = format!("{:?}", program.functions[0].body);
            let target = LoopId(expected);
            let value = None;
            let left: Statement<Type> = Statement::Break { target, value };
            assert!(found.contains(&format!("{left:?}")), "{found}");
        }
    }

    #[test]
    fn when_looping_with_range_then_returns_the_type_of_both_ends_for_its_variable() {
        let cases = [
            ("a", "1", Integer::U8),
            ("1", "a", Integer::U8),
            ("1i64", "2", Integer::I64),
            ("1", "b'a'", Integer::U8),
        ];
        for (start, end, expected) in cases {
            let range = format!("({start}..{end})");
            for range in [range.clone(), format!("{range}.rev()")] {
                let source = format!("fn f(a: u8) {{ for i in {range} {{}} }}");
                let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
                let ty = &program.functions[0].locals[1].ty;
                assert_eq!(*ty, Type::Integer(expected), "{source}");
            }
        }
    }

    #[test]
    fn when_looping_with_range_then_returns_its_variable_for_the_body_only() {
        let source = "fn f(a: u8) -> u8 { for a in a..a { a; } a }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let read = |local| Expr {
            ty: Type::Integer(Integer::U8),
            kind: Kind::Local(LocalId(local)),
        };
        let control = Control::Loop {
            label: None,
            form: LoopForm::For {
                variable: Some(LocalId(1)),
                counting: Counting::Up,
                start: Box::new(read(0)),
                limit: Limit::Excluded,
                end: Box::new(read(0)),
            },
            body: vec![Statement::Evaluate(read(1))],
        };
        let expected = Block {
            statements: vec![Statement::Control(control)],
            value: Some(Box::new(read(0))),
        };
        assert_eq!(program.functions[0].body, expected);
    }

    #[test]
    fn when_looping_with_reversed_range_then_returns_the_type_its_body_settles() {
        let source = "fn f(mut a: u64) { let b = 3; for i in (0..=b).rev() { a = i; } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        for local in &program.functions[0].locals {
            assert_eq!(local.ty, Type::Integer(Integer::U64), "{}", local.name);
        }
    }

    #[test]
    fn when_looping_with_range_then_returns_the_way_it_is_counted() {
        let cases = [
            ("a..=a", Counting::Up),
            ("(a..=a)", Counting::Up),
            ("(a..=a).rev()", Counting::Down),
            ("((a..=a).rev())", Counting::Down),
        ];
        for (range, counting) in cases {
            let source = format!("fn f(a: u8) {{ for i in {range} {{}} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let bound = || {
                let ty = Type::Integer(Integer::U8);
                let kind = Kind::Local(LocalId(0));
                Box::new(Expr { ty, kind })
            };
            let control = Control::Loop {
                label: None,
                form: LoopForm::For {
                    variable: Some(LocalId(1)),
                    counting,
                    start: bound(),
                    limit: Limit::Included,
                    end: bound(),
                },
                body: vec![],
            };
            let expected = vec![Statement::Control(control)];
            assert_eq!(program.functions[0].body.statements, expected, "{range}");
        }
    }

    #[test]
    fn when_looping_with_break_in_a_bound_then_returns_the_loop_around_it() {
        let bound = "{ if true { break } 1u8 }";
        let source = format!("fn f() {{ loop {{ for i in {bound}..2 {{}} }} }}");
        let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
        let found = format!("{:?}", program.functions[0].body);
        assert!(found.contains(&format!("{:?}", LoopId(0))), "{found}");
    }

    #[test]
    fn when_looping_with_two_types_in_a_range_then_returns_the_line_of_the_bound() {
        let cases = [
            ("1u8..\n2u16", 2),
            ("a..\ntrue", 2),
            ("'a'..\n1", 2),
            ("'a'..\nb'b'", 2),
        ];
        for (range, line) in cases {
            let source = format!(
                "fn f(a: u8, b: &Option<u8>) {{ match b {{ Some(b) => for i in {range} {{}} None => {{}} }} }}"
            );
            let reason = Reason::Types;
            let expected = Err(Error { line, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{range}"
            );
        }
    }

    #[test]
    fn when_target_with_no_such_loop_then_returns_error_with_the_label() {
        let cases = [
            ("break", "place of", "break"),
            ("loop {} continue", "place of", "continue"),
            ("loop { break 'a }", "label", "'a"),
            ("'a: loop {} loop { continue 'a }", "label", "'a"),
        ];
        for (body, construct, name) in cases {
            let name = name.to_string();
            let expected = Error {
                line: 1,
                reason: Reason::Meaning { construct, name },
            };
            let source = format!("fn f() {{ {body} }}");
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{body}"
            );
        }
    }

    #[test]
    fn when_evaluated_with_other_type_in_a_loop_then_returns_its_line() {
        let cases = [
            "while\n1 {}",
            "while true { if true {\nbreak 1 } }",
            "loop {\n1u8 }",
            "loop { if true { break 1u8 }\nbreak true }",
            "loop { if true { break }\nbreak true }",
            "loop { break\n{ if true { break true; } 1u8 } }",
        ];
        for body in cases {
            let source = format!("fn f() {{ {body}; }}");
            let line = 2;
            let reason = Reason::Types;
            let expected = Err(Error { line, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_evaluated_with_unit_where_another_type_is_needed_then_returns_its_line() {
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
                reason: Reason::Types,
            };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{body}"
            );
        }
    }

    #[test]
    fn when_evaluated_with_unit_as_a_value_then_returns_it_after_its_statements() {
        let call = || {
            let function = Invoked::Plain(ExportedName::from("g"));
            Statement::Call(Call {
                callee: Callee::Function(function),
                arguments: vec![],
            })
        };
        let cases = [
            ("()", vec![]),
            ("g()", vec![call()]),
            ("{ g(); g() }", vec![call(), call()]),
        ];
        for (value, statements) in cases {
            let source = format!("fn g() {{}} fn f(a: bool) {{ let b = {value}; }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let init = Expr {
                ty: Type::Unit,
                kind: Kind::Done(statements),
            };
            let expected = Statement::Let(Let {
                local: LocalId(1),
                init: Some(init),
            });
            let found = &program.functions.last().unwrap().body.statements;
            assert_eq!(found, &[expected], "{value}");
        }
    }

    #[test]
    fn when_joined_with_unit_and_value_of_its_type_then_returns_a_statement() {
        let cases = [
            "if b { a } else { g() }",
            "if b { g() } else { a }",
            "match b { true => a, false => {} }",
            "loop { if b { break a } break }",
            "loop { if b { break } break a }",
        ];
        for value in cases {
            let source = format!("fn g() {{}} fn f(a: (), b: bool) {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let Block { statements, value } = &program.functions[1].body;
            let is_statement = matches!(statements[..], [Statement::Control(_)]);
            assert!(is_statement && value.is_none(), "{source}");
        }
    }

    #[test]
    fn when_returned_with_value_of_unit_type_then_returns_it_as_a_statement() {
        let read = || {
            let kind = Kind::Local(LocalId(0));
            Statement::Evaluate(Expr {
                ty: Type::Unit,
                kind,
            })
        };
        let leave = || Statement::Return(None);
        let cases = [
            ("a", vec![read()]),
            ("return a", vec![read(), leave()]),
            ("return ()", vec![leave()]),
            ("()", vec![]),
        ];
        for (body, statements) in cases {
            let source = format!("fn f(a: ()) -> () {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let value = None;
            let expected = Block { statements, value };
            assert_eq!(program.functions[0].body, expected, "{body}");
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
            assert_eq!(
                resolve(&parse(0, source).unwrap().items.into()),
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn when_looping_with_collection_then_returns_the_types_of_its_parts() {
        let byte = || Type::Integer(Integer::U8);
        let reference = |to| Type::Reference(Rc::new(to));
        let cases = [
            ("b", "v", vec![byte()]),
            ("b", "&v", vec![reference(byte())]),
            ("b", "s", vec![reference(byte())]),
            ("(b, c)", "m", vec![byte(), Type::Bool]),
            (
                "(b, c)",
                "&m",
                vec![reference(byte()), reference(Type::Bool)],
            ),
            ("(b, _)", "m", vec![byte()]),
            ("(_, c)", "m", vec![Type::Bool]),
            ("b", "h", vec![byte()]),
            ("b", "&h", vec![reference(byte())]),
            ("b", "m.keys()", vec![reference(byte())]),
            ("b", "m.values()", vec![reference(Type::Bool)]),
            (
                "(b, c)",
                "m.iter()",
                vec![reference(byte()), reference(Type::Bool)],
            ),
            ("(&b, _)", "m.iter()", vec![byte()]),
        ];
        for (variables, items, expected) in cases {
            let source = format!(
                "fn f(v: Vec<u8>, s: &[u8], m: HashMap<u8, bool>, h: HashSet<u8>) {{ for {variables} in {items} {{}} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let locals = &program.functions[0].locals[4..];
            let found: Vec<Type> = locals.iter().map(|local| local.ty.clone()).collect();
            assert_eq!(found, expected, "{variables} in {items}");
        }
    }

    #[test]
    fn when_looping_with_entry_as_a_whole_then_returns_the_types_of_what_is_bound() {
        let byte = || Type::Integer(Integer::U8);
        let pair = |[first, second]: [Type; 2]| {
            let first = Rc::new(first);
            let more = vec![Rc::new(second)];
            Type::Tuple(AtLeastOne { first, more })
        };
        let of_value = || pair([byte(), Type::Bool]);
        let of_reference = || pair([byte(), Type::Bool].map(|part| Type::Reference(Rc::new(part))));
        let cases = [
            ("b", "m", vec![of_value()]),
            ("b", "&m", vec![of_reference()]),
            ("b", "m.iter()", vec![of_reference()]),
            ("b", "(&m).iter()", vec![of_reference()]),
            ("_", "m.iter()", vec![]),
            ("(b, ..)", "m", vec![byte()]),
            ("(1, b) | (_, b)", "m", vec![Type::Bool]),
            ("b @ (_, c)", "m", vec![of_value(), Type::Bool]),
            ("(..)", "m", vec![]),
            ("_", "m", vec![]),
        ];
        for (pattern, items, expected) in cases {
            let source = format!("fn f(m: HashMap<u8, bool>) {{ for {pattern} in {items} {{}} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let locals = program.functions[0].locals[1..].iter();
            let bound = locals.filter(|local| local.name != "value");
            let found: Vec<Type> = bound.map(|local| local.ty.clone()).collect();
            assert_eq!(found, expected, "{pattern} in {items}");
        }
    }

    #[test]
    fn when_looping_with_value_that_has_no_items_then_returns_its_line() {
        for items in ["a", "b", "&t"] {
            let source = format!("fn f(a: u8, b: &str, t: String) {{ for c in\n{items} {{}} }}");
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{items}"
            );
        }
    }

    #[test]
    fn when_place_with_index_then_returns_the_locals_of_the_index_as_read() {
        let cases = [
            "v[a] = 1",
            "v[{ let b = a; b }] += 1",
            "w[a].clear()",
            "w[a][0] = 1",
        ];
        for body in cases {
            let source = format!("fn f(a: usize, v: Vec<u8>, w: Vec<Vec<u8>>) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].locals[0].usage, Usage::Read, "{body}");
        }
    }

    #[test]
    fn when_statement_with_unused_result_of_a_change_then_returns_only_the_change() {
        let source = "fn f(m: HashMap<u8, u8>) { m.insert(1, 2); m.remove(&1); }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let statements = &program.functions[0].body.statements;
        let are_changes = matches!(
            statements.as_slice(),
            [
                Statement::Change {
                    change: Change::Library(Method::WithTwo(changing::WithTwo::SetValue, _)),
                    ..
                },
                Statement::Change {
                    change: Change::Library(Method::With(changing::With::DeleteKey, _)),
                    ..
                },
            ]
        );
        assert!(are_changes, "{statements:?}");
    }
}
