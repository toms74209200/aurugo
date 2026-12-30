mod changes;
mod chars;
mod closures;
mod collections;
mod conditions;
mod derived;
mod floats;
mod generics;
mod integers;
mod iterators;
mod loops;
mod matching;
mod messages;
mod parts;
mod places;
mod ranges;
mod statements;
mod texts;
mod tuples;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::convert::identity;
use std::rc::Rc;

use crate::go;
use crate::library::{
    Back, Constructor, END, LastBy, Length, LibraryType, START, Shared, TupleSize,
};
use crate::lower::changes::{
    Changes, Moment, can_be_changed_by_a_call, parameter_reached_by, reached_by,
};
use crate::lower::collections::combined;
use crate::lower::conditions::form_of_matches;
use crate::lower::derived::Support;
use crate::lower::generics::Applied;
use crate::lower::loops::{Enclosing, Innermost};
use crate::lower::messages::{form_of_message, without_references};
use crate::lower::places::{Closing, Taken};
use crate::lower::ranges::form_of_within;
use crate::lower::statements::Destination;
use crate::lower::tuples::is_read_in_place;
use crate::maps::Combination;
use crate::names::{
    ExportedName, HelperName, LocalName, MAIN, Package, PackageName, ReachedBy, Scope,
};
use crate::parsed::Parsed;
use crate::primitive::{
    Ability, Arithmetic, Bitwise, Derived, Direction, Division, Equality, Float, Integer, Logical,
    Operator, Sign, Units,
};
use crate::program::{
    Access, Base, Call, Callee, ChangedBy, Closure, Constant, Content, DefaultId, Definition,
    Effect, Expr, Extraction, ExtractionWith, Failure, FieldPath, Function, FunctionId, Given,
    Held, Holder, Interface, Kind, Lent, Local, LocalId, Lookup, NamedConstant, ParameterId,
    ParsedId, Passing, Place, Position, Program, Reached, Receiver, Side, Step, Storage,
    StoredField, Type, TypeId, Walk,
};
use crate::sizes::{self, Element};

pub(crate) fn lower(package: &PackageName, program: &Program) -> go::Output {
    let named = Named {
        main: program.main,
        definitions: &program.definitions,
        traits: &program.traits,
        constants: &program.constants,
        functions: &program.functions,
        holders: &program.holders,
        parameters: &[],
    };
    let mut support = Support {
        named,
        ..Support::default()
    };
    let taken = program.names();
    let names = program.definitions.iter();
    let names = names.map(|source| generics::names(&taken, &source.type_parameters));
    let of_definitions: Vec<Vec<ExportedName>> = names.collect();
    let definitions = program.definitions.iter().zip(&of_definitions);
    let definitions = definitions.map(|(definition, parameters)| {
        let named = Named {
            parameters,
            ..named
        };
        let fields = |fields: &[(ExportedName, Type)]| {
            let fields = fields.iter();
            let lowered = |field| ty(named, field);
            fields
                .map(|(name, field)| (name.clone(), lowered(field)))
                .collect()
        };
        let content = match &definition.content {
            Content::Struct { fields, .. } => {
                let fields = fields.iter().map(|(stored, field)| {
                    let field = ty(named, field);
                    let field = match stored.storage {
                        Storage::Direct => field,
                        Storage::Boxed => go::Type::Box(Box::new(field)),
                    };
                    (stored.name.clone(), field)
                });
                go::Content::Struct(fields.collect())
            }
            Content::Units(units) => go::Content::Constants(units.clone()),
            Content::Variants { variants, .. } => {
                let variants = variants.iter();
                let variants = variants.map(|(name, inside)| (name.clone(), fields(inside)));
                go::Content::Interface(variants.collect())
            }
        };
        support.named = named;
        let type_parameters = generics::declared(named, &definition.type_parameters);
        let name = definition.name.clone();
        let derived = support.methods(definition);
        let lowered = go::Definition {
            name,
            type_parameters,
            content,
            derived,
        };
        support.packages.extend(ordered(&lowered.type_parameters));
        let packages = std::mem::take(&mut support.packages);
        (definition.module, lowered, packages)
    });
    let traits = program.traits.iter().map(|defined| {
        let methods = defined.methods.iter().map(|method| {
            let parameters = method.parameters.iter();
            let result = method.result.as_ref();
            go::InterfaceMethod {
                name: method.name.clone(),
                parameters: parameters.map(|parameter| ty(named, parameter)).collect(),
                result: result.map(|result| ty(named, result)),
            }
        });
        let lowered = go::Definition {
            name: defined.name.clone(),
            type_parameters: Vec::new(),
            content: go::Content::Methods(methods.collect()),
            derived: Vec::new(),
        };
        (defined.module, lowered, BTreeSet::new())
    });
    let definitions: Vec<_> = definitions.chain(traits).collect();
    let names = program.functions.iter();
    let names = names.map(|source| generics::names(&taken, &source.type_parameters));
    let names: Vec<Vec<ExportedName>> = names.collect();
    let functions = program.functions.iter().zip(&names);
    let functions = functions.map(|(source, parameters)| {
        support.named.parameters = parameters;
        let lowered = function(&mut support, source);
        support.packages.extend(ordered(&lowered.type_parameters));
        let packages = std::mem::take(&mut support.packages);
        (source.module, lowered, packages)
    });
    let functions: Vec<_> = functions.collect();
    let constants = program.constants.iter().map(|source| {
        let lowered = constant(&mut support, source);
        let packages = std::mem::take(&mut support.packages);
        (source.initializer.module, lowered, packages)
    });
    let constants: Vec<_> = constants.collect();
    let debugged = with_debugged(&mut support, &of_definitions, BTreeMap::new());
    let definitions = definitions.into_iter().zip((0..).map(TypeId));
    let definitions = definitions.map(|((module, definition, packages), id)| {
        let debugged = debugged.get(&id).cloned();
        let derived = definition.derived.into_iter().chain(debugged).collect();
        let definition = go::Definition {
            derived,
            ..definition
        };
        (module, definition, packages)
    });
    let definitions: Vec<_> = definitions.collect();
    let holders = program.holders.iter().map(|holder| {
        let Held { ty, .. } = holder.held;
        let Definition { module, name, .. } = &program.definitions[ty.0];
        let value = go::Type::Named(name.clone().into());
        let lowered = go::Definition {
            name: holder.name.clone(),
            type_parameters: Vec::new(),
            content: go::Content::Struct(vec![(holder.value.clone(), value)]),
            derived: Vec::new(),
        };
        (*module, lowered, BTreeSet::new())
    });
    let methods = program.holders.iter().flat_map(|holder| {
        let Held { ty, .. } = holder.held;
        let module = program.definitions[ty.0].module;
        let methods = holder.methods.iter().map(|(name, FunctionId(id))| {
            let (_, called, _) = &functions[*id];
            (module, forwarding(holder, name, called), BTreeSet::new())
        });
        methods.collect::<Vec<_>>()
    });
    let methods: Vec<_> = methods.collect();
    let parameters = definitions.iter();
    let parameters = parameters.flat_map(|(_, definition, _)| &definition.type_parameters);
    let declared = functions.iter();
    let declared = declared.flat_map(|(_, function, _)| &function.type_parameters);
    let parameters = parameters.chain(declared);
    let last_by = support.last_by;
    let counting = match last_by {
        LastBy::Asking => None,
        LastBy::Counting => Some(HelperName::LenOf),
    };
    let helpers = support.helpers.iter().chain(&counting);
    let helpers = helpers.fold(BTreeSet::new(), with_needed);
    let abilities: Vec<Ability> = parameters
        .map(|parameter| parameter.constraint.ability)
        .collect();
    let has_integers = abilities.contains(&Ability::Calculated)
        || helpers.iter().any(|helper| helper.needs_integers());
    let integer = has_integers.then_some(Shared::Integer);
    let looked_up = helpers.contains(&HelperName::GetValue);
    let looked_up = looked_up.then_some(LibraryType::Option);
    let library = program.library().into_iter().chain(looked_up);
    let library = library.map(Shared::Library);
    let lengths = Length::ALL.into_iter().filter(|length| {
        helpers.contains(&HelperName::LenOf)
            && length.needed_by() <= last_by
            && helpers.contains(&length.iterator())
    });
    let backs = Back::ALL.into_iter().filter(|back| {
        helpers.contains(&HelperName::NextBack)
            && back.needed_by() <= last_by
            && helpers.contains(&back.iterator())
    });
    let methods_of_iterators = lengths.map(Shared::Length).chain(backs.map(Shared::Back));
    let methods_of_iterators = methods_of_iterators.collect::<Vec<_>>();
    let helpers = helpers.into_iter().map(Shared::Helper);
    let helpers = helpers.chain(methods_of_iterators);
    let of_tuples = support.of_tuples.into_iter();
    let of_tuples = of_tuples.map(Shared::TupleFunction);
    let helpers = helpers.chain(of_tuples);
    let definitions = definitions.into_iter().chain(holders);
    let definitions = definitions
        .map(|(module, definition, packages)| (module, go::Part::Definition(definition), packages));
    let functions = functions.into_iter().zip((0..).map(FunctionId));
    let functions = functions.map(|((module, function, packages), id)| {
        let part = match program.main == Some(id) {
            true => go::Part::Main(function.body),
            false => go::Part::Function(function),
        };
        (module, part, packages)
    });
    let methods = methods
        .into_iter()
        .map(|(module, method, packages)| (module, go::Part::Function(method), packages));
    let functions = functions.chain(methods);
    let constants = constants
        .into_iter()
        .map(|(module, constant, packages)| (module, go::Part::Constant(constant), packages));
    let declared = definitions.chain(constants).chain(functions);
    let files = declared.fold(
        BTreeMap::new(),
        |mut files, (module, declared, packages)| {
            let file = files.remove(&module);
            let file = file.unwrap_or_else(|| go::File::from(package));
            files.insert(module, file.with(declared, packages));
            files
        },
    );
    go::Output {
        files,
        shared: integer.into_iter().chain(library).chain(helpers).collect(),
    }
}

fn with_debugged<'a>(
    support: &mut Support<'a>,
    names: &'a [Vec<ExportedName>],
    mut known: BTreeMap<TypeId, go::DerivedMethods>,
) -> BTreeMap<TypeId, go::DerivedMethods> {
    let definitions = support.named.definitions;
    let left = support.debugged.iter().find_map(|id| {
        let definition = &definitions[id.0];
        let debugged = definition.debugged.as_ref()?;
        (!known.contains_key(id)).then_some((*id, definition, debugged))
    });
    let Some((id, definition, debugged)) = left else {
        return known;
    };
    support.named = Named {
        parameters: &names[id.0],
        ..support.named
    };
    known.insert(id, support.debug_methods(definition, debugged));
    with_debugged(support, names, known)
}

fn with_needed(known: BTreeSet<HelperName>, helper: &HelperName) -> BTreeSet<HelperName> {
    let needed = helper.needed().iter().fold(known, with_needed);
    needed.into_iter().chain([*helper]).collect()
}

fn forwarding(holder: &Holder, name: &ExportedName, called: &go::Function) -> go::Function {
    let itself = go::Type::Named(holder.name.clone().into());
    let (received, parameters) = called.parameters.split_at(1);
    let held = received.iter().map(|(name, ty)| {
        let value = go::Expr::Field {
            receiver: Box::new(go::Expr::Local(name.clone())),
            field: go::Member::Exported(holder.value.clone()),
        };
        match ty {
            go::Type::Pointer(_) => {
                let itself = go::Type::Pointer(Box::new(itself.clone()));
                ((name.clone(), itself), go::Expr::Pointer(Box::new(value)))
            }
            _ => ((name.clone(), itself.clone()), value),
        }
    });
    let (receivers, held): (Vec<_>, Vec<go::Expr>) = held.unzip();
    let passed = parameters.iter();
    let passed = passed.map(|(name, _)| go::Expr::Local(name.clone()));
    let callee = go::Callee::Item(called.name.clone().into());
    let arguments = held.into_iter().chain(passed).collect();
    let body = match called.result {
        Some(_) => go::Statement::Return(Some(go::Expr::Call { callee, arguments })),
        None => go::Statement::Call { callee, arguments },
    };
    go::Function {
        name: name.clone(),
        type_parameters: Vec::new(),
        receiver: receivers.into_iter().next(),
        parameters: parameters.to_vec(),
        result: called.result.clone(),
        body: vec![body],
    }
}

fn holder<'a>(named: Named<'a>, value: &Type, object: &Type) -> Option<&'a Holder> {
    let value = without_references(value);
    let object = match object {
        Type::Box(object) | Type::Reference(object) => object,
        object => object,
    };
    let mut holders = named.holders.iter();
    holders.find(|Holder { held, .. }| match (value, object) {
        (Type::Defined(ty, _), Type::Object(by)) => *held == Held { ty: *ty, by: *by },
        _ => false,
    })
}

fn ordered(parameters: &[go::TypeParameter]) -> Option<Package> {
    let mut abilities = parameters
        .iter()
        .map(|parameter| parameter.constraint.ability);
    abilities
        .any(|ability| ability == Ability::Ordered)
        .then_some(Package::Cmp)
}

#[derive(Clone, Copy, Default)]
struct Named<'a> {
    main: Option<FunctionId>,
    definitions: &'a [Definition],
    traits: &'a [Interface],
    constants: &'a [NamedConstant],
    functions: &'a [Function],
    holders: &'a [Holder],
    parameters: &'a [ExportedName],
}

impl<'a> Named<'a> {
    fn value(self, name: &ExportedName) -> Option<&'a Constant> {
        let mut constants = self.constants.iter();
        let constant = constants.find(|constant| constant.initializer.name == *name)?;
        constant.value.as_ref()
    }
}

fn pointee(ty: &Type) -> Option<&Type> {
    match ty {
        Type::MutableReference(to) if !matches!(**to, Type::Slice(_)) => Some(to),
        _ => None,
    }
}

fn ty(named: Named<'_>, written: &Type) -> go::Type {
    match written {
        Type::Bool => go::Type::Bool,
        Type::Integer(integer) => go::Type::Integer(*integer),
        Type::Float(float) => go::Type::Float(*float),
        Type::Char => go::Type::Rune,
        Type::ExitCode => go::Type::Integer(Integer::U8),
        Type::ParseError(error) => go::Type::Named(LibraryType::ParseError(*error).name().into()),
        Type::IntErrorKind => go::Type::Named(LibraryType::IntErrorKind.name().into()),
        Type::Str | Type::String => go::Type::String,
        Type::Defined(id, _) => {
            go::Type::Named(item(named, written, &named.definitions[id.0].name))
        }
        Type::Object(id) => go::Type::Named(named.traits[id.0].name.clone().into()),
        Type::Parameter(id) => go::Type::Named(named.parameters[id.0].clone().into()),
        Type::Reference(to) | Type::MutableReference(to) => match pointee(written) {
            Some(to) => go::Type::Pointer(Box::new(ty(named, to))),
            None => ty(named, to),
        },
        Type::Box(inside) => match &**inside {
            object @ Type::Object(_) => ty(named, object),
            inside => go::Type::Pointer(Box::new(ty(named, inside))),
        },
        Type::Option(value) => go::Type::Option(Box::new(ty(named, value))),
        Type::Result(value, error) => {
            let [value, error] = [value, error].map(|inside| Box::new(ty(named, inside)));
            go::Type::Result(value, error)
        }
        Type::Vec(element) | Type::Slice(element) => go::Type::Slice(Box::new(ty(named, element))),
        Type::HashMap(key, value) => {
            let [key, value] = [key, value].map(|inside| Box::new(ty(named, inside)));
            go::Type::Map(key, value)
        }
        Type::HashSet(member) => {
            let member = Box::new(ty(named, member));
            go::Type::Map(member, Box::new(go::Type::Empty))
        }
        Type::Unit => go::Type::Empty,
        Type::Tuple(parts) => {
            let name = LibraryType::Tuple(TupleSize::of(parts)).name();
            go::Type::Named(item(named, written, &name))
        }
        Type::Function {
            parameters, result, ..
        } => {
            let parameters = parameters.iter().map(|parameter| ty(named, parameter));
            let result = result.as_ref();
            go::Type::Closure {
                parameters: parameters.collect(),
                result: result.map(|result| Box::new(ty(named, result))),
            }
        }
        Type::Iterator(..) => go::Type::Named(item(named, written, &LibraryType::Iterator.name())),
        Type::Range(kind, _) => {
            go::Type::Named(item(named, written, &LibraryType::Range(*kind).name()))
        }
    }
}

fn item(named: Named<'_>, of: &Type, name: &ExportedName) -> go::Instance {
    let arguments = match of {
        Type::Defined(_, arguments) => arguments.iter().collect(),
        Type::Tuple(parts) => parts.iter().collect(),
        Type::Iterator(inside, _) | Type::Range(_, inside) => vec![inside],
        _ => Vec::new(),
    };
    let arguments = arguments.into_iter();
    go::Instance {
        name: name.clone(),
        arguments: arguments.map(|argument| ty(named, argument)).collect(),
    }
}

fn name_of_value(ty: &Type) -> &'static str {
    match ty {
        Type::Reference(to) => name_of_value(to),
        Type::Option(_) => "option",
        Type::Result(..) => "result",
        Type::Iterator(..) => "iterator",
        Type::Bool
        | Type::Integer(_)
        | Type::Float(_)
        | Type::Char
        | Type::ExitCode
        | Type::ParseError(_)
        | Type::IntErrorKind
        | Type::Str
        | Type::String
        | Type::Defined(..)
        | Type::Object(_)
        | Type::Parameter(_)
        | Type::MutableReference(_)
        | Type::Box(_)
        | Type::Vec(_)
        | Type::Slice(_)
        | Type::HashMap(..)
        | Type::HashSet(_)
        | Type::Unit
        | Type::Tuple(_)
        | Type::Function { .. }
        | Type::Range(..) => "value",
    }
}

fn type_argument(calculated: &go::Type, operands: &[go::Expr]) -> Option<go::Type> {
    let is_literal = |operand: &go::Expr| {
        matches!(
            operand,
            go::Expr::Integer { .. } | go::Expr::Named(_) | go::Expr::Float(_) | go::Expr::Byte(_)
        )
    };
    let is_untyped = operands.iter().all(is_literal);
    is_untyped.then(|| calculated.clone())
}

fn is(constructor: Constructor, value: go::Expr) -> go::Expr {
    let holds = |field| {
        let receiver = Box::new(value);
        go::Expr::Field { receiver, field }
    };
    match constructor {
        Constructor::Some => holds(go::Member::IsSome),
        Constructor::None => go::Expr::Not(Box::new(holds(go::Member::IsSome))),
        Constructor::Ok => holds(go::Member::IsOk),
        Constructor::Err => go::Expr::Not(Box::new(holds(go::Member::IsOk))),
    }
}

fn boxed(value: go::Expr) -> go::Expr {
    go::Expr::Call {
        callee: go::Callee::NewBox,
        arguments: vec![value],
    }
}

fn inside_box(inside: &Type, pointer: go::Expr) -> go::Expr {
    match inside {
        Type::Object(_) => pointer,
        _ => go::Expr::Pointee(Box::new(pointer)),
    }
}

fn member(receiver: go::Expr, field: &StoredField) -> go::Expr {
    let value = go::Expr::Field {
        receiver: Box::new(receiver),
        field: go::Member::Exported(field.name.clone()),
    };
    match field.storage {
        Storage::Direct => value,
        Storage::Boxed => go::Expr::Unboxed(Box::new(value)),
    }
}

fn is_exact(value: &go::Expr, expected: &go::Type) -> bool {
    match value {
        go::Expr::Integer { .. }
        | go::Expr::Named(go::NamedNumber::Limit(_) | go::NamedNumber::UintSize) => {
            *expected == go::Type::Integer(Integer::Isize)
        }
        go::Expr::Named(go::NamedNumber::Float(..)) | go::Expr::Float(_) => {
            *expected == go::Type::Float(Float::F64)
        }
        go::Expr::Character(_) => *expected == go::Type::Rune,
        go::Expr::Byte(_) => false,
        go::Expr::Struct { item, .. } => *expected == go::Type::Named(item.clone()),
        _ => true,
    }
}

fn converted(value: go::Expr, expected: go::Type) -> go::Expr {
    match is_exact(&value, &expected) {
        true => value,
        false => go::Expr::Call {
            callee: go::Callee::Conversion(expected),
            arguments: vec![value],
        },
    }
}

fn function(support: &mut Support<'_>, source: &Function) -> go::Function {
    let mut scope = Scope::default();
    if support.named.main.is_some() {
        scope.introduce(MAIN);
    }
    let locals = source.receiver.iter().map(|receiver| receiver.local);
    let locals = locals.chain(source.parameters.iter().copied());
    let names = locals.map(|id| (id, scope.introduce(&source.locals[id.0].name)));
    let names: HashMap<LocalId, LocalName> = names.collect();
    let named = support.named;
    let parameter = |id: &LocalId| {
        let of = ty(named, &source.locals[id.0].ty);
        (names[id].clone(), of)
    };
    let parameters = source.parameters.iter().map(parameter);
    let (receiver, first) = match source.receiver {
        None => (None, None),
        Some(Receiver { local, position }) => match position {
            Position::BeforeName => (Some(parameter(&local)), None),
            Position::FirstParameter => (None, Some(parameter(&local))),
        },
    };
    let functions = support.taken(&mut scope, &source.functions);
    let parameters: Vec<_> = first.into_iter().chain(parameters).collect();
    let of_receiver = source.of().map_or(Vec::new(), |(_, parameters)| parameters);
    let type_parameters = generics::declared(support.named, &source.type_parameters);
    let type_parameters = type_parameters.into_iter().zip((0..).map(ParameterId));
    let type_parameters = type_parameters.filter(|(_, id)| !of_receiver.contains(id));
    let type_parameters = type_parameters.map(|(parameter, _)| parameter).collect();
    let parameters = parameters.into_iter().chain(functions).collect();
    let result = source
        .result
        .as_ref()
        .map(|result| ty(support.named, result));

    let mut lowering = Lowering {
        support,
        locals: &source.locals,
        defaults: &source.defaults,
        parsed: &source.parsed,
        names: HashMap::new(),
        matched: HashMap::new(),
        read: HashSet::new(),
        values: HashSet::new(),
        closing: HashMap::new(),
        after: Vec::new(),
        keeps_maps: false,
        scope,
        changes: Changes::default(),
        loops: Vec::new(),
        innermost: Innermost::Loop,
        labels: Scope::default(),
    };
    for (local, name) in names {
        lowering.named(local, name.clone());
        let definitions = lowering.support.named.definitions;
        let by = parameter_reached_by(definitions, &source.locals[local.0].ty);
        lowering.scope.reached(&name, by);
    }
    let body = lowering.whole_body(&source.body, result.as_ref());
    go::Function {
        name: source.name.clone(),
        type_parameters,
        receiver,
        parameters,
        result,
        body,
    }
}

fn constant(support: &mut Support<'_>, source: &NamedConstant) -> go::Constant {
    let mut used = Support {
        named: support.named,
        ..Support::default()
    };
    let go::Function { name, body, .. } = function(&mut used, &source.initializer);
    let ty = ty(support.named, &source.ty);
    let calculated = match <[go::Statement; 1]>::try_from(body) {
        Ok([go::Statement::Return(Some(value))]) => value,
        body => {
            let closure = go::Closure {
                parameters: Vec::new(),
                result: Some(ty.clone()),
                body: body.map_or_else(identity, Vec::from),
            };
            go::Expr::Call {
                callee: go::Callee::Value(Box::new(go::Expr::Closure(closure))),
                arguments: Vec::new(),
            }
        }
    };
    let kept = match source.value {
        None => go::Kept::Variable,
        Some(_) => go::Kept::Constant,
    };
    let value = match &source.value {
        Some(value) if !calculated.is_constant() => matching::expression(value),
        Some(_) | None => {
            support.add(used);
            calculated
        }
    };
    go::Constant {
        kept,
        name,
        ty,
        value,
    }
}

struct Lowering<'a, 'd> {
    support: &'a mut Support<'d>,
    locals: &'a [Local<Type>],
    defaults: &'a [Expr<Type>],
    parsed: &'a [Parsed],
    names: HashMap<LocalId, LocalName>,
    matched: HashMap<LocalId, go::Expr>,
    read: HashSet<LocalId>,
    values: HashSet<LocalId>,
    closing: HashMap<LocalId, Closing>,
    after: Vec<go::Statement>,
    keeps_maps: bool,
    scope: Scope,
    changes: Changes,
    loops: Vec<Enclosing>,
    innermost: Innermost,
    labels: Scope,
}

