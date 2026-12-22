mod matching;

use std::collections::{BTreeSet, HashMap};

use crate::go;
use crate::library::Constructor;
use crate::names::{ExportedName, HelperName, LocalName, PackageName, Scope};
use crate::primitive::{Arithmetic, Division, Equality, Integer, Logical, Operator};
use crate::program::{
    Block, Content, Definition, Expr, Failure, Function, Kind, Let, Local, LocalId, Program,
    Storage, StrMethod, Type, Usage,
};

pub(crate) fn lower(package: &PackageName, program: &Program) -> go::File {
    let definitions = program.definitions.iter().map(|definition| {
        let fields = |fields: &[(ExportedName, Type)]| {
            let fields = fields.iter();
            let lowered = |field| ty(&program.definitions, field);
            fields
                .map(|(name, field)| (name.clone(), lowered(field)))
                .collect()
        };
        let content = match &definition.content {
            Content::Struct(fields) => {
                let fields = fields.iter().map(|(stored, field)| {
                    let field = ty(&program.definitions, field);
                    let field = match stored.storage {
                        Storage::Direct => field,
                        Storage::Boxed => go::Type::Box(Box::new(field)),
                    };
                    (stored.name.clone(), field)
                });
                go::Content::Struct(fields.collect())
            }
            Content::Units(units) => go::Content::Constants(units.clone()),
            Content::Variants(variants) => {
                let variants = variants.iter();
                let variants = variants.map(|(name, inside)| (name.clone(), fields(inside)));
                go::Content::Interface(variants.collect())
            }
        };
        let name = definition.name.clone();
        go::Definition { name, content }
    });
    let lowered = program.functions.iter();
    let lowered = lowered.map(|source| function(&program.definitions, source));
    let (functions, helpers): (_, Vec<_>) = lowered.unzip();
    go::File {
        package: package.clone(),
        definitions: definitions.collect(),
        functions,
        library: program.library(),
        helpers: helpers.into_iter().flatten().collect(),
    }
}

fn ty(definitions: &[Definition], written: &Type) -> go::Type {
    match written {
        Type::Bool => go::Type::Bool,
        Type::Integer(integer) => go::Type::Integer(*integer),
        Type::Str | Type::String => go::Type::String,
        Type::Defined(id) => go::Type::Named(definitions[id.0].name.clone()),
        Type::Reference(to) => ty(definitions, to),
        Type::Option(value) => go::Type::Option(Box::new(ty(definitions, value))),
        Type::Result(value, error) => {
            let [value, error] = [value, error].map(|inside| Box::new(ty(definitions, inside)));
            go::Type::Result(value, error)
        }
    }
}

fn name_of_value(ty: &Type) -> &'static str {
    match ty {
        Type::Reference(to) => name_of_value(to),
        Type::Option(_) => "option",
        Type::Result(..) => "result",
        Type::Bool | Type::Integer(_) | Type::Str | Type::String | Type::Defined(_) => "value",
    }
}

fn converted(value: go::Expr, expected: go::Type) -> go::Expr {
    let ty = match &value {
        go::Expr::Integer { .. } => go::Type::Integer(Integer::Isize),
        go::Expr::Struct { name, .. } => go::Type::Named(name.clone()),
        _ => return value,
    };
    match ty == expected {
        true => value,
        false => go::Expr::Call {
            callee: go::Callee::Conversion(expected),
            arguments: vec![value],
        },
    }
}

fn function(definitions: &[Definition], source: &Function) -> (go::Function, BTreeSet<HelperName>) {
    let mut scope = Scope::default();
    let parameters = source.parameters.iter().map(|id| {
        let Local { name, ty, .. } = &source.locals[id.0];
        (*id, scope.introduce(name), ty)
    });
    let parameters: Vec<(LocalId, LocalName, &Type)> = parameters.collect();
    let names = parameters.iter().map(|(id, name, _)| (*id, name.clone()));
    let names = names.collect();
    let parameters = parameters.into_iter();
    let parameters = parameters.map(|(_, name, found)| (name, ty(definitions, found)));
    let parameters = parameters.collect();

    let mut lowering = Lowering {
        definitions,
        locals: &source.locals,
        names,
        scope,
        helpers: BTreeSet::new(),
    };
    let function = go::Function {
        name: source.name.clone(),
        parameters,
        result: ty(definitions, &source.result),
        body: lowering.body(&source.body.lets, &source.body.value, &Destination::Return),
    };
    (function, lowering.helpers)
}

struct Lowering<'a> {
    definitions: &'a [Definition],
    locals: &'a [Local<Type>],
    names: HashMap<LocalId, LocalName>,
    scope: Scope,
    helpers: BTreeSet<HelperName>,
}

struct Lifted {
    before: Vec<go::Statement>,
    value: go::Expr,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Form {
    Expression,
    ExpressionAfterStatements,
    Statements,
}

fn form(source: &Expr<Type>) -> Form {
    let operands = match &source.kind {
        Kind::Bool(_) | Kind::Integer { .. } | Kind::Text(_) | Kind::Local(_) | Kind::Unit(_) => {
            Form::Expression
        }
        Kind::Borrow(operand)
        | Kind::Dereference(operand)
        | Kind::Not(operand)
        | Kind::Negative(operand)
        | Kind::StrMethod {
            receiver: operand, ..
        }
        | Kind::Field {
            receiver: operand, ..
        } => form(operand),
        Kind::Arithmetic { left, right, .. } => form(left).max(form(right)),
        Kind::Binary {
            operator,
            left,
            right,
        } => match (operator, form(right)) {
            (Operator::Logical(_), Form::ExpressionAfterStatements | Form::Statements) => {
                return Form::Statements;
            }
            (_, right) => form(left).max(right),
        },
        Kind::Call { arguments, .. } => {
            let forms = arguments.iter().map(form);
            forms.max().unwrap_or(Form::Expression)
        }
        Kind::Struct { fields, .. } => {
            let forms = fields.iter().map(|(_, value)| form(value));
            forms.max().unwrap_or(Form::Expression)
        }
        Kind::Constructed(constructed) => {
            let payload = constructed.payload();
            payload.map_or(Form::Expression, |payload| form(payload))
        }
        Kind::Try { .. } => return Form::ExpressionAfterStatements,
        Kind::If { .. } | Kind::Match { .. } | Kind::Block(_) => return Form::Statements,
    };
    operands.min(Form::ExpressionAfterStatements)
}

enum Destination {
    Return,
    Variable(LocalName),
}

impl Destination {
    fn receive(&self, value: go::Expr) -> go::Statement {
        match self {
            Destination::Return => go::Statement::Return(value),
            Destination::Variable(name) => go::Statement::Assign {
                name: name.clone(),
                value,
            },
        }
    }
}

impl Lowering<'_> {
    fn body(
        &mut self,
        lets: &[Let<Type>],
        value: &Expr<Type>,
        destination: &Destination,
    ) -> Vec<go::Statement> {
        let outside = self.scope.enter();
        let lets: Vec<go::Statement> = lets
            .iter()
            .flat_map(|Let { local, init }| {
                let Local { name, usage, .. } = &self.locals[local.0];
                let (name, statements) = self.variable(name, init);
                self.names.insert(*local, name.clone());
                let discard = match usage {
                    Usage::Read => None,
                    Usage::NeverRead => Some(go::Statement::Discard(name)),
                };
                statements.into_iter().chain(discard)
            })
            .collect();
        let value = match &value.kind {
            Kind::Block(Block { lets, value }) => self.body(lets, value, destination),
            _ => self.deliver(value, destination),
        };
        self.scope.leave(outside);
        lets.into_iter().chain(value).collect()
    }

    fn variable(
        &mut self,
        rust_name: &str,
        source: &Expr<Type>,
    ) -> (LocalName, Vec<go::Statement>) {
        match form(source) {
            Form::Expression | Form::ExpressionAfterStatements => {
                let lifted = self.value(source);
                self.stored(rust_name, &source.ty, lifted)
            }
            Form::Statements => {
                let name = self.scope.introduce(rust_name);
                let declare = go::Statement::Declare {
                    name: name.clone(),
                    ty: ty(self.definitions, &source.ty),
                };
                let destination = Destination::Variable(name.clone());
                let delivered = self.deliver(source, &destination);
                (name, std::iter::once(declare).chain(delivered).collect())
            }
        }
    }

    fn stored(
        &mut self,
        rust_name: &str,
        stored: &Type,
        lifted: Lifted,
    ) -> (LocalName, Vec<go::Statement>) {
        let name = self.scope.introduce(rust_name);
        let var = go::Statement::Var {
            name: name.clone(),
            ty: ty(self.definitions, stored),
            init: lifted.value,
        };
        (name, lifted.before.into_iter().chain([var]).collect())
    }

    fn deliver(&mut self, source: &Expr<Type>, destination: &Destination) -> Vec<go::Statement> {
        match &source.kind {
            Kind::If {
                condition,
                then,
                otherwise,
            } => {
                let Lifted { before, value } = self.value(condition);
                let branches = go::Statement::If {
                    condition: value,
                    then: self.body(&then.lets, &then.value, destination),
                    otherwise: self.body(&otherwise.lets, &otherwise.value, destination),
                };
                before.into_iter().chain([branches]).collect()
            }
            Kind::Match {
                subject,
                arms,
                otherwise,
            } => self.matching(subject, arms, otherwise.as_ref(), destination),
            Kind::Block(Block { lets, value }) => {
                vec![go::Statement::Block(self.body(lets, value, destination))]
            }
            Kind::Binary {
                operator: Operator::Logical(operator),
                left,
                right,
            } if form(right) > Form::Expression => {
                let Lifted { before, value } = self.value(left);
                let right = self.body(&[], right, destination);
                let skipped = |value| vec![destination.receive(go::Expr::Bool(value))];
                let (then, otherwise) = match operator {
                    Logical::And => (right, skipped(false)),
                    Logical::Or => (skipped(true), right),
                };
                let branches = go::Statement::If {
                    condition: value,
                    then,
                    otherwise,
                };
                before.into_iter().chain([branches]).collect()
            }
            _ => {
                let Lifted { before, value } = self.value(source);
                let received = destination.receive(value);
                before.into_iter().chain([received]).collect()
            }
        }
    }

    fn local(&mut self, ty: &Type, lifted: Lifted) -> (LocalName, Vec<go::Statement>) {
        match lifted.value {
            go::Expr::Local(name) => (name, lifted.before),
            _ => self.stored(name_of_value(ty), ty, lifted),
        }
    }

    fn fixed(&mut self, source: &Expr<Type>) -> Lifted {
        let lifted = self.value(source);
        if !lifted.value.has_effect() {
            return lifted;
        }
        let (name, before) = self.local(&source.ty, lifted);
        let value = go::Expr::Local(name);
        Lifted { before, value }
    }

    fn operands(&mut self, sources: &[&Expr<Type>]) -> (Vec<go::Statement>, Vec<go::Expr>) {
        let last = sources
            .iter()
            .rposition(|source| form(source) > Form::Expression);
        let lifted = sources.iter().enumerate().map(|(index, source)| {
            let Lifted { before, value } = match last {
                Some(last) if index < last => self.fixed(source),
                _ => self.value(source),
            };
            (before, value)
        });
        let (before, values): (Vec<_>, _) = lifted.unzip();
        (before.into_iter().flatten().collect(), values)
    }

    fn value(&mut self, source: &Expr<Type>) -> Lifted {
        let plain = |value| Lifted {
            before: Vec::new(),
            value,
        };
        match &source.kind {
            Kind::Bool(value) => plain(go::Expr::Bool(*value)),
            Kind::Integer {
                sign, magnitude, ..
            } => plain(go::Expr::Integer {
                sign: *sign,
                magnitude: *magnitude,
            }),
            Kind::Text(value) => plain(go::Expr::Text(value.clone())),
            Kind::Local(local) => plain(go::Expr::Local(self.names[local].clone())),
            Kind::Unit(name) => plain(go::Expr::Constant(name.clone())),
            Kind::Borrow(operand) | Kind::Dereference(operand) => self.value(operand),
            Kind::Not(operand) => {
                let Lifted { before, value } = self.value(operand);
                let value = go::Expr::Not(Box::new(value));
                Lifted { before, value }
            }
            Kind::Negative(operand) => {
                let type_argument = match operand.kind {
                    Kind::Integer { ty, .. } => Some(ty),
                    _ => None,
                };
                let helper = HelperName::Neg;
                self.helpers.insert(helper);
                let (before, arguments) = self.operands(&[operand]);
                let callee = go::Callee::Helper {
                    helper,
                    type_argument,
                };
                let value = go::Expr::Call { callee, arguments };
                Lifted { before, value }
            }
            Kind::Arithmetic {
                operator,
                left,
                right,
            } => {
                let type_argument = match (operator, &left.kind, &right.kind) {
                    (_, Kind::Integer { ty, .. }, Kind::Integer { .. }) => Some(*ty),
                    (
                        Arithmetic::Divide(operator),
                        _,
                        Kind::Integer {
                            sign, magnitude, ..
                        },
                    ) => {
                        if let Some(divisor) = go::Divisor::new(*sign, *magnitude) {
                            let Lifted { before, value } = self.value(left);
                            let value = go::Expr::Division {
                                operator: *operator,
                                dividend: Box::new(value),
                                divisor,
                            };
                            return Lifted { before, value };
                        }
                        None
                    }
                    _ => None,
                };
                let helper = match operator {
                    Arithmetic::Add => HelperName::Add,
                    Arithmetic::Subtract => HelperName::Sub,
                    Arithmetic::Multiply => HelperName::Mul,
                    Arithmetic::Divide(Division::Quotient) => HelperName::Div,
                    Arithmetic::Divide(Division::Remainder) => HelperName::Rem,
                };
                self.helpers.insert(helper);
                let (before, arguments) = self.operands(&[left, right]);
                let callee = go::Callee::Helper {
                    helper,
                    type_argument,
                };
                let value = go::Expr::Call { callee, arguments };
                Lifted { before, value }
            }
            Kind::Binary {
                operator,
                left,
                right,
            } => {
                let compared = ty(self.definitions, &left.ty);
                let left = match (operator, form(right)) {
                    (_, Form::Expression) => self.value(left),
                    (Operator::Logical(_), _) => return self.held(source),
                    (Operator::Equality(_) | Operator::Ordering(_), _) => self.fixed(left),
                };
                let right = self.value(right);
                let left = match right.value {
                    go::Expr::Struct { .. } => {
                        let value = converted(left.value, compared);
                        Lifted { value, ..left }
                    }
                    _ => left,
                };
                let value = go::Expr::Binary {
                    operator: *operator,
                    left: Box::new(left.value),
                    right: Box::new(right.value),
                };
                Lifted {
                    before: left.before.into_iter().chain(right.before).collect(),
                    value,
                }
            }
            Kind::Call {
                function,
                arguments,
            } => {
                let arguments: Vec<_> = arguments.iter().collect();
                let (before, arguments) = self.operands(&arguments);
                let callee = go::Callee::Item(function.clone());
                let value = go::Expr::Call { callee, arguments };
                Lifted { before, value }
            }
            Kind::Struct { name, fields } => {
                let values: Vec<_> = fields.iter().map(|(_, value)| value).collect();
                let (before, values) = self.operands(&values);
                let fields = fields.iter().zip(values);
                let fields = fields.map(|((field, _), value)| {
                    let value = match field.storage {
                        Storage::Direct => value,
                        Storage::Boxed => go::Expr::Call {
                            callee: go::Callee::NewBox,
                            arguments: vec![value],
                        },
                    };
                    (field.name.clone(), value)
                });
                let fields = fields.collect();
                let name = name.clone();
                let value = go::Expr::Struct { name, fields };
                Lifted { before, value }
            }
            Kind::Constructed(constructed) => {
                let payload = constructed.payload().map(|payload| {
                    let Lifted { before, value } = self.value(payload);
                    let ty = ty(self.definitions, &payload.ty);
                    (before, converted(value, ty))
                });
                let (before, argument) = payload.unzip();
                let missing = constructed.missing();
                let callee = go::Callee::Constructor {
                    constructor: constructed.constructor(),
                    type_argument: missing.map(|missing| ty(self.definitions, missing)),
                };
                let arguments = argument.into_iter().collect();
                let value = go::Expr::Call { callee, arguments };
                Lifted {
                    before: before.unwrap_or_default(),
                    value,
                }
            }
            Kind::StrMethod { method, receiver } => {
                let Lifted { before, value } = self.value(receiver);
                let value = match method {
                    StrMethod::Len => {
                        let length = go::Expr::Call {
                            callee: go::Callee::Len,
                            arguments: vec![value],
                        };
                        go::Expr::Call {
                            callee: go::Callee::Conversion(go::Type::Integer(Integer::Usize)),
                            arguments: vec![length],
                        }
                    }
                    StrMethod::IsEmpty => go::Expr::Binary {
                        operator: Operator::Equality(Equality::Equal),
                        left: Box::new(value),
                        right: Box::new(go::Expr::Text(String::new())),
                    },
                    StrMethod::ToString => value,
                };
                Lifted { before, value }
            }
            Kind::Field { receiver, field } => {
                let Lifted { before, value } = self.value(receiver);
                let value = go::Expr::Field {
                    receiver: Box::new(value),
                    field: go::Member::Exported(field.name.clone()),
                };
                let value = match field.storage {
                    Storage::Direct => value,
                    Storage::Boxed => go::Expr::Unboxed(Box::new(value)),
                };
                Lifted { before, value }
            }
            Kind::Try { operand, failure } => {
                let lifted = self.value(operand);
                let (variable, before) = self.local(&operand.ty, lifted);
                let member = |member| {
                    let variable = variable.clone();
                    let path = vec![member];
                    go::Expr::from(go::Subject { variable, path })
                };
                let (succeeded, constructor, missing, error) = match failure {
                    Failure::None(missing) => {
                        (go::Member::IsSome, Constructor::None, missing, None)
                    }
                    Failure::Err(missing) => {
                        let error = member(go::Member::Error);
                        (go::Member::IsOk, Constructor::Err, missing, Some(error))
                    }
                };
                let callee = go::Callee::Constructor {
                    constructor,
                    type_argument: Some(ty(self.definitions, missing)),
                };
                let arguments = error.into_iter().collect();
                let returned = go::Expr::Call { callee, arguments };
                let check = go::Statement::If {
                    condition: go::Expr::Not(Box::new(member(succeeded))),
                    then: vec![go::Statement::Return(returned)],
                    otherwise: Vec::new(),
                };
                Lifted {
                    before: before.into_iter().chain([check]).collect(),
                    value: member(go::Member::Value),
                }
            }
            Kind::If { .. } | Kind::Match { .. } | Kind::Block(_) => self.held(source),
        }
    }