struct Called {
    before: Vec<go::Statement>,
    callee: go::Callee,
    arguments: Vec<go::Expr>,
    after: Vec<go::Statement>,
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

fn iterator_over(given: Given) -> HelperName {
    match given {
        Given::ByValue => HelperName::IterSlice,
        Given::ByPointer => HelperName::IterPointers,
    }
}

fn form_by_effect(ty: &Type) -> Form {
    match ty {
        Type::Function { effect, .. } | Type::Iterator(_, effect) if *effect >= Effect::Outside => {
            Form::ExpressionAfterStatements
        }
        _ => Form::Expression,
    }
}

fn is_changing(source: &Expr<Type>) -> bool {
    match &source.kind {
        Kind::Call(call) => {
            let mut operands = call.operands().into_iter();
            operands.any(|operand| operand.ty.lends_to_change())
        }
        Kind::Consumed { iterator, .. } => {
            matches!(iterator.ty, Type::Iterator(_, Effect::Behind))
        }
        _ => false,
    }
}

fn makes_entry(place: &Place<Type>) -> bool {
    match place.steps.last() {
        Some(Step::Value { access, .. }) => match access {
            Access::Entry { .. } => true,
            Access::Unwrapped(_) | Access::IfAny | Access::Present => false,
        },
        _ => false,
    }
}

fn form_of_place(place: &Place<Type>) -> Form {
    let forms = place.steps.iter().map(|step| match step {
        Step::Field(..) | Step::Unboxed(_) => Form::Expression,
        Step::Element(index) => form(index),
        Step::Part(cut) => {
            let forms = cut.ends().iter().map(|end| form(end));
            forms.fold(Form::Expression, Form::max)
        }
        Step::Value { key, access, .. } => {
            let forms = access.arguments().map(|argument| form(argument));
            forms.fold(form(key), Form::max)
        }
    });
    let one = |operand: &Expr<Type>| usize::from(!is_read_in_place(operand));
    let calls = |step: &Step<Type>| match step {
        Step::Field(..) | Step::Unboxed(_) => 0,
        Step::Element(index) => one(index),
        Step::Part(cut) => cut.ends().iter().map(|end| one(end)).sum(),
        Step::Value { key, access, .. } => {
            let arguments = access.arguments().map(|argument| one(argument));
            arguments.fold(one(key), |calls, more| calls + more)
        }
    };
    let last_call = place.steps.iter().rposition(|step| calls(step) > 0);
    let is_read_before_a_call = last_call.is_some_and(|last| {
        let mut before = place.steps[..last].iter();
        calls(&place.steps[last]) > 1
            || before.any(|step| matches!(step, Step::Element(_) | Step::Part(_)))
    });
    let mut inside = place.steps.iter().rev().skip(1);
    let is_opened = inside.any(|step| matches!(step, Step::Value { .. }));
    let opened = match is_opened || makes_entry(place) || is_read_before_a_call {
        true => Form::ExpressionAfterStatements,
        false => Form::Expression,
    };
    forms.fold(opened, Form::max)
}

fn form(source: &Expr<Type>) -> Form {
    let operands = match &source.kind {
        Kind::Bool(_)
        | Kind::Integer { .. }
        | Kind::IntegerConstant { .. }
        | Kind::FloatConstant { .. }
        | Kind::Float(_)
        | Kind::Character(_)
        | Kind::Byte(_)
        | Kind::Text(_)
        | Kind::Unit(_)
        | Kind::Constant(_)
        | Kind::EmptyMap
        | Kind::Arguments
        | Kind::Default(_) => Form::Expression,
        Kind::Local(_) => form_by_effect(&source.ty),
        Kind::MutableBorrow(Lent::Place(place))
            if place.steps.iter().any(|step| match step {
                Step::Value { .. } => true,
                Step::Field(field, _) => field.storage == Storage::Boxed,
                Step::Element(_) | Step::Part(_) | Step::Unboxed(_) => false,
            }) =>
        {
            return Form::ExpressionAfterStatements;
        }
        Kind::MutableBorrow(Lent::Place(place)) => form_of_place(place),
        Kind::Dereference(operand) if let Some(place) = operand.lent_by_map() => {
            form_of_place(place)
        }
        Kind::MutableBorrow(Lent::Value(operand))
        | Kind::Borrow(operand)
        | Kind::Clone(operand)
        | Kind::Dereference(operand)
        | Kind::Boxed(operand)
        | Kind::Unboxed(operand)
        | Kind::ReadOut(operand)
        | Kind::Not(operand)
        | Kind::Negative(operand)
        | Kind::Cast(operand)
        | Kind::FromBits { bits: operand, .. }
        | Kind::ExitCode(operand)
        | Kind::Parsed { text: operand, .. }
        | Kind::Reserved(operand)
        | Kind::Object { value: operand, .. }
        | Kind::Is {
            receiver: operand, ..
        }
        | Kind::Extracted {
            receiver: operand, ..
        }
        | Kind::Field {
            receiver: operand, ..
        }
        | Kind::Iterated(_, operand)
        | Kind::Ranged(_, operand)
        | Kind::LentRange(_, operand) => form(operand),
        _ if is_changing(source) => {
            return Form::ExpressionAfterStatements;
        }
        Kind::Consumed { iterator, consumer } => {
            let forms = consumer.arguments().iter().map(|argument| form(argument));
            forms.fold(form(iterator), Form::max)
        }
        Kind::Adapted { iterator, adapter } => {
            let argument = adapter.argument().into_iter();
            let forms = argument.map(|argument| form(argument));
            forms.fold(form(iterator), Form::max)
        }
        Kind::CharFunction { first, function } => {
            let forms = function.arguments().iter().map(|argument| form(argument));
            forms.fold(form(first), Form::max)
        }
        Kind::IntegerMethod {
            receiver, method, ..
        } => {
            let forms = method.arguments().iter().map(|argument| form(argument));
            forms.fold(form(receiver), Form::max)
        }
        Kind::FloatMethod {
            receiver, method, ..
        } => {
            let forms = method.arguments().iter().map(|argument| form(argument));
            forms.fold(form(receiver), Form::max)
        }
        Kind::Read { receiver, method } => {
            let forms = method.arguments().iter().map(|argument| form(argument));
            forms.fold(form(receiver), Form::max)
        }
        Kind::Range(cut) | Kind::Counted { cut, .. } => {
            let forms = cut.ends().iter().map(|end| form(end));
            forms.fold(Form::Expression, Form::max)
        }
        Kind::Part { receiver, cut, .. } => {
            let forms = cut.ends().iter().map(|end| form(end));
            forms.fold(form(receiver), Form::max)
        }
        Kind::Arithmetic { left, right, .. }
        | Kind::Lookup {
            receiver: left,
            sought: right,
            ..
        }
        | Kind::ExtractedWith {
            receiver: left,
            argument: right,
            ..
        }
        | Kind::Repeated {
            value: left,
            count: right,
        } => form(left).max(form(right)),
        Kind::Unwrapped {
            receiver, message, ..
        } => {
            let forms = message.iter().map(|message| form(message));
            forms.fold(form(receiver), Form::max)
        }
        Kind::Binary {
            operator: Operator::Ordering(_),
            left,
            right,
        } if matches!(without_references(&left.ty), Type::Tuple(_))
            && !(is_read_in_place(left) && is_read_in_place(right)) =>
        {
            return Form::ExpressionAfterStatements;
        }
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
        Kind::Call(call) => {
            let forms = call.operands().into_iter().map(form);
            forms.max().unwrap_or(Form::Expression)
        }
        Kind::Formatted(message) => form_of_message(message),
        Kind::Done(statements) if statements.is_empty() => Form::Expression,
        Kind::Done(_) => return Form::ExpressionAfterStatements,
        Kind::Tuple(parts) => {
            let forms = parts.iter().map(form);
            forms.fold(Form::Expression, Form::max)
        }
        Kind::List(values) => {
            let forms = values.iter().map(form);
            forms.max().unwrap_or(Form::Expression)
        }
        Kind::Struct { fields, .. } => {
            let forms = fields.iter().map(|(_, value)| form(value));
            forms.max().unwrap_or(Form::Expression)
        }
        Kind::Update {
            fields, kept, base, ..
        } => {
            let start = match base {
                Base::Place(_) if !kept.is_empty() => Form::Expression,
                Base::Place(_) | Base::Value(_) => Form::ExpressionAfterStatements,
            };
            let forms = fields.iter().map(|(_, value)| form(value));
            forms.fold(start, Form::max)
        }
        Kind::Constructed(constructed) => {
            let payload = constructed.payload();
            payload.map_or(Form::Expression, |payload| form(payload))
        }
        Kind::Try { .. } | Kind::Taking { .. } => return Form::ExpressionAfterStatements,
        Kind::Matches { matched, guard } => return form_of_matches(matched, guard.as_deref()),
        Kind::Within { range, value } => return form_of_within(range, value),
        Kind::Control(_) => return Form::Statements,
        Kind::Closure(Closure { copies, .. }) if !copies.is_empty() => {
            return Form::ExpressionAfterStatements;
        }
        Kind::Closure(_) => form_by_effect(&source.ty),
    };
    operands.min(Form::ExpressionAfterStatements)
}

fn is_read_after_index(receiver: &Expr<Type>, index: &Expr<Type>) -> bool {
    let Type::Reference(to) = &receiver.ty else {
        return false;
    };
    matches!(**to, Type::Slice(_)) && form(index) > Form::Expression && receiver.is_inside_a_local()
}

fn set(field: &StoredField, value: go::Expr) -> (ExportedName, go::Expr) {
    let value = match field.storage {
        Storage::Direct => value,
        Storage::Boxed => boxed(value),
    };
    (field.name.clone(), value)
}

impl Lowering<'_, '_> {
    fn named(&mut self, local: LocalId, name: LocalName) {
        if self.locals[local.0].changed_by == ChangedBy::Nothing {
            self.scope.never_changes(&name);
        }
        self.reached_by_type(&name, &self.locals[local.0].ty);
        self.names.insert(local, name);
    }

    fn reached_by_type(&mut self, name: &LocalName, ty: &Type) {
        let by = reached_by(self.support.named.definitions, ty);
        self.scope.reached(name, by);
    }

    fn variable(
        &mut self,
        rust_name: &str,
        source: &Expr<Type>,
    ) -> (LocalName, Vec<go::Statement>) {
        match form(source) {
            Form::Expression | Form::ExpressionAfterStatements => {
                let lifted = self.immediate(source);
                self.stored(rust_name, &source.ty, lifted)
            }
            Form::Statements => {
                let name = self.scope.introduce(rust_name);
                self.reached_by_type(&name, &source.ty);
                let declare = go::Statement::Declare {
                    name: name.clone(),
                    ty: ty(self.support.named, &source.ty),
                };
                let destination = Destination::Place(name.clone().into());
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
        self.reached_by_type(&name, stored);
        let var = go::Statement::Var {
            name: name.clone(),
            ty: ty(self.support.named, stored),
            init: lifted.value,
        };
        (name, lifted.before.into_iter().chain([var]).collect())
    }

    fn local(&mut self, ty: &Type, lifted: Lifted) -> (LocalName, Vec<go::Statement>) {
        match lifted.value {
            go::Expr::Local(name) => (name, lifted.before),
            _ => self.stored(name_of_value(ty), ty, lifted),
        }
    }

    fn fixed(&mut self, source: &Expr<Type>) -> Lifted {
        let lifted = self.value(source);
        self.settled(&source.ty, lifted)
    }

    fn settled(&mut self, ty: &Type, lifted: Lifted) -> Lifted {
        if !lifted.value.has_effect() {
            return lifted;
        }
        let (name, before) = self.local(ty, lifted);
        let value = go::Expr::Local(name);
        Lifted { before, value }
    }

    fn kept(&mut self, ty: &Type, lifted: Lifted, read_at: Moment) -> Lifted {
        if !self.changes.reach(&self.scope, read_at, &lifted.value) {
            return lifted;
        }
        let (name, before) = self.stored(name_of_value(ty), ty, lifted);
        let value = go::Expr::Local(name);
        Lifted { before, value }
    }

    fn may_change_while_lent(&self, place: &Expr<Type>, value: &go::Expr) -> Option<go::Expr> {
        let is_reference = matches!(place.ty, Type::Reference(_) | Type::MutableReference(_));
        let is_copied = is_reference || matches!(place.kind, Kind::ReadOut(_));
        match (place.reached(), is_copied) {
            (Reached::Local(_), false) => None,
            (Reached::Local(local), true) => self.names.get(&local).cloned().map(go::Expr::Local),
            (
                Reached::Within(inside) | Reached::InElement(inside) | Reached::InPart(inside),
                false,
            ) => self.may_change_while_lent(inside, value),
            (Reached::Within(_) | Reached::InElement(_) | Reached::InPart(_), true)
            | (Reached::Value, _) => Some(value.clone()),
        }
    }

    fn read_before(
        &mut self,
        source: &Expr<Type>,
        lifted: Lifted,
        read_at: Moment,
        later: Form,
    ) -> Lifted {
        let changing = match &source.kind {
            Kind::Borrow(place) => self.may_change_while_lent(place, &lifted.value),
            _ => Some(lifted.value.clone()),
        };
        let is_changed = changing.is_some_and(|changing| {
            let changes = &self.changes;
            changes.reach_outside_calls(&self.scope, read_at, &changing)
        });
        match later {
            _ if !is_changed => lifted,
            Form::Expression => {
                let of = ty(self.support.named, &source.ty);
                let type_argument = (!is_exact(&lifted.value, &of)).then_some(of);
                Lifted {
                    before: lifted.before,
                    value: self.helped(HelperName::Itself, type_argument, vec![lifted.value]),
                }
            }
            Form::ExpressionAfterStatements | Form::Statements => {
                let (name, before) = self.stored(name_of_value(&source.ty), &source.ty, lifted);
                let value = go::Expr::Local(name);
                Lifted { before, value }
            }
        }
    }

    fn before_call(&mut self, lifted: Lifted) -> Lifted {
        let checks = lifted.value.checks_outside_calls();
        self.support.helpers.extend(checks);
        Lifted {
            before: lifted.before,
            value: lifted.value.with_calls_for_checks(),
        }
    }

    fn operands<'s>(
        &mut self,
        sources: impl IntoIterator<Item = &'s Expr<Type>>,
    ) -> (Vec<go::Statement>, Vec<go::Expr>) {
        let sources: Vec<_> = sources.into_iter().collect();
        let last = sources
            .iter()
            .rposition(|source| form(source) > Form::Expression);
        let lifted = sources.iter().enumerate().map(|(index, source)| {
            let lifted = match last {
                Some(last) if index < last => self.fixed(source),
                _ => self.value(source),
            };
            (source, lifted, self.changes.now())
        });
        let lifted: Vec<_> = lifted.collect();
        let last_call = lifted
            .iter()
            .rposition(|(_, lifted, _)| lifted.value.runs_before_indexes());
        let last_call = last_call.unwrap_or(0);
        let last_shared = lifted
            .iter()
            .rposition(|(_, lifted, _)| self.is_shared(&lifted.value));
        let last_shared = last_shared.unwrap_or(0);
        let lifted = lifted.into_iter().enumerate();
        let kept = lifted.map(|(index, (source, lifted, read_at))| {
            let lifted = match (index < last_call, pointee(&source.ty)) {
                (true, Some(_)) => self.settled(&source.ty, lifted),
                (true, None) => self.before_call(lifted),
                (false, _) => lifted,
            };
            let later = match last {
                Some(last) if index < last => Form::ExpressionAfterStatements,
                _ => Form::Expression,
            };
            let lifted = self.read_before(source, lifted, read_at, later);
            let Lifted { before, value } =
                match index < last_shared && form(source) > Form::Expression {
                    true => self.settled(&source.ty, lifted),
                    false => lifted,
                };
            (before, value)
        });
        let (before, values): (Vec<_>, _) = kept.unzip();
        (before.into_iter().flatten().collect(), values)
    }

    fn updated(
        &mut self,
        fields: &[(StoredField, Expr<Type>)],
        base: &Base<Type>,
    ) -> (Vec<go::Statement>, Vec<go::Expr>, go::Expr) {
        let sources = fields.iter().map(|(_, value)| value);
        match base {
            Base::Place(FieldPath { local, fields }) => {
                let (before, values) = self.operands(sources.clone());
                let root = self.value_behind(*local);
                let is_shared = self.is_shared(&root);
                let values = sources.zip(values).map(|(source, value)| {
                    let lifted = Lifted {
                        before: Vec::new(),
                        value,
                    };
                    match is_shared && form(source) > Form::Expression {
                        true => self.settled(&source.ty, lifted),
                        false => lifted,
                    }
                });
                let values = values.map(|Lifted { before, value }| (before, value));
                let (settled, values): (Vec<_>, _) = values.unzip();
                let before = before.into_iter().chain(settled.into_iter().flatten());
                (before.collect(), values, fields.iter().fold(root, member))
            }
            Base::Value(base) => {
                let lifted = sources.map(|source| {
                    let lifted = self.fixed(source);
                    (&source.ty, lifted, self.changes.now())
                });
                let lifted: Vec<_> = lifted.collect();
                let base = self.held(base);
                let kept = lifted.into_iter().map(|(ty, lifted, read_at)| {
                    let Lifted { before, value } = self.kept(ty, lifted, read_at);
                    (before, value)
                });
                let (before, values): (Vec<_>, _) = kept.unzip();
                let before = before.into_iter().flatten().chain(base.before);
                (before.collect(), values, base.value)
            }
        }
    }

    fn called_on(&self, of: &Type, receiver: go::Expr) -> go::Expr {
        match (of, receiver) {
            (
                Type::Object(_) | Type::Parameter(_) | Type::Iterator(..),
                receiver @ go::Expr::Pointee(_),
            ) => go::Expr::Call {
                callee: go::Callee::Conversion(ty(self.support.named, of)),
                arguments: vec![receiver],
            },
            (_, receiver) => receiver,
        }
    }

    fn calling<'t>(&mut self, mut parameters: impl Iterator<Item = &'t Type>) {
        let definitions = self.support.named.definitions;
        if parameters.any(|parameter| can_be_changed_by_a_call(definitions, parameter)) {
            self.changes.add_behind_pointers();
        }
    }

    fn call(&mut self, source: &Call<Type>) -> Called {
        let ((before, mut arguments), after) =
            self.with_after(|lowering| lowering.operands(source.operands()));
        self.calling(source.operands().into_iter().map(|operand| &operand.ty));
        let (receiver, invoked) = match &source.callee {
            Callee::Function(function) => (None, function),
            Callee::Method { receiver, method } => {
                let value = arguments.remove(0);
                (
                    Some(self.called_on(without_references(&receiver.ty), value)),
                    method,
                )
            }
            Callee::Main => {
                return Called {
                    before,
                    callee: go::Callee::Main,
                    arguments,
                    after,
                };
            }
            Callee::Value(_) => {
                let callee = go::Callee::Value(Box::new(arguments.remove(0)));
                return Called {
                    before,
                    callee,
                    arguments,
                    after,
                };
            }
        };
        let Applied {
            item: method,
            functions,
        } = self.applied(invoked, &arguments);
        arguments.extend(functions);
        let callee = match receiver.map(Box::new) {
            None => go::Callee::Item(method),
            Some(receiver) => go::Callee::Method { receiver, method },
        };
        Called {
            before,
            callee,
            arguments,
            after,
        }
    }

    fn pair(
        &mut self,
        left: &Expr<Type>,
        right: &Expr<Type>,
    ) -> (Vec<go::Statement>, [go::Expr; 2]) {
        let lifted = match form(right) {
            Form::Expression => self.value(left),
            Form::ExpressionAfterStatements | Form::Statements => self.fixed(left),
        };
        let read_at = self.changes.now();
        let later = form(right);
        let right = self.value(right);
        let lifted = match right.value.runs_before_indexes() {
            true => self.before_call(lifted),
            false => lifted,
        };
        let lifted = self.read_before(left, lifted, read_at, later);
        let left = match self.is_shared(&right.value) && form(left) > Form::Expression {
            true => self.settled(&left.ty, lifted),
            false => lifted,
        };
        let before = left.before.into_iter().chain(right.before);
        (before.collect(), [left.value, right.value])
    }

    fn calculation(
        &mut self,
        operator: Arithmetic,
        calculated: &Type,
        operands: [go::Expr; 2],
    ) -> go::Expr {
        let of_floats = match operator {
            Arithmetic::Add => Some(go::FloatOperator::Add),
            Arithmetic::Subtract => Some(go::FloatOperator::Subtract),
            Arithmetic::Multiply => Some(go::FloatOperator::Multiply),
            Arithmetic::Divide(Division::Quotient) => Some(go::FloatOperator::Divide),
            Arithmetic::Divide(Division::Remainder)
            | Arithmetic::Bitwise(_)
            | Arithmetic::Shift(_) => None,
        };
        if let (Type::Float(float), Some(operator)) = (calculated, of_floats) {
            return self.of_floats(operator, *float, operands);
        }
        if let (Type::Float(float), Arithmetic::Divide(Division::Remainder)) =
            (calculated, operator)
        {
            return self.rounded(*float, go::MathFunction::Mod, operands.into());
        }
        if let (Type::HashSet(_), Some(by)) = (calculated, Combination::by(operator)) {
            let members = self.helped(combined(by), None, operands.into());
            return self.helped(HelperName::SetOf, None, vec![members]);
        }
        let type_argument = type_argument(&ty(self.support.named, calculated), &operands);
        let [left, right] = operands;
        let helper = match (operator, right.number(), &type_argument) {
            (Arithmetic::Divide(operator), Some((sign, magnitude)), None)
                if let Some(divisor) = go::Divisor::new(sign, magnitude) =>
            {
                return go::Expr::Division {
                    operator,
                    dividend: Box::new(left),
                    divisor,
                };
            }
            (Arithmetic::Bitwise(operator), ..) if *calculated == Type::Bool => {
                return self.of_bools(operator, left, right);
            }
            (Arithmetic::Bitwise(operator), ..) => {
                let left = match type_argument {
                    Some(ty) => converted(left, ty.clone()),
                    None => left,
                };
                return go::Expr::Bitwise {
                    operator,
                    left: Box::new(left),
                    right: Box::new(right),
                };
            }
            (Arithmetic::Shift(direction), ..) => {
                return self.shift(direction, calculated, left, right);
            }
            (Arithmetic::Add, ..) => HelperName::Add,
            (Arithmetic::Subtract, ..) => HelperName::Sub,
            (Arithmetic::Multiply, ..) => HelperName::Mul,
            (Arithmetic::Divide(Division::Quotient), ..) => HelperName::Div,
            (Arithmetic::Divide(Division::Remainder), ..) => HelperName::Rem,
        };
        self.helped(helper, type_argument, vec![left, right])
    }

    fn of_floats(
        &mut self,
        operator: go::FloatOperator,
        float: Float,
        [left, right]: [go::Expr; 2],
    ) -> go::Expr {
        let left = match right.is_constant() {
            true => self.at_run_time(left, &Type::Float(float)),
            false => left,
        };
        let exact = go::Expr::OfFloats {
            operator,
            left: Box::new(left),
            right: Box::new(right),
        };
        match (float, operator) {
            (Float::F32, _) | (Float::F64, go::FloatOperator::Multiply) => go::Expr::Call {
                callee: go::Callee::Conversion(go::Type::Float(float)),
                arguments: vec![exact],
            },
            (Float::F64, _) => exact,
        }
    }

    fn of_bools(&mut self, operator: Bitwise, left: go::Expr, right: go::Expr) -> go::Expr {
        let (operator, helper) = match operator {
            Bitwise::And => (Operator::Logical(Logical::And), Some(HelperName::StrictAnd)),
            Bitwise::Or => (Operator::Logical(Logical::Or), Some(HelperName::StrictOr)),
            Bitwise::ExclusiveOr => (Operator::Equality(Equality::NotEqual), None),
        };
        match helper {
            Some(helper) if right.has_effect() => self.helped(helper, None, vec![left, right]),
            _ => go::Expr::Binary {
                operator,
                left: Box::new(left),
                right: Box::new(right),
            },
        }
    }

    fn shift(
        &mut self,
        direction: Direction,
        shifted: &Type,
        value: go::Expr,
        count: go::Expr,
    ) -> go::Expr {
        let known = match (count.number(), shifted) {
            (Some((sign, magnitude)), Type::Integer(integer)) => {
                let count = go::ShiftCount::new(*integer, sign, magnitude);
                count.map(|count| (count, *integer))
            }
            _ => None,
        };
        match (known, value.number()) {
            (Some((count, integer)), Some((sign, magnitude)))
                if integer.holds(sign, count.largest_constant(direction, magnitude)) =>
            {
                go::Expr::Shifted {
                    direction,
                    value: Box::new(converted(value, go::Type::Integer(integer))),
                    count,
                }
            }
            (Some((count, _)), _) if !value.is_constant() => go::Expr::Shifted {
                direction,
                value: Box::new(value),
                count,
            },
            _ => {
                let count = match count {
                    go::Expr::Integer { sign, magnitude }
                        if magnitude > Integer::Isize.largest_on_every_platform() =>
                    {
                        let integer = match sign {
                            Sign::Positive => Integer::U64,
                            Sign::Negative => Integer::I64,
                        };
                        converted(count, go::Type::Integer(integer))
                    }
                    go::Expr::Named(go::NamedNumber::Limit(limit)) => {
                        let of = go::Type::Integer(limit.of);
                        converted(count, of)
                    }
                    _ => count,
                };
                let helper = match direction {
                    Direction::Left => HelperName::Shl,
                    Direction::Right => HelperName::Shr,
                };
                let shifted = ty(self.support.named, shifted);
                let type_argument = type_argument(&shifted, std::slice::from_ref(&value));
                self.helped(helper, type_argument, vec![value, count])
            }
        }
    }

    fn helped(
        &mut self,
        helper: HelperName,
        type_argument: Option<go::Type>,
        arguments: Vec<go::Expr>,
    ) -> go::Expr {
        let callee = self.helper(helper, type_argument);
        go::Expr::Call { callee, arguments }
    }

    fn helper(&mut self, helper: HelperName, type_argument: Option<go::Type>) -> go::Callee {
        self.support.helpers.insert(helper);
        go::Callee::Helper {
            helper,
            type_argument,
        }
    }

    fn at_run_time(&mut self, value: go::Expr, of: &Type) -> go::Expr {
        if !value.is_constant() {
            return value;
        }
        let of = ty(self.support.named, of);
        let type_argument = type_argument(&of, std::slice::from_ref(&value));
        self.helped(HelperName::Itself, type_argument, vec![value])
    }