    fn held(&mut self, source: &Expr<Type>) -> Lifted {
        let (name, before) = self.variable(name_of_value(&source.ty), source);
        let value = go::Expr::Local(name);
        Lifted { before, value }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;
    use crate::parse::parse;
    use crate::primitive::Sign;
    use crate::program::{StoredField, TypeId};
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_lower_with_signature_then_returns_parameters_with_go_names() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let program = Program {
            definitions: vec![],
            functions: vec![Function {
                name: ExportedName::from("f"),
                parameters: vec![LocalId(0), LocalId(1)],
                locals: vec![
                    Local {
                        name: "a".to_string(),
                        ty: Type::Bool,
                        usage: Usage::NeverRead,
                    },
                    Local {
                        name: "func".to_string(),
                        ty: Type::Integer(Integer::U8),
                        usage: Usage::NeverRead,
                    },
                ],
                result: Type::Bool,
                body: Block {
                    lets: vec![],
                    value: Box::new(Expr {
                        ty: Type::Bool,
                        kind: Kind::Bool(true),
                    }),
                },
            }],
        };
        let expected = go::File {
            package: package.clone(),
            definitions: vec![],
            functions: vec![go::Function {
                name: ExportedName::from("f"),
                parameters: vec![
                    (Scope::default().introduce("a"), go::Type::Bool),
                    (
                        Scope::default().introduce("func"),
                        go::Type::Integer(Integer::U8),
                    ),
                ],
                result: go::Type::Bool,
                body: vec![go::Statement::Return(go::Expr::Bool(true))],
            }],
            library: vec![],
            helpers: BTreeSet::new(),
        };
        assert_eq!(lower(&package, &program), expected);
    }

    #[test]
    fn when_lower_with_struct_then_returns_its_fields_with_go_types() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let [first, second, a, b] = ["first", "second", "a", "b"].map(ExportedName::from);
        let id = TypeId(1);
        let program = Program {
            definitions: vec![
                Definition {
                    name: first.clone(),
                    content: Content::Struct(vec![
                        (
                            StoredField {
                                name: a.clone(),
                                storage: Storage::Direct,
                            },
                            Type::Defined(id),
                        ),
                        (
                            StoredField {
                                name: b.clone(),
                                storage: Storage::Direct,
                            },
                            Type::Reference(Rc::new(Type::Defined(id))),
                        ),
                    ]),
                },
                Definition {
                    name: second.clone(),
                    content: Content::Struct(vec![(
                        StoredField {
                            name: a.clone(),
                            storage: Storage::Direct,
                        },
                        Type::Bool,
                    )]),
                },
            ],
            functions: vec![],
        };
        let expected = [
            go::Definition {
                name: first,
                content: go::Content::Struct(vec![
                    (a.clone(), go::Type::Named(second.clone())),
                    (b, go::Type::Named(second.clone())),
                ]),
            },
            go::Definition {
                name: second,
                content: go::Content::Struct(vec![(a, go::Type::Bool)]),
            },
        ];
        assert_eq!(lower(&package, &program).definitions, expected);
    }

    #[test]
    fn when_lower_with_enums_then_returns_constants_unless_a_variant_has_fields() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package: PackageName = package.parse().unwrap();
        let [first, second, a, b] = ["first", "second", "a", "b"].map(ExportedName::from);
        let program = Program {
            definitions: vec![
                Definition {
                    name: first.clone(),
                    content: Content::Units(vec![a.clone(), b.clone()]),
                },
                Definition {
                    name: second.clone(),
                    content: Content::Variants(vec![
                        (a.clone(), vec![]),
                        (b.clone(), vec![(a.clone(), Type::Defined(TypeId(0)))]),
                    ]),
                },
            ],
            functions: vec![],
        };
        let expected = [
            go::Definition {
                name: first.clone(),
                content: go::Content::Constants(vec![a.clone(), b.clone()]),
            },
            go::Definition {
                name: second,
                content: go::Content::Interface(vec![
                    (a.clone(), vec![]),
                    (b, vec![(a, go::Type::Named(first))]),
                ]),
            },
        ];
        assert_eq!(lower(&package, &program).definitions, expected);
    }

    #[test]
    fn when_lower_with_comparison_of_literals_then_returns_the_enum_for_variants_only() {
        let [name, of_enum] = ["s", "e"].map(ExportedName::from);
        let definitions = [
            Definition {
                name: name.clone(),
                content: Content::Struct(vec![]),
            },
            Definition {
                name: of_enum.clone(),
                content: Content::Variants(vec![(name.clone(), vec![])]),
            },
        ];
        let literal = || go::Expr::Struct {
            name: name.clone(),
            fields: vec![],
        };
        let converted = go::Expr::Call {
            callee: go::Callee::Conversion(go::Type::Named(of_enum)),
            arguments: vec![literal()],
        };
        let of_enum = Type::Defined(TypeId(1));
        let cases = [
            (Type::Defined(TypeId(0)), literal()),
            (of_enum.clone(), converted.clone()),
            (Type::Reference(Rc::new(of_enum)), converted),
        ];
        for (ty, left) in cases {
            let [first, second] = [(); 2].map(|()| {
                let kind = Kind::Struct {
                    name: name.clone(),
                    fields: vec![],
                };
                Box::new(Expr {
                    ty: ty.clone(),
                    kind,
                })
            });
            let equal = Operator::Equality(Equality::Equal);
            let (lowered, _) = function(
                &definitions,
                &Function {
                    name: ExportedName::from("f"),
                    parameters: vec![],
                    locals: vec![],
                    result: Type::Bool,
                    body: Block {
                        lets: vec![],
                        value: Box::new(Expr {
                            ty: Type::Bool,
                            kind: Kind::Binary {
                                operator: equal,
                                left: first,
                                right: second,
                            },
                        }),
                    },
                },
            );
            let expected = go::Expr::Binary {
                operator: equal,
                left: Box::new(left),
                right: Box::new(literal()),
            };
            assert_eq!(lowered.body, [go::Statement::Return(expected)]);
        }
    }

    #[test]
    fn when_lower_with_library_types_then_returns_values_with_type_arguments() {
        let cases = [
            ("a == Some(1)", "a == Some(uint8(1))"),
            ("&a == &None", "a == None[uint8]()"),
            ("Some(1isize) == None", "Some(1) == None[int]()"),
            (
                "&Ok(\"\") == &Err(true)",
                "Ok[bool](\"\") == Err[string](true)",
            ),
            ("Some(a) != None", "Some(a) != None[Option[uint8]]()"),
            (
                "None == Some(E::A(1))",
                "None[E]() == Some(E(EA{Field0: 1}))",
            ),
        ];
        for (body, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let source = format!(
                "#[derive(PartialEq)] enum E {{ A(u8) }} fn f(a: Option<u8>) -> bool {{ {body} }}"
            );
            let program = resolve(&parse(&source).unwrap()).unwrap();
            let file = lower(&package, &program).to_string();
            let function = format!("func F(a Option[uint8]) bool {{\n\treturn {expected}\n}}\n");
            assert!(file.contains(&function), "{body}: {file}");
        }
    }

    #[test]
    fn when_lower_with_question_mark_then_returns_early_before_what_comes_after_it() {
        let cases = [
            (
                "fn f(a: Option<u8>) -> Option<bool> { Some(a? == 1) }",
                "if !a.some {
                    return None[bool]()
                }
                return Some(a.value == 1)",
            ),
            (
                "fn f(a: u8) -> Result<u8, bool> { f(f(a)?) }",
                "var result Result[uint8, bool] = F(a)
                if !result.ok {
                    return Err[uint8](result.err)
                }
                return F(result.value)",
            ),
            (
                "fn f(a: Option<Option<u8>>) -> Option<u8> { Some(a??) }",
                "if !a.some {
                    return None[uint8]()
                }
                var option Option[uint8] = a.value
                if !option.some {
                    return None[uint8]()
                }
                return Some(option.value)",
            ),
            (
                "fn f(a: Option<bool>) -> Option<bool> { Some(f(a) == Some(a?)) }",
                "var option Option[bool] = F(a)
                if !a.some {
                    return None[bool]()
                }
                return Some(option == Some(a.value))",
            ),
            (
                "fn f(a: Option<bool>) -> Option<bool> { Some(true && a?) }",
                "var value bool
                if true {
                    if !a.some {
                        return None[bool]()
                    }
                    value = a.value
                } else {
                    value = false
                }
                return Some(value)",
            ),
            (
                "struct S { a: Option<&'static S> } fn f(a: &'static S) -> Option<S> { Some(S { a: Some(a.a?) }) }",
                "var option Option[S] = a.A.Get()
                if !option.some {
                    return None[S]()
                }
                return Some(S{A: NewBox(Some(option.value))})",
            ),
        ];
        for (source, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package: PackageName = package.parse().unwrap();
            let program = resolve(&parse(source).unwrap()).unwrap();
            let file = lower(&package, &program).to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{source}");
        }
    }

    #[test]
    fn when_lower_with_struct_literal_then_returns_calls_in_the_order_of_its_fields() {
        let of_struct = Type::Defined(TypeId(0));
        let [name, first, second, third] = ["s", "c", "b", "a"].map(ExportedName::from);
        let definitions = [Definition {
            name: name.clone(),
            content: Content::Struct(vec![
                (
                    StoredField {
                        name: third.clone(),
                        storage: Storage::Direct,
                    },
                    Type::Bool,
                ),
                (
                    StoredField {
                        name: second.clone(),
                        storage: Storage::Direct,
                    },
                    Type::Bool,
                ),
                (
                    StoredField {
                        name: first.clone(),
                        storage: Storage::Direct,
                    },
                    Type::Bool,
                ),
            ]),
        }];
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let call = |function: &str| {
            bool(Kind::Call {
                function: ExportedName::from(function),
                arguments: vec![],
            })
        };
        let block = bool(Kind::Block(Block {
            lets: vec![],
            value: Box::new(call("g")),
        }));
        let fields = vec![
            (
                StoredField {
                    name: first.clone(),
                    storage: Storage::Direct,
                },
                call("f"),
            ),
            (
                StoredField {
                    name: second.clone(),
                    storage: Storage::Direct,
                },
                block,
            ),
            (
                StoredField {
                    name: third.clone(),
                    storage: Storage::Direct,
                },
                call("h"),
            ),
        ];
        let (lowered, _) = function(
            &definitions,
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![],
                locals: vec![],
                result: of_struct.clone(),
                body: Block {
                    lets: vec![],
                    value: Box::new(Expr {
                        ty: of_struct,
                        kind: Kind::Struct {
                            name: name.clone(),
                            fields,
                        },
                    }),
                },
            },
        );

        let value = Scope::default().introduce("value");
        let value2 = Scope::default().introduce("value2");
        let called = |function: &str| go::Expr::Call {
            callee: go::Callee::Item(ExportedName::from(function)),
            arguments: vec![],
        };
        let expected = [
            go::Statement::Var {
                name: value.clone(),
                ty: go::Type::Bool,
                init: called("f"),
            },
            go::Statement::Declare {
                name: value2.clone(),
                ty: go::Type::Bool,
            },
            go::Statement::Block(vec![go::Statement::Assign {
                name: value2.clone(),
                value: called("g"),
            }]),
            go::Statement::Return(go::Expr::Struct {
                name,
                fields: vec![
                    (first, go::Expr::Local(value)),
                    (second, go::Expr::Local(value2)),
                    (third, called("h")),
                ],
            }),
        ];
        assert_eq!(lowered.body, expected);
    }

    #[test]
    fn when_lower_with_block_in_struct_literal_then_returns_the_call_before_it_stored() {
        let [name, field] = ["s", "a"].map(ExportedName::from);
        let definitions = [Definition {
            name: name.clone(),
            content: Content::Struct(vec![(
                StoredField {
                    name: field.clone(),
                    storage: Storage::Direct,
                },
                Type::Bool,
            )]),
        }];
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let call = |function: &str, arguments| {
            bool(Kind::Call {
                function: ExportedName::from(function),
                arguments,
            })
        };
        let block = bool(Kind::Block(Block {
            lets: vec![],
            value: Box::new(bool(Kind::Bool(true))),
        }));
        let literal = Expr {
            ty: Type::Defined(TypeId(0)),
            kind: Kind::Struct {
                name: name.clone(),
                fields: vec![(
                    StoredField {
                        name: field,
                        storage: Storage::Direct,
                    },
                    block,
                )],
            },
        };
        let (lowered, _) = function(
            &definitions,
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![],
                locals: vec![],
                result: Type::Bool,
                body: Block {
                    lets: vec![],
                    value: Box::new(call("g", vec![call("h", vec![]), literal])),
                },
            },
        );
        let stored = go::Statement::Var {
            name: Scope::default().introduce("value"),
            ty: go::Type::Bool,
            init: go::Expr::Call {
                callee: go::Callee::Item(ExportedName::from("h")),
                arguments: vec![],
            },
        };
        assert_eq!(lowered.body[0], stored);
    }

    #[test]
    fn when_lower_with_struct_literal_without_fields_then_returns_it() {
        let of_struct = Type::Defined(TypeId(0));
        let name = ExportedName::from("s");
        let definitions = [Definition {
            name: name.clone(),
            content: Content::Struct(vec![]),
        }];
        let (lowered, _) = function(
            &definitions,
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![],
                locals: vec![],
                result: of_struct.clone(),
                body: Block {
                    lets: vec![],
                    value: Box::new(Expr {
                        ty: of_struct,
                        kind: Kind::Struct {
                            name: name.clone(),
                            fields: vec![],
                        },
                    }),
                },
            },
        );
        let literal = go::Expr::Struct {
            name,
            fields: vec![],
        };
        assert_eq!(lowered.body, [go::Statement::Return(literal)]);
    }

    #[test]
    fn when_lower_with_expressions_then_returns_the_same_in_go() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let cases = [
            (Kind::Bool(false), go::Expr::Bool(false)),
            (
                Kind::Borrow(Box::new(bool(Kind::Bool(true)))),
                go::Expr::Bool(true),
            ),
            (
                Kind::Dereference(Box::new(bool(Kind::Bool(true)))),
                go::Expr::Bool(true),
            ),
            (
                Kind::Unit(ExportedName::from("u")),
                go::Expr::Constant(ExportedName::from("u")),
            ),
            (
                Kind::Integer {
                    ty: Integer::I8,
                    sign: Sign::Negative,
                    magnitude: 128,
                },
                go::Expr::Integer {
                    sign: Sign::Negative,
                    magnitude: 128,
                },
            ),
            (
                Kind::Local(LocalId(0)),
                go::Expr::Local(Scope::default().introduce("a")),
            ),
            (
                Kind::Field {
                    receiver: Box::new(bool(Kind::Local(LocalId(0)))),
                    field: StoredField {
                        name: ExportedName::from("b"),
                        storage: Storage::Direct,
                    },
                },
                go::Expr::Field {
                    receiver: Box::new(go::Expr::Local(Scope::default().introduce("a"))),
                    field: go::Member::Exported(ExportedName::from("b")),
                },
            ),
            (
                Kind::Not(Box::new(bool(Kind::Bool(true)))),
                go::Expr::Not(Box::new(go::Expr::Bool(true))),
            ),
            (
                Kind::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: Box::new(bool(Kind::Bool(true))),
                    right: Box::new(bool(Kind::Bool(false))),
                },
                go::Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: Box::new(go::Expr::Bool(true)),
                    right: Box::new(go::Expr::Bool(false)),
                },
            ),
            (
                Kind::Call {
                    function: ExportedName::from("g"),
                    arguments: vec![bool(Kind::Bool(true)), bool(Kind::Bool(false))],
                },
                go::Expr::Call {
                    callee: go::Callee::Item(ExportedName::from("g")),
                    arguments: vec![go::Expr::Bool(true), go::Expr::Bool(false)],
                },
            ),
        ];
        for (kind, expected) in cases {
            let (lowered, _) = function(
                &[],
                &Function {
                    name: ExportedName::from("f"),
                    parameters: vec![LocalId(0)],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: Type::Bool,
                        usage: Usage::Read,
                    }],
                    result: Type::Bool,
                    body: Block {
                        lets: vec![],
                        value: Box::new(bool(kind)),
                    },
                },
            );
            assert_eq!(lowered.body, [go::Statement::Return(expected)]);
        }
    }

    #[test]
    fn when_lower_with_let_that_is_never_read_then_returns_discard_after_it() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        for (usage, discards) in [
            (Usage::Read, vec![]),
            (
                Usage::NeverRead,
                vec![go::Statement::Discard(Scope::default().introduce("a"))],
            ),
        ] {
            let (lowered, _) = function(
                &[],
                &Function {
                    name: ExportedName::from("f"),
                    parameters: vec![],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: Type::Bool,
                        usage,
                    }],
                    result: Type::Bool,
                    body: Block {
                        lets: vec![Let {
                            local: LocalId(0),
                            init: bool(Kind::Bool(false)),
                        }],
                        value: Box::new(bool(Kind::Bool(true))),
                    },
                },
            );
            let var = go::Statement::Var {
                name: Scope::default().introduce("a"),
                ty: go::Type::Bool,
                init: go::Expr::Bool(false),
            };
            let expected: Vec<_> = std::iter::once(var)
                .chain(discards)
                .chain([go::Statement::Return(go::Expr::Bool(true))])
                .collect();
            assert_eq!(lowered.body, expected);
        }
    }

    #[test]
    fn when_lower_with_same_name_in_nested_blocks_then_returns_it_numbered_by_go_scope() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let outer = Scope::default().introduce("a");
        let inner = Scope::default().introduce("a2");
        let [first, second, third] = [0, 1, 2].map(LocalId);
        let branch = |local| Block {
            lets: vec![Let {
                local,
                init: bool(Kind::Local(first)),
            }],
            value: Box::new(bool(Kind::Local(local))),
        };
        let (lowered, _) = function(
            &[],
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![first],
                locals: [first, second, third]
                    .map(|_| Local {
                        name: "a".to_string(),
                        ty: Type::Bool,
                        usage: Usage::Read,
                    })
                    .into(),
                result: Type::Bool,
                body: Block {
                    lets: vec![],
                    value: Box::new(bool(Kind::If {
                        condition: Box::new(bool(Kind::Local(first))),
                        then: branch(second),
                        otherwise: branch(third),
                    })),
                },
            },
        );
        let [then, otherwise] = [(); 2].map(|()| {
            vec![
                go::Statement::Var {
                    name: inner.clone(),
                    ty: go::Type::Bool,
                    init: go::Expr::Local(outer.clone()),
                },
                go::Statement::Return(go::Expr::Local(inner.clone())),
            ]
        });
        let expected = go::Statement::If {
            condition: go::Expr::Local(outer),
            then,
            otherwise,
        };
        assert_eq!(lowered.body, [expected]);
    }

    #[test]
    fn when_lower_with_arithmetic_then_returns_operator_only_where_it_cannot_panic() {
        let ty = Type::Integer(Integer::I8);
        let integer = |sign, magnitude| Kind::Integer {
            ty: Integer::I8,
            sign,
            magnitude,
        };
        let written = |sign, magnitude| go::Expr::Integer { sign, magnitude };
        let local = || go::Expr::Local(Scope::default().introduce("a"));
        let quotient = Arithmetic::Divide(Division::Quotient);
        let remainder = Arithmetic::Divide(Division::Remainder);
        let called = |helper, arguments| {
            let callee = go::Callee::Helper {
                helper,
                type_argument: None,
            };
            go::Expr::Call { callee, arguments }
        };
        let divided = |sign, magnitude| go::Expr::Division {
            operator: Division::Quotient,
            dividend: Box::new(local()),
            divisor: go::Divisor::new(sign, magnitude).unwrap(),
        };
        let [positive, negative] = [Sign::Positive, Sign::Negative];
        let variable = || Kind::Local(LocalId(0));
        let cases = [
            (
                (Arithmetic::Add, variable(), variable()),
                called(HelperName::Add, vec![local(), local()]),
            ),
            (
                (Arithmetic::Add, variable(), integer(positive, 2)),
                called(HelperName::Add, vec![local(), written(positive, 2)]),
            ),
            (
                (Arithmetic::Subtract, variable(), variable()),
                called(HelperName::Sub, vec![local(), local()]),
            ),
            (
                (Arithmetic::Multiply, variable(), variable()),
                called(HelperName::Mul, vec![local(), local()]),
            ),
            (
                (remainder, variable(), variable()),
                called(HelperName::Rem, vec![local(), local()]),
            ),
            (
                (quotient, variable(), variable()),
                called(HelperName::Div, vec![local(), local()]),
            ),
            (
                (quotient, variable(), integer(positive, 0)),
                called(HelperName::Div, vec![local(), written(positive, 0)]),
            ),
            (
                (quotient, variable(), integer(negative, 1)),
                called(HelperName::Div, vec![local(), written(negative, 1)]),
            ),
            (
                (quotient, variable(), integer(positive, 1)),
                divided(positive, 1),
            ),
            (
                (quotient, variable(), integer(negative, 2)),
                divided(negative, 2),
            ),
        ];
        for ((operator, left, right), expected) in cases {
            let calculation = Expr {
                ty: ty.clone(),
                kind: Kind::Arithmetic {
                    operator,
                    left: Box::new(Expr {
                        ty: ty.clone(),
                        kind: left,
                    }),
                    right: Box::new(Expr {
                        ty: ty.clone(),
                        kind: right,
                    }),
                },
            };
            let (lowered, _) = function(
                &[],
                &Function {
                    name: ExportedName::from("f"),
                    parameters: vec![LocalId(0)],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: ty.clone(),
                        usage: Usage::Read,
                    }],
                    result: ty.clone(),
                    body: Block {
                        lets: vec![],
                        value: Box::new(calculation),
                    },
                },
            );
            assert_eq!(lowered.body, [go::Statement::Return(expected)]);
        }
    }

    #[test]
    fn when_lower_with_arithmetic_on_literals_then_returns_type_argument() {
        let ty = Type::Integer(Integer::I8);
        let [seven, two] = [7, 2].map(|magnitude| {
            let sign = Sign::Positive;
            let kind = Kind::Integer {
                ty: Integer::I8,
                sign,
                magnitude,
            };
            Box::new(Expr {
                ty: ty.clone(),
                kind,
            })
        });
        let calculation = Kind::Arithmetic {
            operator: Arithmetic::Divide(Division::Quotient),
            left: seven,
            right: two,
        };
        let (lowered, _) = function(
            &[],
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![],
                locals: vec![],
                result: ty.clone(),
                body: Block {
                    lets: vec![],
                    value: Box::new(Expr {
                        ty,
                        kind: calculation,
                    }),
                },
            },
        );
        let expected = go::Expr::Call {
            callee: go::Callee::Helper {
                helper: HelperName::Div,
                type_argument: Some(Integer::I8),
            },
            arguments: vec![
                go::Expr::Integer {
                    sign: Sign::Positive,
                    magnitude: 7,
                },
                go::Expr::Integer {
                    sign: Sign::Positive,
                    magnitude: 2,
                },
            ],
        };
        assert_eq!(lowered.body, [go::Statement::Return(expected)]);
    }

    #[test]
    fn when_lower_with_calculations_then_returns_the_helpers_they_call() {
        let ty = Type::Integer(Integer::I8);
        let local = || {
            let kind = Kind::Local(LocalId(0));
            Box::new(Expr {
                ty: ty.clone(),
                kind,
            })
        };
        let arithmetic = |operator, right| Kind::Arithmetic {
            operator,
            left: local(),
            right,
        };
        let two = Box::new(Expr {
            ty: ty.clone(),
            kind: Kind::Integer {
                ty: Integer::I8,
                sign: Sign::Positive,
                magnitude: 2,
            },
        });
        let quotient = Arithmetic::Divide(Division::Quotient);
        let cases = [
            (arithmetic(Arithmetic::Add, local()), vec![HelperName::Add]),
            (arithmetic(quotient, local()), vec![HelperName::Div]),
            (arithmetic(quotient, two), vec![]),
            (Kind::Negative(local()), vec![HelperName::Neg]),
        ];
        for (kind, expected) in cases {
            let (_, helpers) = function(
                &[],
                &Function {
                    name: ExportedName::from("f"),
                    parameters: vec![LocalId(0)],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: ty.clone(),
                        usage: Usage::Read,
                    }],
                    result: ty.clone(),
                    body: Block {
                        lets: vec![],
                        value: Box::new(Expr {
                            ty: ty.clone(),
                            kind,
                        }),
                    },
                },
            );
            assert_eq!(helpers, BTreeSet::from_iter(expected));
        }
    }

    #[test]
    fn when_lower_with_minus_then_returns_type_argument_for_literal() {
        let ty = Type::Integer(Integer::I8);
        let lowest = Kind::Integer {
            ty: Integer::I8,
            sign: Sign::Negative,
            magnitude: 128,
        };
        let written = go::Expr::Integer {
            sign: Sign::Negative,
            magnitude: 128,
        };
        let local = go::Expr::Local(Scope::default().introduce("a"));
        let cases = [
            (lowest, Some(Integer::I8), written),
            (Kind::Local(LocalId(0)), None, local),
        ];
        for (operand, type_argument, argument) in cases {
            let operand = Box::new(Expr {
                ty: ty.clone(),
                kind: operand,
            });
            let (lowered, _) = function(
                &[],
                &Function {
                    name: ExportedName::from("f"),
                    parameters: vec![LocalId(0)],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: ty.clone(),
                        usage: Usage::Read,
                    }],
                    result: ty.clone(),
                    body: Block {
                        lets: vec![],
                        value: Box::new(Expr {
                            ty: ty.clone(),
                            kind: Kind::Negative(operand),
                        }),
                    },
                },
            );
            let helper = HelperName::Neg;
            let expected = go::Expr::Call {
                callee: go::Callee::Helper {
                    helper,
                    type_argument,
                },
                arguments: vec![argument],
            };
            assert_eq!(lowered.body, [go::Statement::Return(expected)]);
        }
    }

    #[test]
    fn when_lower_with_if_in_let_then_returns_branches_that_assign_the_variable() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let branch = |value| Block {
            lets: vec![],
            value: Box::new(bool(Kind::Bool(value))),
        };
        let [first, second] = [0, 1].map(LocalId);
        let (lowered, _) = function(
            &[],
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![first],
                locals: ["a", "b"]
                    .map(|name| Local {
                        name: name.to_string(),
                        ty: Type::Bool,
                        usage: Usage::Read,
                    })
                    .into(),
                result: Type::Bool,
                body: Block {
                    lets: vec![Let {
                        local: second,
                        init: bool(Kind::If {
                            condition: Box::new(bool(Kind::Local(first))),
                            then: branch(true),
                            otherwise: branch(false),
                        }),
                    }],
                    value: Box::new(bool(Kind::Local(second))),
                },
            },
        );
        let [a, b] = ["a", "b"].map(|name| Scope::default().introduce(name));
        let assign = |value| go::Statement::Assign {
            name: b.clone(),
            value: go::Expr::Bool(value),
        };
        let expected = [
            go::Statement::Declare {
                name: b.clone(),
                ty: go::Type::Bool,
            },
            go::Statement::If {
                condition: go::Expr::Local(a),
                then: vec![assign(true)],
                otherwise: vec![assign(false)],
            },
            go::Statement::Return(go::Expr::Local(b.clone())),
        ];
        assert_eq!(lowered.body, expected);
    }

    #[test]
    fn when_lower_with_operation_on_an_if_then_returns_variable_declared_after_the_branches() {
        let ty = Type::Integer(Integer::I8);
        let [positive, negative] = [Sign::Positive, Sign::Negative];
        let integer = |sign, magnitude| Expr {
            ty: ty.clone(),
            kind: Kind::Integer {
                ty: Integer::I8,
                sign,
                magnitude,
            },
        };
        let branches = || {
            let branch = |sign| Block {
                lets: vec![],
                value: Box::new(integer(sign, 1)),
            };
            Box::new(Expr {
                ty: ty.clone(),
                kind: Kind::If {
                    condition: Box::new(Expr {
                        ty: Type::Bool,
                        kind: Kind::Bool(true),
                    }),
                    then: branch(positive),
                    otherwise: branch(negative),
                },
            })
        };
        let value = Scope::default().introduce("value");
        let lifted = || go::Expr::Local(value.clone());
        let written = |sign, magnitude| go::Expr::Integer { sign, magnitude };
        let helper = |helper| go::Callee::Helper {
            helper,
            type_argument: None,
        };
        let cases = [
            (
                Kind::Negative(branches()),
                go::Expr::Call {
                    callee: helper(HelperName::Neg),
                    arguments: vec![lifted()],
                },
            ),
            (
                Kind::Arithmetic {
                    operator: Arithmetic::Add,
                    left: branches(),
                    right: Box::new(integer(positive, 2)),
                },
                go::Expr::Call {
                    callee: helper(HelperName::Add),
                    arguments: vec![lifted(), written(positive, 2)],
                },
            ),
            (
                Kind::Arithmetic {
                    operator: Arithmetic::Divide(Division::Quotient),
                    left: branches(),
                    right: Box::new(integer(positive, 2)),
                },
                go::Expr::Division {
                    operator: Division::Quotient,
                    dividend: Box::new(lifted()),
                    divisor: go::Divisor::new(positive, 2).unwrap(),
                },
            ),
            (
                Kind::Call {
                    function: ExportedName::from("g"),
                    arguments: vec![*branches()],
                },
                go::Expr::Call {
                    callee: go::Callee::Item(ExportedName::from("g")),
                    arguments: vec![lifted()],
                },
            ),
        ];
        for (kind, expected) in cases {
            let (lowered, _) = function(
                &[],
                &Function {
                    name: ExportedName::from("f"),
                    parameters: vec![],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: ty.clone(),
                        usage: Usage::Read,
                    }],
                    result: ty.clone(),
                    body: Block {
                        lets: vec![Let {
                            local: LocalId(0),
                            init: Expr {
                                ty: ty.clone(),
                                kind,
                            },
                        }],
                        value: Box::new(Expr {
                            ty: ty.clone(),
                            kind: Kind::Local(LocalId(0)),
                        }),
                    },
                },
            );
            let assign = |sign| go::Statement::Assign {
                name: value.clone(),
                value: written(sign, 1),
            };
            let a = Scope::default().introduce("a");
            let expected = [
                go::Statement::Declare {
                    name: value.clone(),
                    ty: go::Type::Integer(Integer::I8),
                },
                go::Statement::If {
                    condition: go::Expr::Bool(true),
                    then: vec![assign(positive)],
                    otherwise: vec![assign(negative)],
                },
                go::Statement::Var {
                    name: a.clone(),
                    ty: go::Type::Integer(Integer::I8),
                    init: expected,
                },
                go::Statement::Return(go::Expr::Local(a)),
            ];
            assert_eq!(lowered.body, expected);
        }
    }

    #[test]
    fn when_lower_with_if_after_other_arguments_then_returns_variables_for_those_that_call() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let local = || Kind::Local(LocalId(0));
        let called = |function: &str, arguments| Kind::Call {
            function: ExportedName::from(function),
            arguments,
        };
        let not = |kind| bool(Kind::Not(Box::new(bool(kind))));
        let branch = |value| Block {
            lets: vec![],
            value: Box::new(bool(Kind::Bool(value))),
        };
        let branches = Kind::If {
            condition: Box::new(bool(local())),
            then: branch(true),
            otherwise: branch(false),
        };
        let arguments = vec![
            not(local()),
            not(called("g", vec![])),
            bool(branches),
            bool(called("g", vec![])),
        ];
        let (lowered, _) = function(
            &[],
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![LocalId(0)],
                locals: vec![Local {
                    name: "a".to_string(),
                    ty: Type::Bool,
                    usage: Usage::Read,
                }],
                result: Type::Bool,
                body: Block {
                    lets: vec![],
                    value: Box::new(bool(called("h", arguments))),
                },
            },
        );

        let a = Scope::default().introduce("a");
        let value = Scope::default().introduce("value");
        let value2 = Scope::default().introduce("value2");
        let called = |function: &str, arguments| go::Expr::Call {
            callee: go::Callee::Item(ExportedName::from(function)),
            arguments,
        };
        let not = |operand| go::Expr::Not(Box::new(operand));
        let assign = |value| go::Statement::Assign {
            name: value2.clone(),
            value: go::Expr::Bool(value),
        };
        let expected = [
            go::Statement::Var {
                name: value.clone(),
                ty: go::Type::Bool,
                init: not(called("g", vec![])),
            },
            go::Statement::Declare {
                name: value2.clone(),
                ty: go::Type::Bool,
            },
            go::Statement::If {
                condition: go::Expr::Local(a.clone()),
                then: vec![assign(true)],
                otherwise: vec![assign(false)],
            },
            go::Statement::Return(called(
                "h",
                vec![
                    not(go::Expr::Local(a)),
                    go::Expr::Local(value),
                    go::Expr::Local(value2.clone()),
                    called("g", vec![]),
                ],
            )),
        ];
        assert_eq!(lowered.body, expected);
    }

    #[test]
    fn when_lower_with_if_on_the_right_of_comparison_then_returns_call_on_the_left_before_it() {
        let bool = |kind| {
            Box::new(Expr {
                ty: Type::Bool,
                kind,
            })
        };
        let branch = |value| Block {
            lets: vec![],
            value: bool(Kind::Bool(value)),
        };
        let operator = Operator::Equality(Equality::Equal);
        let comparison = Kind::Binary {
            operator,
            left: bool(Kind::Call {
                function: ExportedName::from("g"),
                arguments: vec![],
            }),
            right: bool(Kind::Binary {
                operator: Operator::Logical(Logical::And),
                left: bool(Kind::If {
                    condition: bool(Kind::Bool(true)),
                    then: branch(true),
                    otherwise: branch(false),
                }),
                right: bool(Kind::Bool(true)),
            }),
        };
        let (lowered, _) = function(
            &[],
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![],
                locals: vec![],
                result: Type::Bool,
                body: Block {
                    lets: vec![],
                    value: bool(comparison),
                },
            },
        );

        let value = Scope::default().introduce("value");
        let value2 = Scope::default().introduce("value2");
        let assign = |value| go::Statement::Assign {
            name: value2.clone(),
            value: go::Expr::Bool(value),
        };
        let expected = [
            go::Statement::Var {
                name: value.clone(),
                ty: go::Type::Bool,
                init: go::Expr::Call {
                    callee: go::Callee::Item(ExportedName::from("g")),
                    arguments: vec![],
                },
            },
            go::Statement::Declare {
                name: value2.clone(),
                ty: go::Type::Bool,
            },
            go::Statement::If {
                condition: go::Expr::Bool(true),
                then: vec![assign(true)],
                otherwise: vec![assign(false)],
            },
            go::Statement::Return(go::Expr::Binary {
                operator,
                left: Box::new(go::Expr::Local(value)),
                right: Box::new(go::Expr::Binary {
                    operator: Operator::Logical(Logical::And),
                    left: Box::new(go::Expr::Local(value2.clone())),
                    right: Box::new(go::Expr::Bool(true)),
                }),
            }),
        ];
        assert_eq!(lowered.body, expected);
    }

    #[test]
    fn when_lower_with_block_on_the_right_of_logical_then_returns_branch_that_skips_it() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let [first, second] = [0, 1].map(LocalId);
        let [a, b, value] = ["a", "b", "value"].map(|name| Scope::default().introduce(name));
        for operator in [Logical::And, Logical::Or] {
            let logical = || Kind::Binary {
                operator: Operator::Logical(operator),
                left: Box::new(bool(Kind::Local(first))),
                right: Box::new(bool(Kind::Block(Block {
                    lets: vec![Let {
                        local: second,
                        init: bool(Kind::Bool(true)),
                    }],
                    value: Box::new(bool(Kind::Local(second))),
                }))),
            };
            let branches = |receive: &dyn Fn(go::Expr) -> go::Statement| {
                let var = go::Statement::Var {
                    name: b.clone(),
                    ty: go::Type::Bool,
                    init: go::Expr::Bool(true),
                };
                let right = vec![var, receive(go::Expr::Local(b.clone()))];
                let (then, otherwise) = match operator {
                    Logical::And => (right, vec![receive(go::Expr::Bool(false))]),
                    Logical::Or => (vec![receive(go::Expr::Bool(true))], right),
                };
                go::Statement::If {
                    condition: go::Expr::Local(a.clone()),
                    then,
                    otherwise,
                }
            };
            let assigned = branches(&|assigned| go::Statement::Assign {
                name: value.clone(),
                value: assigned,
            });
            let declare = go::Statement::Declare {
                name: value.clone(),
                ty: go::Type::Bool,
            };
            let negated = go::Expr::Not(Box::new(go::Expr::Local(value.clone())));
            let cases = [
                (logical(), vec![branches(&go::Statement::Return)]),
                (
                    Kind::Not(Box::new(bool(logical()))),
                    vec![declare, assigned, go::Statement::Return(negated)],
                ),
            ];
            for (kind, expected) in cases {
                let (lowered, _) = function(
                    &[],
                    &Function {
                        name: ExportedName::from("f"),
                        parameters: vec![first],
                        locals: ["a", "b"]
                            .map(|name| Local {
                                name: name.to_string(),
                                ty: Type::Bool,
                                usage: Usage::Read,
                            })
                            .into(),
                        result: Type::Bool,
                        body: Block {
                            lets: vec![],
                            value: Box::new(bool(kind)),
                        },
                    },
                );
                assert_eq!(lowered.body, expected, "{operator:?}");
            }
        }
    }

    #[test]
    fn when_lower_with_block_as_condition_then_returns_it_in_a_scope_before_the_if() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let branch = |value| Block {
            lets: vec![],
            value: Box::new(bool(Kind::Bool(value))),
        };
        let [first, second] = [0, 1].map(LocalId);
        let condition = Kind::Block(Block {
            lets: vec![Let {
                local: second,
                init: bool(Kind::Local(first)),
            }],
            value: Box::new(bool(Kind::Local(second))),
        });
        let (lowered, _) = function(
            &[],
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![first],
                locals: ["a", "a"]
                    .map(|name| Local {
                        name: name.to_string(),
                        ty: Type::Bool,
                        usage: Usage::Read,
                    })
                    .into(),
                result: Type::Bool,
                body: Block {
                    lets: vec![],
                    value: Box::new(bool(Kind::If {
                        condition: Box::new(bool(condition)),
                        then: branch(true),
                        otherwise: branch(false),
                    })),
                },
            },
        );
        let a = Scope::default().introduce("a");
        let a2 = Scope::default().introduce("a2");
        let value = Scope::default().introduce("value");
        let expected = [
            go::Statement::Declare {
                name: value.clone(),
                ty: go::Type::Bool,
            },
            go::Statement::Block(vec![
                go::Statement::Var {
                    name: a2.clone(),
                    ty: go::Type::Bool,
                    init: go::Expr::Local(a),
                },
                go::Statement::Assign {
                    name: value.clone(),
                    value: go::Expr::Local(a2),
                },
            ]),
            go::Statement::If {
                condition: go::Expr::Local(value),
                then: vec![go::Statement::Return(go::Expr::Bool(true))],
                otherwise: vec![go::Statement::Return(go::Expr::Bool(false))],
            },
        ];
        assert_eq!(lowered.body, expected);
    }

    #[test]
    fn when_lower_with_block_at_the_end_of_a_block_then_returns_both_in_one_scope() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let [first, second] = [0, 1].map(LocalId);
        let inner = Block {
            lets: vec![Let {
                local: second,
                init: bool(Kind::Local(first)),
            }],
            value: Box::new(bool(Kind::Local(second))),
        };
        let (lowered, _) = function(
            &[],
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![],
                locals: ["a", "a"]
                    .map(|name| Local {
                        name: name.to_string(),
                        ty: Type::Bool,
                        usage: Usage::Read,
                    })
                    .into(),
                result: Type::Bool,
                body: Block {
                    lets: vec![Let {
                        local: first,
                        init: bool(Kind::Bool(true)),
                    }],
                    value: Box::new(bool(Kind::Block(inner))),
                },
            },
        );
        let a = Scope::default().introduce("a");
        let a2 = Scope::default().introduce("a2");
        let expected = [
            go::Statement::Var {
                name: a.clone(),
                ty: go::Type::Bool,
                init: go::Expr::Bool(true),
            },
            go::Statement::Var {
                name: a2.clone(),
                ty: go::Type::Bool,
                init: go::Expr::Local(a),
            },
            go::Statement::Return(go::Expr::Local(a2)),
        ];
        assert_eq!(lowered.body, expected);
    }

    #[test]
    fn when_lower_with_each_type_then_returns_one_go_type_for_all_strings() {
        let cases = [
            (Type::Bool, go::Type::Bool),
            (
                Type::Integer(Integer::Usize),
                go::Type::Integer(Integer::Usize),
            ),
            (Type::String, go::Type::String),
            (Type::Str, go::Type::String),
            (Type::Reference(Rc::new(Type::String)), go::Type::String),
        ];
        for (ty, expected) in cases {
            assert_eq!(super::ty(&[], &ty), expected);
        }
    }

    #[test]
    fn when_lower_with_strings_then_returns_the_operations_of_go() {
        let expr = |ty, kind| Box::new(Expr { ty, kind });
        let local = || expr(Type::String, Kind::Local(LocalId(0)));
        let called = |method| Kind::StrMethod {
            method,
            receiver: local(),
        };
        let a = || go::Expr::Local(Scope::default().introduce("a"));
        let text = |value: &str| go::Expr::Text(value.to_string());
        let length = go::Expr::Call {
            callee: go::Callee::Len,
            arguments: vec![a()],
        };
        let usize = Integer::Usize;
        let cases = [
            (Type::Str, Kind::Text("a\n".to_string()), text("a\n")),
            (
                Type::Reference(Rc::new(Type::String)),
                Kind::Borrow(local()),
                a(),
            ),
            (Type::String, called(StrMethod::ToString), a()),
            (
                Type::Bool,
                called(StrMethod::IsEmpty),
                go::Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: Box::new(a()),
                    right: Box::new(text("")),
                },
            ),
            (
                Type::Integer(usize),
                called(StrMethod::Len),
                go::Expr::Call {
                    callee: go::Callee::Conversion(go::Type::Integer(usize)),
                    arguments: vec![length],
                },
            ),
        ];
        for (ty, kind, expected) in cases {
            let (lowered, _) = function(
                &[],
                &Function {
                    name: ExportedName::from("f"),
                    parameters: vec![LocalId(0)],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: Type::String,
                        usage: Usage::Read,
                    }],
                    result: ty.clone(),
                    body: Block {
                        lets: vec![],
                        value: expr(ty, kind),
                    },
                },
            );
            assert_eq!(lowered.body, [go::Statement::Return(expected)]);
        }
    }

    #[test]
    fn when_lower_with_method_of_an_if_then_returns_the_branches_before_it() {
        let str = Type::Str;
        let text = |value: &str| {
            let kind = Kind::Text(value.to_string());
            Box::new(Expr {
                ty: str.clone(),
                kind,
            })
        };
        let branch = |value| Block {
            lets: vec![],
            value: text(value),
        };
        let condition = Expr {
            ty: Type::Bool,
            kind: Kind::Bool(true),
        };
        let receiver = Box::new(Expr {
            ty: str.clone(),
            kind: Kind::If {
                condition: Box::new(condition),
                then: branch("a"),
                otherwise: branch("b"),
            },
        });
        let (lowered, _) = function(
            &[],
            &Function {
                name: ExportedName::from("f"),
                parameters: vec![],
                locals: vec![],
                result: Type::String,
                body: Block {
                    lets: vec![],
                    value: Box::new(Expr {
                        ty: Type::String,
                        kind: Kind::StrMethod {
                            method: StrMethod::ToString,
                            receiver,
                        },
                    }),
                },
            },
        );
        let value = Scope::default().introduce("value");
        let assign = |text: &str| go::Statement::Assign {
            name: value.clone(),
            value: go::Expr::Text(text.to_string()),
        };
        let expected = [
            go::Statement::Declare {
                name: value.clone(),
                ty: go::Type::String,
            },
            go::Statement::If {
                condition: go::Expr::Bool(true),
                then: vec![assign("a")],
                otherwise: vec![assign("b")],
            },
            go::Statement::Return(go::Expr::Local(value.clone())),
        ];
        assert_eq!(lowered.body, expected);
    }
}