    fn cast(&mut self, value: go::Expr, from: &Type, to: &Type) -> go::Expr {
        let definitions = self.support.named.definitions;
        let signed = |number: i128| {
            let sign = match number {
                0.. => Sign::Positive,
                _ => Sign::Negative,
            };
            (sign, number.unsigned_abs())
        };
        let (value, known) = match (from, to) {
            (Type::Bool, Type::Integer(integer)) => {
                let type_argument = Some(go::Type::Integer(*integer));
                return self.helped(HelperName::FromBool, type_argument, vec![value]);
            }
            (Type::Float(float), Type::Integer(integer)) => {
                let type_argument = Some(go::Type::Integer(*integer));
                let value = converted(value, go::Type::Float(*float));
                return self.helped(HelperName::FromFloat, type_argument, vec![value]);
            }
            (Type::Defined(id, _), _) if let Content::Units(units) = &definitions[id.0].content => {
                let known = match &value {
                    go::Expr::Constant(name) => match self.support.named.value(name) {
                        Some(Constant::Unit(unit)) => units.number(unit),
                        _ => units.number(name),
                    },
                    _ => None,
                };
                let known = known.map(signed);
                match units {
                    Units::InOrder(_) => (go::Expr::Position(Box::new(value)), known),
                    Units::Numbered(..) => (value, known),
                }
            }
            _ => match value {
                go::Expr::Named(go::NamedNumber::Limit(limit)) => {
                    (value, limit.number().map(signed))
                }
                go::Expr::Character(character) => {
                    (value, Some((Sign::Positive, u32::from(character).into())))
                }
                go::Expr::Constant(name) => {
                    let known = match self.support.named.value(&name) {
                        Some(Constant::Integer(number)) => Some(number.value()),
                        Some(Constant::Character(character)) => {
                            Some((Sign::Positive, u32::from(*character).into()))
                        }
                        _ => None,
                    };
                    (go::Expr::Constant(name), known)
                }
                value => {
                    let known = value.number();
                    (value, known)
                }
            },
        };
        let value = match (known, to) {
            (Some((sign, magnitude)), Type::Integer(integer)) if integer.holds(sign, magnitude) => {
                value
            }
            (Some(_), Type::Char | Type::Float(_)) => value,
            (None, Type::Float(_)) if from == to => value,
            _ => self.at_run_time(value, from),
        };
        go::Expr::Call {
            callee: go::Callee::Conversion(ty(self.support.named, to)),
            arguments: vec![value],
        }
    }

    fn value(&mut self, source: &Expr<Type>) -> Lifted {
        let plain = |value| Lifted {
            before: Vec::new(),
            value,
        };
        if let Type::Function { parameters, .. } = &source.ty {
            self.calling(parameters.iter().map(Rc::as_ref));
        }
        match &source.kind {
            Kind::Bool(value) => plain(go::Expr::Bool(*value)),
            Kind::Integer {
                sign, magnitude, ..
            } => plain(go::Expr::Integer {
                sign: *sign,
                magnitude: *magnitude,
            }),
            Kind::IntegerConstant { constant, of } => {
                plain(self.constant_of_integer(*constant, *of))
            }
            Kind::FloatConstant { constant, of } => plain(self.constant_of_float(*constant, *of)),
            Kind::IntegerMethod {
                of,
                receiver,
                method,
            } => self.method_of_integer(*of, receiver, method),
            Kind::Float(value) => plain(go::Expr::Float(value.clone())),
            Kind::Character(value) => plain(go::Expr::Character(*value)),
            Kind::Byte(value) => plain(go::Expr::Byte(*value)),
            Kind::Text(value) => plain(go::Expr::Text(value.clone())),
            Kind::Local(local) => plain(self.value_of(*local)),
            Kind::Unit(name) => plain(go::Expr::Constant(name.clone())),
            Kind::Constant(name) => plain(match self.support.named.value(name) {
                Some(_) => go::Expr::Constant(name.clone()),
                None => go::Expr::Item(name.clone()),
            }),
            Kind::Borrow(operand) | Kind::ReadOut(operand) | Kind::ExitCode(operand) => {
                self.value(operand)
            }
            Kind::Dereference(operand) if let Some(place) = operand.lent_by_map() => {
                match makes_entry(place) {
                    true => {
                        let (name, before) = self.variable(name_of_value(&source.ty), source);
                        self.scope.reached(&name, ReachedBy::OtherNames);
                        let value = go::Expr::Local(name);
                        Lifted { before, value }
                    }
                    false => self.value_of_map(place),
                }
            }
            Kind::Dereference(operand)
                if let Kind::MutableBorrow(Lent::Value(value)) = &operand.kind =>
            {
                self.value(value)
            }
            Kind::Dereference(operand) => {
                let (value, _) = self.with_after(|lowering| lowering.pointee(operand));
                value
            }
            Kind::MutableBorrow(lent) => self.lent(&source.ty, lent),
            Kind::Boxed(inside) => self.allocated(inside),
            Kind::Unboxed(operand) => {
                let Lifted { before, value } = self.value(operand);
                let value = inside_box(&source.ty, value);
                Lifted { before, value }
            }
            Kind::Not(operand) => {
                let Lifted { before, value } = self.value(operand);
                let value = match &source.ty {
                    Type::Bool => match (&operand.kind, value) {
                        (Kind::Is { .. } | Kind::Matches { .. }, go::Expr::Not(holds)) => *holds,
                        (_, value) => go::Expr::Not(Box::new(value)),
                    },
                    integer => {
                        let value = converted(value, ty(self.support.named, integer));
                        go::Expr::Complement(Box::new(value))
                    }
                };
                Lifted { before, value }
            }
            Kind::Negative(operand) if let Type::Float(_) = source.ty => {
                let Lifted { before, value } = self.value(operand);
                let value = match value {
                    go::Expr::Negative(inside) => *inside,
                    value if let Some(below) = value.below_zero() => below,
                    value => go::Expr::Negative(Box::new(self.at_run_time(value, &source.ty))),
                };
                Lifted { before, value }
            }
            Kind::Negative(operand) => {
                let (before, arguments) = self.operands([&**operand]);
                let type_argument = type_argument(&ty(self.support.named, &source.ty), &arguments);
                let value = self.helped(HelperName::Neg, type_argument, arguments);
                Lifted { before, value }
            }
            Kind::FloatMethod {
                of,
                receiver,
                method,
            } => self.method_of_float(*of, receiver, method),
            Kind::CharFunction { first, function } => self.function_of_char(first, function),
            Kind::FromBits { of, bits } => {
                let Lifted { before, value } = self.value(bits);
                let value = self.math(go::MathFunction::FromBits(*of), vec![value]);
                Lifted { before, value }
            }
            Kind::Cast(operand) => {
                let Lifted { before, value } = self.value(operand);
                let value = self.cast(value, &operand.ty, &source.ty);
                Lifted { before, value }
            }
            Kind::Arithmetic {
                operator,
                left,
                right,
            } => {
                let (before, operands) = self.pair(left, right);
                let value = match &source.ty {
                    Type::String => {
                        let [left, right] = operands.map(Box::new);
                        go::Expr::Concatenated { left, right }
                    }
                    calculated => self.calculation(*operator, calculated, operands),
                };
                Lifted { before, value }
            }
            Kind::Binary {
                operator,
                left,
                right,
            } => {
                if let Operator::Logical(_) = operator {
                    if form(right) > Form::Expression {
                        return self.held(source);
                    }
                    let Lifted { before, value } = self.value(left);
                    let right = self.value(right);
                    let before = before.into_iter().chain(right.before).collect();
                    let value = go::Expr::Binary {
                        operator: *operator,
                        left: Box::new(value),
                        right: Box::new(right.value),
                    };
                    return Lifted { before, value };
                }
                let compared = &left.ty;
                let (before, sides) = self.pair(left, right);
                if let Operator::Equality(equality) = operator
                    && let derived = Derived::Equality
                    && let Some(by) = self.support.derivation(derived, compared)
                {
                    let equal = go::Expr::Call {
                        callee: go::Callee::Derived { derived, by },
                        arguments: sides.into(),
                    };
                    let value = match equality {
                        Equality::Equal => equal,
                        Equality::NotEqual => go::Expr::Not(Box::new(equal)),
                    };
                    return Lifted { before, value };
                }
                if let (Operator::Ordering(ordering), Type::Tuple(_)) =
                    (operator, without_references(compared))
                {
                    let [first, second] = sides;
                    let sides = [(left.as_ref(), first), (right.as_ref(), second)];
                    let compared = self.ordering_of_tuples(*ordering, sides);
                    return Lifted {
                        before: before.into_iter().chain(compared.before).collect(),
                        value: compared.value,
                    };
                }
                let [left, right] = sides;
                let left = match (&right, ty(self.support.named, compared)) {
                    (go::Expr::Struct { .. }, compared) => converted(left, compared),
                    (right, go::Type::Float(_)) if right.is_constant() => {
                        self.at_run_time(left, compared)
                    }
                    _ => left,
                };
                let value = go::Expr::Binary {
                    operator: *operator,
                    left: Box::new(left),
                    right: Box::new(right),
                };
                Lifted { before, value }
            }
            Kind::Matches { matched, guard } => match form(source) {
                Form::Statements => self.held(source),
                Form::Expression | Form::ExpressionAfterStatements => {
                    self.matches(matched, guard.as_deref())
                }
            },
            Kind::Control(_) | Kind::Taking { .. } => self.held(source),
            _ if is_changing(source) => self.held(source),
            Kind::Closure(closure) => self.closure(closure),
            Kind::Arguments => plain(self.helped(HelperName::ProgramArgs, None, Vec::new())),
            Kind::Iterated(walk, source) => {
                let Lifted { before, value } = self.value(source);
                let (helper, around) = match walk {
                    Walk::Elements(given) => (iterator_over(*given), None),
                    Walk::Enumerated(given) => {
                        (iterator_over(*given), Some(HelperName::EnumerateIter))
                    }
                    Walk::Chars => (HelperName::IterChars, None),
                    Walk::CharIndices => (HelperName::IterCharIndices, None),
                };
                let value = self.helped(helper, None, vec![value]);
                let value = around.into_iter().fold(value, |value, around| {
                    self.helped(around, None, vec![value])
                });
                Lifted { before, value }
            }
            Kind::Range(cut) => {
                let ends = cut.ends().iter().map(|end| &**end);
                let (before, values) = self.operands(ends);
                let name = LibraryType::Range(cut.kind()).name();
                let item = item(self.support.named, &source.ty, &name);
                let names = [START, END].map(ExportedName::from);
                let fields = names.into_iter().zip(values).collect();
                let value = go::Expr::Struct { item, fields };
                Lifted { before, value }
            }
            Kind::Ranged(limit, range) => self.numbers_of(*limit, range),
            Kind::LentRange(lent, range) => self.numbers_lent(*lent, range),
            Kind::Counted { of, cut } => self.numbers(*of, cut),
            Kind::Within { range, value } => self.within(range, value),
            Kind::Adapted { iterator, adapter } => self.adapted(&source.ty, iterator, adapter),
            Kind::Consumed { iterator, consumer } => self.consumed(&source.ty, iterator, consumer),
            Kind::Call(call) => {
                let called = self.call(call);
                let (callee, arguments) = (called.callee, called.arguments);
                Lifted {
                    before: called.before,
                    value: go::Expr::Call { callee, arguments },
                }
            }
            Kind::Struct { name, fields } => {
                let values = fields.iter().map(|(_, value)| value);
                let (before, values) = self.operands(values);
                let fields = fields.iter().zip(values);
                let fields = fields.map(|((field, _), value)| set(field, value));
                let fields = fields.collect();
                let item = item(self.support.named, &source.ty, name);
                let value = go::Expr::Struct { item, fields };
                Lifted { before, value }
            }
            Kind::Update {
                name,
                fields,
                kept,
                base,
            } => {
                let (before, values, base) = self.updated(fields, base);
                let given = fields.iter().zip(values);
                let given = given.map(|((field, _), value)| set(field, value));
                let from_base = kept.iter();
                let from_base = from_base.map(|field| set(field, member(base.clone(), field)));
                let fields = given.chain(from_base).collect();
                let unread = kept.is_empty().then_some(go::Statement::Discard(base));
                let before = before.into_iter().chain(unread).collect();
                let item = item(self.support.named, &source.ty, name);
                let value = go::Expr::Struct { item, fields };
                Lifted { before, value }
            }
            Kind::Constructed(constructed) => {
                let payload = constructed.payload().map(|payload| {
                    let Lifted { before, value } = self.value(payload);
                    let ty = ty(self.support.named, &payload.ty);
                    (before, converted(value, ty))
                });
                let (before, argument) = payload.unzip();
                let missing = constructed.missing();
                let callee = go::Callee::Constructor {
                    constructor: constructed.constructor(),
                    type_argument: missing.map(|missing| ty(self.support.named, missing)),
                };
                let arguments = argument.into_iter().collect();
                let value = go::Expr::Call { callee, arguments };
                Lifted {
                    before: before.unwrap_or_default(),
                    value,
                }
            }
            Kind::Formatted(message) => self.text(message),
            Kind::Clone(operand) => {
                let Lifted { before, value } = self.value(operand);
                let value = self.support.cloned(&source.ty, value);
                Lifted { before, value }
            }
            Kind::Object { passing, value } => {
                let named = self.support.named;
                let holder = holder(named, &value.ty, &source.ty);
                let Lifted { before, value } = self.value(value);
                let value = match holder {
                    None => value,
                    Some(holder) => go::Expr::Struct {
                        item: holder.name.clone().into(),
                        fields: vec![(holder.value.clone(), value)],
                    },
                };
                let argument = match passing {
                    Passing::Value => value,
                    Passing::Pointer => go::Expr::Call {
                        callee: go::Callee::New,
                        arguments: vec![value],
                    },
                };
                let value = go::Expr::Call {
                    callee: go::Callee::Conversion(ty(named, &source.ty)),
                    arguments: vec![argument],
                };
                Lifted { before, value }
            }
            Kind::Default(DefaultId(id)) => self.value(&self.defaults[*id]),
            Kind::Parsed {
                text,
                into: ParsedId(id),
            } => {
                let Lifted { before, value } = self.value(text);
                let (helper, of) = match self.parsed[*id] {
                    Parsed::Integer(integer) => {
                        (HelperName::ParseInt, Some(go::Type::Integer(integer)))
                    }
                    Parsed::Float(float) => (HelperName::ParseFloat, Some(go::Type::Float(float))),
                    Parsed::Bool => (HelperName::ParseBool, None),
                };
                let value = self.helped(helper, of, vec![value]);
                Lifted { before, value }
            }
            Kind::EmptyMap => plain(go::Expr::Literal {
                ty: ty(self.support.named, &source.ty),
                values: Vec::new(),
            }),
            Kind::Reserved(capacity) => {
                let Lifted { before, value } = self.value(capacity);
                let value = self.reserved(&source.ty, value);
                Lifted { before, value }
            }
            Kind::Repeated { value, count } => {
                let element = &value.ty;
                let (before, [value, count]) = self.pair(value, count);
                let count = match self.index(count) {
                    count @ go::Expr::Integer { .. } => count,
                    count => go::Expr::Call {
                        callee: go::Callee::Conversion(go::Type::Integer(Integer::Isize)),
                        arguments: vec![count],
                    },
                };
                let derived = Derived::Clone;
                let value = match self.support.derivation(derived, element) {
                    None => {
                        self.support.packages.insert(Package::Slices);
                        let ty = ty(self.support.named, &source.ty);
                        let values = vec![value];
                        go::Expr::Call {
                            callee: go::Callee::Repeat,
                            arguments: vec![go::Expr::Literal { ty, values }, count],
                        }
                    }
                    Some(by) => {
                        let clone = go::Expr::Function { derived, by };
                        let element = ty(self.support.named, element);
                        let arguments = vec![clone, value, count];
                        self.helped(HelperName::CloneRepeated, Some(element), arguments)
                    }
                };
                Lifted { before, value }
            }
            Kind::List(elements) => {
                let (before, values) = self.operands(elements);
                let ty = ty(self.support.named, &source.ty);
                let value = go::Expr::Literal { ty, values };
                Lifted { before, value }
            }
            Kind::Done(statements) => {
                let before = self.statements(statements);
                let (ty, values) = (go::Type::Empty, Vec::new());
                let value = go::Expr::Literal { ty, values };
                Lifted { before, value }
            }
            Kind::Tuple(parts) => {
                let (before, values) = self.operands(parts.iter());
                let size = TupleSize::of(parts);
                let name = LibraryType::Tuple(size).name();
                let item = item(self.support.named, &source.ty, &name);
                let names = size.positions().map(ExportedName::unnamed);
                let fields = names.zip(values).collect();
                let value = go::Expr::Struct { item, fields };
                Lifted { before, value }
            }
            Kind::Read { receiver, method } => self.read_by(&source.ty, receiver, method),
            Kind::Lookup {
                lookup,
                receiver,
                sought,
            } => {
                let ty = &sought.ty;
                let (before, [receiver, sought]) = match lookup {
                    Lookup::Element if is_read_after_index(receiver, sought) => {
                        let index = self.fixed(sought);
                        let receiver = self.value(receiver);
                        let before = index.before.into_iter().chain(receiver.before);
                        (before.collect(), [receiver.value, index.value])
                    }
                    Lookup::Element | Lookup::Entry => self.pair(receiver, sought),
                };
                let value = match lookup {
                    Lookup::Element => go::Expr::Index {
                        receiver: Box::new(receiver),
                        index: Box::new(self.index(sought)),
                    },
                    Lookup::Entry => {
                        let arguments = vec![receiver, self.generic(ty, sought)];
                        self.helped(HelperName::ValueAt, None, arguments)
                    }
                };
                Lifted { before, value }
            }
            Kind::Part { of, receiver, cut } => self.part(*of, receiver, cut),
            Kind::Is {
                constructor,
                receiver,
            } => {
                let Lifted { before, value } = self.value(receiver);
                let value = is(*constructor, value);
                Lifted { before, value }
            }
            Kind::Extracted {
                extraction,
                receiver,
            } => {
                let Lifted { before, value } = self.value(receiver);
                let helper = match extraction {
                    Extraction::UnwrapOption => HelperName::UnwrapOption,
                    Extraction::Ok => HelperName::OkOption,
                    Extraction::Err => HelperName::ErrOption,
                };
                let value = self.helped(helper, None, vec![value]);
                Lifted { before, value }
            }
            Kind::ExtractedWith {
                extraction,
                receiver,
                argument,
            } => {
                let of = &argument.ty;
                let (before, [value, argument]) = self.pair(receiver, argument);
                let (helper, argument) = match extraction {
                    ExtractionWith::ExpectOption => (HelperName::ExpectOption, argument),
                    ExtractionWith::UnwrapOptionOr => {
                        (HelperName::UnwrapOptionOr, self.generic(of, argument))
                    }
                    ExtractionWith::UnwrapResultOr => {
                        (HelperName::UnwrapResultOr, self.generic(of, argument))
                    }
                    ExtractionWith::OkOr => {
                        let of = ty(self.support.named, of);
                        (HelperName::OkOr, converted(argument, of))
                    }
                    ExtractionWith::MapOption => (HelperName::MapOption, argument),
                    ExtractionWith::MapResult => (HelperName::MapResult, argument),
                    ExtractionWith::MapErr => (HelperName::MapErr, argument),
                    ExtractionWith::AndThenOption => (HelperName::AndThenOption, argument),
                    ExtractionWith::AndThenResult => (HelperName::AndThenResult, argument),
                    ExtractionWith::UnwrapOptionOrElse => {
                        (HelperName::UnwrapOptionOrElse, argument)
                    }
                    ExtractionWith::UnwrapResultOrElse => {
                        (HelperName::UnwrapResultOrElse, argument)
                    }
                    ExtractionWith::FilterOption => (HelperName::FilterOption, argument),
                    ExtractionWith::OrElseOption => (HelperName::OrElseOption, argument),
                    ExtractionWith::OrElseResult => (HelperName::OrElseResult, argument),
                    ExtractionWith::OkOrElse => (HelperName::OkOrElse, argument),
                    ExtractionWith::IsSomeAnd => (HelperName::IsSomeAnd, argument),
                    ExtractionWith::IsOkAnd => (HelperName::IsOkAnd, argument),
                };
                let value = self.helped(helper, None, vec![value, argument]);
                Lifted { before, value }
            }
            Kind::Unwrapped {
                side,
                shown,
                receiver,
                message,
            } => {
                let helper = match (side, message) {
                    (Side::Ok, None) => HelperName::UnwrapResult,
                    (Side::Ok, Some(_)) => HelperName::ExpectResult,
                    (Side::Err, None) => HelperName::UnwrapErr,
                    (Side::Err, Some(_)) => HelperName::ExpectErr,
                };
                let (before, arguments) = match message {
                    None => {
                        let Lifted { before, value } = self.value(receiver);
                        (before, vec![value])
                    }
                    Some(message) => {
                        let (before, arguments) = self.pair(receiver, message);
                        (before, arguments.into())
                    }
                };
                let shown = self.support.function(Derived::Debug, shown);
                let arguments = arguments.into_iter().chain([shown]).collect();
                let value = self.helped(helper, None, arguments);
                Lifted { before, value }
            }
            Kind::Field { receiver, field } => {
                let Lifted { before, value } = self.value(receiver);
                let value = member(value, field);
                Lifted { before, value }
            }
            Kind::Try { operand, failure } => {
                let lifted = self.value(operand);
                let (variable, before) = self.local(&operand.ty, lifted);
                let member = |member| {
                    let receiver = Box::new(go::Expr::Local(variable.clone()));
                    let field = member;
                    go::Expr::Field { receiver, field }
                };
                let (succeeded, constructor, missing, error) = match failure {
                    Failure::None(missing) => {
                        (go::Member::IsSome, Constructor::None, missing, None)
                    }
                    Failure::Err(missing) => {
                        let error = member(go::Member::Error);
                        (go::Member::IsOk, Constructor::Err, missing, Some(error))
                    }
                    Failure::Converted { missing, by } => {
                        let error = go::Expr::Call {
                            callee: go::Callee::Item(by.clone().into()),
                            arguments: vec![member(go::Member::Error)],
                        };
                        (go::Member::IsOk, Constructor::Err, missing, Some(error))
                    }
                };
                let callee = go::Callee::Constructor {
                    constructor,
                    type_argument: Some(ty(self.support.named, missing)),
                };
                let arguments = error.into_iter().collect();
                let returned = go::Expr::Call { callee, arguments };
                let check = go::Statement::If(Box::new(go::If {
                    condition: go::Expr::Not(Box::new(member(succeeded))),
                    then: vec![go::Statement::Return(Some(returned))],
                    otherwise: go::Else::Nothing,
                }));
                Lifted {
                    before: before.into_iter().chain([check]).collect(),
                    value: member(go::Member::Value),
                }
            }
        }
    }

    fn unstored(&mut self, source: &Expr<Type>) -> Taken {
        match &source.kind {
            Kind::Taking { place, taking } => self.taken(place, taking),
            Kind::Call(call) => {
                let called = self.call(call);
                let (callee, arguments) = (called.callee, called.arguments);
                Taken {
                    lifted: Lifted {
                        before: called.before,
                        value: go::Expr::Call { callee, arguments },
                    },
                    after: called.after,
                }
            }
            Kind::Consumed { iterator, consumer } => {
                let (lifted, after) =
                    self.with_after(|lowering| lowering.consumed(&source.ty, iterator, consumer));
                Taken { lifted, after }
            }
            Kind::Dereference(operand) if let Some(place) = operand.lent_by_map() => {
                let (lifted, after) = (self.value_of_map(place), Vec::new());
                Taken { lifted, after }
            }
            _ => {
                let (lifted, after) = (self.value(source), Vec::new());
                Taken { lifted, after }
            }
        }
    }

    fn immediate(&mut self, source: &Expr<Type>) -> Lifted {
        let Taken { lifted, after } = self.unstored(source);
        if after.is_empty() {
            return lifted;
        }
        let (name, before) = self.stored(name_of_value(&source.ty), &source.ty, lifted);
        Lifted {
            before: before.into_iter().chain(after).collect(),
            value: go::Expr::Local(name),
        }
    }

    fn generic(&self, expected: &Type, argument: go::Expr) -> go::Expr {
        match argument {
            go::Expr::Struct { .. } => converted(argument, ty(self.support.named, expected)),
            _ => argument,
        }
    }

    fn reserved(&mut self, of: &Type, capacity: go::Expr) -> go::Expr {
        let named = self.support.named;
        let element = of.inside_of().first().map(|element| ty(named, element));
        match sizes::element(named.definitions, of) {
            Element::WithoutSize => self.helped(HelperName::WithoutLimit, element, vec![capacity]),
            Element::OfParameter => self.helped(HelperName::WithCapacity, element, vec![capacity]),
            Element::WithSize => {
                let empty = go::Expr::Integer {
                    sign: Sign::Positive,
                    magnitude: 0,
                };
                go::Expr::Call {
                    callee: go::Callee::Make(ty(named, of)),
                    arguments: vec![empty, self.index(capacity)],
                }
            }
        }
    }

    fn index(&mut self, index: go::Expr) -> go::Expr {
        let type_argument = match &index {
            go::Expr::Integer { magnitude, .. }
                if *magnitude > Integer::Isize.largest_on_every_platform() =>
            {
                Some(go::Type::Integer(Integer::Usize))
            }
            go::Expr::Named(_) => Some(go::Type::Integer(Integer::Usize)),
            go::Expr::Call {
                callee: go::Callee::Extreme(_),
                ..
            } if index.is_constant() => None,
            go::Expr::Integer { .. } | go::Expr::Call { .. } => return index,
            calculated if calculated.is_constant() => None,
            _ => return index,
        };
        self.helped(HelperName::Itself, type_argument, vec![index])
    }

    fn held(&mut self, source: &Expr<Type>) -> Lifted {
        let (name, before) = match form(source) {
            Form::Statements => self.variable(name_of_value(&source.ty), source),
            Form::Expression | Form::ExpressionAfterStatements => {
                let lifted = self.immediate(source);
                self.local(&source.ty, lifted)
            }
        };
        let value = go::Expr::Local(name);
        Lifted { before, value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::at_least_one::AtLeastOne;
    use crate::collections::{Reading, reading};
    use crate::library::TupleFunction;
    use crate::modules::ModuleId;
    use crate::parse::parse;
    use crate::primitive::{Logical, RangeKind, Sign};
    use crate::program::{
        Block, ChangedBy, Checked, Condition, Control, Invoked, Let, Statement, Usage,
    };
    use crate::resolve::resolve;
    use crate::texts;
    use std::hash::{BuildHasher, RandomState};
    use std::rc::Rc;

    #[test]
    fn when_lower_with_signature_then_returns_parameters_with_go_names() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = Program {
            main: None,
            definitions: vec![],
            traits: vec![],
            holders: vec![],
            constants: Vec::new(),
            functions: vec![Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![LocalId(0), LocalId(1)],
                locals: vec![
                    Local {
                        name: "a".to_string(),
                        ty: Type::Bool,
                        usage: Usage::NeverRead,
                        changed_by: ChangedBy::Statements,
                    },
                    Local {
                        name: "func".to_string(),
                        ty: Type::Integer(Integer::U8),
                        usage: Usage::NeverRead,
                        changed_by: ChangedBy::Statements,
                    },
                ],
                result: Some(Type::Bool),
                body: Block {
                    statements: vec![],
                    value: Some(Box::new(Expr {
                        ty: Type::Bool,
                        kind: Kind::Bool(true),
                    })),
                },
            }],
        };
        let expected = go::File {
            constants: Vec::new(),
            main: None,
            package: package.clone(),
            definitions: vec![],
            functions: vec![go::Function {
                name: ExportedName::from("f"),
                type_parameters: vec![],
                receiver: None,
                parameters: vec![
                    (Scope::default().introduce("a"), go::Type::Bool),
                    (
                        Scope::default().introduce("func"),
                        go::Type::Integer(Integer::U8),
                    ),
                ],
                result: Some(go::Type::Bool),
                body: vec![go::Statement::Return(Some(go::Expr::Bool(true)))],
            }],
            packages: BTreeSet::new(),
        };
        assert_eq!(lower(&package, &program).files[&ModuleId::ROOT], expected);
    }

    #[test]
    fn when_lower_with_struct_then_returns_its_fields_with_go_types() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let [first, second, a, b] = ["first", "second", "a", "b"].map(ExportedName::from);
        let id = TypeId(1);
        let program = Program {
            main: None,
            holders: vec![],
            definitions: vec![
                Definition {
                    debugged: None,
                    by_hand: vec![],
                    module: ModuleId::ROOT,
                    type_parameters: Vec::new(),
                    name: first.clone(),
                    content: Content::Struct {
                        fields: vec![
                            (
                                StoredField {
                                    name: a.clone(),
                                    storage: Storage::Direct,
                                },
                                Type::Defined(id, Vec::new()),
                            ),
                            (
                                StoredField {
                                    name: b.clone(),
                                    storage: Storage::Direct,
                                },
                                Type::Reference(Rc::new(Type::Defined(id, Vec::new()))),
                            ),
                        ],
                        methods: vec![],
                    },
                },
                Definition {
                    debugged: None,
                    by_hand: vec![],
                    module: ModuleId::ROOT,
                    type_parameters: Vec::new(),
                    name: second.clone(),
                    content: Content::Struct {
                        fields: vec![(
                            StoredField {
                                name: a.clone(),
                                storage: Storage::Direct,
                            },
                            Type::Bool,
                        )],
                        methods: vec![],
                    },
                },
            ],
            traits: vec![],
            constants: Vec::new(),
            functions: vec![],
        };
        let expected = [
            go::Definition {
                type_parameters: Vec::new(),
                name: first,
                content: go::Content::Struct(vec![
                    (a.clone(), go::Type::Named(second.clone().into())),
                    (b, go::Type::Named(second.clone().into())),
                ]),
                derived: vec![],
            },
            go::Definition {
                type_parameters: Vec::new(),
                name: second,
                content: go::Content::Struct(vec![(a, go::Type::Bool)]),
                derived: vec![],
            },
        ];
        assert_eq!(
            lower(&package, &program).files[&ModuleId::ROOT].definitions,
            expected
        );
    }

    #[test]
    fn when_lower_with_enums_then_returns_constants_unless_a_variant_has_fields() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let [first, second, a, b] = ["first", "second", "a", "b"].map(ExportedName::from);
        let program = Program {
            main: None,
            holders: vec![],
            definitions: vec![
                Definition {
                    debugged: None,
                    by_hand: vec![],
                    module: ModuleId::ROOT,
                    type_parameters: Vec::new(),
                    name: first.clone(),
                    content: Content::Units(Units::InOrder(vec![a.clone(), b.clone()])),
                },
                Definition {
                    debugged: None,
                    by_hand: vec![],
                    module: ModuleId::ROOT,
                    type_parameters: Vec::new(),
                    name: second.clone(),
                    content: Content::Variants {
                        variants: vec![
                            (a.clone(), vec![]),
                            (
                                b.clone(),
                                vec![(a.clone(), Type::Defined(TypeId(0), Vec::new()))],
                            ),
                        ],
                        methods: vec![],
                    },
                },
            ],
            traits: vec![],
            constants: Vec::new(),
            functions: vec![],
        };
        let expected = [
            go::Definition {
                type_parameters: Vec::new(),
                name: first.clone(),
                content: go::Content::Constants(Units::InOrder(vec![a.clone(), b.clone()])),
                derived: vec![],
            },
            go::Definition {
                type_parameters: Vec::new(),
                name: second,
                content: go::Content::Interface(vec![
                    (a.clone(), vec![]),
                    (b, vec![(a, go::Type::Named(first.into()))]),
                ]),
                derived: vec![],
            },
        ];
        assert_eq!(
            lower(&package, &program).files[&ModuleId::ROOT].definitions,
            expected
        );
    }

    #[test]
    fn when_lower_with_each_position_then_returns_the_receiver_there() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let [of, name] = ["of", "name"].map(ExportedName::from);
        let mut scope = Scope::default();
        let [receiver, argument] = ["self", "a"].map(|name| scope.introduce(name));
        let named = (receiver.clone(), go::Type::Named(of.clone().into()));
        let flag = (argument.clone(), go::Type::Bool);
        let [receiver, argument] = [receiver, argument].map(go::Expr::Local);
        let method = go::Callee::Method {
            receiver: Box::new(receiver.clone()),
            method: name.clone().into(),
        };
        let cases = [
            (
                Position::BeforeName,
                (Some(named.clone()), vec![flag.clone()]),
            ),
            (Position::FirstParameter, (None, vec![named, flag])),
        ];
        for (position, (receiver, parameters)) in cases {
            let ty = Type::Reference(Rc::new(Type::Defined(TypeId(0), Vec::new())));
            let [found_receiver, found_argument] =
                [(0, &ty), (1, &Type::Bool)].map(|(id, ty)| Expr {
                    ty: ty.clone(),
                    kind: Kind::Local(LocalId(id)),
                });
            let call = Call {
                callee: Callee::Method {
                    receiver: Box::new(found_receiver),
                    method: Invoked::Plain(name.clone()),
                },
                arguments: vec![found_argument],
            };
            let locals = [("self", ty), ("a", Type::Bool)].map(|(name, ty)| Local {
                name: name.to_string(),
                ty,
                usage: Usage::Read,
                changed_by: ChangedBy::Statements,
            });
            let program = Program {
                main: None,
                holders: vec![],
                definitions: vec![Definition {
                    debugged: None,
                    by_hand: vec![],
                    module: ModuleId::ROOT,
                    type_parameters: Vec::new(),
                    name: of.clone(),
                    content: Content::Units(Units::InOrder(vec![])),
                }],
                traits: vec![],
                constants: Vec::new(),
                functions: vec![Function {
                    module: ModuleId::ROOT,
                    name: name.clone(),
                    type_parameters: vec![],
                    functions: BTreeSet::new(),
                    defaults: vec![],
                    parsed: vec![],
                    receiver: Some(Receiver {
                        local: LocalId(0),
                        position,
                    }),
                    parameters: vec![LocalId(1)],
                    locals: locals.into(),
                    result: Some(Type::Bool),
                    body: Block {
                        statements: vec![],
                        value: Some(Box::new(Expr {
                            ty: Type::Bool,
                            kind: Kind::Call(call),
                        })),
                    },
                }],
            };
            let value = go::Expr::Call {
                callee: method.clone(),
                arguments: vec![argument.clone()],
            };
            let expected = go::Function {
                name: name.clone(),
                type_parameters: vec![],
                receiver,
                parameters,
                result: Some(go::Type::Bool),
                body: vec![go::Statement::Return(Some(value))],
            };
            assert_eq!(
                lower(&package, &program).files[&ModuleId::ROOT].functions,
                [expected]
            );
        }
    }

    #[test]
    fn when_lower_with_comparison_of_literals_then_returns_the_enum_for_variants_only() {
        let [name, of_enum] = ["s", "e"].map(ExportedName::from);
        let definitions = [
            Definition {
                debugged: None,
                by_hand: vec![],
                module: ModuleId::ROOT,
                type_parameters: Vec::new(),
                name: name.clone(),
                content: Content::Struct {
                    fields: vec![],
                    methods: vec![],
                },
            },
            Definition {
                debugged: None,
                by_hand: vec![],
                module: ModuleId::ROOT,
                type_parameters: Vec::new(),
                name: of_enum.clone(),
                content: Content::Variants {
                    variants: vec![(name.clone(), vec![])],
                    methods: vec![],
                },
            },
        ];
        let literal = || go::Expr::Struct {
            item: name.clone().into(),
            fields: vec![],
        };
        let converted = go::Expr::Call {
            callee: go::Callee::Conversion(go::Type::Named(of_enum.into())),
            arguments: vec![literal()],
        };
        let of_enum = Type::Defined(TypeId(1), Vec::new());
        let cases = [
            (Type::Defined(TypeId(0), Vec::new()), literal()),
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
            let lowered = function(
                &mut Support {
                    named: Named {
                        definitions: &definitions,
                        traits: &[],
                        ..Named::default()
                    },
                    ..Support::default()
                },
                &Function {
                    module: ModuleId::ROOT,
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    functions: BTreeSet::new(),
                    defaults: vec![],
                    parsed: vec![],
                    receiver: None,
                    parameters: vec![],
                    locals: vec![],
                    result: Some(Type::Bool),
                    body: Block {
                        statements: vec![],
                        value: Some(Box::new(Expr {
                            ty: Type::Bool,
                            kind: Kind::Binary {
                                operator: equal,
                                left: first,
                                right: second,
                            },
                        })),
                    },
                },
            );
            let expected = go::Expr::Binary {
                operator: equal,
                left: Box::new(left),
                right: Box::new(literal()),
            };
            assert_eq!(lowered.body, [go::Statement::Return(Some(expected))]);
        }
    }

    #[test]
    fn when_lower_with_dyn_value_then_returns_a_pointer_only_for_methods_that_change_it() {
        let cases = [
            ("a(&s)", "return A(Area(s))"),
            ("a(r)", "return A(Area(r))"),
            ("a(&U::B)", "return A(Area(UB))"),
            ("a(&S { b: 1 })", "return A(Area(S{B: 1}))"),
            ("a(o)", "return A(o)"),
            ("a(&*o)", "return A(o)"),
            ("c(&s)", "return C(Count(new(s)))"),
            ("c(&U::B)", "return C(Count(new(UB)))"),
            ("g(Box::new(s))", "return G(Count(new(s)))"),
            ("i(Some(Box::new(s)))", "return I(Some(Count(new(s))))"),
            ("o.area()", "return o.Area()"),
            ("(*o).area()", "return o.Area()"),
        ];
        for (body, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let source = format!(
                "trait Area {{ fn area(&self) -> u8; }} trait Count {{ fn count(&mut self); }}
                struct S {{ b: u8 }} enum U {{ B }}
                impl Area for S {{ fn area(&self) -> u8 {{ 1 }} }} impl Count for S {{ fn count(&mut self) {{}} }}
                impl Area for U {{ fn area(&self) -> u8 {{ 1 }} }} impl Count for U {{ fn count(&mut self) {{}} }}
                fn a(b: &dyn Area) -> u8 {{ 1 }} fn c(b: &dyn Count) -> u8 {{ 1 }}
                fn g(b: Box<dyn Count>) -> u8 {{ 1 }} fn i(b: Option<Box<dyn Count>>) -> u8 {{ 1 }}
                fn f(s: S, r: &S, o: &dyn Area) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            assert_eq!(lines.map(str::trim).nth(1), Some(expected), "{body}");
        }
    }

    #[test]
    fn when_lower_with_converted_error_then_returns_the_call_of_its_conversion() {
        let source = "enum E { A } impl From<u8> for E { fn from(a: u8) -> E { E::A } }
            fn f(a: Result<bool, u8>) -> Result<bool, E> { Ok(a?) }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
        let lines: Vec<&str> = lines.skip(1).take(3).map(str::trim).collect();
        assert_eq!(
            lines,
            ["if !a.ok {", "return Err[bool](EFromU8(a.err))", "}"]
        );
    }

    #[test]
    fn when_lower_with_enum_with_fields_as_dyn_then_returns_a_struct_with_its_methods() {
        let source =
            "enum E { A(u8) } trait T { fn f(&self, a: u8) -> bool; fn g(&mut self, b: Vec<u8>); }
            impl T for E { fn f(&self, a: u8) -> bool { true } fn g(&mut self, b: Vec<u8>) {} }
            fn h<EAsT>(c: E, d: EAsT) -> Box<dyn T> { Box::new(c) } trait U {} impl U for E {}
            fn i(c: &E) { let e: &dyn U = c; }
            fn j<P: U>(c: P) -> Box<dyn U> { Box::new(c) }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = [
            "type EAsT struct {\n\tValue E\n}\n",
            "type EAsU struct {\n\tValue E\n}\n",
            "func (self EAsT) F(a uint8) bool {\n\treturn EF(self.Value, a)\n}\n",
            "func (self *EAsT) G(b []uint8) {\n\tEG(&self.Value, b)\n}\n",
            "func H[EAsT2 any](c E, d EAsT2) T {\n\treturn T(new(EAsT{Value: c}))\n}\n",
            "\tvar e U = U(EAsU{Value: c})\n",
            "func J[P U](c P) U {\n\treturn U(c)\n}\n",
        ];
        for expected in expected {
            assert!(file.contains(expected), "{expected}{file}");
        }
    }

    #[test]
    fn when_lower_with_trait_then_returns_an_interface_of_its_methods() {
        let cases = [
            ("trait T {}", "type T interface{}\n"),
            ("trait T { fn f(&self); }", "type T interface {\n\tF()\n}\n"),
            (
                "trait T { fn f(&mut self, a: u8, b: Vec<u8>) -> bool { true } fn g(&self); }",
                "type T interface {\n\tF(uint8, []uint8) bool\n\tG()\n}\n",
            ),
        ];
        for (source, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{file}");
        }
    }

    #[test]
    fn when_lower_with_use_of_shared_declarations_then_returns_each_once() {
        let [option, result] = [LibraryType::Option, LibraryType::Result].map(Shared::Library);
        let iterator = Shared::Library(LibraryType::Iterator);
        let kinds = [RangeKind::Excluded, RangeKind::Included, RangeKind::From];
        let [range, inclusive, from] = kinds.map(|kind| Shared::Library(LibraryType::Range(kind)));
        let [add, neg] = [HelperName::Add, HelperName::Neg].map(Shared::Helper);
        let helpers = [HelperName::IterSlice, HelperName::SumIter];
        let [iter_slice, sum_iter] = helpers.map(Shared::Helper);
        let size = TupleSize::of(&AtLeastOne {
            first: (),
            more: vec![()],
        });
        let pair = Shared::Library(LibraryType::Tuple(size));
        let derived = Derived::Clone;
        let clone_pair = Shared::TupleFunction(TupleFunction { derived, size });
        let cases = [
            ("trait T { fn f(&self); }", vec![]),
            ("trait T { fn f(&self, a: Option<u8>); }", vec![option]),
            ("trait T { fn f(&self) -> Result<u8, u8>; }", vec![result]),
            (
                "struct S<T> where T: Sub<Output = T> { a: T }",
                vec![Shared::Integer],
            ),
            (
                "fn f(a: i8) -> i8 { a + a + -a }",
                vec![Shared::Integer, add, neg],
            ),
            ("fn f(a: Vec<Option<u8>>) { a.get(0); }", {
                vec![option, Shared::Helper(HelperName::GetElement)]
            }),
            ("fn f(a: (u8, u8)) { a.clone(); }", vec![pair]),
            (
                "fn f(mut a: std::collections::HashMap<u8, u8>) { *a.get_mut(&1).unwrap() = 2; }",
                vec![
                    option,
                    Shared::Helper(HelperName::GetValue),
                    Shared::Helper(HelperName::UnwrapOption),
                ],
            ),
            (
                "fn f(mut a: std::collections::HashMap<u8, u8>) { a.entry((1, 2).0).or_insert(3); }",
                vec![pair, Shared::Helper(HelperName::OrInsert)],
            ),
            (
                "fn f(mut a: std::collections::HashMap<u8, u8>) { a.entry(1).or_insert((2, 3).0); }",
                vec![pair, Shared::Helper(HelperName::OrInsert)],
            ),
            (
                "fn f(a: Vec<u8>) { a.iter().sum::<u8>(); }",
                vec![Shared::Integer, option, iterator, iter_slice, sum_iter],
            ),
            ("fn f(a: Vec<u8>) { a.iter().any(|b| (*b, true).1); }", {
                let any_iter = Shared::Helper(HelperName::AnyIter);
                vec![option, iterator, pair, iter_slice, any_iter]
            }),
            (
                "fn f(a: (Vec<u8>, ())) { a.clone(); }",
                vec![pair, clone_pair, Shared::Helper(HelperName::Itself)],
            ),
            (
                "fn f(a: Vec<u8>) { a.iter().map(|b| b).zip(a.iter().skip(1)).next(); }",
                {
                    let helpers = [
                        HelperName::IterSlice,
                        HelperName::MapIter,
                        HelperName::SkipIter,
                        HelperName::ZipIndexed,
                        HelperName::LenOf,
                    ];
                    let lengths = [Length::Slice, Length::Mapped, Length::Skipped];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    let shared = shared.chain(lengths.map(Shared::Length));
                    shared.chain([option, iterator, pair]).collect()
                },
            ),
            ("fn f(a: Vec<u8>) { a.iter().map(|b| b).rev().next(); }", {
                let helpers = [
                    HelperName::IterSlice,
                    HelperName::MapIter,
                    HelperName::RevIter,
                    HelperName::NextBack,
                ];
                let backs = [Back::Slice, Back::Mapped].map(Shared::Back);
                let shared = helpers.map(Shared::Helper).into_iter().chain(backs);
                shared.chain([option, iterator]).collect()
            }),
            ("fn f(a: Vec<u8>) { a.iter().map(|b| b).next_back(); }", {
                let helpers = [
                    HelperName::IterSlice,
                    HelperName::MapIter,
                    HelperName::NextBack,
                ];
                let backs = [Back::Slice, Back::Mapped].map(Shared::Back);
                let shared = helpers.map(Shared::Helper).into_iter().chain(backs);
                shared.chain([option, iterator]).collect()
            }),
            ("fn f(a: Vec<u8>) { a.iter().enumerate().next_back(); }", {
                let helpers = [
                    HelperName::IterSlice,
                    HelperName::EnumerateIter,
                    HelperName::NextBack,
                    HelperName::LenOf,
                ];
                let lengths = [Length::Slice, Length::Enumerated].map(Shared::Length);
                let backs = [Back::Slice, Back::Enumerated].map(Shared::Back);
                let shared = helpers.map(Shared::Helper).into_iter();
                let shared = shared.chain(lengths).chain(backs);
                shared.chain([option, iterator, pair]).collect()
            }),
            (
                "fn f(a: Vec<u8>) { a.iter().map(|b| b).rposition(|b| *b > 1); }",
                {
                    let helpers = [
                        HelperName::IterSlice,
                        HelperName::MapIter,
                        HelperName::RpositionIter,
                        HelperName::NextBack,
                        HelperName::LenOf,
                    ];
                    let lengths = [Length::Slice, Length::Mapped].map(Shared::Length);
                    let backs = [Back::Slice, Back::Mapped].map(Shared::Back);
                    let shared = helpers.map(Shared::Helper).into_iter();
                    let shared = shared.chain(lengths).chain(backs);
                    shared.chain([option, iterator]).collect()
                },
            ),
            (
                "fn f(a: Vec<u8>) { a.iter().inspect(|b| {}).zip(a.iter().zip(&a).rev()).skip(1).take(1).enumerate().rev().next(); }",
                {
                    let helpers = [
                        HelperName::IterSlice,
                        HelperName::InspectIter,
                        HelperName::ZipIter,
                        HelperName::ZipIndexed,
                        HelperName::SkipIter,
                        HelperName::TakeIter,
                        HelperName::EnumerateIter,
                        HelperName::RevIter,
                        HelperName::NextBack,
                        HelperName::LenOf,
                    ];
                    let lengths = [
                        Length::Slice,
                        Length::Inspected,
                        Length::Zipped,
                        Length::Skipped,
                        Length::Taken,
                        Length::Enumerated,
                        Length::Reversed,
                    ];
                    let backs = [
                        Back::Slice,
                        Back::Inspected,
                        Back::Zipped,
                        Back::Paired,
                        Back::Skipped,
                        Back::Taken,
                        Back::Enumerated,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    let shared = shared.chain(lengths.map(Shared::Length));
                    let shared = shared.chain(backs.map(Shared::Back));
                    shared.chain([option, iterator, pair]).collect()
                },
            ),
            (
                "fn f(a: Vec<u8>) { a.iter().rev().inspect(|b| {}).zip(a.iter().zip(&a)).skip(1).take(1).enumerate().next(); }",
                {
                    let helpers = [
                        HelperName::IterSlice,
                        HelperName::RevIter,
                        HelperName::NextBack,
                        HelperName::InspectIter,
                        HelperName::ZipIter,
                        HelperName::ZipIndexed,
                        HelperName::LenOf,
                        HelperName::SkipIter,
                        HelperName::TakeIter,
                        HelperName::EnumerateIter,
                    ];
                    let lengths = [Length::Slice, Length::Skipped, Length::Enumerated];
                    let backs = [Back::Slice, Back::Inspected];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    let shared = shared.chain(lengths.map(Shared::Length));
                    let shared = shared.chain(backs.map(Shared::Back));
                    shared.chain([option, iterator, pair]).collect()
                },
            ),
            (
                "fn f(a: Vec<u8>) { a.iter().enumerate().zip(&a).next(); }",
                {
                    let helpers = [
                        HelperName::IterSlice,
                        HelperName::EnumerateIter,
                        HelperName::ZipIndexed,
                        HelperName::LenOf,
                    ];
                    let lengths = [Length::Slice, Length::Enumerated];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    let shared = shared.chain(lengths.map(Shared::Length));
                    shared.chain([option, iterator, pair]).collect()
                },
            ),
            ("fn f(a: Vec<u8>) { a.iter().step_by(2).next(); }", {
                let helpers = [
                    HelperName::IterSlice,
                    HelperName::StepByIter,
                    HelperName::StepOf,
                ];
                let shared = helpers.map(Shared::Helper).into_iter();
                shared.chain([option, iterator]).collect()
            }),
            ("fn f(a: Vec<u8>) { a.iter().step_by(2).next_back(); }", {
                let helpers = [
                    HelperName::IterSlice,
                    HelperName::StepByIter,
                    HelperName::StepOf,
                    HelperName::NextBack,
                    HelperName::LenOf,
                ];
                let lengths = [Length::Slice, Length::Spaced].map(Shared::Length);
                let backs = [Back::Slice, Back::Spaced].map(Shared::Back);
                let shared = helpers.map(Shared::Helper).into_iter();
                let shared = shared.chain(lengths).chain(backs);
                shared.chain([option, iterator]).collect()
            }),
            ("fn f() { let a = 0..Some(1).unwrap(); }", {
                let unwrap_option = Shared::Helper(HelperName::UnwrapOption);
                vec![option, range, unwrap_option]
            }),
            ("fn f() { ((0..1), true).0.sum::<u8>(); }", {
                let helpers = [HelperName::IterRangeOf, HelperName::IterRange];
                let shared = helpers.map(Shared::Helper).into_iter();
                let types = [option, iterator, pair, range, Shared::Integer, sum_iter];
                shared.chain(types).collect()
            }),
            ("fn f() { ((0..=1), true).0.sum::<u8>(); }", {
                let helpers = [HelperName::IterInclusiveOf, HelperName::IterInclusive];
                let shared = helpers.map(Shared::Helper).into_iter();
                let types = [option, iterator, pair, inclusive, Shared::Integer, sum_iter];
                shared.chain(types).collect()
            }),
            (
                "fn f(a: &mut std::ops::Range<u8>) { a.enumerate().next_back(); }",
                {
                    let helpers = [
                        HelperName::LendRange,
                        HelperName::EnumerateIter,
                        HelperName::NextBack,
                        HelperName::LenOf,
                    ];
                    let lengths = [Length::LentRange, Length::Enumerated];
                    let backs = [Back::LentRange, Back::Enumerated];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    let shared = shared.chain(lengths.map(Shared::Length));
                    let shared = shared.chain(backs.map(Shared::Back));
                    let types = [option, iterator, pair, range, Shared::Integer];
                    shared.chain(types).collect()
                },
            ),
            (
                "fn f(a: Vec<u8>, b: &mut std::ops::Range<u8>) { a.iter().zip(&a).next(); b.next(); }",
                {
                    let helpers = [
                        HelperName::IterSlice,
                        HelperName::ZipIndexed,
                        HelperName::LenOf,
                        HelperName::LendRange,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    let types = [option, iterator, pair, range, Shared::Integer];
                    let shared = shared.chain(types);
                    shared.chain([Shared::Length(Length::Slice)]).collect()
                },
            ),
            ("fn f(a: &mut std::ops::RangeFrom<u8>) { a.next(); }", {
                let lend_from = Shared::Helper(HelperName::LendFrom);
                vec![option, iterator, from, Shared::Integer, lend_from, add]
            }),
            ("fn f(a: u8) { (0..a).step_by(2).next_back(); }", {
                let helpers = [
                    HelperName::IterRangeBy,
                    HelperName::IterInclusiveBy,
                    HelperName::LastInSteps,
                    HelperName::StepOf,
                    HelperName::NextBack,
                    HelperName::LenOf,
                ];
                let shared = helpers.map(Shared::Helper).into_iter();
                let methods = [Shared::Length(Length::RangeBy), Shared::Back(Back::RangeBy)];
                let types = [option, iterator, Shared::Integer];
                shared.chain(types).chain(methods).collect()
            }),
            ("fn f(a: u8) { (a..).step_by(2).next(); }", {
                let helpers = [HelperName::IterFromBy, HelperName::StepOf];
                let shared = helpers.map(Shared::Helper).into_iter();
                let types = [option, iterator, Shared::Integer, add];
                shared.chain(types).collect()
            }),
            ("fn f(a: u8) { (0..=a).len(); }", {
                let helpers = [HelperName::IterInclusive, HelperName::LenOf];
                let shared = helpers.map(Shared::Helper).into_iter();
                let types = [option, iterator, Shared::Integer];
                shared
                    .chain(types)
                    .chain([Shared::Length(Length::Inclusive)])
                    .collect()
            }),
            (
                "use std::collections::HashMap; fn f(mut a: HashMap<u8, u8>) { a.retain(|_, b| *b > 1); }",
                {
                    let helpers = [
                        HelperName::RetainEntries,
                        HelperName::InOrder,
                        HelperName::KeysOf,
                        HelperName::CompareKeys,
                        HelperName::FromBool,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.chain([Shared::Integer]).collect()
                },
            ),
            (
                "use std::collections::HashMap; fn f(a: &HashMap<u8, bool>) { a.values().count(); }",
                {
                    let helpers = [
                        HelperName::CountIter,
                        HelperName::IterSlice,
                        HelperName::ValuesOfMap,
                        HelperName::InOrder,
                        HelperName::KeysOf,
                        HelperName::CompareKeys,
                        HelperName::FromBool,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    let types = [option, iterator, Shared::Integer];
                    shared.chain(types).collect()
                },
            ),
            (
                "use std::collections::HashMap; fn f(a: &HashMap<u8, bool>) { a.iter().count(); }",
                {
                    let helpers = [
                        HelperName::CountIter,
                        HelperName::IterSlice,
                        HelperName::EntriesOf,
                        HelperName::InOrder,
                        HelperName::KeysOf,
                        HelperName::CompareKeys,
                        HelperName::FromBool,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    let types = [option, iterator, pair, Shared::Integer];
                    shared.chain(types).collect()
                },
            ),
            (
                "use std::collections::HashSet; fn f(mut a: HashSet<u8>) { a.retain(|b| *b > 1); }",
                {
                    let helpers = [
                        HelperName::RetainMembers,
                        HelperName::InOrder,
                        HelperName::KeysOf,
                        HelperName::CompareKeys,
                        HelperName::FromBool,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.chain([Shared::Integer]).collect()
                },
            ),
            (
                "use std::collections::HashSet; fn f(a: Vec<u8>) { a.iter().collect::<HashSet<_>>(); }",
                {
                    let helpers = [
                        HelperName::IterSlice,
                        HelperName::CollectSet,
                        HelperName::InsertMembers,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.chain([option, iterator]).collect()
                },
            ),
            (
                "use std::collections::HashSet; fn f(a: Vec<u8>, mut b: HashSet<u8>) { b.extend(a); }",
                {
                    let helpers = [HelperName::IterSlice, HelperName::InsertMembers];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.chain([option, iterator]).collect()
                },
            ),
            (
                "use std::collections::HashSet; fn f(a: &HashSet<u8>, b: &HashSet<u8>) { a.union(b).count(); }",
                {
                    let helpers = [
                        HelperName::CountIter,
                        HelperName::IterSlice,
                        HelperName::UnionOf,
                        HelperName::DifferenceOf,
                        HelperName::HasKey,
                        HelperName::KeysOf,
                        HelperName::CompareKeys,
                        HelperName::FromBool,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.chain([option, iterator, Shared::Integer]).collect()
                },
            ),
            (
                "use std::collections::HashSet; fn f(a: &HashSet<u8>, b: &HashSet<u8>) { a.intersection(b).count(); }",
                {
                    let helpers = [
                        HelperName::CountIter,
                        HelperName::IterSlice,
                        HelperName::IntersectionOf,
                        HelperName::HasKey,
                        HelperName::KeysOf,
                        HelperName::CompareKeys,
                        HelperName::FromBool,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.chain([option, iterator, Shared::Integer]).collect()
                },
            ),
            (
                "use std::collections::HashSet; fn f(a: &HashSet<u8>, b: &HashSet<u8>) { a ^ b; }",
                {
                    let helpers = [
                        HelperName::SetOf,
                        HelperName::SymmetricDifferenceOf,
                        HelperName::DifferenceOf,
                        HelperName::HasKey,
                        HelperName::KeysOf,
                        HelperName::CompareKeys,
                        HelperName::FromBool,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.chain([Shared::Integer]).collect()
                },
            ),
            (
                "use std::collections::HashSet; fn f(a: &HashSet<u8>, b: &HashSet<u8>) { a.is_superset(b); }",
                {
                    let helpers = [
                        HelperName::IsSuperset,
                        HelperName::IsSubset,
                        HelperName::HasKey,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.collect()
                },
            ),
            (
                "use std::collections::HashSet; fn f(a: &HashSet<u8>, b: &HashSet<u8>) { a.is_disjoint(b); }",
                {
                    let helpers = [HelperName::IsDisjoint, HelperName::HasKey];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.collect()
                },
            ),
            (
                "use std::collections::HashMap; fn f(a: Vec<(u8, u8)>, mut b: HashMap<u8, u8>) { b.extend(a); }",
                {
                    let helpers = [HelperName::IterSlice, HelperName::InsertEntries];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.chain([option, iterator, pair]).collect()
                },
            ),
            (
                "use std::collections::HashMap; fn f(a: Vec<(u8, u8)>) { a.into_iter().collect::<HashMap<_, _>>(); }",
                {
                    let helpers = [
                        HelperName::IterSlice,
                        HelperName::CollectMap,
                        HelperName::InsertEntries,
                    ];
                    let shared = helpers.map(Shared::Helper).into_iter();
                    shared.chain([option, iterator, pair]).collect()
                },
            ),
            (
                "use std::collections::HashMap; fn f(mut a: HashMap<u8, u8>) { a.entry(1).and_modify(|b| *b = 1); }",
                vec![Shared::Helper(HelperName::ModifyValue)],
            ),
        ];
        for (source, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
            let shared = lower(&package, &program).shared;
            assert_eq!(shared, BTreeSet::from_iter(expected), "{source}");
        }
    }

    #[test]
    fn when_lower_with_library_types_then_returns_values_with_type_arguments() {
        let cases = [
            ("a == Some(1)", "a == Some(uint8(1))"),
            ("&a == &None", "a == None[uint8]()"),
            ("Some(1isize) == None", "Some(1) == None[int]()"),
            ("Some('b') == None", "Some('b') == None[rune]()"),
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
            let package = PackageName::Library(package.parse().unwrap());
            let source = format!(
                "#[derive(PartialEq)] enum E {{ A(u8) }} fn f(a: Option<u8>) -> bool {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let function = format!("func F(a Option[uint8]) bool {{\n\treturn {expected}\n}}\n");
            assert!(file.contains(&function), "{body}: {file}");
        }
    }

    #[test]
    fn when_lower_with_tuples_then_returns_structs_with_numbered_fields() {
        let cases = [
            ("(1, true)", "Tuple2[int32, bool]{Field0: 1, Field1: true}"),
            (
                "((), a.0)",
                "Tuple2[struct{}, uint8]{Field0: struct{}{}, Field1: a.Field0}",
            ),
            (
                "(((a.0,),),).0",
                "Tuple1[Tuple1[Tuple1[uint8]]]{Field0: Tuple1[Tuple1[uint8]]{Field0: Tuple1[uint8]{Field0: a.Field0}}}.Field0",
            ),
        ];
        for (body, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let source = format!("fn f(a: (u8, u8)) {{ a; {body}; }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(&format!("\t_ = {expected}\n")), "{file}");
        }
    }

    #[test]
    fn when_lower_with_range_value_then_returns_a_struct_with_its_ends_in_order() {
        let cases = [
            (
                "let b = 1..a;",
                "\tvar b Range[uint8] = Range[uint8]{Start: 1, End: a}\n",
            ),
            (
                "let b = 'a'..='c';",
                "\tvar b RangeInclusive[rune] = RangeInclusive[rune]{Start: 'a', End: 'c'}\n",
            ),
            (
                "let b = a..;",
                "\tvar b RangeFrom[uint8] = RangeFrom[uint8]{Start: a}\n",
            ),
            (
                "let b = g(1)..if a == 1 { 2 } else { 3 };",
                "\tvar value uint8 = G(1)
\tvar value2 uint8
\tif a == 1 {
\t\tvalue2 = 2
\t} else {
\t\tvalue2 = 3
\t}
\tvar b Range[uint8] = Range[uint8]{Start: value, End: value2}
",
            ),
            (
                "let mut b = 1..a; b.end = 5;",
                "\tvar b Range[uint8] = Range[uint8]{Start: 1, End: a}\n\t_ = b\n\tb.End = 5\n",
            ),
            (
                "if (1..a) == (2..3) {}",
                "\tif (Range[uint8]{Start: 1, End: a}) == (Range[uint8]{Start: 2, End: 3}) {\n",
            ),
            (
                "let b = Some(1..a).unwrap();",
                "\tvar b Range[uint8] = unwrapOption(Some(Range[uint8]{Start: 1, End: a}))\n",
            ),
        ];
        for (body, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let source = format!("fn g(a: u8) -> u8 {{ a }} fn f(a: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{file}");
        }
    }

    #[test]
    fn when_lower_with_range_that_acts_after_a_condition_then_returns_it_inside_the_branch() {
        let cases = [
            (
                "c && { let q = t(r); q }.count() == 1",
                "\tif c {
\t\tvar value Range[uint8]
\t\t{
\t\t\tvar q Range[uint8] = T(r)
\t\t\tvalue = q
\t\t}
\t\treturn countIter(iterRangeOf(value)) == 1
\t} else {
",
            ),
            (
                "c && ({ let q = u(n); q }..3) == (0..3)",
                "\tif c {
\t\tvar value uint8
\t\t{
\t\t\tvar q uint8 = U(n)
\t\t\tvalue = q
\t\t}
\t\treturn Range[uint8]{Start: value, End: 3} == Range[uint8]{Start: 0, End: 3}
\t} else {
",
            ),
        ];
        for (value, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let source = format!(
                "use std::ops::Range; fn t(a: Range<u8>) -> Range<u8> {{ a }} fn u(a: u8) -> u8 {{ a }}
                fn f(c: bool, n: u8, r: Range<u8>) -> bool {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{file}");
        }
    }

    #[test]
    fn when_lower_with_value_stored_in_a_block_of_the_unit_type_then_returns_its_name_once() {
        let source =
            "fn f(a: u8) { let value = Some({ println!(\"{}\", if a == 1 { 2 } else { 3 }); }); }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        for expected in ["\tvar value int32\n", "\tvar value2 Option[struct{}] = "] {
            assert!(file.contains(expected), "{file}");
        }
    }

    #[test]
    fn when_lower_with_block_in_a_tuple_then_returns_the_call_before_it_stored() {
        let source = "fn f(a: u8) -> (u8, u8) { (f(a).0, if a == 1 { 2 } else { 3 }) }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
\tvar value uint8 = F(a).Field0
\tvar value2 uint8
\tif a == 1 {
\t\tvalue2 = 2
\t} else {
\t\tvalue2 = 3
\t}
\treturn Tuple2[uint8, uint8]{Field0: value, Field1: value2}
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_lower_with_pattern_in_a_block_of_the_unit_type_then_returns_its_names_in_a_scope() {
        let source = "fn f(a: (u8, u8)) { let b = { let (c, _) = a; c; }; b; }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        assert!(file.contains("\t{\n\t\tvar c uint8 = a.Field0\n"), "{file}");
    }

    #[test]
    fn when_lower_with_unit_before_a_question_mark_then_returns_it_stored_as_a_value() {
        let source = "fn i<T>(a: T) -> T { a }
            fn f(a: Option<u8>) -> Option<((), u8)> { Some((i(()), a?)) }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "\tvar value struct{} = I(struct{}{})\n\tif !a.some {\n";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_lower_with_question_mark_in_a_tuple_after_a_condition_then_returns_it_inside_of_the_if()
    {
        let source =
            "fn f(a: bool, b: Option<u8>) -> Option<bool> { Some(a && (b?, 1) == (2, 1)) }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        assert!(file.contains("\tif a {\n\t\tif !b.some {\n"), "{file}");
    }

    #[test]
    fn when_lower_with_let_of_tuple_literal_then_returns_a_variable_for_each_name() {
        let cases = [
            (
                "(b, c) = (a, 2u8)",
                "\tvar b uint8 = a\n\tvar c uint8 = 2\n",
            ),
            (
                "(b, (_, c)) = (a, (g(1), g(2)))",
                "\tvar b uint8 = a\n\tG(1)\n\tvar c uint8 = G(2)\n",
            ),
            (
                "(b, .., c) = (a, g(1), a)",
                "\tvar b uint8 = a\n\tG(1)\n\tvar c uint8 = a\n",
            ),
            (
                "((1 | _, b), c) = (d, a)",
                "\tvar b uint8 = d.Field1\n\tvar c uint8 = a\n",
            ),
            (
                "((0, b) | (_, b), c) = ((g(1), g(2)), a)",
                "\tvar value uint8 = G(1)\n\tvar value2 uint8 = G(2)\n\t_ = value\n\tvar b uint8 = value2\n",
            ),
        ];
        for (binding, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let source = format!(
                "fn g(a: u8) -> u8 {{ a }}
                fn f(a: u8, d: (u8, u8)) -> u8 {{ let {binding}; b + c }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{binding} gives {file}");
        }
    }

    #[test]
    fn when_lower_with_assignment_to_a_tuple_then_returns_each_part_stored_before_the_first_changes()
     {
        let cases = [
            (
                "(a, b) = (b, a)",
                "\t\tvar value uint8 = b\n\t\tvar value2 uint8 = a\n\t\ta = value\n\t\tb = value2\n",
            ),
            (
                "(a, (d.0, b)) = (1, g())",
                "\t\tvar value uint8 = 1\n\t\tvar value2 Tuple2[uint8, uint8] = G()\n\t\ta = value\n\t\td.Field0 = value2.Field0\n\t\tb = value2.Field1\n",
            ),
            (
                "((a, b), (d,)) = h()",
                "\t\ta = value.Field0.Field0\n\t\tb = value.Field0.Field1\n\t\td = value.Field1.Field0\n",
            ),
        ];
        for (assignment, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let source = format!(
                "fn g() -> (u8, u8) {{ (1, 2) }} fn h() -> ((u8, u8), ((u8, u8),)) {{ (g(), (g(),)) }}
                fn f(mut a: u8, mut b: u8, mut d: (u8, u8)) {{ {assignment}; a; b; d; }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{assignment} gives {file}");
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
            let package = PackageName::Library(package.parse().unwrap());
            let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{source}");
        }
    }

    #[test]
    fn when_lower_with_struct_literal_then_returns_calls_in_the_order_of_its_fields() {
        let of_struct = Type::Defined(TypeId(0), Vec::new());
        let [name, first, second, third] = ["s", "c", "b", "a"].map(ExportedName::from);
        let definitions = [Definition {
            debugged: None,
            by_hand: vec![],
            module: ModuleId::ROOT,
            type_parameters: Vec::new(),
            name: name.clone(),
            content: Content::Struct {
                fields: vec![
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
                ],
                methods: vec![],
            },
        }];
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let call = |function: &str| {
            bool(Kind::Call(Call {
                callee: Callee::Function(Invoked::Plain(ExportedName::from(function))),
                arguments: vec![],
            }))
        };
        let block = bool(Kind::Control(Control::Block(Block {
            statements: vec![],
            value: Some(Box::new(call("g"))),
        })));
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
        let lowered = function(
            &mut Support {
                named: Named {
                    definitions: &definitions,
                    traits: &[],
                    ..Named::default()
                },
                ..Support::default()
            },
            &Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![],
                locals: vec![],
                result: Some(of_struct.clone()),
                body: Block {
                    statements: vec![],
                    value: Some(Box::new(Expr {
                        ty: of_struct,
                        kind: Kind::Struct {
                            name: name.clone(),
                            fields,
                        },
                    })),
                },
            },
        );

        let value = Scope::default().introduce("value");
        let value2 = Scope::default().introduce("value2");
        let called = |function: &str| go::Expr::Call {
            callee: go::Callee::Item(ExportedName::from(function).into()),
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
                place: go::Target::from(value2.clone()),
                value: called("g"),
            }]),
            go::Statement::Return(Some(go::Expr::Struct {
                item: name.into(),
                fields: vec![
                    (first, go::Expr::Local(value)),
                    (second, go::Expr::Local(value2)),
                    (third, called("h")),
                ],
            })),
        ];
        assert_eq!(lowered.body, expected);
    }

    #[test]
    fn when_lower_with_block_in_struct_literal_then_returns_the_call_before_it_stored() {
        let [name, field] = ["s", "a"].map(ExportedName::from);
        let definitions = [Definition {
            debugged: None,
            by_hand: vec![],
            module: ModuleId::ROOT,
            type_parameters: Vec::new(),
            name: name.clone(),
            content: Content::Struct {
                fields: vec![(
                    StoredField {
                        name: field.clone(),
                        storage: Storage::Direct,
                    },
                    Type::Bool,
                )],
                methods: vec![],
            },
        }];
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let call = |function: &str, arguments| {
            bool(Kind::Call(Call {
                callee: Callee::Function(Invoked::Plain(ExportedName::from(function))),
                arguments,
            }))
        };
        let block = bool(Kind::Control(Control::Block(Block {
            statements: vec![],
            value: Some(Box::new(bool(Kind::Bool(true)))),
        })));
        let literal = Expr {
            ty: Type::Defined(TypeId(0), Vec::new()),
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
        let lowered = function(
            &mut Support {
                named: Named {
                    definitions: &definitions,
                    traits: &[],
                    ..Named::default()
                },
                ..Support::default()
            },
            &Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![],
                locals: vec![],
                result: Some(Type::Bool),
                body: Block {
                    statements: vec![],
                    value: Some(Box::new(call("g", vec![call("h", vec![]), literal]))),
                },
            },
        );
        let stored = go::Statement::Var {
            name: Scope::default().introduce("value"),
            ty: go::Type::Bool,
            init: go::Expr::Call {
                callee: go::Callee::Item(ExportedName::from("h").into()),
                arguments: vec![],
            },
        };
        assert_eq!(lowered.body[0], stored);
    }

    #[test]
    fn when_lower_with_struct_literal_without_fields_then_returns_it() {
        let of_struct = Type::Defined(TypeId(0), Vec::new());
        let name = ExportedName::from("s");
        let definitions = [Definition {
            debugged: None,
            by_hand: vec![],
            module: ModuleId::ROOT,
            type_parameters: Vec::new(),
            name: name.clone(),
            content: Content::Struct {
                fields: vec![],
                methods: vec![],
            },
        }];
        let lowered = function(
            &mut Support {
                named: Named {
                    definitions: &definitions,
                    traits: &[],
                    ..Named::default()
                },
                ..Support::default()
            },
            &Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![],
                locals: vec![],
                result: Some(of_struct.clone()),
                body: Block {
                    statements: vec![],
                    value: Some(Box::new(Expr {
                        ty: of_struct,
                        kind: Kind::Struct {
                            name: name.clone(),
                            fields: vec![],
                        },
                    })),
                },
            },
        );
        let literal = go::Expr::Struct {
            item: name.into(),
            fields: vec![],
        };
        assert_eq!(lowered.body, [go::Statement::Return(Some(literal))]);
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
            (Kind::Character('b'), go::Expr::Character('b')),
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
                Kind::Call(Call {
                    callee: Callee::Function(Invoked::Plain(ExportedName::from("g"))),
                    arguments: vec![bool(Kind::Bool(true)), bool(Kind::Bool(false))],
                }),
                go::Expr::Call {
                    callee: go::Callee::Item(ExportedName::from("g").into()),
                    arguments: vec![go::Expr::Bool(true), go::Expr::Bool(false)],
                },
            ),
        ];
        for (kind, expected) in cases {
            let lowered = function(
                &mut Support::default(),
                &Function {
                    module: ModuleId::ROOT,
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    functions: BTreeSet::new(),
                    defaults: vec![],
                    parsed: vec![],
                    receiver: None,
                    parameters: vec![LocalId(0)],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: Type::Bool,
                        usage: Usage::Read,
                        changed_by: ChangedBy::Statements,
                    }],
                    result: Some(Type::Bool),
                    body: Block {
                        statements: vec![],
                        value: Some(Box::new(bool(kind))),
                    },
                },
            );
            assert_eq!(lowered.body, [go::Statement::Return(Some(expected))]);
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
                vec![go::Statement::Discard(go::Expr::Local(
                    Scope::default().introduce("a"),
                ))],
            ),
        ] {
            let lowered = function(
                &mut Support::default(),
                &Function {
                    module: ModuleId::ROOT,
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    functions: BTreeSet::new(),
                    defaults: vec![],
                    parsed: vec![],
                    receiver: None,
                    parameters: vec![],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: Type::Bool,
                        usage,
                        changed_by: ChangedBy::Statements,
                    }],
                    result: Some(Type::Bool),
                    body: Block {
                        statements: vec![Statement::Let(Let {
                            local: LocalId(0),
                            init: Some(bool(Kind::Bool(false))),
                        })],
                        value: Some(Box::new(bool(Kind::Bool(true)))),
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
                .chain([go::Statement::Return(Some(go::Expr::Bool(true)))])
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
            statements: vec![Statement::Let(Let {
                local,
                init: Some(bool(Kind::Local(first))),
            })],
            value: Some(Box::new(bool(Kind::Local(local)))),
        };
        let lowered = function(
            &mut Support::default(),
            &Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![first],
                locals: [first, second, third]
                    .map(|_| Local {
                        name: "a".to_string(),
                        ty: Type::Bool,
                        usage: Usage::Read,
                        changed_by: ChangedBy::Statements,
                    })
                    .into(),
                result: Some(Type::Bool),
                body: Block {
                    statements: vec![],
                    value: Some(Box::new(bool(Kind::Control(Control::If {
                        conditions: Box::new(AtLeastOne {
                            first: Condition {
                                before: vec![],
                                checked: Checked::Holds(bool(Kind::Local(first))),
                            },
                            more: vec![],
                        }),
                        then: branch(second),
                        otherwise: branch(third),
                    })))),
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
                go::Statement::Return(Some(go::Expr::Local(inner.clone()))),
            ]
        });
        let expected = go::Statement::If(Box::new(go::If {
            condition: go::Expr::Local(outer),
            then,
            otherwise: otherwise.into(),
        }));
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
            let lowered = function(
                &mut Support::default(),
                &Function {
                    module: ModuleId::ROOT,
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    functions: BTreeSet::new(),
                    defaults: vec![],
                    parsed: vec![],
                    receiver: None,
                    parameters: vec![LocalId(0)],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: ty.clone(),
                        usage: Usage::Read,
                        changed_by: ChangedBy::Statements,
                    }],
                    result: Some(ty.clone()),
                    body: Block {
                        statements: vec![],
                        value: Some(Box::new(calculation)),
                    },
                },
            );
            assert_eq!(lowered.body, [go::Statement::Return(Some(expected))]);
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
        let lowered = function(
            &mut Support::default(),
            &Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![],
                locals: vec![],
                result: Some(ty.clone()),
                body: Block {
                    statements: vec![],
                    value: Some(Box::new(Expr {
                        ty,
                        kind: calculation,
                    })),
                },
            },
        );
        let expected = go::Expr::Call {
            callee: go::Callee::Helper {
                helper: HelperName::Div,
                type_argument: Some(go::Type::Integer(Integer::I8)),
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
        assert_eq!(lowered.body, [go::Statement::Return(Some(expected))]);
    }

    #[test]
    fn when_lower_with_arithmetic_on_borrowed_literals_then_returns_type_argument() {
        let calculations = ["&4 + &3", "&4 + 3", "*&4 + 3", "-&4", "(&4).clone() + 3"];
        for calculation in calculations {
            let source = format!("fn f() -> i8 {{ {calculation} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_typed = matches!(
                &lowered.body[..],
                [go::Statement::Return(Some(go::Expr::Call {
                    callee: go::Callee::Helper {
                        type_argument: Some(go::Type::Integer(Integer::I8)),
                        ..
                    },
                    ..
                }))]
            );
            assert!(is_typed, "{calculation}: {:?}", lowered.body);
        }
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
            let mut support = Support::default();
            function(
                &mut support,
                &Function {
                    module: ModuleId::ROOT,
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    functions: BTreeSet::new(),
                    defaults: vec![],
                    parsed: vec![],
                    receiver: None,
                    parameters: vec![LocalId(0)],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: ty.clone(),
                        usage: Usage::Read,
                        changed_by: ChangedBy::Statements,
                    }],
                    result: Some(ty.clone()),
                    body: Block {
                        statements: vec![],
                        value: Some(Box::new(Expr {
                            ty: ty.clone(),
                            kind,
                        })),
                    },
                },
            );
            assert_eq!(support.helpers, BTreeSet::from_iter(expected));
        }
    }

    #[test]
    fn when_lower_with_bitwise_operator_then_returns_a_type_only_for_a_constant() {
        let cases = [
            ("a & b", "a & b"),
            ("&a | 1", "a | 1"),
            ("1 ^ a", "1 ^ a"),
            ("1 | 2", "uint8(1) | 2"),
            ("1 | 2 ^ 3", "1 | (uint8(2) ^ 3)"),
            ("!a", "^a"),
            ("!&1", "^uint8(1)"),
            ("!!1", "^^uint8(1)"),
        ];
        for (calculation, expected) in cases {
            let source = format!("fn f(a: u8, b: u8) -> u8 {{ {calculation} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{calculation}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_bytes_then_returns_characters_with_their_type_where_go_has_another() {
        let cases = [
            ("a == b'a'", "return a == 'a'"),
            ("a - b'0' < 10", "return sub(a, '0') < 10"),
            ("b'a' - b'\\n' < a", "return sub[uint8]('a', '\\n') < a"),
            ("a / b'\\x02' < 10", "return a/2 < 10"),
            ("a << b'\\x02' < 10", "return a<<2 < 10"),
            ("b'\\x01' << 3 < a", "return uint8('\\x01')<<3 < a"),
            ("!b'a' < a", "return ^uint8('a') < a"),
            ("let b = b'a'; b == a", "var b uint8 = 'a'\nreturn b == a"),
            (
                "Some(b'a') == None",
                "return Some(uint8('a')) == None[uint8]()",
            ),
            (
                "(b'a', a) < (a, b'b')",
                "return 'a' < a || 'a' == a && a < 'b'",
            ),
            ("b'a' as u32 == 97", "return uint32('a') == 97"),
            ("b'a' as i8 == 97", "return int8('a') == 97"),
            (
                "b'\\xff' as i8 == -1",
                "return int8(itself[uint8]('\\xff')) == -1",
            ),
            (
                "matches!(b'a', b'b' | b'\\'')",
                "var value uint8 = 'a'\nreturn value == 'b' || value == '\\''",
            ),
            (
                "println!(\"{} {a}\", b'a'); true",
                "fmt.Printf(\"%d %d\\n\", uint8('a'), a)\nreturn true",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: u8) -> bool {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_cast_then_returns_a_conversion_that_go_does_not_calculate() {
        let cases = [
            ("a as u8", "uint8(a)"),
            ("a as i32 as u8", "uint8(int32(a))"),
            ("(a & 1) as u8", "uint8(a & 1)"),
            ("255 as u8", "uint8(255)"),
            ("300i32 as u8", "uint8(itself[int32](300))"),
            ("-1i8 as u8", "uint8(itself[int8](-1))"),
            ("!0u16 as u8", "uint8(itself(^uint16(0)))"),
            ("7u16 as i8 as u8", "uint8(itself(int8(7)))"),
            ("b as u8", "fromBool[uint8](b)"),
            ("true as u8", "fromBool[uint8](true)"),
        ];
        for (cast, expected) in cases {
            let source = format!("fn f(a: i32, b: bool) -> u8 {{ {cast} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{cast}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_float_literals_then_returns_the_numbers_of_rust_for_their_type() {
        let cases = [
            ("1.", "1.0"),
            ("1f64", "1.0"),
            ("-1_0.5E-3_f64", "-10.5e-3"),
            ("-(1.5)", "-1.5"),
            ("-0.0", "-itself[float64](0.0)"),
            ("-1e-400", "-itself[float64](0.0)"),
            ("--1.5", "-itself[float64](-1.5)"),
            ("-a", "-a"),
            ("--a", "a"),
            ("---a", "-a"),
        ];
        for (value, expected) in cases {
            let source = format!("fn f(a: f64) -> f64 {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{value}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_calculated_floats_then_returns_each_step_rounded_as_in_rust() {
        let cases = [
            ("f64", "a + b - 0.5", "a + b - 0.5"),
            ("f64", "a * b + a", "float64(a*b) + a"),
            ("f64", "a / 0.0", "a / 0.0"),
            ("f64", "0.1 + 0.2 + 0.3", "itself[float64](0.1) + 0.2 + 0.3"),
            ("f64", "0.1 * 3.0", "float64(itself[float64](0.1) * 3.0)"),
            ("f64", "a % 0.5", "math.Mod(a, 0.5)"),
            ("f64", "1. - &a", "1.0 - a"),
            ("f32", "a + b + 0.5", "float32(float32(a+b) + 0.5)"),
            ("f32", "1.0 / 0.0", "float32(itself[float32](1.0) / 0.0)"),
            (
                "f32",
                "a % 0.1",
                "float32(math.Mod(float64(a), float64(float32(0.1))))",
            ),
        ];
        for (ty, value, expected) in cases {
            let source = format!("fn f(a: {ty}, b: {ty}) -> {ty} {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{value}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_float_remainder_then_returns_the_package_it_is_in() {
        let source = "fn f(a: f64) -> f64 { a % 2.0 }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        assert!(file.contains("import \"math\"\n"), "{file}");
    }

    #[test]
    fn when_lower_with_cast_of_floats_then_returns_each_rounded_as_often_as_in_rust() {
        let cases = [
            ("i as f32", "float32(i)"),
            ("1 as f32", "float32(1)"),
            ("9007199254740993i64 as f32", "float32(9007199254740993)"),
            ("!0u8 as f32", "float32(itself(^uint8(0)))"),
            ("a as f32", "float32(a)"),
            ("0.1 as f32", "float32(0.1)"),
            ("-0.1 as f32", "float32(-0.1)"),
            ("0.1f64 as f32", "float32(itself[float64](0.1))"),
            ("0.1 as f64 as f32", "float32(itself(float64(0.1)))"),
            ("a as u8 as f32", "float32(fromFloat[uint8](a))"),
            ("1.5 as u8 as f32", "float32(fromFloat[uint8](1.5))"),
            (
                "1.5f32 as u8 as f32",
                "float32(fromFloat[uint8](float32(1.5)))",
            ),
        ];
        for (cast, expected) in cases {
            let source = format!("fn f(a: f64, i: i64) -> f32 {{ {cast} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{cast}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_compared_floats_then_returns_one_side_rounded_to_the_type() {
        let cases = [
            ("a == 0.1", "a == 0.1"),
            ("0.1 < a", "0.1 < a"),
            ("a >= b", "a >= b"),
            ("0.1 == 0.2", "itself[float64](0.1) == 0.2"),
            ("0.1 != 0.2f32", "itself[float32](0.1) != 0.2"),
            ("&0.1 > &0.2", "itself[float64](0.1) > 0.2"),
            ("-0.0 < 0.0", "-itself[float64](0.0) < 0.0"),
            (
                "Some(0.1) == Some(0.1f32)",
                "Some(float32(0.1)) == Some(float32(0.1))",
            ),
        ];
        for (value, expected) in cases {
            let source = format!("fn f(a: f32, b: f32) -> bool {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{value}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_cast_of_characters_then_returns_what_go_can_hold_as_a_constant() {
        let cases = [
            ("a as char", "rune(a)"),
            ("97 as char", "rune(97)"),
            ("a as char as char", "rune(rune(a))"),
            ("c as u8 as char", "rune(uint8(c))"),
            ("'a' as u8 as char", "rune(itself(uint8('a')))"),
            ("'値' as u8 as char", "rune(uint8(itself('値')))"),
            ("'é' as i8 as u8 as char", "rune(uint8(int8(itself('é'))))"),
        ];
        for (cast, expected) in cases {
            let source = format!("fn f(a: u8, c: char) -> char {{ {cast} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{cast}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_cast_of_enum_then_returns_the_number_of_rust() {
        let cases = [
            ("a as u8", "uint8(a - 1)"),
            ("Color::Blue as u8", "uint8(ColorBlue - 1)"),
            ("b as u8", "uint8(b)"),
            ("Level::Low as u8", "uint8(LevelLow)"),
            ("Level::High as u8", "uint8(itself(LevelHigh))"),
            ("Level::Below as u8", "uint8(itself(LevelBelow))"),
            ("Huge::Top as u64", "uint64(HugeTop)"),
            ("Huge::Top as i64", "int64(itself(HugeTop))"),
        ];
        for (cast, expected) in cases {
            let ty = cast.rsplit(' ').next().unwrap();
            let source = format!(
                "#[repr(u64)] enum Huge {{ Top = 18446744073709551615 }}
                enum Color {{ Red, Blue }} enum Level {{ Low = 255, High, Below = -1 }}
                fn f(a: Color, b: Level) -> {ty} {{ {cast} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut support = Support {
                named: Named {
                    definitions: &program.definitions,
                    ..Named::default()
                },
                ..Support::default()
            };
            let lowered = function(&mut support, &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{cast}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_shift_then_returns_operator_only_where_it_cannot_panic() {
        let cases = [
            ("a << 0", "a << 0"),
            ("a >> &7", "a >> 7"),
            ("a << 8", "shl(a, 8)"),
            ("a >> -1", "shr(a, -1)"),
            ("a >> 2147483647", "shr(a, 2147483647)"),
            ("a >> 2147483648u32", "shr(a, uint64(2147483648))"),
            ("a << -2147483648", "shl(a, int64(-2147483648))"),
            ("a << n", "shl(a, n)"),
            ("1 << 7", "uint8(1) << 7"),
            ("2 << 7", "shl[uint8](2, 7)"),
            ("1 << 8", "shl[uint8](1, 8)"),
            ("200 >> 3", "uint8(200) >> 3"),
            ("1 << 3 | 1 << 7", "uint8(1)<<3 | uint8(1)<<7"),
            ("(1 << 7) + 200", "add(uint8(1)<<7, 200)"),
            ("a / (1 >> 1)", "div(a, uint8(1)>>1)"),
            ("!(1 << 3)", "^(uint8(1) << 3)"),
            ("1 << 3 << 2", "shl(uint8(1)<<3, 2)"),
            ("(1i8 << 6) as u8", "uint8(itself(int8(1) << 6))"),
            ("(1i8 << 7) as u8", "uint8(shl[int8](1, 7))"),
            ("(-1i8 << 7) as u8", "uint8(itself(int8(-1) << 7))"),
            ("(-1i8 >> 7) as u8", "uint8(itself(int8(-1) >> 7))"),
            ("(1usize << 40) as u8", "uint8(shl[uint](1, 40))"),
            ("1 >> n", "shr[uint8](1, n)"),
            ("!0 << 1", "shl(^uint8(0), 1)"),
            ("!a >> 1 << 2", "^a >> 1 << 2"),
            ("a | a << 3", "a | a<<3"),
            ("(a | a) >> 3", "(a | a) >> 3"),
        ];
        for (calculation, expected) in cases {
            let source = format!("fn f(a: u8, n: i64) -> u8 {{ {calculation} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{calculation}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_bitwise_operator_on_bool_then_returns_a_call_for_a_right_with_effect() {
        let cases = [
            ("a & b", "a && b"),
            ("f(a, b, v) | b", "F(a, b, v) || b"),
            ("a & v[0]", "strictAnd(a, v[0])"),
            ("a | f(a, b, v)", "strictOr(a, F(a, b, v))"),
            ("a ^ f(a, b, v)", "a != F(a, b, v)"),
            (
                "v[0] & f(a, b, v)",
                "strictAnd(elementAt(v, 0), F(a, b, v))",
            ),
            ("a == b & !b", "a == (b && !b)"),
        ];
        for (calculation, expected) in cases {
            let source = format!("fn f(a: bool, b: bool, v: &[bool]) -> bool {{ {calculation} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{calculation}: {:?}", lowered.body);
        }
    }

    #[test]
    fn when_lower_with_constant_index_then_returns_a_call_where_go_would_refuse_it() {
        let cases = [
            ("v[2]", "v[2]"),
            ("v[1 << 2]", "v[itself(uint(1)<<2)]"),
            ("v[1 | 2]", "v[itself(uint(1)|2)]"),
            ("v[!0]", "v[itself(^uint(0))]"),
            ("v[!0 & a]", "v[^uint(0)&a]"),
            (r#"v["b".len()]"#, r#"v[uint(len("b"))]"#),
        ];
        for (read, expected) in cases {
            let source = format!("fn f(a: usize, v: &[u8]) -> u8 {{ {read} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let lowered = function(&mut Support::default(), &program.functions[0]);
            let is_expected = matches!(&lowered.body[..], [go::Statement::Return(Some(value))] if value.to_string() == expected);
            assert!(is_expected, "{read}: {:?}", lowered.body);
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
            let lowered = function(
                &mut Support::default(),
                &Function {
                    module: ModuleId::ROOT,
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    functions: BTreeSet::new(),
                    defaults: vec![],
                    parsed: vec![],
                    receiver: None,
                    parameters: vec![LocalId(0)],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: ty.clone(),
                        usage: Usage::Read,
                        changed_by: ChangedBy::Statements,
                    }],
                    result: Some(ty.clone()),
                    body: Block {
                        statements: vec![],
                        value: Some(Box::new(Expr {
                            ty: ty.clone(),
                            kind: Kind::Negative(operand),
                        })),
                    },
                },
            );
            let helper = HelperName::Neg;
            let expected = go::Expr::Call {
                callee: go::Callee::Helper {
                    helper,
                    type_argument: type_argument.map(go::Type::Integer),
                },
                arguments: vec![argument],
            };
            assert_eq!(lowered.body, [go::Statement::Return(Some(expected))]);
        }
    }

    #[test]
    fn when_lower_with_if_in_let_then_returns_branches_that_assign_the_variable() {
        let bool = |kind| Expr {
            ty: Type::Bool,
            kind,
        };
        let branch = |value| Block {
            statements: vec![],
            value: Some(Box::new(bool(Kind::Bool(value)))),
        };
        let [first, second] = [0, 1].map(LocalId);
        let lowered = function(
            &mut Support::default(),
            &Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![first],
                locals: ["a", "b"]
                    .map(|name| Local {
                        name: name.to_string(),
                        ty: Type::Bool,
                        usage: Usage::Read,
                        changed_by: ChangedBy::Statements,
                    })
                    .into(),
                result: Some(Type::Bool),
                body: Block {
                    statements: vec![Statement::Let(Let {
                        local: second,
                        init: Some(bool(Kind::Control(Control::If {
                            conditions: Box::new(AtLeastOne {
                                first: Condition {
                                    before: vec![],
                                    checked: Checked::Holds(bool(Kind::Local(first))),
                                },
                                more: vec![],
                            }),
                            then: branch(true),
                            otherwise: branch(false),
                        }))),
                    })],
                    value: Some(Box::new(bool(Kind::Local(second)))),
                },
            },
        );
        let [a, b] = ["a", "b"].map(|name| Scope::default().introduce(name));
        let assign = |value| go::Statement::Assign {
            place: go::Target::from(b.clone()),
            value: go::Expr::Bool(value),
        };
        let expected = [
            go::Statement::Declare {
                name: b.clone(),
                ty: go::Type::Bool,
            },
            go::Statement::If(Box::new(go::If {
                condition: go::Expr::Local(a),
                then: vec![assign(true)],
                otherwise: vec![assign(false)].into(),
            })),
            go::Statement::Return(Some(go::Expr::Local(b.clone()))),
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
                statements: vec![],
                value: Some(Box::new(integer(sign, 1))),
            };
            Box::new(Expr {
                ty: ty.clone(),
                kind: Kind::Control(Control::If {
                    conditions: Box::new(AtLeastOne {
                        first: Condition {
                            before: vec![],
                            checked: Checked::Holds(Expr {
                                ty: Type::Bool,
                                kind: Kind::Bool(true),
                            }),
                        },
                        more: vec![],
                    }),
                    then: branch(positive),
                    otherwise: branch(negative),
                }),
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
                Kind::Call(Call {
                    callee: Callee::Function(Invoked::Plain(ExportedName::from("g"))),
                    arguments: vec![*branches()],
                }),
                go::Expr::Call {
                    callee: go::Callee::Item(ExportedName::from("g").into()),
                    arguments: vec![lifted()],
                },
            ),
        ];
        for (kind, expected) in cases {
            let lowered = function(
                &mut Support::default(),
                &Function {
                    module: ModuleId::ROOT,
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    functions: BTreeSet::new(),
                    defaults: vec![],
                    parsed: vec![],
                    receiver: None,
                    parameters: vec![],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: ty.clone(),
                        usage: Usage::Read,
                        changed_by: ChangedBy::Statements,
                    }],
                    result: Some(ty.clone()),
                    body: Block {
                        statements: vec![Statement::Let(Let {
                            local: LocalId(0),
                            init: Some(Expr {
                                ty: ty.clone(),
                                kind,
                            }),
                        })],
                        value: Some(Box::new(Expr {
                            ty: ty.clone(),
                            kind: Kind::Local(LocalId(0)),
                        })),
                    },
                },
            );
            let assign = |sign| go::Statement::Assign {
                place: go::Target::from(value.clone()),
                value: written(sign, 1),
            };
            let a = Scope::default().introduce("a");
            let expected = [
                go::Statement::Declare {
                    name: value.clone(),
                    ty: go::Type::Integer(Integer::I8),
                },
                go::Statement::If(Box::new(go::If {
                    condition: go::Expr::Bool(true),
                    then: vec![assign(positive)],
                    otherwise: vec![assign(negative)].into(),
                })),
                go::Statement::Var {
                    name: a.clone(),
                    ty: go::Type::Integer(Integer::I8),
                    init: expected,
                },
                go::Statement::Return(Some(go::Expr::Local(a))),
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
        let called = |function: &str, arguments| {
            Kind::Call(Call {
                callee: Callee::Function(Invoked::Plain(ExportedName::from(function))),
                arguments,
            })
        };
        let not = |kind| bool(Kind::Not(Box::new(bool(kind))));
        let branch = |value| Block {
            statements: vec![],
            value: Some(Box::new(bool(Kind::Bool(value)))),
        };
        let branches = Kind::Control(Control::If {
            conditions: Box::new(AtLeastOne {
                first: Condition {
                    before: vec![],
                    checked: Checked::Holds(bool(local())),
                },
                more: vec![],
            }),
            then: branch(true),
            otherwise: branch(false),
        });
        let arguments = vec![
            not(local()),
            not(called("g", vec![])),
            bool(branches),
            bool(called("g", vec![])),
        ];
        let lowered = function(
            &mut Support::default(),
            &Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![LocalId(0)],
                locals: vec![Local {
                    name: "a".to_string(),
                    ty: Type::Bool,
                    usage: Usage::Read,
                    changed_by: ChangedBy::Statements,
                }],
                result: Some(Type::Bool),
                body: Block {
                    statements: vec![],
                    value: Some(Box::new(bool(called("h", arguments)))),
                },
            },
        );

        let a = Scope::default().introduce("a");
        let value = Scope::default().introduce("value");
        let value2 = Scope::default().introduce("value2");
        let called = |function: &str, arguments| go::Expr::Call {
            callee: go::Callee::Item(ExportedName::from(function).into()),
            arguments,
        };
        let not = |operand| go::Expr::Not(Box::new(operand));
        let assign = |value| go::Statement::Assign {
            place: go::Target::from(value2.clone()),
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
            go::Statement::If(Box::new(go::If {
                condition: go::Expr::Local(a.clone()),
                then: vec![assign(true)],
                otherwise: vec![assign(false)].into(),
            })),
            go::Statement::Return(Some(called(
                "h",
                vec![
                    not(go::Expr::Local(a)),
                    go::Expr::Local(value),
                    go::Expr::Local(value2.clone()),
                    called("g", vec![]),
                ],
            ))),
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
            statements: vec![],
            value: Some(bool(Kind::Bool(value))),
        };
        let operator = Operator::Equality(Equality::Equal);
        let comparison = Kind::Binary {
            operator,
            left: bool(Kind::Call(Call {
                callee: Callee::Function(Invoked::Plain(ExportedName::from("g"))),
                arguments: vec![],
            })),
            right: bool(Kind::Binary {
                operator: Operator::Logical(Logical::And),
                left: bool(Kind::Control(Control::If {
                    conditions: Box::new(AtLeastOne {
                        first: Condition {
                            before: vec![],
                            checked: Checked::Holds(*bool(Kind::Bool(true))),
                        },
                        more: vec![],
                    }),
                    then: branch(true),
                    otherwise: branch(false),
                })),
                right: bool(Kind::Bool(true)),
            }),
        };
        let lowered = function(
            &mut Support::default(),
            &Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![],
                locals: vec![],
                result: Some(Type::Bool),
                body: Block {
                    statements: vec![],
                    value: Some(bool(comparison)),
                },
            },
        );

        let value = Scope::default().introduce("value");
        let value2 = Scope::default().introduce("value2");
        let assign = |value| go::Statement::Assign {
            place: go::Target::from(value2.clone()),
            value: go::Expr::Bool(value),
        };
        let expected = [
            go::Statement::Var {
                name: value.clone(),
                ty: go::Type::Bool,
                init: go::Expr::Call {
                    callee: go::Callee::Item(ExportedName::from("g").into()),
                    arguments: vec![],
                },
            },
            go::Statement::Declare {
                name: value2.clone(),
                ty: go::Type::Bool,
            },
            go::Statement::If(Box::new(go::If {
                condition: go::Expr::Bool(true),
                then: vec![assign(true)],
                otherwise: vec![assign(false)].into(),
            })),
            go::Statement::Return(Some(go::Expr::Binary {
                operator,
                left: Box::new(go::Expr::Local(value)),
                right: Box::new(go::Expr::Binary {
                    operator: Operator::Logical(Logical::And),
                    left: Box::new(go::Expr::Local(value2.clone())),
                    right: Box::new(go::Expr::Bool(true)),
                }),
            })),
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
                right: Box::new(bool(Kind::Control(Control::Block(Block {
                    statements: vec![Statement::Let(Let {
                        local: second,
                        init: Some(bool(Kind::Bool(true))),
                    })],
                    value: Some(Box::new(bool(Kind::Local(second)))),
                })))),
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
                go::Statement::If(Box::new(go::If {
                    condition: go::Expr::Local(a.clone()),
                    then,
                    otherwise: otherwise.into(),
                }))
            };
            let assigned = branches(&|assigned| go::Statement::Assign {
                place: go::Target::from(value.clone()),
                value: assigned,
            });
            let declare = go::Statement::Declare {
                name: value.clone(),
                ty: go::Type::Bool,
            };
            let negated = go::Expr::Not(Box::new(go::Expr::Local(value.clone())));
            let cases = [
                (
                    logical(),
                    vec![branches(&|value| go::Statement::Return(Some(value)))],
                ),
                (
                    Kind::Not(Box::new(bool(logical()))),
                    vec![declare, assigned, go::Statement::Return(Some(negated))],
                ),
            ];
            for (kind, expected) in cases {
                let lowered = function(
                    &mut Support::default(),
                    &Function {
                        module: ModuleId::ROOT,
                        name: ExportedName::from("f"),
                        type_parameters: vec![],
                        functions: BTreeSet::new(),
                        defaults: vec![],
                        parsed: vec![],
                        receiver: None,
                        parameters: vec![first],
                        locals: ["a", "b"]
                            .map(|name| Local {
                                name: name.to_string(),
                                ty: Type::Bool,
                                usage: Usage::Read,
                                changed_by: ChangedBy::Statements,
                            })
                            .into(),
                        result: Some(Type::Bool),
                        body: Block {
                            statements: vec![],
                            value: Some(Box::new(bool(kind))),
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
            statements: vec![],
            value: Some(Box::new(bool(Kind::Bool(value)))),
        };
        let [first, second] = [0, 1].map(LocalId);
        let condition = Kind::Control(Control::Block(Block {
            statements: vec![Statement::Let(Let {
                local: second,
                init: Some(bool(Kind::Local(first))),
            })],
            value: Some(Box::new(bool(Kind::Local(second)))),
        }));
        let lowered = function(
            &mut Support::default(),
            &Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![first],
                locals: ["a", "a"]
                    .map(|name| Local {
                        name: name.to_string(),
                        ty: Type::Bool,
                        usage: Usage::Read,
                        changed_by: ChangedBy::Statements,
                    })
                    .into(),
                result: Some(Type::Bool),
                body: Block {
                    statements: vec![],
                    value: Some(Box::new(bool(Kind::Control(Control::If {
                        conditions: Box::new(AtLeastOne {
                            first: Condition {
                                before: vec![],
                                checked: Checked::Holds(bool(condition)),
                            },
                            more: vec![],
                        }),
                        then: branch(true),
                        otherwise: branch(false),
                    })))),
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
                    place: go::Target::from(value.clone()),
                    value: go::Expr::Local(a2),
                },
            ]),
            go::Statement::If(Box::new(go::If {
                condition: go::Expr::Local(value),
                then: vec![go::Statement::Return(Some(go::Expr::Bool(true)))],
                otherwise: vec![go::Statement::Return(Some(go::Expr::Bool(false)))].into(),
            })),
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
            (Type::Float(Float::F32), go::Type::Float(Float::F32)),
            (Type::Float(Float::F64), go::Type::Float(Float::F64)),
            (Type::Char, go::Type::Rune),
            (Type::String, go::Type::String),
            (Type::Str, go::Type::String),
            (Type::Reference(Rc::new(Type::String)), go::Type::String),
        ];
        for (ty, expected) in cases {
            assert_eq!(super::ty(super::Named::default(), &ty), expected);
        }
    }

    #[test]
    fn when_lower_with_strings_then_returns_the_operations_of_go() {
        let expr = |ty, kind| Box::new(Expr { ty, kind });
        let local = || expr(Type::String, Kind::Local(LocalId(0)));
        let of_text = reading::Alone::OfText;
        let called = |method| Kind::Read {
            method: Reading::Alone(method),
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
            (Type::String, called(of_text(texts::Alone::Itself)), a()),
            (
                Type::Bool,
                called(of_text(texts::Alone::IsEmpty)),
                go::Expr::Binary {
                    operator: Operator::Equality(Equality::Equal),
                    left: Box::new(a()),
                    right: Box::new(text("")),
                },
            ),
            (
                Type::Integer(usize),
                called(reading::Alone::Len),
                go::Expr::Call {
                    callee: go::Callee::Conversion(go::Type::Integer(usize)),
                    arguments: vec![length],
                },
            ),
        ];
        for (ty, kind, expected) in cases {
            let lowered = function(
                &mut Support::default(),
                &Function {
                    module: ModuleId::ROOT,
                    name: ExportedName::from("f"),
                    type_parameters: vec![],
                    functions: BTreeSet::new(),
                    defaults: vec![],
                    parsed: vec![],
                    receiver: None,
                    parameters: vec![LocalId(0)],
                    locals: vec![Local {
                        name: "a".to_string(),
                        ty: Type::String,
                        usage: Usage::Read,
                        changed_by: ChangedBy::Statements,
                    }],
                    result: Some(ty.clone()),
                    body: Block {
                        statements: vec![],
                        value: Some(expr(ty, kind)),
                    },
                },
            );
            assert_eq!(lowered.body, [go::Statement::Return(Some(expected))]);
        }
    }

    #[test]
    fn when_lower_with_texts_after_a_string_then_returns_them_in_the_order_of_rust() {
        let cases = [
            ("a + b", "return a + b"),
            ("a + \"x\" + &c", "return a + \"x\" + c"),
            ("a + &(c + b)", "return a + c + b"),
            (
                "a + if b == \"\" { \"x\" } else { b }",
                "var value string\nif b == \"\" {\nvalue = \"x\"\n} else {\nvalue = b\n}\nreturn a + value",
            ),
            (
                "a.clone() + { a = c; b }",
                "var value2 string = a\nvar value string\n{\na = c\nvalue = b\n}\nreturn value2 + value",
            ),
            (
                "v[0].clone() + &f(a, b, c, v)",
                "return elementAt(v, 0) + F(a, b, c, v)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn f(mut a: String, b: &str, c: String, v: Vec<String>) -> String {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            assert_eq!(found.join("\n"), expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_to_string_then_returns_its_type_only_around_a_literal() {
        let cases = [
            ("a.to_string()", "return fmt.Sprint(a)"),
            ("b.to_string()", "return fmt.Sprint(b)"),
            ("(&b).to_string()", "return fmt.Sprint(b)"),
            ("(a / 2).to_string()", "return fmt.Sprint(a / 2)"),
            ("(!b).to_string() + \"c\"", "return fmt.Sprint(!b) + \"c\""),
            ("true.to_string()", "return fmt.Sprint(true)"),
            ("1.to_string()", "return fmt.Sprint(int32(1))"),
            ("(-128i8).to_string()", "return fmt.Sprint(int8(-128))"),
            ("1isize.to_string()", "return fmt.Sprint(1)"),
            ("a.to_string();\nc", "_ = fmt.Sprint(a)\nreturn c"),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(a: u8, b: bool, c: String) -> String {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let before = format!(
                "package {package}\n\nimport \"fmt\"\n\nfunc F(a uint8, b bool, c string) string {{"
            );
            let lines = file.strip_prefix(&before).unwrap().lines();
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            assert_eq!(found.join("\n"), expected, "{body}");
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
            statements: vec![],
            value: Some(text(value)),
        };
        let condition = Expr {
            ty: Type::Bool,
            kind: Kind::Bool(true),
        };
        let receiver = Box::new(Expr {
            ty: str.clone(),
            kind: Kind::Control(Control::If {
                conditions: Box::new(AtLeastOne {
                    first: Condition {
                        before: vec![],
                        checked: Checked::Holds(condition),
                    },
                    more: vec![],
                }),
                then: branch("a"),
                otherwise: branch("b"),
            }),
        });
        let lowered = function(
            &mut Support::default(),
            &Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![],
                locals: vec![],
                result: Some(Type::String),
                body: Block {
                    statements: vec![],
                    value: Some(Box::new(Expr {
                        ty: Type::String,
                        kind: Kind::Read {
                            method: Reading::Alone(reading::Alone::OfText(texts::Alone::Itself)),
                            receiver,
                        },
                    })),
                },
            },
        );
        let value = Scope::default().introduce("value");
        let assign = |text: &str| go::Statement::Assign {
            place: go::Target::from(value.clone()),
            value: go::Expr::Text(text.to_string()),
        };
        let expected = [
            go::Statement::Declare {
                name: value.clone(),
                ty: go::Type::String,
            },
            go::Statement::If(Box::new(go::If {
                condition: go::Expr::Bool(true),
                then: vec![assign("a")],
                otherwise: vec![assign("b")].into(),
            })),
            go::Statement::Return(Some(go::Expr::Local(value.clone()))),
        ];
        assert_eq!(lowered.body, expected);
    }

    #[test]
    fn when_lower_with_lists_then_returns_literals_or_a_repetition() {
        let cases = [
            (
                "let b = vec![1u8, 2];",
                "var b []uint8 = []uint8{1, 2}
                _ = b",
            ),
            (
                "let b: Vec<u8> = vec![];",
                "var b []uint8 = []uint8{}
                _ = b",
            ),
            (
                "let b: Vec<Vec<u8>> = Vec::new();",
                "var b [][]uint8 = [][]uint8{}
                _ = b",
            ),
            (
                "let b = vec![1u8; a];",
                "var b []uint8 = slices.Repeat([]uint8{1}, int(a))
                _ = b",
            ),
            (
                "let b = vec![1u8; 2];",
                "var b []uint8 = slices.Repeat([]uint8{1}, 2)
                _ = b",
            ),
            (
                "let b = vec![a; { a = 1; a }];",
                "var value2 uint = a
                var value uint
                {
                a = 1
                value = a
                }
                var b []uint = slices.Repeat([]uint{value2}, int(value))
                _ = b",
            ),
            (
                "let b = vec![v; a];",
                "var b [][]uint8 = cloneRepeated[[]uint8](slices.Clone[[]uint8], v, int(a))
                _ = b",
            ),
            (
                "let b = vec![Some(v), { a = 1; None }];",
                "var option Option[[]uint8]
                {
                a = 1
                option = None[[]uint8]()
                }
                var b []Option[[]uint8] = []Option[[]uint8]{Some(v), option}
                _ = b",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(v: Vec<u8>, mut a: usize) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_index_then_returns_the_operation_of_go() {
        let cases = [
            ("v[a]", "return v[a]"),
            ("v[0]", "return v[0]"),
            ("v[4294967296]", "return v[itself[uint](4294967296)]"),
            ("m[k][0]", "return valueAt(m, k)[0]"),
            ("m[\"b\"][a + 1]", "return valueAt(m, \"b\")[add(a, 1)]"),
            (
                "m[&(k.to_string())][v.len() - 1]",
                "return valueAt(m, k)[sub(uint(len(v)), 1)]",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn f(v: &[u8], m: &HashMap<String, Vec<u8>>, k: &str, a: usize) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_index_that_changes_something_then_returns_a_slice_read_after_it() {
        let cases = [
            (
                "p.s[p.next()]",
                "var value uint = p.Next()
                return p.S[value]",
            ),
            ("p.s[n + 1]", "return p.S[add(n, 1)]"),
            ("(&*p.s)[n + 1]", "return p.S[add(n, 1)]"),
            (
                "(*p.v)[p.next()]",
                "var value2 []uint8 = p.V
                var value uint = p.Next()
                return value2[value]",
            ),
            (
                "{ let mut s = p.s; let mut g = || { s = &s[1..]; n }; s[g()] }",
                "var s []uint8 = p.S
                var g func() uint = func() uint {
                s = s[1:]
                return n
                }
                var value uint = g()
                return s[value]",
            ),
            (
                "(*p).s[p.next()]",
                "var value uint = p.Next()
                return p.S[value]",
            ),
            (
                "(&*p.s)[p.next()]",
                "{
                var value []uint8 = p.S
                var value2 uint = p.Next()
                return value[value2]
                }",
            ),
            (
                "(&p.v[..])[p.next()]",
                "{
                var value []uint8 = p.V
                var value2 uint = p.Next()
                return value[value2]
                }",
            ),
            (
                "q().s[p.next()]",
                "var value []uint8 = Q().S
                var value2 uint = p.Next()
                return value[value2]",
            ),
            (
                "p.v[p.next()]",
                "var value2 []uint8 = p.V
                var value uint = p.Next()
                return value2[value]",
            ),
            (
                "p.w[0][p.next()]",
                "var value []uint8 = p.W[0]
                var value2 uint = p.Next()
                return value[value2]",
            ),
            (
                "match p.o { Some(s) => s[p.next()], None => 0 }",
                "var option Option[[]uint8] = p.O
                if option.some {
                var s []uint8 = option.value
                var value uint = p.Next()
                return s[value]
                } else {
                return 0
                }",
            ),
        ];
        for (value, expected) in cases {
            let source = format!(
                "struct P<'a> {{ s: &'a [u8], v: &'a Vec<u8>, w: &'a [Vec<u8>], o: Option<&'a [u8]> }} impl P<'_> {{ fn next(&mut self) -> usize {{ 0 }} }} fn q<'a>() -> P<'a> {{ q() }}
                fn f(p: &mut P, n: usize) -> u8 {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{value}");
        }
    }

    #[test]
    fn when_lower_with_index_that_replaces_a_slice_inside_a_value_then_returns_when_it_is_read() {
        let cases = [
            ("o.i.s[o.next()]", "o.I.S[value]"),
            ("o.i.s[{ o.i.s = q; 0 }]", "o.I.S[value]"),
            ("o.b[{ *o.b = q; 0 }]", "(*o.B)[value]"),
            ("b[{ *b = q; 0 }]", "(*b)[value]"),
            ("{ *o.i }.s[o.next()]", "value[value2]"),
            ("{ j }.s[{ j.s = q; 0 }]", "value[value2]"),
        ];
        for (value, expected) in cases {
            let source = format!(
                "#[derive(Clone, Copy)] struct I<'a> {{ s: &'a [u8] }} struct O<'a> {{ i: Box<I<'a>>, b: Box<&'a [u8]> }}
                impl O<'_> {{ fn next(&mut self) -> usize {{ 0 }} }}
                fn f<'a>(o: &mut O<'a>, mut b: Box<&'a [u8]>, mut j: I<'a>, q: &'a [u8]) -> u8 {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let found = file
                .lines()
                .map(str::trim)
                .rfind(|line| line.starts_with("return "));
            let expected = format!("return {expected}");
            assert_eq!(found, Some(expected.as_str()), "{value}: {file}");
        }
    }

    #[test]
    fn when_lower_with_index_that_changes_an_element_it_goes_through_then_returns_when_it_is_read()
    {
        let cases = [
            (
                "m[0].s[m[0].next()]",
                "{
                var value *T = &m[0]
                var value2 uint = m[0].Next()
                return value.S[value2]
                }",
            ),
            (
                "(*m)[0].s[cut(m)]",
                "{
                var value *T = &m[0]
                var value2 uint = Cut(m)
                return value.S[value2]
                }",
            ),
            (
                "m[0].s[{ m[0].s = o; 0 }]",
                "{
                var value *T = &m[0]
                var value2 uint
                {
                m[0].S = o
                value2 = 0
                }
                return value.S[value2]
                }",
            ),
            (
                "m[0].b.s[m[0].next()]",
                "{
                var value *T = &m[0]
                var value2 uint = m[0].Next()
                return value.B.S[value2]
                }",
            ),
            (
                "m[0].r.s[m[0].next()]",
                "{
                var value *T = &m[0]
                var value2 uint = m[0].Next()
                return value.R.S[value2]
                }",
            ),
            (
                "(*m[0].r).s[m[0].next()]",
                "{
                var value *T = &m[0]
                var value2 uint = m[0].Next()
                return value.R.S[value2]
                }",
            ),
            (
                "m[{ i += 1; i }].s[{ i = 0; m[0].next() }]",
                "{
                var value uint
                {
                i = add(i, 1)
                value = i
                }
                var value2 *T = &m[value]
                var value3 uint
                {
                i = 0
                value3 = m[0].Next()
                }
                return value2.S[value3]
                }",
            ),
            (
                "k[0][{ k[0] = o; 0 }]",
                "{
                var value *[]uint8 = &k[0]
                var value2 uint
                {
                k[0] = o
                value2 = 0
                }
                return (*value)[value2]
                }",
            ),
            (
                "(&*m[0].s)[m[0].next()]",
                "var value []uint8 = m[0].S
                var value2 uint = m[0].Next()
                return value[value2]",
            ),
            (
                "m[0].s[1..][m[0].next()]",
                "var value []uint8 = m[0].S[1:]
                var value2 uint = m[0].Next()
                return value[value2]",
            ),
            (
                "m[0].w[1][{ m[0].n = 1; 0 }]",
                "var value []uint8 = m[0].W[1]
                var value2 uint
                {
                m[0].N = 1
                value2 = 0
                }
                return value[value2]",
            ),
            (
                "m[0].v[m[0].next()]",
                "var value []uint8 = m[0].V
                var value2 uint = m[0].Next()
                return value[value2]",
            ),
            (
                "m[0].c[0].s[{ m[0].n = 1; 0 }]",
                "var value []uint8 = m[0].C[0].S
                var value2 uint
                {
                m[0].N = 1
                value2 = 0
                }
                return value[value2]",
            ),
            (
                "x.l[0].s[{ x.n = 1; 0 }]",
                "var value []uint8 = x.L[0].S
                var value2 uint
                {
                x.N = 1
                value2 = 0
                }
                return value[value2]",
            ),
            (
                "m[0].s[l[0].next()]",
                "var value []uint8 = m[0].S
                var value2 uint = l[0].Next()
                return value[value2]",
            ),
            ("m[0].s[m[0].n]", "return m[0].S[m[0].N]"),
        ];
        for (value, expected) in cases {
            let source = format!(
                "struct J<'a> {{ s: &'a [u8] }} struct X<'a> {{ l: Vec<J<'a>>, n: usize }}
                struct T<'a> {{ s: &'a [u8], b: Box<J<'a>>, r: &'a J<'a>, w: &'a [&'a [u8]], v: &'a Vec<u8>, c: Vec<J<'a>>, n: usize }}
                impl T<'_> {{ fn next(&mut self) -> usize {{ 0 }} }} fn cut(m: &mut [T]) -> usize {{ 0 }}
                fn f<'a>(m: &mut [T<'a>], l: &mut [T<'a>], k: &mut [&'a [u8]], x: &mut X<'a>, o: &'a [u8], mut i: usize) -> u8 {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{value}");
        }
    }

    #[test]
    fn when_lower_with_lookup_then_returns_the_helper_for_it() {
        let cases = [
            (
                "let b = v.get(a);",
                "var b Option[uint8] = getElement(v, a)
                _ = b",
            ),
            (
                "let b = v.get(0);",
                "var b Option[uint8] = getElement(v, 0)
                _ = b",
            ),
            (
                "let b = m.get(&k);",
                "var b Option[uint8] = getValue(m, k)
                _ = b",
            ),
            (
                "let b = m.get(&E::B(1));",
                "var b Option[uint8] = getValue(m, E(EB{Field0: 1}))
                _ = b",
            ),
            (
                "let b = m.contains_key(&E::A);",
                "var b bool = hasKey(m, E(EA{}))
                _ = b",
            ),
            (
                "let b = s.contains(&E::A);",
                "var b bool = hasKey(s, E(EA{}))
                _ = b",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; #[derive(PartialEq, Eq, Hash)] enum E {{ A, B(u8) }} fn f(v: &[u8], m: &HashMap<E, u8>, s: &HashSet<E>, k: E, a: usize) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_size_then_returns_len_for_each_collection() {
        let cases = [
            (
                "let b = v.len();",
                "var b uint = uint(len(v))
                _ = b",
            ),
            (
                "let b = s.len();",
                "var b uint = uint(len(s))
                _ = b",
            ),
            (
                "let b = m.len();",
                "var b uint = uint(len(m))
                _ = b",
            ),
            (
                "let b = v.is_empty();",
                "var b bool = len(v) == 0
                _ = b",
            ),
            (
                "let b = !m.is_empty();",
                "var b bool = !(len(m) == 0)
                _ = b",
            ),
            (
                "let b = h.len();",
                "var b uint = uint(len(h))
                _ = b",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn f(v: &Vec<u8>, m: HashMap<u8, u8>, h: HashSet<u8>, s: &[u8]) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_struct_update_then_returns_a_literal_of_all_fields() {
        let cases = [
            ("S { a: b, ..s }", "return S{A: b, B: s.B}"),
            ("S { ..s }", "return S{A: s.A, B: s.B}"),
            (
                "S { a: 1, b: 2, ..s }",
                "_ = s
                return S{A: 1, B: 2}",
            ),
            (
                "S { a: 1, ..g(2) }",
                "var value S = G(2)
                return S{A: 1, B: value.B}",
            ),
            (
                "S { a: h(1), ..g(2) }",
                "var value uint8 = H(1)
                var value2 S = G(2)
                return S{A: value, B: value2.B}",
            ),
            (
                "S { a: 1, b: 2, ..g(2) }",
                "var value S = G(2)
                _ = value
                return S{A: 1, B: 2}",
            ),
            (
                "k(h(1), S { a: 1, ..s })",
                "return K(H(1), S{A: 1, B: s.B})",
            ),
            (
                "k(h(1), S { a: 1, b: 2, ..s })",
                "var value uint8 = H(1)
                _ = s
                return K(value, S{A: 1, B: 2})",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct S {{ a: u8, b: u8 }} fn g(a: u8) -> S {{ S {{ a, b: a }} }} fn h(a: u8) -> u8 {{ a }} fn k(a: u8, s: S) -> S {{ s }} fn f(s: S, b: u8) -> S {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_base_whose_field_is_boxed_then_returns_a_box_of_its_own() {
        let source = "struct S<'a> { a: u8, b: Option<&'a S<'a>> } fn f<'a>(s: S<'a>) -> S<'a> { S { a: 1, ..s } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "return S{A: 1, B: NewBox(s.B.Get())}";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_lower_with_inequality_of_lists_then_returns_the_equality_negated() {
        let source = "fn f(a: Vec<u8>, b: Vec<u8>) -> bool { a != b }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        assert!(file.contains("return !slices.Equal(a, b)"), "{file}");
    }

    #[test]
    fn when_lower_with_method_of_option_or_result_then_returns_a_field_or_its_helper() {
        let cases = [
            ("a.is_some()", "a.some"),
            ("a.is_none()", "!a.some"),
            ("!a.is_none()", "a.some"),
            ("!a.is_some()", "!a.some"),
            ("r.is_ok()", "r.ok"),
            ("r.is_err()", "!r.ok"),
            ("!r.is_err()", "r.ok"),
            ("a.unwrap()", "unwrapOption(a)"),
            ("a.expect(\"b\")", "expectOption(a, \"b\")"),
            ("a.unwrap_or(1)", "unwrapOptionOr(a, 1)"),
            ("a.ok_or(1u8)", "okOr(a, uint8(1))"),
            ("a.ok_or(\"b\")", "okOr(a, \"b\")"),
            ("e.unwrap_or(E::A)", "unwrapOptionOr(e, E(EA{}))"),
            ("e.ok_or(E::A)", "okOr(e, E(EA{}))"),
            ("r.unwrap()", "unwrapResult(r, debugBool)"),
            ("r.expect(\"b\")", "expectResult(r, \"b\", debugBool)"),
            ("r.unwrap_err()", "unwrapErr(r, E.debug)"),
            ("r.expect_err(\"b\")", "expectErr(r, \"b\", E.debug)"),
            ("r.unwrap_or(E::A)", "unwrapResultOr(r, E(EA{}))"),
            ("r.ok()", "okOption(r)"),
            ("r.err()", "errOption(r)"),
            ("a.as_ref()", "a"),
            ("r.as_ref()", "r"),
            ("v.as_deref()", "v"),
            (
                "v.as_ref().cloned()",
                "cloneOptions(slices.Clone[[]uint8])(v)",
            ),
            ("v.as_ref().unwrap().len()", "uint(len(unwrapOption(v)))"),
        ];
        for (value, expected) in cases {
            let source = format!(
                "#[derive(Debug)] enum E {{ A, B(u8) }}
                fn f(a: Option<u8>, e: Option<E>, r: Result<E, bool>, v: Option<Vec<u8>>) {{ h({value}); }}
                fn h<T>(value: T) {{}}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let mut lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            assert_eq!(lines.nth(1), Some(format!("\tH({expected})").as_str()));
        }
    }

    #[test]
    fn when_lower_with_result_behind_a_reference_then_returns_the_function_that_shows_it() {
        let cases = [
            ("a", "*a"),
            ("b", "b"),
            ("c", "*c"),
            ("d.as_ref().unwrap()", "unwrapOption(d)"),
        ];
        for (receiver, value) in cases {
            for (method, expected) in [
                ("unwrap()", format!("unwrapResult({value}, debugBool)")),
                (
                    "expect(\"e\")",
                    format!("expectResult({value}, \"e\", debugBool)"),
                ),
                ("unwrap_err()", format!("unwrapErr({value}, debugChar)")),
                (
                    "expect_err(\"e\")",
                    format!("expectErr({value}, \"e\", debugChar)"),
                ),
            ] {
                let source = format!(
                    "fn f(a: &mut Result<char, bool>, b: &Result<char, bool>,
                        c: Box<Result<char, bool>>, d: Option<&Result<char, bool>>) {{ h({receiver}.{method}); }}
                    fn h<T>(value: T) {{}}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
                let package = format!("p{}", RandomState::new().hash_one("package"));
                let package = PackageName::Library(package.parse().unwrap());
                let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
                let mut lines = file.lines().skip_while(|line| !line.starts_with("func F("));
                assert_eq!(lines.nth(1), Some(format!("\tH({expected})").as_str()));
            }
        }
    }

    #[test]
    fn when_lower_with_method_that_can_panic_then_returns_the_helpers_it_calls() {
        let cases = [
            ("a.unwrap()", vec![HelperName::UnwrapOption]),
            ("a.expect(\"b\")", vec![HelperName::ExpectOption]),
            (
                "r.unwrap()",
                vec![
                    HelperName::UnwrapResult,
                    HelperName::DebugFormat,
                    HelperName::DebugBool,
                    HelperName::PadStart,
                    HelperName::PadEnd,
                    HelperName::PadZeros,
                ],
            ),
            (
                "r.expect(\"b\")",
                vec![
                    HelperName::ExpectResult,
                    HelperName::DebugFormat,
                    HelperName::DebugBool,
                    HelperName::PadStart,
                    HelperName::PadEnd,
                    HelperName::PadZeros,
                ],
            ),
        ];
        for (value, expected) in cases {
            let source = format!("fn f(a: Option<u8>, r: Result<u8, bool>) -> u8 {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let shared = lower(&PackageName::Library(package.parse().unwrap()), &program).shared;
            let helpers = shared.into_iter().filter_map(|shared| match shared {
                Shared::Helper(helper) => Some(helper),
                _ => None,
            });
            assert_eq!(helpers.collect::<Vec<_>>(), expected, "{value}");
        }
    }

    #[test]
    fn when_lower_with_not_twice_then_returns_it_twice() {
        let source = "fn f(a: bool) -> bool { !!a }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let file = &lower(&PackageName::Library(package.parse().unwrap()), &program).files
            [&ModuleId::ROOT];
        assert!(file.to_string().contains("\treturn !!a\n"), "{file}");
    }

    #[test]
    fn when_lower_with_method_after_or_then_returns_statements_of_its_operands_inside_the_else() {
        let cases = [
            ("Some(MATCHES).is_none()", "!Some(MATCHED).some"),
            ("Some(MATCHES).unwrap()", "unwrapOption(Some(MATCHED))"),
            (
                "Some(MATCHES).unwrap_or(b)",
                "unwrapOptionOr(Some(MATCHED), b)",
            ),
            (
                "Some(b).unwrap_or(MATCHES)",
                "unwrapOptionOr(Some(b), MATCHED)",
            ),
        ];
        for (value, expected) in cases {
            let value = value.replace("MATCHES", "matches!(g(), Some(1))");
            let expected = expected.replace("MATCHED", "option.some && option.value == 1");
            let source =
                format!("fn g() -> Option<u8> {{ None }} fn f(b: bool) -> bool {{ b || {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let file = &lower(&PackageName::Library(package.parse().unwrap()), &program).files
                [&ModuleId::ROOT];
            let expected = format!(
                "\tif b {{
\t\treturn true
\t}} else {{
\t\tvar option Option[uint8] = G()
\t\treturn {expected}
\t}}"
            );
            assert!(file.to_string().contains(&expected), "{value}: {file}");
        }
    }

    #[test]
    fn when_lower_with_argument_that_changes_the_option_then_returns_it_stored_before() {
        let source = "fn f(mut a: Option<u8>) -> u8 { a.unwrap_or({ a = None; 1 }) }";
        let expected = "\tvar option Option[uint8] = a
\tvar value uint8
\t{
\t\ta = None[uint8]()
\t\tvalue = 1
\t}
\treturn unwrapOptionOr(option, value)";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let file = &lower(&PackageName::Library(package.parse().unwrap()), &program).files
            [&ModuleId::ROOT];
        assert!(file.to_string().contains(expected), "{file}");
    }

    #[test]
    fn when_lower_with_call_that_changes_its_argument_then_returns_values_in_the_order_of_rust() {
        let cases = [
            (
                "mut a: u8",
                "h(a, g(&mut a));",
                "var value2 uint8 = a
                var value uint8 = G(&a)
                H(value2, value)",
            ),
            (
                "mut a: u8",
                "h(g(&mut a), a);",
                "var value uint8 = G(&a)
                H(value, a)",
            ),
            (
                "mut a: u8",
                "h(g(&mut a), g(&mut a));",
                "var value uint8 = G(&a)
                var value2 uint8 = G(&a)
                H(value, value2)",
            ),
            (
                "mut s: S",
                "h(*n(&mut s), g(n(&mut s)));",
                "var value *uint8 = N(&s)
                var value4 uint8 = *value
                var value2 *uint8 = N(&s)
                var value3 uint8 = G(value2)
                H(value4, value3)",
            ),
            (
                "mut a: u8",
                "let b = g(&mut a);",
                "var b uint8 = G(&a)
                _ = b",
            ),
            (
                "mut a: u8, mut v: Vec<u8>",
                "v[a as usize] = g(&mut a);",
                "var value uint8 = G(&a)
                v[uint(a)] = value",
            ),
            (
                "mut a: u8",
                "let p = &mut a; h(*p, g(&mut a));",
                "var p *uint8 = &a
                var value2 uint8 = *p
                var value uint8 = G(&a)
                H(value2, value)",
            ),
            ("mut a: u8, mut s: S", "s.n = g(&mut a);", "s.N = G(&a)"),
            (
                "mut a: u8, r: Result<bool, bool>",
                "a == 1 && r.expect({ u(&mut a); \"b\" });",
                "if a == 1 {
                    var value string
                    {
                        U(&a)
                        value = \"b\"
                    }
                    expectResult(r, value, debugBool)
                } else {
                    _ = false
                }",
            ),
            (
                "mut a: u8, r: Result<u8, bool>",
                "h(a, r.expect({ u(&mut a); \"b\" }));",
                "var value2 uint8 = a
                var value string
                {
                    U(&a)
                    value = \"b\"
                }
                H(value2, expectResult(r, value, debugBool))",
            ),
            (
                "a: &mut u8",
                "if g(a) == 1 && g(a) == 2 { u(a); }",
                "var value bool
                var value2 uint8 = G(a)
                if value2 == 1 {
                    var value3 uint8 = G(a)
                    value = value3 == 2
                } else {
                    value = false
                }
                if value {
                    U(a)
                }",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "struct S {{ n: u8 }}
                fn n(s: &mut S) -> &mut u8 {{ &mut s.n }} fn g(a: &mut u8) -> u8 {{ *a }} fn h(a: u8, b: u8) -> u8 {{ a }} fn u(a: &mut u8) {{}}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_operand_that_changes_what_is_behind_a_pointer_then_returns_reads_before_it()
    {
        let cases = [
            (
                "mut b: Box<S>",
                "let x = &b; h(x.n, { b.n = 7; 3 });",
                "var x *S = b
                var value2 uint8 = x.N
                var value uint8
                {
                    b.N = 7
                    value = 3
                }
                H(value2, value)",
            ),
            (
                "mut b: Box<S>",
                "let x = &b; h(x.n, change(&mut b));",
                "var x *S = b
                var value2 uint8 = x.N
                var value uint8 = Change(b)
                H(value2, value)",
            ),
            (
                "mut b: Box<S>, mut m: HashMap<u8, u8>",
                "let x = &b; m.insert(x.n, { b.n = 7; 3 });",
                "var x *S = b
                var value2 uint8 = x.N
                var value uint8
                {
                    b.N = 7
                    value = 3
                }
                m[value2] = value",
            ),
            (
                "mut b: Box<S>, mut v: Vec<u8>",
                "let x = &b; v.insert(x.k, { b.k = 0; 3 });",
                "var x *S = b
                var value2 uint = x.K
                var value uint8
                {
                    b.K = 0
                    value = 3
                }
                insertElement(&v, value2, value)",
            ),
            (
                "mut b: P",
                "let P { b: x, .. } = &b; h(x.n, { b.b.n = 7; 3 });",
                "var x *S = b.B
                var value2 uint8 = x.N
                var value uint8
                {
                    b.B.N = 7
                    value = 3
                }
                H(value2, value)",
            ),
            (
                "mut b: Box<S>, mut v: Vec<char>",
                "let x = &v; let a = (x.iter().collect::<String>(), { v[0] = b.n as char; 3 }); b.n = 1; a.1;",
                "var x []rune = v
                var value2 string = string(x)
                var value int32
                {
                    v[0] = rune(b.N)
                    value = 3
                }
                var a Tuple2[string, int32] = Tuple2[string, int32]{Field0: value2, Field1: value}
                b.N = 1
                _ = a.Field1",
            ),
            (
                "mut v: Vec<u8>",
                "let x = &v; let a = (x.contains(&1), { v[0] = 1; 3 }); a.1;",
                "var x []uint8 = v
                var value2 bool = slices.Contains(x, 1)
                var value int32
                {
                    v[0] = 1
                    value = 3
                }
                var a Tuple2[bool, int32] = Tuple2[bool, int32]{Field0: value2, Field1: value}
                _ = a.Field1",
            ),
            (
                "b: &mut P",
                "h(b.b.n, { let P { b: x, .. } = b; x.n = 7; 3 });",
                "var value2 uint8 = b.B.N
                var value uint8
                {
                    var value2 P = *b
                    var x *S = value2.B
                    x.N = 7
                    value = 3
                }
                H(value2, value)",
            ),
            (
                "b: Box<S>",
                "h(b.n, { let mut x = b; x.n = 7; 3 });",
                "var value2 uint8 = b.N
                var value uint8
                {
                    var x *S = b
                    x.N = 7
                    value = 3
                }
                H(value2, value)",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap;
                struct S {{ n: u8, k: usize }} impl S {{ fn plus(&self, a: u8) -> u8 {{ self.n + a }} fn change(&mut self) -> u8 {{ self.n += 1; self.n }} }}
                struct P {{ b: Box<S>, v: Vec<Box<S>>, c: u8 }}
                fn h(a: u8, b: u8) -> u8 {{ a + b }} fn r(a: &u8, b: u8) -> u8 {{ *a + b }} fn take(mut b: Box<S>) -> u8 {{ b.n = 7; 3 }} fn change(b: &mut S) -> u8 {{ b.n = 7; 3 }}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_operand_that_moves_a_box_then_returns_reads_before_the_call() {
        let cases = [
            (
                "b: Box<S>",
                "h(r(&b.n, 1), take(b));",
                "H(R(b.N, 1), Take(b))",
            ),
            (
                "b: Box<S>",
                "h(b.n, take(b));",
                "H(itself(b.N), Take(b))",
            ),
            (
                "b: Box<S>, c: u8",
                "h(b.n, h(c, take(b)));",
                "H(itself(b.N), H(c, Take(b)))",
            ),
            (
                "b: Box<S>",
                "E::A(b.n) == E::B(take(b));",
                "_ = itself[E](EA{Field0: b.N}) == EB{Field0: Take(b)}",
            ),
            (
                "b: Box<S>, c: u8",
                "c == 1 && b.n == take(b);",
                "_ = c == 1 && itself(b.N) == Take(b)",
            ),
            (
                "b: Box<S>",
                "let a = b.plus(1) + take(b);",
                "var a uint8 = add(b.Plus(1), Take(b))
                _ = a",
            ),
            (
                "o: Option<Box<S>>",
                "let x = o.as_ref().unwrap(); let a = (x.n, o.map(take)); a.0;",
                "var x *S = unwrapOption(o)
                var a Tuple2[uint8, Option[uint8]] = Tuple2[uint8, Option[uint8]]{Field0: itself(x.N), Field1: mapOption(o, Take)}
                _ = a.Field0",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap;
                struct S {{ n: u8, k: usize }} impl S {{ fn plus(&self, a: u8) -> u8 {{ self.n + a }} fn change(&mut self) -> u8 {{ self.n += 1; self.n }} }}
                #[derive(PartialEq)] enum E {{ A(u8), B(u8) }} struct P {{ b: Box<S>, v: Vec<Box<S>>, c: u8 }}
                fn h(a: u8, b: u8) -> u8 {{ a + b }} fn r(a: &u8, b: u8) -> u8 {{ *a + b }} fn take(mut b: Box<S>) -> u8 {{ b.n = 7; 3 }} fn change(b: &mut S) -> u8 {{ b.n = 7; 3 }}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_operand_that_changes_something_else_then_returns_reads_in_place() {
        let cases = [
            (
                "mut c: Box<S>, o: Option<Box<S>>",
                "if let Some(x) = o { h(x.n, { c.n = 7; 3 }); }",
                "if o.some {
                    var x *S = o.value
                    var value uint8
                    {
                        c.N = 7
                        value = 3
                    }
                    H(x.N, value)
                }",
            ),
            (
                "mut c: Box<S>, mut v: Vec<Box<S>>",
                "h(v.remove(0).n, { c.n = 7; 3 });",
                "var value *S = removeElement(&v, 0)
                var value2 uint8
                {
                    c.N = 7
                    value2 = 3
                }
                H(value.N, value2)",
            ),
            (
                "mut c: Box<S>",
                "h(*{ let a = 1; Box::new(a) }, { c.n = 7; 3 });",
                "var value *uint8
                {
                    var a uint8 = 1
                    value = new(a)
                }
                var value2 uint8
                {
                    c.N = 7
                    value2 = 3
                }
                H(*value, value2)",
            ),
            (
                "mut c: Box<S>",
                "let b = Box::new(S { n: 1, k: 2 }); let x = &b; l(x.n, &mut c); h(b.n, take(c));",
                "var b *S = new(S{N: 1, K: 2})
                var x *S = b
                L(x.N, c)
                H(b.N, Take(c))",
            ),
            (
                "b: Box<S>, c: Box<S>",
                "h(b.n, take(c));",
                "H(b.N, Take(c))",
            ),
            (
                "b: &Box<S>, c: Box<S>",
                "h(b.n, h(b.n, take(c)));",
                "H(b.N, H(b.N, Take(c)))",
            ),
            (
                "b: Box<S>, c: Box<S>",
                "let x = &b; r(&x.n, take(c));",
                "var x *S = b
                R(x.N, Take(c))",
            ),
            (
                "b: Box<S>, c: Box<S>",
                "let x = &b; x.plus(take(c));",
                "var x *S = b
                x.Plus(Take(c))",
            ),
            (
                "mut b: Box<S>, c: u8",
                "h(c, { b.n = 7; 3 });",
                "var value uint8
                {
                    b.N = 7
                    value = 3
                }
                H(c, value)",
            ),
            (
                "mut p: P",
                "r(&p.c, { p.b.n = 7; 3 });",
                "var value uint8
                {
                    p.B.N = 7
                    value = 3
                }
                R(p.C, value)",
            ),
            ("p: P", "r(&p.c, take(p.b));", "R(p.C, Take(p.B))"),
            (
                "mut b: Box<S>",
                "r(&{ 1 }, { b.n = 7; 3 });",
                "var value uint8
                {
                    b.N = 7
                    value = 3
                }
                R(1, value)",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap;
                struct S {{ n: u8, k: usize }} impl S {{ fn plus(&self, a: u8) -> u8 {{ self.n + a }} fn change(&mut self) -> u8 {{ self.n += 1; self.n }} }}
                struct P {{ b: Box<S>, v: Vec<Box<S>>, c: u8 }}
                fn h(a: u8, b: u8) -> u8 {{ a + b }} fn r(a: &u8, b: u8) -> u8 {{ *a + b }} fn l(a: u8, b: &mut S) {{}} fn take(mut b: Box<S>) -> u8 {{ b.n = 7; 3 }} fn change(b: &mut S) -> u8 {{ b.n = 7; 3 }}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_lent_part_whose_reference_is_replaced_then_returns_it_read_before() {
        let cases = [
            (
                "b: Box<S>, c: Box<S>",
                "let mut x = &b; r(&x.n, { x = &c; 3 }); h(x.n, 1);",
                "var x *S = b
                var value2 uint8 = x.N
                var value uint8
                {
                    x = c
                    value = 3
                }
                R(value2, value)
                H(x.N, 1)",
            ),
            (
                "b: Box<S>, c: Box<S>",
                "let mut x = Box::new((&b, 1)); r(&x.0.n, { x.0 = &c; 3 }); h(x.0.n, 1);",
                "var x *Tuple2[*S, int32] = new(Tuple2[*S, int32]{Field0: b, Field1: 1})
                var value2 uint8 = x.Field0.N
                var value uint8
                {
                    x.Field0 = c
                    value = 3
                }
                R(value2, value)
                H(x.Field0.N, 1)",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap;
                struct S {{ n: u8, k: usize }} impl S {{ fn plus(&self, a: u8) -> u8 {{ self.n + a }} fn change(&mut self) -> u8 {{ self.n += 1; self.n }} }}
                struct P {{ b: Box<S>, v: Vec<Box<S>>, c: u8 }}
                fn h(a: u8, b: u8) -> u8 {{ a + b }} fn r(a: &u8, b: u8) -> u8 {{ *a + b }} fn take(mut b: Box<S>) -> u8 {{ b.n = 7; 3 }} fn change(b: &mut S) -> u8 {{ b.n = 7; 3 }}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_lent_value_built_from_what_changes_then_returns_it_built_before() {
        let cases = [
            (
                "mut i: u8",
                "q(&S { n: i, k: 1 }, { i = 5; 3 });",
                "var value2 S = S{N: i, K: 1}
                var value uint8
                {
                    i = 5
                    value = 3
                }
                Q(value2, value)",
            ),
            (
                "mut i: u8",
                "S { n: i, k: 1 }.plus({ i = 5; 3 });",
                "var value2 S = S{N: i, K: 1}
                var value uint8
                {
                    i = 5
                    value = 3
                }
                value2.Plus(value)",
            ),
            (
                "mut i: u8",
                "r(&{ i }, { i = 5; 3 });",
                "var value2 uint8 = i
                var value uint8
                {
                    i = 5
                    value = 3
                }
                R(value2, value)",
            ),
            (
                "mut s: S",
                "r(&{ s }.n, { s.n = 5; 3 });",
                "var value2 uint8 = s.N
                var value uint8
                {
                    s.N = 5
                    value = 3
                }
                R(value2, value)",
            ),
            (
                "mut i: u8",
                "o(&Some(i), { i = 5; 3 });",
                "var option Option[uint8] = Some(i)
                var value uint8
                {
                    i = 5
                    value = 3
                }
                O(option, value)",
            ),
            (
                "mut i: u8",
                "x(&Box::new(i), { i = 5; 3 });",
                "var value2 *uint8 = new(i)
                var value uint8
                {
                    i = 5
                    value = 3
                }
                X(value2, value)",
            ),
            (
                "b: Box<S>",
                "t(&(b.n, 1), take(b));",
                "T(itself(Tuple2[uint8, uint8]{Field0: b.N, Field1: 1}), Take(b))",
            ),
            (
                "b: Box<S>",
                "r(&{ b.n }, take(b));",
                "R(itself(b.N), Take(b))",
            ),
            (
                "b: Box<S>",
                "x(&Box::new(b.n), take(b));",
                "X(itself(new(b.N)), Take(b))",
            ),
            (
                "mut i: u8",
                "&S { n: i, k: 1 } == &{ i = 5; S { n: 5, k: 1 } };",
                "var value2 S = S{N: i, K: 1}
                var value S
                {
                    i = 5
                    value = S{N: 5, K: 1}
                }
                _ = value2 == value",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "#[derive(Clone, Copy, PartialEq)] struct S {{ n: u8, k: usize }} impl S {{ fn plus(&self, a: u8) -> u8 {{ self.n + a }} }}
                fn q(a: &S, b: u8) -> u8 {{ a.n + b }} fn r(a: &u8, b: u8) -> u8 {{ *a + b }} fn o(a: &Option<u8>, b: u8) -> u8 {{ a.unwrap() + b }}
                fn x(a: &Box<u8>, b: u8) -> u8 {{ **a + b }} fn t(a: &(u8, u8), b: u8) -> u8 {{ a.0 + b }} fn take(mut b: Box<S>) -> u8 {{ b.n = 7; 3 }}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_reference_to_type_parameter_or_dyn_value_then_returns_calls_on_what_it_points_to()
     {
        let cases = [
            (
                "a: &mut Box<dyn T>",
                "let b = a.n() + a.o();",
                "var b uint8 = add(T(*a).N(), T(*a).O())
                _ = b",
            ),
            (
                "a: &mut Box<dyn T>",
                "a.m(); a.m();",
                "T(*a).M()
                T(*a).M()",
            ),
            ("a: &mut (Box<dyn T>, u8)", "a.0.m();", "a.Field0.M()"),
            (
                "mut s: S<u8>",
                "*s.y() = 2; k(s.y(), 3); k(&mut s.x, 4);",
                "{
                    var value uint8 = 2
                    var value2 *uint8 = s.Y()
                    *value2 = value
                }
                var value *uint8 = s.Y()
                K(value, 3)
                K(&s.X, 4)",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "trait T {{ fn n(&self) -> u8; fn o(&self) -> u8 {{ 1 }} fn m(&mut self); }} struct S<X> {{ x: X }} impl<X> S<X> {{ fn y(&mut self) -> &mut X {{ &mut self.x }} }} fn k<X>(a: &mut X, b: X) {{ *a = b; }}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_returned_value_of_a_changing_call_then_returns_it_directly() {
        let cases = [
            ("a: &mut u8", "g(a)", "return G(a)"),
            ("a: &mut u8", "return g(a);", "return G(a)"),
            (
                "a: &mut E",
                "match a { E::A(b) => g(b), E::N => 1 }",
                "switch variant := (*a).(type) {
                case EA:
                    var b *uint8 = &variant.Field0
                    var value uint8 = G(b)
                    *a = variant
                    return value
                case EN:
                    return 1
                default:
                    panic(\"unreachable\")
                }",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), N }} fn g(a: &mut u8) -> u8 {{ *a }}
                fn f({parameters}) -> u8 {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_method_on_a_type_parameter_behind_a_reference_then_returns_a_conversion() {
        let source =
            "trait T { fn n(&self) -> u8; } fn f<X: T>(a: &mut X, b: X) -> u8 { a.n() + b.n() }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "return add(X(*a).N(), b.N())";
        assert!(file.lines().any(|line| line.trim() == expected), "{file}");
    }

    #[test]
    fn when_lower_with_box_then_returns_what_its_pointer_points_to() {
        let cases = [
            (
                "n: u8",
                "let a = Box::new(n); let b = Box::new(1); let c = *a + *b; let d = c == 2;",
                "var a *uint8 = new(n)
                var b *uint8 = new(uint8(1))
                var c uint8 = add(*a, *b)
                var d bool = c == 2
                _ = d",
            ),
            (
                "a: Box<S>, b: &Box<S>, c: &mut Box<S>",
                "a.i(); b.i(); c.i(); r(&a); r(b); r(&**b); r(c); r(a.as_ref()); a.k();",
                "a.I()
                b.I()
                (*c).I()
                R(*a)
                R(*b)
                R(*b)
                R(**c)
                R(*a)
                a.K()",
            ),
            (
                "a: Box<Box<S>>, b: &Box<Box<S>>",
                "a.i(); r(&a); r(b); let c = a.n + b.c.1;",
                "(*a).I()
                R(**a)
                R(**b)
                var c uint8 = add((*a).N, (*b).C.Field1)
                _ = c",
            ),
            (
                "mut n: u8",
                "let a = n > 1 && *Box::new({ n += 1; n > 2 });",
                "var a bool
                if n > 1 {
                var value bool
                {
                n = add(n, 1)
                value = n > 2
                }
                a = *new(value)
                } else {
                a = false
                }
                _ = a",
            ),
            (
                "a: Box<S>",
                "let c = S { n: 1, ..*a };",
                "var value S = *a
                var c S = S{N: 1, B: value.B, C: value.C}
                _ = c",
            ),
            (
                "a: &Option<Box<S>>",
                "let b = a; while let Some(c) = b { r(c); }",
                "var b Option[*S] = a
                for b.some {
                var c *S = b.value
                R(*c)
                }",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "struct S {{ n: u8, b: Box<u8>, c: (Box<u8>, u8) }} impl S {{ fn i(&self) {{}} fn k(self) {{}} }}
                fn r(a: &S) {{}}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_dyn_value_in_a_box_then_returns_the_interface_itself() {
        let cases = [
            (
                "a: Box<dyn T>, mut b: Box<dyn T>, c: &Box<dyn T>",
                "a.g(); (*a).g(); b.h(); o(&*a); o(c.as_ref()); d(a); m(&mut b);",
                "a.G()
                a.G()
                b.H()
                O(a)
                O(c)
                D(a)
                M(&b)",
            ),
            (
                "a: Box<S>, b: S, mut c: Box<Box<dyn T>>",
                "d(a); d(Box::new(b)); c.h(); c.g(); (*c).h(); d(*c);",
                "D(T(new(*a)))
                D(T(new(b)))
                T(*c).H()
                T(*c).G()
                T(*c).H()
                D(*c)",
            ),
            (
                "a: &Box<dyn T>, b: &Box<dyn T>",
                "let c = a.clone(); let d = b; o(&**c); o(&**d);",
                "var c T = a
                var d T = b
                O(c)
                O(d)",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "trait T {{ fn g(&self); fn h(&mut self); }} struct S; impl T for S {{ fn g(&self) {{}} fn h(&mut self) {{}} }}
                fn d(a: Box<dyn T>) {{}} fn o(a: &dyn T) {{}} fn m(a: &mut Box<dyn T>) {{}}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_lower_with_constant_then_returns_its_declaration() {
        let cases = [
            ("u8", "5", "const A uint8 = 5"),
            ("&str", "\"a\"", "const A string = \"a\""),
            ("char", "'a'", "const A rune = 'a'"),
            ("bool", "!true", "const A bool = !true"),
            ("M", "M::C", "const A M = MC"),
            ("usize", "usize::MAX", "const A uint = math.MaxUint"),
            ("i32", "B", "const A int32 = B"),
            ("i32", "B * 2 + 1", "const A int32 = 2001"),
            ("u8", "B as u8", "const A uint8 = 232"),
            ("u8", "M::C as u8", "const A uint8 = uint8(MC)"),
            (
                "f64",
                "0.5 + 1.0",
                "var A float64 = itself[float64](0.5) + 1.0",
            ),
            ("i32", "g()", "var A int32 = G()"),
            ("Option<i32>", "Some(B)", "var A Option[int32] = Some(B)"),
            ("(i32, M)", "(1, M::C)", {
                "var A Tuple2[int32, M] = Tuple2[int32, M]{Field0: 1, Field1: MC}"
            }),
            ("i32", "{ let a = g(); a }", "var A int32 = func() int32 {"),
        ];
        for (ty, value, expected) in cases {
            let source = format!(
                "enum M {{ C = 3 }} const fn g() -> i32 {{ 1 }} const B: i32 = 1000; const A: {ty} = {value};"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let mut lines = file.lines();
            let found = lines.find(|line| line.contains(" A ") && !line.starts_with("type"));
            assert_eq!(found, Some(expected), "{ty}: {value}");
        }
    }

    #[test]
    fn when_lower_with_constant_that_go_need_not_calculate_then_returns_no_helper_for_it() {
        let cases = [
            ("const A: i32 = 1 + 2;", 0),
            ("static A: f64 = 0.5 + 1.0;", 1),
        ];
        for (source, expected) in cases {
            let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let shared = lower(&package, &program).shared;
            assert_eq!(shared.len(), expected, "{source}");
        }
    }

    #[test]
    fn when_lower_with_constant_that_go_calculates_then_returns_all_that_it_uses() {
        let cases = [
            ("1u8.count_ones()", "import \"math/bits\""),
            (
                "{ let _f = |a: (u8, Vec<u8>), b: (u8, Vec<u8>)| a == b; g() }",
                "TupleFunction { derived: Equality",
            ),
            (
                "{ let _f = |a: &S| format!(\"{a:?}\"); g() }",
                "func (a S) debug(",
            ),
        ];
        for (value, expected) in cases {
            let source = format!(
                "#[derive(Debug)] struct S {{ a: u8 }} const fn g() -> u32 {{ 1 }} const A: u32 = {value};"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let lowered = lower(&package, &program);
            let file = &lowered.files[&ModuleId::ROOT];
            let written = format!("{file}{:?}", lowered.shared);
            assert!(written.contains(expected), "{value}: {written}");
        }
    }

    #[test]
    fn when_lower_with_use_of_constant_then_returns_go_that_leaves_it_unchanged() {
        let cases = [
            ("u8", "BIG as u8", "uint8(itself(Big))"),
            ("f64", "HALF as f64", "float64(itself(Half))"),
            ("i64", "BIG as i64", "int64(Big)"),
            ("u32", "LETTER as u32", "uint32(Letter)"),
            ("u8", "LETTER as u8", "uint8(Letter)"),
            ("u8", "MODE as u8", "uint8(Mode)"),
            ("i32", "TRUE as i32", "fromBool[int32](True)"),
            ("i32", "FALSE as i32", "fromBool[int32](False)"),
            ("S", "START", "Start"),
            ("&'static mut S", "&mut START", "new(Start)"),
            ("bool", "BIG == 3 && TRUE", "Big == 3 && True"),
        ];
        for (ty, value, expected) in cases {
            let source = format!(
                "struct S {{ a: u8 }} #[derive(Clone, Copy)] enum M {{ B = 3 }} const MODE: M = M::B;
                const BIG: i32 = 1000; const LETTER: char = 'a'; const START: S = S {{ a: 1 }};
                const HALF: f32 = 0.5; const TRUE: bool = true; const FALSE: bool = false; fn f() -> {ty} {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let returned = format!("return {expected}");
            assert!(
                file.lines().any(|line| line.trim() == returned),
                "{value}: {file}"
            );
        }
    }
}
