mod alternatives;
mod chars;
mod closures;
mod conditions;
mod defaults;
mod fitting;
mod floats;
mod integers;
mod iterators;
mod maps;
mod matching;
mod messages;
mod methods;
mod options;
mod parsed;
mod parts;
mod postponed;
mod ranges;
mod references;
mod statements;
mod texts;
mod unsettled;
mod vectors;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::at_least_one::AtLeastOne;
use crate::chars::{CharOrByte, constant_of_char};
use crate::collections::{Reading, reading};
use crate::error::{Error, Reason};
use crate::integers::{Declared, IntegerConstant};
use crate::library::Constructor;
use crate::maps::Combination;
use crate::names::ExportedName;
use crate::primitive::{
    Ability, Arithmetic, Bitwise, Derived, Direction, Division, Integer, Operator, Sign,
};
use crate::program::{
    Base, Block, Call, Callee, ChangedBy, Constructed, Control, Expr, Failure, Function,
    FunctionId, Held, Invoked, Kind, Local, LocalId, Lookup, NamedConstant, ParameterId,
    ParameterName, PassedFunctions, Receiver, Root, Statement, Storage, StoredField, TraitId, Type,
    TypeId, TypeParameter, Usage,
};
use crate::resolve::capacities::Uses;
use crate::resolve::constants::DeclaredConstant;
use crate::resolve::constants::values::Values;
use crate::resolve::flow::Flow;
use crate::resolve::generics::{BoundedParameter, Context, Instance, LibraryTrait, Node, Of};
use crate::resolve::inference::closures::{Captured, Due, Replaced};
use crate::resolve::inference::defaults::Defaulted;
use crate::resolve::inference::fitting::{Fit, OpenNumbers};
use crate::resolve::inference::iterators::{AskedLess, CloneRun};
use crate::resolve::inference::matching::{FloatTest, Repeats};
use crate::resolve::inference::parsed::parse_into;
use crate::resolve::inference::parts::after;
use crate::resolve::inference::postponed::{Assumed, Calculation, Compared, Comparison, Postponed};
use crate::resolve::inference::ranges::{end_of_range, without_numbers};
use crate::resolve::inference::references::{
    Bound, Provenance, dereference, is_temporary, unboxed,
};
use crate::resolve::inference::statements::{Enclosing, End, Evaluated, First};
use crate::resolve::inference::unsettled::Unsettled;
use crate::resolve::names::{
    BlockNames, FreeConstant, FreeFunction, LibraryFunction, NamedItem, Namespace, Scope,
};
use crate::resolve::unknowns::{
    AtBothEnds, Demand, FunctionSlots, Inferred, Lending, Mismatch, Origin, RangeEnds, Slot,
    SlotOf, Slots, TupleSlots, Unknown, Unknowns, Unsolved, Value, Within,
};
use crate::resolve::{
    Associated, Belonging, CalledFunction, Conversion, Declaration, DeclaredFunction, Field,
    Header, Implementor, Inside, Items, Method, Own, Owner, PathTarget, Signature, Types, Variant,
    WrittenParameter, float, integer, range_to, ty, type_of_item,
};
use crate::syntax;
use crate::texts::Alone;

type OpenExpr = Expr<Inferred, Unknown>;
fn common(unknowns: &Unknowns, first: Inferred, second: Inferred) -> Inferred {
    match [first, second].map(|ty| unknowns.behind(ty)) {
        [(1.., Value::Str), (1.., Value::String)]
        | [(1.., Value::Slice(_)), (1.., Value::Vec(_))] => unknowns.sized_behind(first),
        [(1.., Value::String), (1.., Value::Str)]
        | [(1.., Value::Vec(_)), (1.., Value::Slice(_))] => unknowns.sized_behind(second),
        [(many, _), (few @ 1.., _)] if few < many => second,
        _ => first,
    }
}

struct OpenField {
    rust_name: String,
    stored: StoredField,
    ty: Inferred,
}

fn positions(parts: TupleSlots) -> Vec<OpenField> {
    let parts = parts.types().into_iter().enumerate();
    let parts = parts.map(|(position, ty)| OpenField {
        rust_name: position.to_string(),
        stored: StoredField {
            name: ExportedName::unnamed(position),
            storage: Storage::Direct,
        },
        ty,
    });
    parts.collect()
}

fn field_of_library(receiver: OpenExpr, field: &str, ty: Inferred) -> OpenExpr {
    let kind = Kind::Field {
        receiver: Box::new(receiver),
        field: StoredField {
            name: ExportedName::from(field),
            storage: Storage::Direct,
        },
    };
    Expr { ty, kind }
}

enum OpenVariant {
    Struct(ExportedName, Vec<OpenField>),
    Unit(ExportedName),
    WithFields(ExportedName, Vec<OpenField>),
    Constructed(Constructed<Slot, Slot>),
}

enum Meant<'a> {
    Struct(TypeId, &'a ExportedName, &'a [Field]),
    Variant(TypeId, Variant<'a>),
    Constructor(Constructor),
}

struct Given<'a> {
    values: Vec<(StoredField, OpenExpr)>,
    left: Vec<&'a OpenField>,
}

struct Cast {
    line: usize,
    operand: Inferred,
    target: Inferred,
}

struct IntoObject {
    line: usize,
    value: Value,
    object: TraitId,
}

struct Obligation {
    line: usize,
    derived: Derived,
    ty: Inferred,
}

pub(super) struct TypedMethod {
    pub(super) of: TypeId,
    pub(super) parameters: Vec<ParameterId>,
    pub(super) is_of_interface: bool,
}

pub(crate) struct Resolved<'a, Build> {
    pub(super) line: usize,
    pub(super) parameters: &'a [BoundedParameter],
    pub(super) method: Option<TypedMethod>,
    pub(super) build: Build,
    pub(super) needed: HashSet<(ParameterId, Derived)>,
    pub(super) mentioned: Vec<Mentioned>,
    pub(super) held: Vec<(Held, usize)>,
    pub(super) constants: Vec<(NamedConstant, usize)>,
    pub(super) by_hand: Option<Derived>,
    pub(super) uses: Uses,
}

pub(super) struct Mentioned {
    pub(super) line: usize,
    pub(super) parameter: ParameterId,
    pub(super) by: Node,
    pub(super) is_inside: bool,
    pub(super) with_functions: HashSet<Derived>,
}

impl<Build> Resolved<'_, Build> {
    pub(super) fn node(&self, id: FunctionId, parameter: ParameterId) -> Node {
        let of_method = self.method.as_ref().and_then(|method| {
            let index = method.parameters.iter().position(|of| *of == parameter)?;
            Some(Node(Of::Type(method.of), ParameterId(index)))
        });
        of_method.unwrap_or(Node(Of::Function(id), parameter))
    }
}

fn without_derive(context: Context<'_>, derived: Derived, ty: &Type) -> Option<String> {
    let has = match (ty, derived) {
        (Type::Reference(_), Derived::Clone) => return None,
        (Type::Defined(id, arguments), _)
            if let Some(parameters) = context.declarations[id.0].by_hand.get(&derived.into()) =>
        {
            let mut arguments = arguments.iter().zip(parameters);
            return arguments.find_map(|(ty, parameter)| match parameter.is(derived.into()) {
                true => without_derive(context, derived, ty),
                false => None,
            });
        }
        (Type::Defined(id, _), _) => context.declarations[id.0].derives.contains(&derived.into()),
        (Type::Parameter(id), _) => context.parameters[id.0].is(derived.into()),
        (Type::MutableReference(_), _) => return Some("&mut".to_string()),
        (Type::Function { .. } | Type::Object(_) | Type::Iterator(..), _) => false,
        _ => true,
    };
    let mut inside = ty.inside_of().into_iter();
    match has {
        true => inside.find_map(|ty| without_derive(context, derived, ty)),
        false => Some(context.name(ty)),
    }
}

fn refused_cast(context: Context<'_>, operand: &Type, target: &Type) -> Option<Reason> {
    let (construct, name) = match (operand, target) {
        (Type::Reference(to), _) if !matches!(**to, Type::Str | Type::Slice(_)) => {
            return Some(Reason::Types);
        }
        (Type::Bool | Type::Integer(_) | Type::Float(_) | Type::Char, Type::Integer(_))
        | (Type::Integer(_) | Type::Float(_), Type::Float(_))
        | (Type::Integer(Integer::U8) | Type::Char, Type::Char) => return None,
        (Type::Defined(id, _), Type::Integer(_))
            if matches!(context.declarations[id.0].inside, Inside::Units(_)) =>
        {
            return None;
        }
        (_, Type::Integer(_)) => ("cast of", context.name(operand)),
        _ => ("cast to", context.name(target)),
    };
    Some(Reason::Meaning { construct, name })
}

fn literal(expr: &OpenExpr) -> Option<Inferred> {
    match &expr.kind {
        Kind::Integer { .. } | Kind::Float(_) => Some(expr.ty),
        Kind::Not(operand) | Kind::Negative(operand) => literal(operand),
        Kind::Control(Control::Block(block)) => block.value.as_deref().and_then(literal),
        _ => None,
    }
}

fn exit_code(constant: &str) -> Option<u128> {
    match constant {
        "SUCCESS" => Some(0),
        "FAILURE" => Some(1),
        _ => None,
    }
}

fn symbol(operator: Arithmetic) -> &'static str {
    match operator {
        Arithmetic::Add => "+",
        Arithmetic::Subtract => "-",
        Arithmetic::Multiply => "*",
        Arithmetic::Divide(Division::Quotient) => "/",
        Arithmetic::Divide(Division::Remainder) => "%",
        Arithmetic::Bitwise(Bitwise::And) => "&",
        Arithmetic::Bitwise(Bitwise::Or) => "|",
        Arithmetic::Bitwise(Bitwise::ExclusiveOr) => "^",
        Arithmetic::Shift(Direction::Left) => "<<",
        Arithmetic::Shift(Direction::Right) => ">>",
    }
}

enum ByPath<'a, 's> {
    Function(&'a DeclaredFunction),
    Library(LibraryFunction),
    OfType(TypeId, AtLeastOne<&'a Associated>, &'s syntax::NamedType),
    OfParameter(ParameterId),
    OfTrait(TraitId, Option<&'s syntax::Type>),
}

enum MethodOf<'a> {
    Type(Method<'a>),
    Parameter,
    Trait(TraitId),
}

struct Inference<'a> {
    items: &'a Items<'a>,
    values: Values<'a>,
    constants: Vec<(NamedConstant, usize)>,
    held_by_constants: Vec<(Held, usize)>,
    around_constants: ExportedName,
    types: Types<'a>,
    blocks: Vec<BlockNames>,
    parameters: &'a [BoundedParameter],
    provided_for: Option<Value>,
    locals: Vec<(String, Inferred)>,
    reads: Vec<LocalId>,
    read_in_guards: Vec<LocalId>,
    changes: Vec<Root>,
    replaced_behind: HashSet<LocalId>,
    replaced: Vec<Replaced>,
    bound: Vec<Bound>,
    copied: HashMap<LocalId, Provenance>,
    still_open: HashSet<LocalId>,
    borrowed: Vec<LocalId>,
    uses: Vec<Inferred>,
    captured: Vec<Captured>,
    shared: HashSet<LocalId>,
    changed_behind_by_closures: HashSet<LocalId>,
    lent_from: Vec<(Inferred, Option<LocalId>)>,
    flow: Flow,
    repeats: Option<Repeats>,
    float_tests: Vec<FloatTest>,
    float_tests_of_matches: Vec<Vec<FloatTest>>,
    visible: Vec<LocalId>,
    unknowns: Unknowns<'a>,
    clones_run: Vec<CloneRun>,
    asked_less: Vec<AskedLess>,
    obligations: Vec<Obligation>,
    totally_ordered: Vec<(usize, Inferred)>,
    casts: Vec<Cast>,
    defaults: Vec<Defaulted>,
    reserved: Vec<(usize, Inferred)>,
    objects: Vec<IntoObject>,
    postponed: Vec<Postponed>,
    foreseen_first: Vec<First>,
    first: Vec<([Inferred; 2], First)>,
    assumed: Vec<Assumed>,
    due: Due,
    loops: Vec<Enclosing>,
    is_in_closure: bool,
}

#[derive(Clone, Copy)]
pub(super) enum Itself<'a> {
    Nothing,
    Type(Own<'a>),
    Owner(&'a Owner),
    Provided {
        owner: &'a Owner,
        parameters: &'a [BoundedParameter],
    },
    Implementor(syntax::Receiver),
}

impl<'a> Itself<'a> {
    fn owner(self) -> Option<&'a Owner> {
        match self {
            Itself::Nothing | Itself::Type(_) | Itself::Implementor(_) => None,
            Itself::Owner(owner) | Itself::Provided { owner, .. } => Some(owner),
        }
    }

    fn received(self) -> Option<(syntax::Receiver, Type)> {
        let (receiver, ty) = match self {
            Itself::Nothing | Itself::Type(_) => return None,
            Itself::Owner(owner) => (owner.receiver, owner.of.itself()),
            Itself::Provided { owner, .. } => {
                (owner.receiver, Type::Parameter(owner.implementor()))
            }
            Itself::Implementor(receiver) => {
                return Some((receiver, Type::Parameter(ParameterId(0))));
            }
        };
        let (receiver, _) = receiver?;
        Some((receiver, ty))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Written<'a> {
    pub(super) scope: Scope<'a>,
    pub(super) values: &'a Values<'a>,
    pub(super) name: &'a syntax::Name,
    pub(super) body: Body<'a>,
}

#[derive(Clone, Copy)]
pub(super) enum Body<'a> {
    Function {
        parameters: &'a [syntax::Parameter],
        block: &'a syntax::Block,
    },
    Value(&'a syntax::Expr),
}

#[derive(Default)]
struct Foreseen {
    at_both_ends: Vec<AtBothEnds>,
    lending: Vec<Option<Lending>>,
    first: Vec<First>,
}

struct InferredBody<'a> {
    inference: Inference<'a>,
    parameters: Vec<LocalId>,
    body: Evaluated,
}

fn inferred<'a>(
    items: &'a Items<'a>,
    itself: Itself<'a>,
    header: &'a Header,
    source: Written<'a>,
    foreseen: Foreseen,
) -> Result<InferredBody<'a>, Error> {
    let Header {
        name,
        parameters: type_parameters,
        signature,
        ..
    } = header;
    let Written {
        scope,
        values,
        name: written,
        body,
    } = source;
    let mut unknowns =
        Unknowns::foreseeing(foreseen.at_both_ends.clone(), foreseen.lending.clone());
    let owner = itself.owner();
    let received = itself.received().map(|(receiver, ty)| {
        let line = written.line;
        let ty = unknowns.declared(line, &ty, Within::Function);
        let ty = match receiver {
            syntax::Receiver::Value => ty,
            syntax::Receiver::Reference => unknowns.reference(line, ty),
            syntax::Receiver::Changing => {
                Inferred::MutableReference(unknowns.mutable_reference(line, ty))
            }
        };
        ("self".to_string(), ty)
    });
    let locals: Vec<(String, Inferred)> = received.into_iter().collect();
    let visible = (0..locals.len()).map(LocalId).collect();

    let line = written.line;
    let result = signature.result.as_ref();
    let result = result.map(|ty| unknowns.declared(line, ty, Within::Function));
    let (own, inside, provided_for) = match itself {
        Itself::Nothing | Itself::Implementor(_) => (None, &type_parameters[..], None),
        Itself::Type(own) => (Some(own), &type_parameters[..], None),
        Itself::Owner(owner) => {
            let Implementor { ty, arguments, .. } = &owner.of;
            let own = Own { ty: *ty, arguments };
            (Some(own), &type_parameters[..], None)
        }
        Itself::Provided { owner, parameters } => (None, parameters, Some(owner)),
    };
    let implementor = provided_for.map(|owner| {
        let ty = owner.of.itself();
        unknowns.declared(line, &ty, Within::Function)
    });
    let mut inference = Inference {
        items,
        values: Values::of(values, Vec::new()),
        constants: Vec::new(),
        held_by_constants: Vec::new(),
        around_constants: match owner {
            None => name.clone(),
            Some(owner) => {
                let of = items.declarations[owner.of.ty.0].rust_name;
                ExportedName::inside(&of.text, &written.text)
            }
        },
        types: Types {
            own,
            scope,
            parameters: inside,
            ..items.types
        },
        blocks: scope.without_locals(),
        parameters: inside,
        provided_for: implementor.map(|ty| unknowns.behind(ty).1),
        locals,
        reads: Vec::new(),
        read_in_guards: Vec::new(),
        changes: Vec::new(),
        replaced_behind: HashSet::new(),
        replaced: Vec::new(),
        bound: Vec::new(),
        copied: HashMap::new(),
        still_open: HashSet::new(),
        borrowed: Vec::new(),
        uses: Vec::new(),
        captured: Vec::new(),
        shared: HashSet::new(),
        changed_behind_by_closures: HashSet::new(),
        lent_from: Vec::new(),
        flow: Flow::default(),
        repeats: None,
        float_tests: Vec::new(),
        float_tests_of_matches: Vec::new(),
        visible,
        unknowns,
        clones_run: Vec::new(),
        asked_less: Vec::new(),
        obligations: Vec::new(),
        totally_ordered: Vec::new(),
        casts: Vec::new(),
        defaults: Vec::new(),
        reserved: Vec::new(),
        objects: Vec::new(),
        postponed: Vec::new(),
        foreseen_first: foreseen.first.clone(),
        first: Vec::new(),
        assumed: Vec::new(),
        due: result.map_or(Due::Nothing, Due::Value),
        loops: Vec::new(),
        is_in_closure: false,
    };
    let sources = match body {
        Body::Function { parameters, .. } => parameters,
        Body::Value(_) => &[],
    };
    let parameters = sources.iter().zip(&signature.parameters);
    let parameters = parameters.map(|(syntax::Parameter { pattern, .. }, ty)| {
        let declared = inference
            .unknowns
            .declared(pattern.line, ty, Within::Function);
        inference.parameter(pattern, declared)
    });
    let parameters: Vec<_> = parameters.collect::<Result<_, _>>()?;
    let (parameters, taken_apart): (_, Vec<_>) = parameters.into_iter().unzip();
    let (line, body) = match body {
        Body::Function { block, .. } => {
            let line = block.value.as_ref().map_or(line, |value| value.line);
            (line, inference.block(block, result)?)
        }
        Body::Value(source) => (source.line, inference.evaluated(source, result)?),
    };
    let body = inference.returned(line, body)?;

    inference.settled()?;
    for assumed in std::mem::take(&mut inference.assumed) {
        inference.confirmed(assumed)?;
    }
    inference.settled()?;
    let joined = inference.unknowns.joined_after_reads();
    let lending = inference.unknowns.lending_known_later();
    let first = inference.first_known_later();
    if joined.is_some() || lending.is_some() || first.is_some() {
        let foreseen = Foreseen {
            at_both_ends: joined.unwrap_or(foreseen.at_both_ends),
            lending: lending.unwrap_or(foreseen.lending),
            first: first.unwrap_or(foreseen.first),
        };
        return inferred(items, itself, header, source, foreseen);
    }
    let error = inference.second_state();
    if let Some(error) = error.or_else(|| inference.left_open()) {
        return Err(error);
    }
    let taken_apart = taken_apart.into_iter().flatten();
    let body = Evaluated {
        statements: taken_apart.chain(body.statements).collect(),
        end: body.end,
    };
    Ok(InferredBody {
        inference,
        parameters,
        body,
    })
}

pub(super) fn function<'a>(
    items: &Items<'_>,
    itself: Itself<'_>,
    header: &'a Header,
    source: Written<'_>,
) -> Result<Resolved<'a, impl FnOnce(PassedFunctions) -> Function + use<'a>>, Error> {
    let InferredBody {
        mut inference,
        parameters,
        body,
    } = inferred(items, itself, header, source, Foreseen::default())?;
    let Header {
        module,
        name,
        parameters: type_parameters,
        signature,
    } = header;
    let written = source.name;
    let owner = itself.owner();
    let receiver = owner.and_then(|owner| {
        let (_, position) = owner.receiver?;
        let local = LocalId(0);
        Some(Receiver { local, position })
    });
    let itself = match itself {
        Itself::Provided { owner, .. } => Some((owner.implementor(), owner.of.itself())),
        Itself::Nothing | Itself::Type(_) | Itself::Owner(_) | Itself::Implementor(_) => None,
    };
    let context = inference.context();
    let solution = inference.unknowns.solve(itself).map_err(|unsolved| {
        let (line, construct, name) = match unsolved {
            Unsolved::Argument(Origin { line, of }) => {
                (line, "type argument of", of.name().to_string())
            }
            Unsolved::Size(Origin { line, of }) => {
                (line, "size of the type inside", of.name().to_string())
            }
            Unsolved::Closure(Origin { line, of }) => {
                (line, "closure inside", of.name().to_string())
            }
            Unsolved::Iterator(Origin { line, of }) => {
                (line, "iterator inside", of.name().to_string())
            }
            Unsolved::Parsed { line, into } => return parse_into(context, line, &into),
            Unsolved::MutableReference(Origin { line, of }) => {
                (line, "mutable reference inside", of.name().to_string())
            }
        };
        let reason = Reason::Meaning { construct, name };
        Error { line, reason }
    })?;
    let misfit = inference.unknowns.demands.iter().find_map(|demand| {
        let ty = solution.ty(demand.ty);
        let misfit = context.misfit(&demand.constraint, &ty)?;
        Some(misfit.at(demand.line))
    });
    let mut ranges = inference.unknowns.ranges.iter();
    ranges.try_for_each(|RangeEnds { line, kind, ty }| {
        let range = range_to(*kind, Rc::new(solution.ty(*ty)));
        range.map(drop).ok_or_else(|| without_numbers(*line, *kind))
    })?;
    let mentions = inference.unknowns.mentions.iter();
    let misfit = misfit.or_else(|| {
        mentions.clone().find_map(|mention| {
            let Of::Type(TypeId(of)) = mention.of else {
                return None;
            };
            let parameters = &items.declarations[of].parameters;
            let arguments = mention.type_arguments.types();
            arguments.zip(parameters).find_map(|(argument, parameter)| {
                let misfit = context.misfit(&parameter.constraint, &solution.ty(argument))?;
                Some(misfit.at(mention.line))
            })
        })
    });
    let misfit = misfit.or_else(|| {
        inference.totally_ordered.iter().find_map(|(line, ty)| {
            let misfit = context.without_total_order(&solution.ty(*ty))?;
            Some(misfit.at(*line))
        })
    });
    if let Some(misfit) = misfit {
        return Err(misfit);
    }
    let refused = inference.casts.iter().find_map(|cast| {
        let [operand, target] = [cast.operand, cast.target].map(|ty| solution.ty(ty));
        let reason = refused_cast(context, &operand, &target)?;
        let line = cast.line;
        Some(Error { line, reason })
    });
    if let Some(refused) = refused.or_else(|| inference.refused_zero(&solution)) {
        return Err(refused);
    }
    for CloneRun { cloned, refused } in std::mem::take(&mut inference.clones_run) {
        let cloned = solution.ty(Inferred::Value(Value::Open(cloned)));
        if context.is_cloned_by_hand(&cloned) {
            return Err(refused);
        }
    }
    for AskedLess { starts, refused } in std::mem::take(&mut inference.asked_less) {
        let mut starts = starts.into_iter();
        if starts.any(|start| start.reaches_the_largest(&solution)) {
            return Err(refused);
        }
    }
    let defaults = inference.defaults.iter().map(|Defaulted { line, ty }| {
        items.default(solution.ty(*ty), &[]).map_err(|without| {
            let construct = "default of";
            let name = context.name(&without);
            let reason = Reason::Meaning { construct, name };
            Error {
                line: *line,
                reason,
            }
        })
    });
    let defaults: Vec<_> = defaults.collect::<Result<_, _>>()?;
    let held = inference.objects.iter().filter_map(|into| {
        let line = into.line;
        let held = match solution.ty(Inferred::Value(into.value)) {
            Type::Defined(id, _) => context.held(id, into.object),
            Type::Parameter(_) => return None,
            _ => {
                let reason = Reason::Types;
                return Some(Err(Error { line, reason }));
            }
        };
        let held = held.transpose()?.map(|held| (held, line));
        Some(held.map_err(|misfit| misfit.at(line)))
    });
    let held_by_constants = std::mem::take(&mut inference.held_by_constants);
    let held = held_by_constants.into_iter().map(Ok).chain(held);
    let held = held.collect::<Result<_, _>>()?;
    let only_read = inference.only_read()?;
    let solved = |ty| match ty {
        Inferred::MutableReference(to) if only_read.contains(&to) => {
            solution.ty(Inferred::Reference(to))
        }
        ty => solution.ty(ty),
    };
    let copies = inference.copies()?;
    let opened_before = inference.opened_before_a_new_target();
    let read_in_copies = copies
        .iter()
        .filter(|(_, usage)| *usage == Usage::Read)
        .map(|(copied, _)| copied.to);
    let changed_in_copies = copies.iter().map(|(copied, _)| copied.to);
    let needed = inference.obligations.into_iter().map(|obligation| {
        let Obligation { line, derived, ty } = obligation;
        let ty = solution.ty(ty);
        match without_derive(context, derived, &ty) {
            None => {
                let parameters = context.with_functions(derived, &ty).into_iter();
                Ok(parameters.map(move |parameter| (parameter, derived)))
            }
            Some(name) => {
                let construct = match derived {
                    Derived::Clone => "clone of",
                    Derived::Equality => "equality of",
                    Derived::Debug => "Debug text of",
                };
                let reason = Reason::Meaning { construct, name };
                Err(Error { line, reason })
            }
        }
    });
    let needed = needed.collect::<Result<Vec<_>, _>>()?.into_iter().flatten();
    let by_hand = owner.and_then(|owner| match owner.belonging {
        Belonging::Library(library) => library.derived(),
        Belonging::Type(..) | Belonging::Trait(_) => None,
    });
    let needed = needed.collect();
    let mentions = mentions.map(|mention| {
        let arguments = mention.type_arguments.types();
        Instance {
            line: mention.line,
            of: mention.of,
            arguments: arguments.map(|argument| solution.ty(argument)).collect(),
        }
    });
    let lines = inference.defaults.iter().map(|defaulted| defaulted.line);
    let in_defaults = lines.zip(&defaults).flat_map(|(line, default)| {
        let called = defaults::called(default).into_iter();
        called.map(move |(function, arguments)| Instance {
            line,
            of: Of::Function(function),
            arguments: arguments.to_vec(),
        })
    });
    let instances: Vec<Instance> = mentions.chain(in_defaults).collect();
    let mentioned = instances.iter().flat_map(|instance| {
        let Instance {
            line,
            of,
            arguments,
        } = instance;
        arguments.iter().enumerate().flat_map(move |(index, ty)| {
            let derived = [Derived::Clone, Derived::Equality, Derived::Debug];
            let by_function = derived.map(|derived| (derived, context.with_functions(derived, ty)));
            let mentioned = ty.mentioned().into_iter().map(|parameter| Mentioned {
                line: *line,
                parameter,
                by: Node(*of, ParameterId(index)),
                is_inside: !matches!(ty, Type::Parameter(_)),
                with_functions: by_function
                    .iter()
                    .filter(|(_, parameters)| parameters.contains(&parameter))
                    .map(|(derived, _)| *derived)
                    .collect(),
            });
            mentioned.collect::<Vec<_>>()
        })
    });
    let mentioned = mentioned.collect();
    let reserved = inference.reserved.iter();
    let reserved = reserved.map(|(line, vec)| (*line, solution.ty(*vec)));
    let uses = Uses {
        name: written.text.clone(),
        parameters: type_parameters.len(),
        instances,
        reserved: reserved.collect(),
    };
    let read = inference.reads.into_iter();
    let read: HashSet<LocalId> = read.chain(read_in_copies).collect();
    let changed_also_behind: HashSet<LocalId> =
        inference.changes.iter().map(|root| root.local()).collect();
    let changed: HashSet<LocalId> = inference
        .changes
        .into_iter()
        .filter_map(|root| match root {
            Root::Itself(local) => Some(local),
            Root::Behind(_) => None,
        })
        .chain(changed_in_copies)
        .collect();
    let borrowed = match inference.changed_behind_by_closures.is_empty() {
        true => Vec::new(),
        false => inference.borrowed,
    };
    let shared: HashSet<LocalId> = inference.shared.into_iter().chain(borrowed).collect();
    let locals = (0..).map(LocalId).zip(inference.locals);
    let locals = locals.map(|(id, (name, ty))| Local {
        name,
        ty: solved(ty),
        usage: match (read.contains(&id), changed.contains(&id)) {
            (true, _) => Usage::Read,
            (false, true) => Usage::OnlyChanged,
            (false, false) => Usage::NeverRead,
        },
        changed_by: match (opened_before.contains(&id), shared.contains(&id)) {
            (true, _) => ChangedBy::AfterANewTarget,
            (false, true) => ChangedBy::Closures,
            (false, false) if changed.contains(&id) || changed_also_behind.contains(&id) => {
                ChangedBy::Statements
            }
            (false, false) => ChangedBy::Nothing,
        },
    });
    let locals = locals.collect();
    let used = read.into_iter().chain(changed);
    let used = used.chain(inference.read_in_guards).collect();
    let body = Block::from(body).map(&solved, &|integer| solution.integer(integer), &used);
    let build = move |functions| Function {
        module: *module,
        name: name.clone(),
        type_parameters: type_parameters.iter().map(TypeParameter::from).collect(),
        receiver,
        parameters,
        functions,
        defaults,
        parsed: solution.parsed,
        locals,
        result: signature.result.as_ref().map(Type::without_names),
        body,
    };
    Ok(Resolved {
        line: written.line,
        parameters: type_parameters,
        method: owner.and_then(Owner::of_method),
        build,
        needed,
        mentioned,
        held,
        constants: inference.constants,
        by_hand,
        uses,
    })
}

impl<'a> Inference<'a> {
    fn context(&self) -> Context<'a> {
        Context {
            declarations: self.items.declarations,
            sharing: &self.items.sharing,
            by_functions: &self.items.by_functions,
            parameters: self.parameters,
        }
    }

    fn types(&self) -> Types<'_> {
        let blocks = &self.blocks;
        let scope = Scope {
            blocks,
            ..self.types.scope
        };
        Types {
            scope,
            ..self.types
        }
    }

    fn written(
        &mut self,
        (item, name): (&NamedItem, &syntax::QualifiedName),
        arguments: &[syntax::Type],
    ) -> Result<Option<Inferred>, Error> {
        let line = name.line;
        let ty = match self.types.own {
            Some(own) if name.is_own() => {
                let own = self.types.itself(own, name)?;
                return Ok(Some(self.unknowns.declared(line, &own, Within::Function)));
            }
            _ if arguments.is_empty() => return Ok(None),
            _ => type_of_item::<WrittenParameter>(self.types(), item, name, arguments)?,
        };
        let ty = ty.ok_or_else(|| {
            let construct = "type";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        })?;
        Ok(Some(self.unknowns.declared(line, &ty, Within::Function)))
    }

    fn written_type(&mut self, written: &syntax::Type) -> Result<Inferred, Error> {
        let ty = ty::<WrittenParameter>(self.types(), written)?;
        Ok(self
            .unknowns
            .declared(written.line(), &ty, Within::Function))
    }

    fn instance(&mut self, line: usize, id: TypeId, expected: Option<Inferred>) -> Slots {
        if let Some(expected) = expected
            && let Inferred::Value(Value::Defined(found, slots)) = self.unknowns.found(expected)
            && found == id
        {
            return slots;
        }
        let parameters = &self.items.declarations[id.0].parameters;
        self.unknowns.instance(line, Of::Type(id), parameters)
    }

    fn opened(&mut self, line: usize, fields: &[Field], slots: Slots) -> Vec<OpenField> {
        let fields = fields.iter().map(|field| OpenField {
            rust_name: field.rust_name.clone(),
            stored: field.stored.clone(),
            ty: self
                .unknowns
                .declared(line, &field.ty, Within::Instance(slots)),
        });
        fields.collect()
    }

    fn constructed(
        &mut self,
        line: usize,
        constructor: Constructor,
        expected: Option<Inferred>,
    ) -> (Value, Constructed<Slot, Slot>) {
        let of = SlotOf::BuiltIn(constructor.name());
        let origin = Origin { line, of };
        match constructor {
            Constructor::Some => {
                let value = self.unknowns.option(origin, expected);
                (Value::Option(value), Constructed::Some(value))
            }
            Constructor::None => {
                let value = self.unknowns.option(origin, expected);
                (Value::Option(value), Constructed::None(value))
            }
            Constructor::Ok => {
                let (value, error) = self.unknowns.result(origin, expected);
                (Value::Result(value, error), Constructed::Ok(value, error))
            }
            Constructor::Err => {
                let (value, error) = self.unknowns.result(origin, expected);
                (Value::Result(value, error), Constructed::Err(error, value))
            }
        }
    }

    fn built(
        &mut self,
        line: usize,
        (namespace, path): (Namespace, &syntax::Path),
        expected: Option<Inferred>,
    ) -> Result<Option<(Value, OpenVariant)>, Error> {
        let last = path.last.name.text.as_str();
        let (written, meant) = match self.types().target(namespace, path) {
            PathTarget::Item(item) => {
                let qualifier = path.qualifier().into_iter();
                let written = syntax::QualifiedName {
                    line,
                    qualifier: qualifier.map(str::to_string).collect(),
                    name: last.to_string(),
                };
                let (of, name, meant) = match item {
                    NamedItem::Defined(id) => {
                        let Declaration { name, inside, .. } = &self.items.declarations[id.0];
                        let Inside::Struct(fields) = inside else {
                            return Ok(None);
                        };
                        (item, written, Meant::Struct(id, name, fields))
                    }
                    NamedItem::Variant(id, rust_name) => {
                        let variant = self.items.variants[&(id, rust_name.as_str())];
                        (NamedItem::Defined(id), written, Meant::Variant(id, variant))
                    }
                    NamedItem::Library(name) => {
                        let Some(constructor) = Constructor::new(&name) else {
                            return Ok(None);
                        };
                        let library = constructor.library().to_string();
                        let name = syntax::QualifiedName {
                            name: library.clone(),
                            ..written
                        };
                        let meant = Meant::Constructor(constructor);
                        (NamedItem::Library(library), name, meant)
                    }
                    NamedItem::Module(_)
                    | NamedItem::Trait(_)
                    | NamedItem::Function(_)
                    | NamedItem::Constant(_)
                    | NamedItem::ConstantOfBlock(_)
                    | NamedItem::LibraryFunction(_)
                    | NamedItem::LibraryConstant(..)
                    | NamedItem::IntErrorKind(_) => {
                        return Ok(None);
                    }
                };
                let written = self.written((&of, &name), &path.last.arguments)?;
                (written, Some(meant))
            }
            PathTarget::Inside(item, of) => {
                let meant = match (&item, Constructor::new(last)) {
                    (NamedItem::Defined(id), _) => {
                        let variant = self.items.variants.get(&(*id, last));
                        variant.map(|variant| Meant::Variant(*id, *variant))
                    }
                    (NamedItem::Library(name), Some(constructor))
                        if constructor.library().to_string() == *name =>
                    {
                        Some(Meant::Constructor(constructor))
                    }
                    _ => None,
                };
                let written = self.written((&item, &of.name), &of.arguments)?;
                if !path.last.arguments.is_empty() {
                    let construct = "type arguments after";
                    let name = last.to_string();
                    let reason = Reason::Meaning { construct, name };
                    return Err(Error { line, reason });
                }
                (written, meant)
            }
            PathTarget::OfImplementor(..) | PathTarget::OfParameter(_) => return Ok(None),
        };
        let Some(meant) = meant else {
            return Ok(None);
        };
        let expected = written.or(expected);
        let instance = |inference: &mut Self, id, fields| {
            let slots = inference.instance(line, id, expected);
            let fields = inference.opened(line, fields, slots);
            (Value::Defined(id, slots), fields)
        };
        Ok(Some(match meant {
            Meant::Constructor(constructor) => {
                let (ty, constructed) = self.constructed(line, constructor, expected);
                (ty, OpenVariant::Constructed(constructed))
            }
            Meant::Variant(id, Variant::Unit(name)) => {
                let slots = self.instance(line, id, expected);
                let variant = OpenVariant::Unit(name.clone());
                (Value::Defined(id, slots), variant)
            }
            Meant::Variant(id, Variant::WithFields(name, fields)) => {
                let (ty, fields) = instance(self, id, fields);
                (ty, OpenVariant::WithFields(name.clone(), fields))
            }
            Meant::Struct(id, name, fields) => {
                let (ty, fields) = instance(self, id, fields);
                (ty, OpenVariant::Struct(name.clone(), fields))
            }
        }))
    }

    fn called_function<'s>(
        &self,
        path: &'s syntax::Path,
        fields: &'s syntax::Fields<syntax::Expr, (syntax::Name, syntax::Expr)>,
    ) -> Option<(ByPath<'a, 's>, &'s [syntax::Expr])> {
        let syntax::Fields::Tuple(arguments) = fields else {
            return None;
        };
        let named = self.types().named(Namespace::Values, &path.segments());
        if let NamedItem::LibraryFunction(function) = named {
            return Some((ByPath::Library(function), arguments));
        }
        let name = path.last.name.text.as_str();
        let reached = match self.types().target(Namespace::Values, path) {
            PathTarget::Item(NamedItem::Function(FreeFunction(index))) => {
                ByPath::Function(&self.items.functions[index])
            }
            PathTarget::Inside(NamedItem::Defined(ty), of) => {
                let functions = AtLeastOne::new(self.functions_of_type(ty, name))?;
                ByPath::OfType(ty, functions, of)
            }
            PathTarget::Inside(NamedItem::Trait(id), of) if of.arguments.is_empty() => {
                self.items.methods.get(&(id, name))?;
                ByPath::OfTrait(id, None)
            }
            PathTarget::OfImplementor(NamedItem::Trait(id), of, written)
                if of.arguments.is_empty() =>
            {
                self.items.methods.get(&(id, name))?;
                ByPath::OfTrait(id, Some(written))
            }
            PathTarget::OfParameter(id) => {
                let mut traits = self.parameters[id.0].constraint.traits.iter();
                traits.find(|of| self.items.methods.contains_key(&(**of, name)))?;
                ByPath::OfParameter(id)
            }
            _ => return None,
        };
        Some((reached, arguments))
    }

    fn called_local<'s>(
        &self,
        path: &syntax::Path,
        fields: &'s syntax::Fields<syntax::Expr, (syntax::Name, syntax::Expr)>,
    ) -> Option<(LocalId, &'s [syntax::Expr])> {
        match (&path.of, path.last.arguments.as_slice(), fields) {
            (None, [], syntax::Fields::Tuple(arguments)) => {
                Some((self.local(&path.last.name.text)?, arguments))
            }
            _ => None,
        }
    }

    fn same(&mut self, line: usize, found: Inferred, expected: Inferred) -> Result<(), Error> {
        let equated = self.unknowns.equate(found, expected);
        equated.map_err(|Mismatch| Error {
            line,
            reason: Reason::Types,
        })
    }

    fn invoked(
        &mut self,
        line: usize,
        called: &syntax::Segment,
        (target, of): (CalledFunction<'a>, Option<Inferred>),
    ) -> Result<(Within, Invoked<Inferred>), Error> {
        let misfit = || {
            let construct = "number of type arguments for";
            let name = called.name.text.clone();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        };
        let (declared, owner) = match target {
            CalledFunction::OfTrait(_) if !called.arguments.is_empty() => return misfit(),
            CalledFunction::OfTrait(method) => {
                return Ok((Within::Function, Invoked::Plain(method.header.name.clone())));
            }
            CalledFunction::Function(declared) => (declared, None),
            CalledFunction::Associated(associated) => {
                (&associated.function, Some(&associated.owner))
            }
        };
        let DeclaredFunction {
            id: function,
            header: declared,
        } = declared;
        let of_function = Of::Function(*function);
        let slots = self
            .unknowns
            .instance(line, of_function, &declared.parameters);
        for (ty, parameter) in slots.types().zip(&declared.parameters) {
            let constraint = parameter.constraint.clone();
            self.unknowns.demands.push(Demand {
                line,
                ty,
                constraint,
            });
        }
        let within = Within::Call(slots, self.unknowns.call());
        let own = slots.types().zip(&declared.parameters);
        let own = own.skip(owner.map_or(0, |owner| owner.of.parameters.len()));
        let named = own.filter_map(|(ty, parameter)| match parameter.name {
            ParameterName::Named(_) => Some(ty),
            ParameterName::Implementor { .. } => None,
        });
        let named: Vec<Inferred> = named.collect();
        if !called.arguments.is_empty() && called.arguments.len() != named.len() {
            return misfit();
        }
        for (written, slot) in called.arguments.iter().zip(named) {
            let written = self.written_type(written)?;
            self.same(line, slot, written)?;
        }
        if let (Some(owner), Some(of)) = (owner, of) {
            let own = self.unknowns.declared(line, &owner.of.itself(), within);
            self.same(line, own, of)?;
        }
        let type_arguments: Vec<Inferred> = slots.types().collect();
        let invoked = match type_arguments.is_empty() {
            true => Invoked::Plain(declared.name.clone()),
            false => Invoked::Generic {
                function: *function,
                type_arguments,
            },
        };
        Ok((within, invoked))
    }

    fn called(
        &mut self,
        line: usize,
        signature: &Signature,
        within: Within,
        call: Call<Inferred, Unknown>,
    ) -> Evaluated {
        match &signature.result {
            None => Statement::Call(call).into(),
            Some(result) => {
                let ty = self.unknowns.declared(line, result, within);
                let kind = Kind::Call(call);
                Expr { ty, kind }.into()
            }
        }
    }

    fn arguments(
        &mut self,
        line: usize,
        function: &str,
        (signature, within): (&Signature, Within),
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<Vec<OpenExpr>, Error> {
        if arguments.len() != signature.parameters.len() {
            let construct = "number of arguments for";
            let name = function.to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        let types = arguments.iter().zip(&signature.parameters);
        let types = types.map(|(argument, ty)| self.unknowns.declared(argument.line, ty, within));
        let types: Vec<Inferred> = types.collect();
        if let (Some(result), Some(expected)) = (&signature.result, expected) {
            let result = self.unknowns.declared(line, result, within);
            let given = self.unknowns.given_by(&types, result, expected);
            let given = given.map_err(|Mismatch| Error {
                line,
                reason: Reason::Types,
            });
            let mut given = given?.into_iter();
            given.try_for_each(|(unknown, ty)| self.same(line, unknown, ty))?;
        }
        let arguments = arguments.iter().zip(types);
        let arguments = arguments.map(|(argument, ty)| self.passed(argument, ty));
        let arguments: Vec<OpenExpr> = arguments.collect::<Result<_, _>>()?;
        self.uses
            .extend(arguments.iter().map(|argument| argument.ty));
        let check = match signature.result {
            Some(Type::MutableReference(_)) => Self::leaving,
            _ => Self::staying,
        };
        arguments
            .iter()
            .try_for_each(|argument| check(self, line, argument))?;
        Ok(arguments)
    }

    fn calculated(
        &mut self,
        line: usize,
        written: &'static str,
        (operator, left): (Arithmetic, Inferred),
        source: &syntax::Expr,
    ) -> Result<(Inferred, OpenExpr), Error> {
        let left_side = self.left_side(line, (operator, left))?;
        let borrowed = match self.unknowns.behind(left) {
            (0, Value::String) => Some(Value::Str),
            (1, set @ Value::HashSet(_)) => Some(set),
            (
                _,
                Value::Bool
                | Value::Integer(_)
                | Value::OpenInteger(_)
                | Value::Float(_)
                | Value::OpenFloat(_)
                | Value::Char
                | Value::ExitCode
                | Value::ParseError(_)
                | Value::IntErrorKind
                | Value::Str
                | Value::String
                | Value::Defined(..)
                | Value::Object(_)
                | Value::Parameter(_)
                | Value::Box(_)
                | Value::Option(_)
                | Value::Result(..)
                | Value::Vec(_)
                | Value::Slice(_)
                | Value::HashMap(..)
                | Value::HashSet(_)
                | Value::Unit
                | Value::Tuple(_)
                | Value::Function(..)
                | Value::Iterator(..)
                | Value::Range(..)
                | Value::Open(_),
            ) => None,
        };
        if let Some(borrowed) = borrowed {
            let expected = self
                .unknowns
                .reference(source.line, Inferred::Value(borrowed));
            let right = self.passed(source, expected)?;
            let mut in_blocks = std::iter::successors(Some(source), |source| {
                let syntax::Kind::Block(block) = &source.kind else {
                    return None;
                };
                block.value.as_deref()
            });
            let lent =
                in_blocks.find(|source| matches!(source.kind, syntax::Kind::MutableBorrow(_)));
            if let (Some(lent), Kind::Borrow(read)) = (lent, &right.kind)
                && is_temporary(read)
            {
                let construct = "mutable reference to a temporary value on the right of";
                let name = written.to_string();
                let reason = Reason::Meaning { construct, name };
                let line = lent.line;
                return Err(Error { line, reason });
            }
            return Ok((Inferred::Value(left_side), right));
        }
        let right = self.expr(source, None)?;
        let (_, operand) = self.unknowns.behind(right.ty);
        let ty = match (operator, left_side, operand) {
            (Arithmetic::Shift(_), Value::Open(_), _) => self.unknowns.open(line),
            (
                _,
                Value::Open(_),
                Value::Integer(_)
                | Value::OpenInteger(_)
                | Value::Float(_)
                | Value::OpenFloat(_)
                | Value::Parameter(_),
            ) => Inferred::Value(operand),
            (_, Value::Open(_), _) => self.unknowns.open(line),
            (_, left_side, _) => Inferred::Value(left_side),
        };
        self.asked(Postponed::Calculation(Calculation {
            line,
            line_of_right: source.line,
            written,
            operator,
            left,
            right: right.ty,
            ty,
        }))?;
        Ok((ty, right))
    }

    fn left_side(
        &self,
        line: usize,
        (operator, operand): (Arithmetic, Inferred),
    ) -> Result<Value, Error> {
        let (_, value) = self.unknowns.behind(operand);
        let reason = match (operator, value) {
            (_, Value::Open(_) | Value::Integer(_) | Value::OpenInteger(_))
            | (Arithmetic::Add, Value::String)
            | (Arithmetic::Bitwise(_), Value::Bool) => return Ok(value),
            (
                Arithmetic::Add
                | Arithmetic::Subtract
                | Arithmetic::Multiply
                | Arithmetic::Divide(_),
                Value::Float(_) | Value::OpenFloat(_),
            ) => return Ok(value),
            (
                Arithmetic::Add
                | Arithmetic::Subtract
                | Arithmetic::Multiply
                | Arithmetic::Divide(_),
                Value::Parameter(id),
            ) if self.ability(id) == Ability::Calculated => return Ok(value),
            (_, Value::Parameter(id)) => Reason::Meaning {
                construct: "calculation with",
                name: self.parameters[id.0].name.written().to_string(),
            },
            (_, Value::HashSet(_))
                if self.expects_shared(operand) && Combination::by(operator).is_some() =>
            {
                return Ok(value);
            }
            (_, Value::HashSet(_)) => Reason::Meaning {
                construct: "calculation with",
                name: "HashSet".to_string(),
            },
            _ => Reason::Types,
        };
        Err(Error { line, reason })
    }

    fn compared(
        &mut self,
        line: usize,
        by: Compared,
        left: &syntax::Expr,
        right: &syntax::Expr,
    ) -> Result<(OpenExpr, OpenExpr), Error> {
        let line_of_right = right.line;
        let left = self.unsettled(left, None)?;
        let type_of_left = left.expr().ty;
        let left = self.as_shared(line, left);
        let expected = match (self.unknowns.behind(left.ty).1, &right.kind) {
            (Value::Str | Value::String, _)
            | (
                Value::Vec(_) | Value::Slice(_),
                syntax::Kind::Path { .. } | syntax::Kind::Method { .. },
            ) => None,
            _ => Some(left.ty),
        };
        let right = self.unsettled(right, expected)?;
        let right = self.as_shared(line_of_right, right);
        self.asked(Postponed::Comparison(Comparison {
            line,
            line_of_right,
            by,
            left: type_of_left,
            right: right.ty,
        }))?;
        Ok((left, right))
    }

    fn ability(&self, id: ParameterId) -> Ability {
        self.parameters[id.0].constraint.ability
    }

    fn coerce(&mut self, line: usize, found: Inferred, expected: Inferred) -> Result<(), Error> {
        if self.elements_lent(found, expected).is_some() {
            let construct = "mutable reference to a slice beside one to";
            let name = "Vec".to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        let types = [found, expected];
        let (found, expected) = match types.map(|ty| self.unknowns.behind(ty)) {
            [(1.., Value::String), (_, Value::Str)] => return Ok(()),
            [(1.., Value::Vec(found)), (_, Value::Slice(expected))] => {
                let open = |slot| Inferred::Value(Value::Open(slot));
                (open(found), open(expected))
            }
            [(_, _), (_, Value::Open(_))] => (found, expected),
            [(many, _), (few @ 1.., _)] if few < many => {
                types.map(|ty| self.unknowns.sized_behind(ty)).into()
            }
            [(_, Value::Function(found)), (_, Value::Function(expected))]
                if found.result.is_some() != expected.result.is_some() =>
            {
                let construct = "result other than expected of a referenced";
                let name = "closure".to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
            [
                (1.., found @ Value::Function(..)),
                (0, expected @ Value::Function(..)),
            ] => (Inferred::Value(found), Inferred::Value(expected)),
            _ => (found, expected),
        };
        let equated = self.unknowns.equate(found, expected);
        equated.map_err(|Mismatch| Error {
            line,
            reason: Reason::Types,
        })
    }

    fn typed(&mut self, source: &syntax::Expr, expected: Inferred) -> Result<OpenExpr, Error> {
        let expr = self.expr(source, Some(expected))?;
        self.coerce(source.line, expr.ty, expected)?;
        Ok(expr)
    }

    fn value_or_function(
        &mut self,
        source: &syntax::Expr,
        function: FunctionSlots,
    ) -> Result<OpenExpr, Error> {
        let expected = self.unknowns.open_or_function(source.line, function);
        self.typed(source, expected)
    }

    fn fields<'d>(
        &mut self,
        declared: &'d [OpenField],
        source: &[(syntax::Name, syntax::Expr)],
    ) -> Result<Given<'d>, Error> {
        let given = |fields: &[(syntax::Name, syntax::Expr)], name: &str| {
            fields.iter().any(|(field, _)| field.text == name)
        };
        let values = source.iter().enumerate().map(|(index, (name, value))| {
            let unsupported = |construct| Error {
                line: name.line,
                reason: Reason::Meaning {
                    construct,
                    name: name.text.clone(),
                },
            };
            let mut declared = declared.iter();
            let field = declared.find(|field| field.rust_name == name.text);
            let field = field.ok_or_else(|| unsupported("field"))?;
            if given(&source[..index], &name.text) {
                return Err(unsupported("second value for field"));
            }
            let value = self.typed(value, field.ty)?;
            Ok((field.stored.clone(), value))
        });
        let values = values.collect::<Result<_, _>>()?;
        let left = declared
            .iter()
            .filter(|field| !given(source, &field.rust_name));
        Ok(Given {
            values,
            left: left.collect(),
        })
    }

    fn in_order(
        &mut self,
        line: usize,
        variant: &str,
        declared: &[OpenField],
        values: &[syntax::Expr],
    ) -> Result<Vec<(StoredField, OpenExpr)>, Error> {
        if values.len() != declared.len() {
            let construct = "number of fields for";
            let name = variant.to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        let values = declared.iter().zip(values).map(|(field, value)| {
            let value = self.typed(value, field.ty)?;
            Ok((field.stored.clone(), value))
        });
        values.collect()
    }

    fn given(
        &mut self,
        line: usize,
        path: &syntax::Path,
        declared: &[OpenField],
        values: &syntax::Fields<syntax::Expr, (syntax::Name, syntax::Expr)>,
    ) -> Result<Vec<(StoredField, OpenExpr)>, Error> {
        let variant = &path.last.name.text;
        match values {
            syntax::Fields::Named(values) => {
                let Given { values, left } = self.fields(declared, values)?;
                match left.first() {
                    None => Ok(values),
                    Some(missing) => {
                        let construct = "missing field";
                        let name = missing.rust_name.clone();
                        let reason = Reason::Meaning { construct, name };
                        Err(Error { line, reason })
                    }
                }
            }
            syntax::Fields::Tuple(values) => self.in_order(line, variant, declared, values),
            syntax::Fields::Unit => self.in_order(line, variant, declared, &[]),
        }
    }

    fn construction(
        &mut self,
        line: usize,
        constructed: Constructed<Slot, Slot>,
        values: &[syntax::Expr],
    ) -> Result<Kind<Inferred, Unknown>, Error> {
        let open = |slot| Inferred::Value(Value::Open(slot));
        let mut boxed = |value, slot| Ok(Box::new(self.typed(value, open(slot))?));
        let constructed = match (constructed, values) {
            (Constructed::Some(slot), [value]) => Constructed::Some(boxed(value, slot)?),
            (Constructed::None(missing), []) => Constructed::None(open(missing)),
            (Constructed::Ok(slot, missing), [value]) => {
                Constructed::Ok(boxed(value, slot)?, open(missing))
            }
            (Constructed::Err(slot, missing), [value]) => {
                Constructed::Err(boxed(value, slot)?, open(missing))
            }
            (constructed, _) => {
                let construct = "number of fields for";
                let name = constructed.constructor().name().to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
        };
        Ok(Kind::Constructed(constructed))
    }

    fn elements(
        &mut self,
        line: usize,
        element: Slot,
        sources: &[syntax::Expr],
    ) -> Result<Vec<OpenExpr>, Error> {
        let expected = Inferred::Value(Value::Open(element));
        let elements = sources.iter();
        let elements = elements.map(|source| self.expr(source, Some(expected)));
        let elements: Vec<OpenExpr> = elements.collect::<Result<_, _>>()?;
        let types = elements.iter().map(|element| element.ty);
        let shared = types.reduce(|first, second| common(&self.unknowns, first, second));
        if let Some(shared) = shared {
            self.coerce(line, shared, expected)?;
        }
        let mut found = sources.iter().zip(&elements);
        found.try_for_each(|(source, element)| self.coerce(source.line, element.ty, expected))?;
        Ok(elements)
    }

    fn same_error(&mut self, line: usize, found: Slot, expected: Slot) -> Result<(), Error> {
        let (construct, name) = ("conversion of the error by", "?");
        let types = [found, expected].map(|slot| Inferred::Value(Value::Open(slot)));
        let [found, expected] = types.map(|ty| self.unknowns.found(ty));
        if let (
            Inferred::Value(Value::Open(_) | Value::OpenInteger(_)),
            Inferred::Value(Value::Integer(Integer::I64)),
        ) = (found, expected)
        {
            self.assumed.push(Assumed {
                line,
                found,
                expected: Type::Integer(Integer::I64),
                construct,
                name,
            });
            return Ok(());
        }
        let equated = match (found, expected) {
            (Inferred::Value(Value::Open(error)), Inferred::Value(Value::Defined(..)))
                if self.unknowns.is_error_of_open_parse(error) =>
            {
                Err(Mismatch)
            }
            _ => self.unknowns.equate(found, expected),
        };
        equated.map_err(|Mismatch| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        })
    }

    fn conversion(
        &mut self,
        line: usize,
        into: TypeId,
        found: Inferred,
        (construct, name): (&'static str, &'static str),
    ) -> Option<ExportedName> {
        let conversions = self.items.conversions.get(&into)?;
        let fitting = |open: OpenNumbers| {
            let conversions = conversions.iter().copied();
            let conversions = conversions
                .filter(|conversion| self.converts(found, &conversion.from, &open) != Fit::No);
            conversions.collect::<Vec<&Conversion<'_>>>()
        };
        let every = fitting(OpenNumbers::FitEveryType);
        let of_default = fitting(OpenNumbers::FitTheFallback);
        let conversion = match (every.as_slice(), of_default.as_slice()) {
            ([conversion], _) => {
                let from = &conversion.from;
                let from = self.unknowns.declared(line, from, Within::Function);
                self.unknowns.equate(found, from).ok()?;
                conversion
            }
            (_, [conversion]) => {
                self.assumed.push(Assumed {
                    line,
                    found,
                    expected: conversion.from.clone(),
                    construct,
                    name,
                });
                conversion
            }
            _ => return None,
        };
        Some(conversion.function.header.name.clone())
    }

    fn open_float(&mut self, line: usize, suffix: Option<&String>) -> Result<Value, Error> {
        let suffix = suffix.map(|suffix| {
            float(suffix).ok_or_else(|| {
                let construct = "type";
                let name = suffix.clone();
                let reason = Reason::Meaning { construct, name };
                Error { line, reason }
            })
        });
        Ok(self.unknowns.float(suffix.transpose()?))
    }

    fn dereferenced(&self, line: usize, operand: Unsettled) -> Result<OpenExpr, Error> {
        let reason = match self.unknowns.found(operand.expr().ty) {
            Inferred::MutableReference(_) => return Ok(self.behind(operand)),
            Inferred::Value(Value::Box(inside)) => return Ok(unboxed(inside, operand.itself())),
            Inferred::Value(_) => Reason::Types,
            Inferred::Reference(to) => match self.unknowns.behind(Inferred::Reference(to)) {
                (1, Value::Str) => Reason::Meaning {
                    construct: "operator on a string",
                    name: "*".to_string(),
                },
                (1, Value::Slice(_)) => Reason::Types,
                _ => return Ok(dereference(to, operand.itself())),
            },
        };
        Err(Error { line, reason })
    }

    fn expr(
        &mut self,
        source: &syntax::Expr,
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let expr = self.as_written(source, expected)?;
        self.not_lent_by_map(source.line, &expr)?;
        self.as_expected(source.line, expr, expected)
    }

    fn passed(&mut self, source: &syntax::Expr, expected: Inferred) -> Result<OpenExpr, Error> {
        let passed = self.as_written(source, Some(expected))?;
        let passed = self.as_expected(source.line, passed, Some(expected))?;
        self.coerce(source.line, passed.ty, expected)?;
        Ok(passed)
    }

    fn expects_shared(&self, expected: Inferred) -> bool {
        matches!(self.unknowns.found(expected), Inferred::Reference(_))
    }

    fn as_expected(
        &mut self,
        line: usize,
        expr: OpenExpr,
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let Some(expected) = expected else {
            return Ok(expr);
        };
        let expr = self.behind_fewer_boxes(line, expr, expected)?;
        if let Some(element) = self.elements_lent(expr.ty, expected) {
            return Ok(self.as_slice(line, element, expr));
        }
        let expr = match self.unknowns.found(expr.ty) {
            Inferred::MutableReference(to) if self.expects_shared(expected) => {
                self.shared(line, dereference(to, expr))
            }
            _ => expr,
        };
        if let Some((inside, found, object)) = self.object_for_box(expr.ty, expected) {
            let value = match expr.kind {
                Kind::Boxed(value) => *value,
                kind => unboxed(inside, Expr { kind, ..expr }),
            };
            return Ok(self.as_object(line, (value, found), (expected, object)));
        }
        let references = [expr.ty, expected].map(|ty| self.unknowns.behind(ty));
        let (found, object) = match references {
            [
                (references, found @ (Value::Defined(..) | Value::Parameter(_))),
                (expected, Value::Object(object)),
            ] if references == expected => (found, object),
            [
                (references @ 1.., found @ Value::Open(_)),
                (expected, Value::Object(object)),
            ] if references == expected => (found, object),
            _ => return Ok(expr),
        };
        Ok(self.as_object(line, (expr, found), (expected, object)))
    }

    fn object_for_box(
        &self,
        found: Inferred,
        expected: Inferred,
    ) -> Option<(Slot, Value, TraitId)> {
        let [found, expected] = [found, expected].map(|ty| self.unknowns.found(ty));
        let (Inferred::Value(Value::Box(inside)), Inferred::Value(Value::Box(object))) =
            (found, expected)
        else {
            return None;
        };
        let types = [inside, object].map(|slot| Inferred::Value(Value::Open(slot)));
        match types.map(|ty| self.unknowns.found(ty)) {
            [
                Inferred::Value(
                    found @ (Value::Defined(..) | Value::Parameter(_) | Value::Open(_)),
                ),
                Inferred::Value(Value::Object(object)),
            ] => Some((inside, found, object)),
            _ => None,
        }
    }

    fn as_object(
        &mut self,
        line: usize,
        (expr, found): (OpenExpr, Value),
        (expected, object): (Inferred, TraitId),
    ) -> OpenExpr {
        self.objects.push(IntoObject {
            line,
            value: found,
            object,
        });
        let passing = self.items.traits[object.0].passing();
        let value = Box::new(expr);
        let kind = Kind::Object { passing, value };
        Expr { ty: expected, kind }
    }

    fn declared_constant(&self, path: &syntax::Path) -> Option<DeclaredConstant> {
        let last = path.last.name.text.as_str();
        match self.types().target(Namespace::Values, path) {
            PathTarget::Item(NamedItem::Constant(FreeConstant(index))) => {
                Some(self.items.constants[index].clone())
            }
            PathTarget::Item(NamedItem::ConstantOfBlock(declared)) => {
                Some(DeclaredConstant::clone(&declared))
            }
            PathTarget::Inside(NamedItem::Defined(id), _)
                if !self.items.variants.contains_key(&(id, last)) =>
            {
                let declared = self.items.associated_constants.get(&(id, last));
                declared.copied().cloned()
            }
            _ => None,
        }
    }

    fn constant(&mut self, line: usize, path: &syntax::Path) -> Result<Option<OpenExpr>, Error> {
        if let Some(DeclaredConstant { name, ty }) = self.declared_constant(path) {
            let ty = self.unknowns.declared(line, &ty, Within::Function);
            let kind = Kind::Constant(name);
            return Ok(Some(Expr { ty, kind }));
        }
        if let PathTarget::Inside(item, of) = self.types().target(Namespace::Values, path)
            && path.last.arguments.is_empty()
            && let Some(constant) = IntegerConstant::named(&path.last.name.text)
            && let Some(Type::Integer(of)) =
                type_of_item::<WrittenParameter>(self.types(), &item, &of.name, &of.arguments)?
        {
            let ty = Inferred::Value(Value::Integer(match constant {
                IntegerConstant::Extreme(_) => of,
                IntegerConstant::Bits => Integer::U32,
            }));
            let kind = Kind::IntegerConstant { constant, of };
            return Ok(Some(Expr { ty, kind }));
        }
        if let Some(constant) = self.constant_of_float(path) {
            return Ok(Some(constant));
        }
        if let NamedItem::IntErrorKind(kind) =
            self.types().named(Namespace::Values, &path.segments())
        {
            let ty = Inferred::Value(Value::IntErrorKind);
            let kind = Kind::Unit(kind.constant());
            return Ok(Some(Expr { ty, kind }));
        }
        if let PathTarget::Inside(NamedItem::Library(library), _) =
            self.types().target(Namespace::Values, path)
            && library == "char"
            && let Some(constant) = constant_of_char(&path.last.name.text)
        {
            let ty = Inferred::Value(Value::Char);
            let kind = Kind::Character(constant);
            return Ok(Some(Expr { ty, kind }));
        }
        Ok(None)
    }

    fn by_path(
        &mut self,
        line: usize,
        path: &syntax::Path,
        fields: &syntax::Fields<syntax::Expr, (syntax::Name, syntax::Expr)>,
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let unsupported = |construct, name: String| {
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        };
        let namespace = match fields {
            syntax::Fields::Named(_) => Namespace::Types,
            syntax::Fields::Unit | syntax::Fields::Tuple(_) => Namespace::Values,
        };
        if let syntax::Fields::Unit = fields
            && let Some(constant) = self.constant(line, path)?
        {
            return Ok(constant);
        }
        if let (syntax::Fields::Unit, Some(called)) =
            (fields, self.unknowns.expected_function(expected))
        {
            return self.item(path, called);
        }
        if let PathTarget::Inside(NamedItem::Library(library), _) =
            self.types().target(namespace, path)
            && let syntax::Fields::Unit = fields
            && library == "ExitCode"
            && let Some(magnitude) = exit_code(&path.last.name.text)
        {
            let code = Expr {
                ty: Inferred::Value(Value::Integer(Integer::U8)),
                kind: Kind::Integer {
                    ty: self.unknowns.integer(Some(Integer::U8)),
                    sign: Sign::Positive,
                    magnitude,
                },
            };
            let ty = Inferred::Value(Value::ExitCode);
            let kind = Kind::ExitCode(Box::new(code));
            return Ok(Expr { ty, kind });
        }
        if let PathTarget::Inside(item, of) = self.types().target(namespace, path)
            && let syntax::Fields::Tuple(arguments) = fields
            && path.last.arguments.is_empty()
        {
            let last = path.last.name.text.as_str();
            match (&item, last, arguments.as_slice()) {
                (NamedItem::Defined(id), "from", [argument])
                    if self.items.conversions.contains_key(id) =>
                {
                    let argument = self.expr(argument, None)?;
                    let construct = "type of the argument of";
                    let refused = (construct, "from");
                    let Some(name) = self.conversion(line, *id, argument.ty, refused) else {
                        return unsupported(construct, "from".to_string());
                    };
                    let ty = <Type>::Defined(*id, Vec::new());
                    let ty = self.unknowns.declared(line, &ty, Within::Function);
                    let callee = Callee::Function(Invoked::Plain(name));
                    let arguments = vec![argument];
                    let kind = Kind::Call(Call { callee, arguments });
                    return Ok(Expr { ty, kind });
                }
                (NamedItem::Library(library), "new", [inside]) if library == "Box" => {
                    let written = self.written((&item, &of.name), &of.arguments)?;
                    return self.new_box((line, inside), written, expected);
                }
                (NamedItem::Defined(id), "default", [])
                    if self.items.declarations[id.0].has(LibraryTrait::Default) =>
                {
                    let written = self.written((&item, &of.name), &of.arguments)?;
                    let slots = self.instance(line, *id, written);
                    let ty = Inferred::Value(Value::Defined(*id, slots));
                    return Ok(self.default(line, ty));
                }
                (NamedItem::Library(library), "default", [])
                    if library == "Default" && of.arguments.is_empty() =>
                {
                    let ty = expected.unwrap_or_else(|| {
                        let of = SlotOf::BuiltIn("Default");
                        let ty = self.unknowns.slot(Origin { line, of }, None);
                        Inferred::Value(Value::Open(ty))
                    });
                    return Ok(self.default(line, ty));
                }
                (NamedItem::Library(library), "new" | "default", []) if library == "Vec" => {
                    let written = self.written((&item, &of.name), &of.arguments)?;
                    let element = self.unknowns.vec(line, written.or(expected));
                    let ty = Inferred::Value(Value::Vec(element));
                    let kind = Kind::List(Vec::new());
                    return Ok(Expr { ty, kind });
                }
                (NamedItem::Library(library), "with_capacity", [capacity]) if library == "Vec" => {
                    let written = self.written((&item, &of.name), &of.arguments)?;
                    let element = self.unknowns.vec(line, written.or(expected));
                    let ty = Inferred::Value(Value::Vec(element));
                    let capacity = self.typed(capacity, Inferred::Value(Value::USIZE))?;
                    self.reserved.push((line, ty));
                    let kind = Kind::Reserved(Box::new(capacity));
                    return Ok(Expr { ty, kind });
                }
                (NamedItem::Library(library), "new" | "default", []) if library == "HashMap" => {
                    let written = self.written((&item, &of.name), &of.arguments)?;
                    let (key, value) = self.unknowns.hash_map(line, written.or(expected));
                    let ty = Inferred::Value(Value::HashMap(key, value));
                    let kind = Kind::EmptyMap;
                    return Ok(Expr { ty, kind });
                }
                (NamedItem::Library(library), "new" | "default", []) if library == "HashSet" => {
                    let written = self.written((&item, &of.name), &of.arguments)?;
                    let member = self.unknowns.hash_set(line, written.or(expected));
                    let ty = Inferred::Value(Value::HashSet(member));
                    let kind = Kind::EmptyMap;
                    return Ok(Expr { ty, kind });
                }
                (NamedItem::Library(library), "new", []) if library == "String" => {
                    let ty = Inferred::Value(Value::String);
                    let kind = Kind::Text(String::new());
                    return Ok(Expr { ty, kind });
                }
                (NamedItem::Library(_), "default", [])
                    if let Some(ty) = type_of_item::<WrittenParameter>(
                        self.types(),
                        &item,
                        &of.name,
                        &of.arguments,
                    )? =>
                {
                    let ty = self.unknowns.declared(line, &ty, Within::Function);
                    return Ok(self.default(line, ty));
                }
                (NamedItem::Library(_), name, [receiver, arguments @ ..])
                    if let Some(declared) = Declared::named(name)
                        && let Some(Type::Integer(integer)) = type_of_item::<WrittenParameter>(
                            self.types(),
                            &item,
                            &of.name,
                            &of.arguments,
                        )? =>
                {
                    let of = self.unknowns.integer(Some(integer));
                    let itself = Inferred::Value(Value::OpenInteger(of));
                    let receiver = self.typed(receiver, itself)?;
                    let method = (declared, &path.last.name);
                    return self.method_of_integer(method, (receiver, of), arguments);
                }
                (NamedItem::Library(library), _, arguments)
                    if let Some(of) = float(library)
                        && let Some(called) =
                            self.float_by_path(of, &path.last.name, arguments)? =>
                {
                    return Ok(called);
                }
                (NamedItem::Library(library), _, arguments)
                    if let Some(of) = CharOrByte::named(library)
                        && let Some(called) =
                            self.char_by_path(of, &path.last.name, arguments)? =>
                {
                    return Ok(called);
                }
                (NamedItem::Library(library), "from", [character])
                    if let Some(integer) = match library.as_str() {
                        "u32" => Some(Integer::U32),
                        "u64" => Some(Integer::U64),
                        _ => None,
                    } =>
                {
                    let character = self.expr(character, None)?;
                    let Inferred::Value(Value::Char) = self.unknowns.found(character.ty) else {
                        return unsupported("path", path.to_string());
                    };
                    let ty = Inferred::Value(Value::Integer(integer));
                    let kind = Kind::Cast(Box::new(character));
                    return Ok(Expr { ty, kind });
                }
                (NamedItem::Library(library), "from", [code]) if library == "ExitCode" => {
                    let code = self.typed(code, Inferred::Value(Value::Integer(Integer::U8)))?;
                    let ty = Inferred::Value(Value::ExitCode);
                    let kind = Kind::ExitCode(Box::new(code));
                    return Ok(Expr { ty, kind });
                }
                (NamedItem::Library(library), "from", [text]) if library == "String" => {
                    let receiver = Box::new(self.expr(text, None)?);
                    let (_, Value::Str | Value::String) = self.unknowns.behind(receiver.ty) else {
                        return unsupported("type of the argument of", "from".to_string());
                    };
                    let ty = Inferred::Value(Value::String);
                    let method = Reading::Alone(reading::Alone::OfText(Alone::Itself));
                    let kind = Kind::Read { receiver, method };
                    return Ok(Expr { ty, kind });
                }
                _ => {}
            }
        }
        if let (PathTarget::Item(NamedItem::Defined(id)), syntax::Fields::Unit) =
            (self.types().target(namespace, path), fields)
            && let (_, definition) = self.types.definitions[id.0]
            && let syntax::Content::Struct(syntax::Fields::Tuple(_)) = definition.content
        {
            return unsupported("function as a value", path.to_string());
        }
        let Some((ty, variant)) = self.built(line, (namespace, path), expected)? else {
            let construct = match (&path.of, fields) {
                (Some(_), _) => "path",
                (None, syntax::Fields::Unit) => "function as a value",
                (None, syntax::Fields::Tuple(_)) => "function",
                (None, syntax::Fields::Named(_)) => "struct",
            };
            return unsupported(construct, path.to_string());
        };
        let kind = match variant {
            OpenVariant::Unit(name) => {
                self.given(line, path, &[], fields)?;
                Kind::Unit(name)
            }
            OpenVariant::Struct(name, declared) | OpenVariant::WithFields(name, declared) => {
                let fields = self.given(line, path, &declared, fields)?;
                Kind::Struct { name, fields }
            }
            OpenVariant::Constructed(constructed) => {
                let values = match fields {
                    syntax::Fields::Unit => &[][..],
                    syntax::Fields::Tuple(values) => values,
                    syntax::Fields::Named(values) => match values.first() {
                        None => &[],
                        Some((name, _)) => {
                            let line = name.line;
                            let construct = "field";
                            let name = name.text.clone();
                            let reason = Reason::Meaning { construct, name };
                            return Err(Error { line, reason });
                        }
                    },
                };
                self.construction(line, constructed, values)?
            }
        };
        let ty = Inferred::Value(ty);
        Ok(Expr { ty, kind })
    }

    fn new_box(
        &mut self,
        (line, source): (usize, &syntax::Expr),
        written: Option<Inferred>,
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let expected = expected.map(|ty| self.unknowns.found(ty));
        let slot = match written.or(expected) {
            Some(Inferred::Value(Value::Box(inside))) => inside,
            _ => self.unknowns.slot(
                Origin {
                    line,
                    of: SlotOf::BuiltIn("Box"),
                },
                None,
            ),
        };
        let inside = Inferred::Value(Value::Open(slot));
        let ty = Inferred::Value(Value::Box(slot));
        let Inferred::Value(Value::Object(object)) = self.unknowns.found(inside) else {
            let kind = Kind::Boxed(Box::new(self.typed(source, inside)?));
            return Ok(Expr { ty, kind });
        };
        let value = self.expr(source, Some(inside))?;
        if let (0, found @ Value::Open(_)) = self.unknowns.behind(value.ty) {
            return Ok(self.as_object(source.line, (value, found), (ty, object)));
        }
        self.coerce(source.line, value.ty, inside)?;
        Ok(Expr { ty, ..value })
    }

    fn updated(
        &mut self,
        line: usize,
        path: &syntax::Path,
        fields: &[(syntax::Name, syntax::Expr)],
        base: &syntax::Expr,
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let built = self.built(line, (Namespace::Types, path), expected)?;
        let Some((ty, OpenVariant::Struct(name, declared))) = built else {
            let construct = "struct";
            let name = path.to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        };
        let Given { values, left } = self.fields(&declared, fields)?;
        let ty = Inferred::Value(ty);
        let base = Base::from(self.typed(base, ty)?);
        let kept = left.into_iter().map(|field| field.stored.clone());
        let kind = Kind::Update {
            name,
            fields: values,
            kept: kept.collect(),
            base,
        };
        Ok(Expr { ty, kind })
    }

    fn tuple(
        &mut self,
        line: usize,
        sources: &AtLeastOne<syntax::Expr>,
        expected: Option<Inferred>,
        as_type: fn(&mut Self, &syntax::Expr, Inferred) -> Result<OpenExpr, Error>,
    ) -> Result<OpenExpr, Error> {
        let expected = expected.and_then(|ty| match self.unknowns.found(ty) {
            Inferred::Value(Value::Tuple(slots))
                if slots.types().more.len() == sources.more.len() =>
            {
                Some(slots)
            }
            _ => None,
        });
        let mut types = expected.into_iter().flat_map(TupleSlots::types);
        let parts = sources.borrowed().map(|source| match types.next() {
            Some(ty) => as_type(self, source, ty),
            None => self.expr(source, None),
        });
        let parts = parts.transposed()?;
        let types = match expected {
            Some(slots) => slots.types(),
            None => parts.borrowed().map(|part| part.ty),
        };
        let slots = self.unknowns.tuple(line, types.map(Some));
        let kind = Kind::Tuple(Box::new(parts));
        let ty = Inferred::Value(Value::Tuple(slots));
        Ok(Expr { ty, kind })
    }

    fn as_written(
        &mut self,
        source: &syntax::Expr,
        expected: Option<Inferred>,
    ) -> Result<OpenExpr, Error> {
        let line = source.line;
        let unsupported = |construct, name: &str| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        };
        let mistyped = || {
            let reason = Reason::Types;
            Err(Error { line, reason })
        };
        let bool = Inferred::Value(Value::Bool);
        match &source.kind {
            syntax::Kind::Bool(value) => Ok(Expr {
                ty: bool,
                kind: Kind::Bool(*value),
            }),
            syntax::Kind::Integer { magnitude, suffix } => {
                let magnitude = *magnitude;
                let suffix = match suffix {
                    None => None,
                    Some(suffix) => match integer(suffix) {
                        Some(integer) => Some(integer),
                        None => return unsupported("type", suffix),
                    },
                };
                let ty = self.unknowns.integer(suffix);
                let sign = Sign::Positive;
                Ok(Expr {
                    ty: Inferred::Value(Value::OpenInteger(ty)),
                    kind: Kind::Integer {
                        ty,
                        sign,
                        magnitude,
                    },
                })
            }
            syntax::Kind::Float { value, suffix } => Ok(Expr {
                ty: Inferred::Value(self.open_float(line, suffix.as_ref())?),
                kind: Kind::Float(value.clone()),
            }),
            syntax::Kind::Character(value) => Ok(Expr {
                ty: Inferred::Value(Value::Char),
                kind: Kind::Character(*value),
            }),
            syntax::Kind::Byte(value) => Ok(Expr {
                ty: Inferred::Value(Value::Integer(Integer::U8)),
                kind: Kind::Byte(*value),
            }),
            syntax::Kind::Text(value) => Ok(Expr {
                ty: self.unknowns.reference(line, Inferred::Value(Value::Str)),
                kind: Kind::Text(value.clone()),
            }),
            syntax::Kind::Tuple(sources) => self.tuple(line, sources, expected, Self::typed),
            syntax::Kind::Local(name) => {
                let Some(id) = self.local(name) else {
                    return match self.types().named(Namespace::Values, &[name]) {
                        NamedItem::Module(_) => unsupported("name", name),
                        NamedItem::Library(library) if Constructor::new(&library).is_none() => {
                            unsupported("name", name)
                        }
                        _ => {
                            let text = name.clone();
                            let path = syntax::Path::from(syntax::Name { line, text });
                            self.by_path(line, &path, &syntax::Fields::Unit, expected)
                        }
                    };
                };
                self.value_of_local((line, name), id, expected)
            }
            syntax::Kind::Borrow(operand)
                if let syntax::Kind::Part { receiver, extent } = &operand.kind =>
            {
                let Expr { ty, kind } = self.part(line, receiver, extent)?;
                let ty = self.unknowns.reference(line, ty);
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Borrow(operand) => {
                let function = self.unknowns.expected_function(expected);
                let expected = match expected.map(|ty| self.unknowns.found(ty)) {
                    Some(Inferred::Reference(to)) => self.unknowns.sized(to),
                    _ => None,
                };
                let operand = match &operand.kind {
                    syntax::Kind::Dereference(inside) => {
                        let inside = self.unsettled(inside, None)?;
                        if let Some((_, to)) = self.unsized_in(inside.expr().ty) {
                            let ty = self.unknowns.reference(line, to);
                            let kind = inside.itself().kind;
                            return Ok(Expr { ty, kind });
                        }
                        let line = operand.line;
                        let operand = self.dereferenced(line, inside)?;
                        self.as_expected(line, operand, expected)?
                    }
                    _ => match function {
                        Some(function) => self.value_or_function(operand, function)?,
                        None => self.expr(operand, expected)?,
                    },
                };
                if let Inferred::Value(Value::Slice(_) | Value::Str) =
                    self.unknowns.found(operand.ty)
                {
                    let Expr { ty, kind } = operand;
                    let ty = self.unknowns.reference(line, ty);
                    return Ok(Expr { ty, kind });
                }
                self.lends(&operand);
                self.asked(Postponed::Borrow {
                    line,
                    operand: operand.ty,
                })?;
                Ok(Expr {
                    ty: self.unknowns.reference(line, operand.ty),
                    kind: Kind::Borrow(Box::new(operand)),
                })
            }
            syntax::Kind::MutableBorrow(operand) => {
                let operand = match &operand.kind {
                    syntax::Kind::Dereference(inside) => {
                        let inside = self.unsettled(inside, None)?;
                        match self.unsized_in(inside.expr().ty) {
                            Some((_, ty)) => {
                                let kind = inside.itself().kind;
                                Expr { ty, kind }
                            }
                            None => self.dereferenced(operand.line, inside)?,
                        }
                    }
                    _ => self.expr(operand, None)?,
                };
                self.borrow((line, "&mut"), operand)
            }
            syntax::Kind::Dereference(operand) => {
                let operand = self.unsettled(operand, None)?;
                let read = self.dereferenced(line, operand)?;
                self.copied_from_behind(line, read.ty);
                Ok(read)
            }
            syntax::Kind::Not(operand) => {
                let operand = self.expr(operand, None)?;
                match self.unknowns.behind(operand.ty).1 {
                    value @ (Value::Bool | Value::Integer(_) | Value::OpenInteger(_)) => Ok(Expr {
                        ty: Inferred::Value(value),
                        kind: Kind::Not(Box::new(operand)),
                    }),
                    Value::Float(_)
                    | Value::OpenFloat(_)
                    | Value::Char
                    | Value::ExitCode
                    | Value::ParseError(_)
                    | Value::IntErrorKind
                    | Value::Str
                    | Value::String
                    | Value::Defined(..)
                    | Value::Object(_)
                    | Value::Parameter(_)
                    | Value::Box(_)
                    | Value::Option(_)
                    | Value::Result(..)
                    | Value::Vec(_)
                    | Value::Slice(_)
                    | Value::HashMap(..)
                    | Value::HashSet(_)
                    | Value::Unit
                    | Value::Tuple(_)
                    | Value::Function(..)
                    | Value::Iterator(..)
                    | Value::Range(..)
                    | Value::Open(_) => mistyped(),
                }
            }
            syntax::Kind::Negative(operand) => {
                let operand = self.expr(operand, None)?;
                let (_, value) = self.unknowns.behind(operand.ty);
                match value {
                    Value::Integer(_)
                    | Value::OpenInteger(_)
                    | Value::Float(_)
                    | Value::OpenFloat(_) => {}
                    Value::Parameter(id) if self.ability(id) == Ability::Calculated => {}
                    _ => return mistyped(),
                }
                let kind = match operand.kind {
                    Kind::Integer {
                        ty,
                        sign: Sign::Positive,
                        magnitude,
                    } => Kind::Integer {
                        ty,
                        sign: Sign::Negative,
                        magnitude,
                    },
                    Kind::Float(value) => match value.below_zero() {
                        Some(below) => Kind::Float(below),
                        None => {
                            let kind = Kind::Float(value);
                            let ty = operand.ty;
                            Kind::Negative(Box::new(Expr { ty, kind }))
                        }
                    },
                    _ => Kind::Negative(Box::new(operand)),
                };
                let ty = Inferred::Value(value);
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Cast { operand, target } => {
                let operand = self.expr(operand, None)?;
                let ty = self.written_type(target)?;
                let literal = literal(&operand).map(|ty| self.unknowns.found(ty));
                if let (Some(Inferred::Value(literal)), Inferred::Value(target)) = (literal, ty) {
                    let known = match (literal, target) {
                        (Value::OpenInteger(_), Value::Integer(_))
                        | (Value::OpenFloat(_), Value::Float(_)) => target,
                        (Value::OpenInteger(_), Value::Char) => Value::Integer(Integer::U8),
                        _ => literal,
                    };
                    self.same(line, Inferred::Value(literal), Inferred::Value(known))?;
                }
                self.casts.push(Cast {
                    line,
                    operand: operand.ty,
                    target: ty,
                });
                let kind = Kind::Cast(Box::new(operand));
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Arithmetic {
                operator,
                left,
                right,
            } => {
                let left = self.expr(left, None)?;
                let (ty, right) =
                    self.calculated(line, symbol(*operator), (*operator, left.ty), right)?;
                let kind = Kind::Arithmetic {
                    operator: *operator,
                    left: Box::new(left),
                    right: Box::new(right),
                };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Binary {
                operator,
                left,
                right,
            } => {
                let (left, right) = match operator {
                    Operator::Logical(_) => {
                        let left = self.typed(left, bool)?;
                        let after = self.flow.point();
                        self.flow.may_go_to(after);
                        let right = self.typed(right, bool)?;
                        self.flow.goes_to(after);
                        (left, right)
                    }
                    Operator::Equality(_) => {
                        self.compared(line, Compared::Equality, left, right)?
                    }
                    Operator::Ordering(_) => {
                        self.compared(line, Compared::Ordering, left, right)?
                    }
                };
                let kind = Kind::Binary {
                    operator: *operator,
                    left: Box::new(left),
                    right: Box::new(right),
                };
                Ok(Expr { ty: bool, kind })
            }
            syntax::Kind::Range(extent) => self.range_value(line, extent),
            syntax::Kind::Path { path, fields }
                if self.called_local(path, fields).is_none()
                    && self.called_function(path, fields).is_none() =>
            {
                self.by_path(line, path, fields, expected)
            }
            syntax::Kind::Update { path, fields, base } => {
                self.updated(line, path, fields, base, expected)
            }
            syntax::Kind::Macro(syntax::Macro::Other(name)) => unsupported("macro", name),
            syntax::Kind::Macro(syntax::Macro::Matches { matched, guard }) => {
                self.matches(matched, guard.as_deref())
            }
            syntax::Kind::Macro(syntax::Macro::Format(message)) => Ok(Expr {
                ty: Inferred::Value(Value::String),
                kind: Kind::Formatted(self.message(message)?),
            }),
            syntax::Kind::Macro(syntax::Macro::Vec(elements)) => {
                let element = self.unknowns.vec(line, expected);
                let kind = match elements {
                    syntax::Elements::Listed(elements) => {
                        Kind::List(self.elements(line, element, elements)?)
                    }
                    syntax::Elements::Repeated {
                        value,
                        count: written_count,
                    } => {
                        let ty = Inferred::Value(Value::Open(element));
                        let value = Box::new(self.typed(value, ty)?);
                        let count = Inferred::Value(Value::USIZE);
                        let count = Box::new(self.typed(written_count, count)?);
                        self.obligations.push(Obligation {
                            line,
                            derived: Derived::Clone,
                            ty,
                        });
                        Kind::Repeated { value, count }
                    }
                };
                let ty = Inferred::Value(Value::Vec(element));
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Index { receiver, index } => {
                let written = receiver;
                let receiver = self.unsettled(receiver, None)?;
                let receiver = self.innermost(receiver.itself());
                let (_, value) = self.unknowns.behind(receiver.ty);
                let Value::HashMap(key, value) = value else {
                    return self.at(line, (receiver, value), (written, index));
                };
                let kind = Kind::Lookup {
                    lookup: Lookup::Entry,
                    receiver: Box::new(receiver),
                    sought: Box::new(self.key(index, key)?),
                };
                let ty = Inferred::Value(Value::Open(value));
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Part { receiver, extent } => self.part(line, receiver, extent),
            syntax::Kind::Field { receiver, field } => {
                let receiver = self.unsettled(receiver, None)?;
                let receiver = self.innermost(receiver.itself());
                let construct = match self.unknowns.behind(receiver.ty).1 {
                    Value::Defined(id, slots) => match &self.items.declarations[id.0].inside {
                        Inside::Struct(declared) => {
                            let mut declared = declared.iter();
                            let found = declared.find(|found| found.rust_name == field.text);
                            if let Some(field) = found {
                                let within = Within::Instance(slots);
                                let ty = self.unknowns.declared(line, &field.ty, within);
                                let receiver = Box::new(receiver);
                                let kind = Kind::Field {
                                    receiver,
                                    field: field.stored.clone(),
                                };
                                return Ok(Expr { ty, kind });
                            }
                            "field"
                        }
                        Inside::Units(_) | Inside::Variants(_) => "field of an enum",
                    },
                    Value::Object(_) => "field of a dyn value",
                    Value::Parameter(_) => "field of a type parameter",
                    Value::Bool => "field of a bool",
                    Value::Integer(_) | Value::OpenInteger(_) => "field of an integer",
                    Value::Float(_) | Value::OpenFloat(_) => "field of a float",
                    Value::Char => "field of a char",
                    Value::ExitCode => "field of an ExitCode",
                    Value::ParseError(_) => "field of an error of `parse`",
                    Value::IntErrorKind => "field of an enum",
                    Value::Str | Value::String => "field of a string",
                    Value::Option(_) => "field of an Option",
                    Value::Result(..) => "field of a Result",
                    Value::Vec(_) => "field of a Vec",
                    Value::Slice(_) => "field of a slice",
                    Value::HashMap(..) => "field of a HashMap",
                    Value::HashSet(_) => "field of a HashSet",
                    Value::Unit => "field of a tuple",
                    Value::Function(..) => "field of a closure",
                    Value::Iterator(..) => "field of an iterator",
                    Value::Range(kind, end) => {
                        if let Some(field) = end_of_range(kind, &field.text) {
                            let ty = Inferred::Value(Value::Open(end));
                            return Ok(field_of_library(receiver, field, ty));
                        }
                        "field of a range"
                    }
                    Value::Tuple(parts) => {
                        let found = positions(parts)
                            .into_iter()
                            .find(|part| part.rust_name == field.text);
                        if let Some(OpenField { stored, ty, .. }) = found {
                            let receiver = Box::new(receiver);
                            let field = stored;
                            let kind = Kind::Field { receiver, field };
                            return Ok(Expr { ty, kind });
                        }
                        "field of a tuple"
                    }
                    Value::Box(_) | Value::Open(_) => "field of a value without a known type",
                };
                let name = field.text.clone();
                let reason = Reason::Meaning { construct, name };
                Err(Error {
                    line: field.line,
                    reason,
                })
            }
            syntax::Kind::Try { operand, line } => {
                let operand = Box::new(self.expr(operand, None)?);
                self.flow.may_return();
                let found = self.unknowns.found(operand.ty);
                if let Due::Undecided = self.due {
                    let line = *line;
                    let construct = "operator in a closure without a known result";
                    let name = "?".to_string();
                    let reason = Reason::Meaning { construct, name };
                    return Err(Error { line, reason });
                }
                let result = self.due.value().map(|ty| self.unknowns.found(ty));
                let (inside, failure) = match (found, result) {
                    (
                        Inferred::Value(Value::Option(inside)),
                        Some(Inferred::Value(Value::Option(missing))),
                    ) => {
                        let missing = Inferred::Value(Value::Open(missing));
                        (inside, Failure::None(missing))
                    }
                    (
                        Inferred::Value(Value::Result(value, error)),
                        Some(Inferred::Value(Value::Result(missing, failed))),
                    ) => {
                        let missing = Inferred::Value(Value::Open(missing));
                        let found = Inferred::Value(Value::Open(error));
                        if let Some(ty) = expected
                            && self.unknowns.is_error_of_open_parse(error)
                        {
                            self.same(*line, Inferred::Value(Value::Open(value)), ty)?;
                        }
                        let into = self.unknowns.found(Inferred::Value(Value::Open(failed)));
                        let by = match into {
                            Inferred::Value(Value::Defined(into, _)) => {
                                let refused = ("conversion of the error by", "?");
                                self.conversion(*line, into, found, refused)
                            }
                            _ => None,
                        };
                        match by {
                            Some(by) => (value, Failure::Converted { missing, by }),
                            None => {
                                self.same_error(*line, error, failed)?;
                                (value, Failure::Err(missing))
                            }
                        }
                    }
                    _ => {
                        let line = *line;
                        let reason = Reason::Types;
                        return Err(Error { line, reason });
                    }
                };
                let ty = Inferred::Value(Value::Open(inside));
                let kind = Kind::Try { operand, failure };
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Closure(closure) => {
                let expected = self.unknowns.expected_function(expected);
                let (ty, closure) = self.closure(line, closure, expected)?;
                let kind = Kind::Closure(closure);
                Ok(Expr { ty, kind })
            }
            syntax::Kind::Unit
            | syntax::Kind::Path { .. }
            | syntax::Kind::Macro(syntax::Macro::Print { .. } | syntax::Macro::Panic(_))
            | syntax::Kind::If { .. }
            | syntax::Kind::Match { .. }
            | syntax::Kind::Method { .. }
            | syntax::Kind::Block(_)
            | syntax::Kind::Return(_)
            | syntax::Kind::Assign { .. }
            | syntax::Kind::Calculate { .. }
            | syntax::Kind::Loop { .. }
            | syntax::Kind::Break { .. }
            | syntax::Kind::Continue { .. }
            | syntax::Kind::Call { .. } => {
                let evaluated = self.evaluated(source, expected)?;
                self.value_of(line, evaluated)
            }
        }
    }

    fn value_of(&self, line: usize, evaluated: Evaluated) -> Result<OpenExpr, Error> {
        let Evaluated { statements, end } = evaluated;
        match end {
            End::Value(value) => Ok(after(statements, value)),
            End::Unit => {
                let evaluated = Evaluated { statements, end }.in_block();
                Ok(Expr {
                    ty: Inferred::UNIT,
                    kind: Kind::Done(evaluated.statements),
                })
            }
            End::Never(_) => {
                let construct = "value of type";
                let name = "!".to_string();
                let reason = Reason::Meaning { construct, name };
                Err(Error { line, reason })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::hash::{BuildHasher, RandomState};

    use super::*;
    use crate::parse::parse;
    use crate::primitive::Integer;
    use crate::program::{Let, TypeId};
    use crate::resolve::resolve;
    use crate::sources::{Refusal, load};
    use std::path::Path;

    #[test]
    fn when_resolve_with_items_of_modules_then_returns_the_same_as_with_their_whole_path() {
        let items = "mod a { pub fn g(a: u8) -> u8 { a } pub struct S { pub b: u8 }
            pub enum E { A, B(u8), C { d: u8 } } } use a::E; use a::E::*;
            use a::S; use a::{g, g as h};";
        let cases = [
            ("g(1);", "a::g(1);"),
            ("h(1);", "a::g(1);"),
            ("S { b: 1 };", "a::S { b: 1 };"),
            ("A;", "a::E::A;"),
            ("B(1);", "a::E::B(1);"),
            ("C { d: 1 };", "a::E::C { d: 1 };"),
            (
                "match e { A => 1, B(b) => b, C { d } => d };",
                "match e { a::E::A => 1, a::E::B(b) => b, crate::a::E::C { d } => d };",
            ),
            ("match n { g => g };", "match n { h => h };"),
        ];
        for (short, whole) in cases {
            let [short, whole] = [short, whole].map(|body| {
                let source = format!("{items} fn f(e: E, n: u8) {{ {body} }}");
                let file = Path::new("a.rs");
                let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
                let program = resolve(&modules).unwrap();
                program.functions.into_iter().next_back().unwrap().body
            });
            assert_eq!(short, whole);
        }
    }

    #[test]
    fn when_resolve_with_path_that_makes_no_value_then_returns_it() {
        let cases = [
            ("a::g;", "path", "a::g"),
            ("a::h();", "path", "a::h"),
            ("a::<u8>::g();", "type", "a"),
            ("E {};", "struct", "E"),
            ("a::T {};", "path", "a::T"),
            ("a;", "name", "a"),
            ("S;", "function as a value", "S"),
            ("a::U;", "function as a value", "a::U"),
            ("T { ..1 };", "struct", "T"),
            ("a::V { ..1 };", "struct", "a::V"),
            ("match 1 { a::g => 1 };", "path", "a::g"),
            ("match 1 { a::g::h => 1 };", "path", "a::g::h"),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "enum E {{ A }} struct S(u8); mod a {{ pub struct U(); pub fn g() {{}} fn h() {{}} trait T {{}} }} fn f() {{\n{body} }}"
            );
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct,
                    name: name.to_string(),
                },
            };
            let file = Path::new("a.rs");
            let (_, modules) = load::<Refusal>(file, &source, &|_| Ok(None)).unwrap();
            assert_eq!(resolve(&modules), Err(expected), "{body}");
        }
    }

    #[test]
    fn when_common_with_two_references_then_returns_the_type_both_become_in_either_order() {
        let mut unknowns = Unknowns::default();
        let line = RandomState::new().hash_one("line") as usize;
        let id = TypeId(RandomState::new().hash_one(0) as usize);
        let slots = unknowns.instance(line, Of::Type(id), &[]);
        let others = [Value::Integer(Integer::U8), Value::Defined(id, slots)];
        let others = others.map(|other| {
            let one = unknowns.reference(line, Inferred::Value(other));
            (one, unknowns.reference(line, one), one)
        });
        let [text, string] =
            [Value::Str, Value::String].map(|to| unknowns.reference(line, Inferred::Value(to)));
        let two_to_text = unknowns.reference(line, text);
        let two_to_string = unknowns.reference(line, string);
        let cases = [
            (text, two_to_text, text),
            (text, string, text),
            (text, two_to_string, text),
            (two_to_text, string, text),
            (two_to_text, two_to_string, text),
            (string, two_to_string, string),
            (two_to_text, two_to_text, two_to_text),
            (two_to_string, two_to_string, two_to_string),
        ];
        for (first, second, expected) in cases.into_iter().chain(others) {
            for (first, second) in [(first, second), (second, first)] {
                let found = common(&unknowns, first, second);
                assert_eq!(found, expected, "{first:?} {second:?}");
            }
        }
    }

    #[test]
    fn when_resolve_with_branches_of_mixed_references_then_returns_program() {
        let cases = [
            ("bool", "g(IF b1 ELSE b2)"),
            ("bool", "let c = IF b1 ELSE b2; g(c)"),
            ("bool", "IF b1 ELSE b2.is_empty()"),
            ("bool", "IF b1 ELSE b2 == a1"),
            ("&str", "IF b1 ELSE b2"),
            ("&str", "IF a2 ELSE b1"),
            ("&str", "IF a2 ELSE b2"),
            ("bool", "let c: &str = IF a2 ELSE b1; true"),
            ("bool", "h(IF a2 ELSE b2)"),
            ("&str", "let c = IF a1 ELSE a2; c"),
            ("&str", "let c = IF a1 ELSE b1; c"),
            ("&str", "let c = IF a1 ELSE b2; c"),
            ("&S", "let c = IF s1 ELSE s2; c"),
            ("bool", "let c = IF s1 ELSE s2; *c == *s1"),
        ];
        for (result, body) in cases {
            let (start, rest) = body.split_once("IF ").unwrap();
            let (first, rest) = rest.split_once(" ELSE ").unwrap();
            let (second, end) = rest.split_at(2);
            for (first, second) in [(first, second), (second, first)] {
                let branches = [
                    format!("(if d {{ {first} }} else {{ {second} }})"),
                    format!("(match d {{ true => {first}, false => {second} }})"),
                    format!("(match d {{ true => {first}, _ => {{ let e = 1u8; {second} }} }})"),
                ];
                for value in branches {
                    let source = format!(
                        "#[derive(PartialEq)] struct S {{ x: u8 }}
                        enum E {{ E(&'static str, String, &'static String, S, &'static S) }}
                        fn g(a: &String) -> bool {{ true }} fn h(a: &str) -> bool {{ true }}
                        fn f(d: bool, e: &E) -> {result} {{
                            match e {{ E::E(a2, b1, b2, s1, s2) => {{
                                let a1 = *a2;
                                {start}{value}{end}
                            }} }}
                        }}"
                    );
                    let program = resolve(&parse(0, &source).unwrap().items.into());
                    assert!(program.is_ok(), "{start}{value}{end}: {program:?}");
                }
            }
        }
    }

    #[test]
    fn when_by_path_with_functions_of_string_then_returns_a_string() {
        let cases = [
            ("String::new()", "&str", false),
            ("String::new()", "String", true),
            ("String::from(\"a\")", "String", true),
            ("String::from(a)", "String", true),
            ("String::from(b)", "String", true),
            ("String::from(c)", "String", true),
            ("String::from(c)", "&str", false),
        ];
        for (value, ty, is_resolved) in cases {
            let source = format!("fn f(a: &str, b: &String, c: String) -> {ty} {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_resolved, "{value} as {ty}: {program:?}");
        }
    }

    #[test]
    fn when_by_path_with_own_type_named_string_then_returns_the_call_of_its_function() {
        let source = "struct String { a: u8 } impl String { fn new() -> String { String { a: 1 } } } fn f() -> String { String::new() }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let value = program.functions[1].body.value.as_ref().unwrap();
        assert_eq!(value.ty, Type::Defined(TypeId(0), vec![]));
    }

    #[test]
    fn when_by_path_with_text_of_another_type_then_returns_the_function_with_its_line() {
        for argument in ["a", "true", "None"] {
            let source = format!("fn f(a: u8) -> String {{\nString::from(\n{argument}) }}");
            let construct = "type of the argument of";
            let name = "from".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{argument}"
            );
        }
    }

    #[test]
    fn when_conversion_with_argument_then_returns_the_function_rust_chooses() {
        let cases = [
            ("E::from(a)", "EFromU8"),
            ("E::from(1)", "EFromI32"),
            ("E::from(1u8)", "EFromU8"),
            ("E::from(\"\")", "EFromStr"),
            ("E::from(\"\".to_string())", "EFromString"),
            ("E::from(Some(1))", "EFromOptionU8"),
            ("E::from(None)", "EFromOptionU8"),
            ("E::from(vec![1])", "EFromVecU8"),
            ("E::from(w)", "EFromSliceU8"),
            ("E::from(&s)", "EFromS"),
            ("E::from(true)", "EFromBool"),
            ("E::from(r)", "EFromResultU8Bool"),
            ("E::from(m)", "EFromHashMapU8Bool"),
            ("E::from(o)", "EFromT"),
            ("a.into()", "EFromU8"),
            ("2.into()", "EFromI32"),
            ("E::from('b')", "EFromChar"),
            ("E::from(1.5f32)", "EFromF32"),
            ("E::from((1, true))", "EFromTupleU8Bool"),
            ("E::from((1, 2))", "EFromTupleU8U8"),
            ("E::from((1,))", "EFromTupleU8"),
            ("1.5.into()", "EFromF64"),
            ("{ if true { return a.into(); } E::A }", "EFromU8"),
        ];
        for (body, name) in cases {
            let source = format!(
                "use std::collections::HashMap; enum E {{ A }} struct S {{}} trait T {{}}
                fn f(a: u8, s: S, w: &[u8], r: Result<u8, bool>, m: HashMap<u8, bool>, o: &dyn T) -> E {{ {body} }}
                impl From<u8> for E {{ fn from(a: u8) -> E {{ E::A }} }}
                impl From<i32> for E {{ fn from(a: i32) -> Self {{ E::A }} }}
                impl From<char> for E {{ fn from(a: char) -> Self {{ E::A }} }}
                impl From<f32> for E {{ fn from(a: f32) -> Self {{ E::A }} }}
                impl From<f64> for E {{ fn from(a: f64) -> Self {{ E::A }} }}
                impl From<(u8, bool)> for E {{ fn from(a: (u8, bool)) -> Self {{ E::A }} }}
                impl From<(u8, u8)> for E {{ fn from(a: (u8, u8)) -> Self {{ E::A }} }}
                impl From<(u8,)> for E {{ fn from(a: (u8,)) -> Self {{ E::A }} }}
                impl From<&str> for E {{ fn from(a: &str) -> Self {{ E::A }} }}
                impl From<String> for E {{ fn from(a: String) -> Self {{ E::A }} }}
                impl From<Option<u8>> for E {{ fn from(a: Option<u8>) -> Self {{ E::A }} }}
                impl From<Vec<u8>> for E {{ fn from(a: Vec<u8>) -> Self {{ E::A }} }}
                impl From<&[u8]> for E {{ fn from(a: &[u8]) -> Self {{ E::A }} }}
                impl From<&S> for E {{ fn from(a: &S) -> Self {{ E::A }} }}
                impl From<bool> for E {{ fn from(a: bool) -> Self {{ E::A }} }}
                impl From<Result<u8, bool>> for E {{ fn from(a: Result<u8, bool>) -> Self {{ E::A }} }}
                impl From<HashMap<u8, bool>> for E {{ fn from(a: HashMap<u8, bool>) -> Self {{ E::A }} }}
                impl From<&dyn T> for E {{ fn from(a: &dyn T) -> Self {{ E::A }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let body = &program.functions.last().unwrap().body;
            let body = format!("{body:?}");
            let expected = format!("Function(Plain(ExportedName({name:?})))");
            assert!(body.contains(&expected), "{body}");
        }
    }

    #[test]
    fn when_conversion_with_question_mark_then_returns_it_only_for_another_error() {
        let cases = [
            ("u8", Some("EFromU8")),
            ("bool", Some("EFromBool")),
            ("E", None),
        ];
        for (error, by) in cases {
            let source = format!(
                "enum E {{ A }} impl From<u8> for E {{ fn from(a: u8) -> E {{ E::A }} }}
                impl From<bool> for E {{ fn from(a: bool) -> E {{ E::A }} }}
                fn f(a: Result<u8, {error}>) -> Result<bool, E> {{ let b = a?; Ok(true) }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = match by {
                None => Failure::Err(Type::Bool),
                Some(by) => Failure::Converted {
                    missing: Type::Bool,
                    by: ExportedName::from(by),
                },
            };
            let statement = &program.functions[2].body.statements[0];
            let is_expected = matches!(
                statement,
                Statement::Let(Let {
                    init: Some(Expr {
                        kind: Kind::Try { failure, .. },
                        ..
                    }),
                    ..
                }) if *failure == expected
            );
            assert!(is_expected, "{error}: {statement:?}");
        }
    }

    #[test]
    fn when_conversion_with_unsupported_form_then_returns_it_with_its_line() {
        let cases = [
            ("E::from(\nNone)", "type of the argument of", "from"),
            ("let e = \na.into(); e", "method of an integer", "into"),
            (
                "let e: S = \na.into(); E::A",
                "method of an integer",
                "into",
            ),
            ("E::from(\ntrue)", "type of the argument of", "from"),
            ("\nE::from(a, a)", "path", "E::from"),
            ("\nS::from(a)", "path", "S::from"),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "enum E {{ A }} struct S {{}} impl From<u8> for E {{ fn from(a: u8) -> E {{ E::A }} }} impl From<Option<u8>> for E {{ fn from(a: Option<u8>) -> E {{ E::A }} }} impl From<Option<bool>> for E {{ fn from(a: Option<bool>) -> E {{ E::A }} }} fn f(a: u8) -> E {{ {body} }}"
            );
            let line = match construct == "type of the argument of" {
                true => 1,
                false => 2,
            };
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{body}"
            );
        }
    }

    #[test]
    fn when_conversion_with_integer_set_later_then_returns_program_only_for_the_type_assumed() {
        let from = ("type of the argument of", "from");
        let into = ("conversion by", "into");
        let question_mark = ("conversion of the error by", "?");
        let cases = [
            ("let b = 1; let c =\nE::from(b); let d: i32 = b;", None),
            ("let b = 1; let c =\nE::from(b); let d: u8 = b;", Some(from)),
            ("let b = 1; let c: E =\nb.into(); let d: i32 = b;", None),
            (
                "let b = 1; let c: E =\nb.into(); let d: u8 = b;",
                Some(into),
            ),
            ("let b = 1; let c = Err(b);\nc?; let d: i64 = b;", None),
            (
                "let b = 1; let c = Err(b);\nc?; let d: i32 = b;",
                Some(question_mark),
            ),
            ("let b = 1; let c = Err(b);\nc?;", Some(question_mark)),
            ("let mut c = Ok(a);\nc?; c = Err(1i64);", None),
            ("let mut c = Ok(a);\nc?; c = Err(1);", Some(question_mark)),
        ];
        for (body, refused) in cases {
            let body = body.replace("c?;", "let e: bool = c?;");
            let source = format!(
                "enum E {{ A }} impl From<u8> for E {{ fn from(a: u8) -> E {{ E::A }} }} impl From<i32> for E {{ fn from(a: i32) -> E {{ E::A }} }} fn f(a: bool) -> Result<bool, i64> {{ {body} Ok(a) }}"
            );
            let expected = refused.map(|(construct, name)| {
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_as_expected_with_value_whose_type_a_later_statement_sets_then_returns_if_it_fits() {
        let generic = || Reason::Meaning {
            construct: "dyn of the generic type",
            name: "P".to_string(),
        };
        let values: [(&str, &dyn Fn() -> Option<Reason>); 5] = [
            ("S", &|| None),
            ("E", &|| None),
            ("U", &|| None),
            ("Box<dyn T>", &|| Some(Reason::Types)),
            ("P<u8>", &|| Some(generic())),
        ];
        let bodies = [
            "match b.get(0) { Some(c) => g(\nc), None => {} }",
            "match b.pop() { Some(c) => h(\nBox::new(c)), None => {} }",
            "match b.pop() { Some(c) => g(\n&c), None => {} }",
        ];
        let [fits, types]: [&dyn Fn() -> Option<Reason>; 2] = [&|| None, &|| Some(Reason::Types)];
        let more = [
            (
                "Box<dyn T>",
                "match b.pop() { Some(c) => h(\nc), None => {} }",
                fits,
            ),
            (
                "&dyn T",
                "let v: Vec<&dyn T> = vec![]; for mut d in &v { for c in &b { d = \nc; } }",
                fits,
            ),
            (
                "S",
                "match b.pop() { Some(c) => h(\nBox::new(&c)), None => {} }",
                types,
            ),
        ];
        let cases = values.iter();
        let cases = cases.flat_map(|(ty, refused)| bodies.map(|body| (*ty, body, *refused)));
        for (ty, body, refused) in cases.chain(more) {
            let source = format!(
                "trait T {{ fn m(&self) {{}} }} struct S {{}} impl T for S {{}} enum E {{ A(u8) }} impl T for E {{}}
                struct P<V> {{ a: V }} impl T for P<u8> {{}} fn g(a: &dyn T) {{}} fn h(a: Box<dyn T>) {{}}
                fn f<U: T>(a: {ty}) {{ let mut b = Vec::new(); {body} b.push(a); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            let expected = refused().map(|reason| Error { line: 4, reason });
            assert_eq!(program.err(), expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_vec_where_a_slice_is_expected_then_returns_program_for_a_reference() {
        let cases = [
            ("g(v)", true),
            ("g(&w)", true),
            ("g(s)", true),
            ("g(w)", false),
            ("h(s)", false),
            ("g(if b { v } else { s })", true),
            ("g(if b { s } else { v })", true),
            ("v == s", true),
            ("s == v", true),
            ("s == w", true),
            ("w == s", true),
            ("*v == s", true),
            ("w == v", false),
            ("s == b", false),
        ];
        for (value, is_resolved) in cases {
            let source = format!(
                "fn g(s: &[u8]) -> bool {{ true }} fn h(v: &Vec<u8>) -> bool {{ true }}
                fn f(v: &Vec<u8>, w: Vec<u8>, s: &[u8], b: bool) -> bool {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_resolved, "{value}: {program:?}");
        }
    }

    #[test]
    fn when_resolve_with_index_of_value_without_elements_then_returns_types() {
        for value in ["a", "b", "c"] {
            let source = format!("fn f(a: u8, b: &str, c: Option<u8>) {{\n{value}[0]; }}");
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{value}"
            );
        }
    }

    #[test]
    fn when_calculated_with_a_right_side_lent_again_then_returns_what_it_leads_to() {
        let cases = [
            ("t + m;", "t + &*m;"),
            ("t += m;", "t += &*m;"),
            ("t + b;", "t + &**b;"),
            ("t + if c { m } else { s };", "t + if c { &*m } else { s };"),
            ("t + { m };", "t + { &*m };"),
            ("r | h;", "r | &*h;"),
            ("r - d;", "r - &**d;"),
            (
                "r & if c { h } else { d };",
                "r & if c { &*h } else { &**d };",
            ),
        ];
        for (lent_again, written) in cases {
            let [found, expected] = [lent_again, written].map(|body| {
                let source = format!(
                    "use std::collections::HashSet; fn f(c: bool, mut t: String, s: &str, m: &mut String, b: &Box<String>, r: &HashSet<u8>, h: &mut HashSet<u8>, d: &Box<HashSet<u8>>) {{ {body} }}"
                );
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            });
            assert_eq!(found, expected, "{lent_again}");
        }
    }

    #[test]
    fn when_calculated_with_a_left_side_behind_a_reference_too_many_then_returns_its_line() {
        for statement in ["r +\nb;", "m +\nb;", "for s in &v { s |\nd; }"] {
            let source = format!(
                "use std::collections::HashSet; fn f(r: &String, m: &mut String, b: &Box<String>, v: Vec<&HashSet<u8>>, d: &Box<HashSet<u8>>) {{ {statement} }}"
            );
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{statement}");
        }
    }

    #[test]
    fn when_calculated_with_a_mutable_reference_to_a_call_then_returns_its_line() {
        let cases = [
            ("t +\n&mut text();", "+"),
            ("t +=\n&mut text();", "+="),
            ("t +\n&mut *boxed();", "+"),
            ("t +\n&mut boxed();", "+"),
            ("t + {\n&mut text() };", "+"),
            ("r ^\n&mut set();", "^"),
        ];
        for (body, operator) in cases {
            let source = format!(
                "use std::collections::HashSet; fn text() -> String {{ String::new() }} fn boxed() -> Box<String> {{ Box::new(text()) }} fn set() -> HashSet<u8> {{ HashSet::new() }} fn f(mut t: String, r: &HashSet<u8>) {{ {body} }}"
            );
            let reason = Reason::Meaning {
                construct: "mutable reference to a temporary value on the right of",
                name: operator.to_string(),
            };
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{body}");
        }
    }

    #[test]
    fn when_calculated_with_a_reference_that_is_read_at_once_then_returns_program() {
        for right in ["&text()", "&*&mut text()", "&mut u", "&boxed()"] {
            let source = format!(
                "fn text() -> String {{ String::new() }} fn boxed() -> Box<String> {{ Box::new(text()) }} fn f(t: String, mut u: String) -> String {{ t + {right} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{right}: {program:?}");
        }
    }

    #[test]
    fn when_called_with_a_result_lent_again_then_returns_the_type_of_its_arguments() {
        let cases = [
            ("show(first(&v));", "show(first::<String>(&v));"),
            ("bytes(first(&w));", "bytes(first::<Vec<u8>>(&w));"),
            ("show(part(&mut v));", "show(part::<String>(&mut v));"),
            ("show(value(&h));", "show(value::<String>(&h));"),
            ("show(or(&v, &s));", "show(or::<String>(&v, &s));"),
            (
                "show(made(s, |_| &v[0]));",
                "show(made::<String>(s, |_| &v[0]));",
            ),
            ("show(changed(&mut s));", "show(changed::<String>(&mut s));"),
            ("fill(part(&mut w));", "fill(part::<Vec<u8>>(&mut w));"),
            ("s + first(&v);", "s + first::<String>(&v);"),
            ("s += first(&v);", "s += first::<String>(&v);"),
            ("r | first(&a);", "r | first::<HashSet<u8>>(&a);"),
        ];
        for (inferred, written) in cases {
            let [found, expected] = [inferred, written].map(|body| {
                let source = format!(
                    "use std::collections::HashSet; struct Held<T> {{ inner: T }} fn first<T>(v: &[T]) -> &T {{ &v[0] }} fn changed<T>(t: &mut T) -> &mut T {{ t }} fn part<T>(v: &mut Vec<T>) -> &mut T {{ &mut v[0] }} fn value<T>(h: &Held<T>) -> &T {{ &h.inner }} fn or<'a, T>(v: &'a [T], other: &'a T) -> &'a T {{ if v.len() == 0 {{ other }} else {{ &v[0] }} }} fn made<'a, T>(from: T, make: impl Fn(T) -> &'a T) -> &'a T {{ make(from) }} fn show(s: &str) {{}} fn bytes(b: &[u8]) {{}} fn fill(b: &mut [u8]) {{}} fn f(mut s: String, mut v: Vec<String>, mut w: Vec<Vec<u8>>, h: Held<String>, r: &HashSet<u8>, a: Vec<HashSet<u8>>) {{ {body} }}"
                );
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            });
            assert_eq!(found, expected, "{inferred}");
        }
    }

    #[test]
    fn when_called_with_a_result_that_makes_its_type_unsized_then_returns_its_line() {
        for call in [
            "show(\nsame(&s));",
            "show(\nread(&mut s));",
            "show(\ninside(&b));",
            "show(\nor(&s, &b));",
            "bytes(\nsame(&v));",
            "s +\nsame(&b);",
        ] {
            let source = format!(
                "fn same<T>(t: &T) -> &T {{ t }} fn read<T>(t: &mut T) -> &T {{ t }} fn inside<T>(b: &Box<T>) -> &T {{ b }} fn or<'a, T>(t: &'a T, b: &'a Box<T>) -> &'a T {{ if true {{ t }} else {{ b }} }} fn show(s: &str) {{}} fn bytes(b: &[u8]) {{}} fn f(mut s: String, b: Box<String>, v: Vec<u8>) {{ {call} }}"
            );
            let reason = Reason::Types;
            let expected = Err(Error { line: 2, reason });
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, expected, "{call}");
        }
    }

    #[test]
    fn when_new_box_with_each_type_expected_then_returns_program_only_if_its_value_fits() {
        let cases = [
            ("let b = Box::new(1); let c: u8 = *b;", true),
            ("let b = Box::<u8>::new(1); let c: u8 = *b;", true),
            ("let b: Box<u8> = Box::new(1);", true),
            ("let b: Box<dyn T> = Box::new(s);", true),
            ("let b: Box<dyn T> = Box::<S>::new(s);", true),
            ("let b = Box::new(s); let c: Box<dyn T> = b;", true),
            ("let b: Box<dyn T> = a;", true),
            ("let b: Box<dyn T> = p;", true),
            (
                "let b = |c| { let d = Box::new(c); let e: Box<dyn T> = d; let g: S = c; }; b(s);",
                true,
            ),
            ("let b: Vec<Box<dyn T>> = vec![a, Box::new(s)];", true),
            (
                "let b = |c| { let d = Box::new(c); let e: Box<dyn T> = d; }; b(s);",
                true,
            ),
            ("let b: Box<Box<dyn T>> = Box::new(Box::new(s));", true),
            ("let b = Box::<bool>::new(1);", false),
            ("let b: Box<bool> = Box::new(1);", false),
            ("let b: Box<bool> = Box::<u8>::new(1);", false),
            ("let b: Box<dyn T> = Box::new(1);", false),
            ("let b: Box<dyn T> = s;", false),
            ("let b: Box<dyn T> = Box::<u8>::new(s);", false),
            ("let b: Box<S> = c;", false),
            (
                "let b = |c| { let d = Box::new(c); let e: Box<dyn T> = d; }; b(1);",
                false,
            ),
        ];
        for (body, is_resolved) in cases {
            let source = format!(
                "trait T {{}} struct S; impl T for S {{}} fn f<P: T>(s: S, a: Box<S>, c: Box<dyn T>, p: Box<P>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_resolved, "{body}: {program:?}");
        }
    }
}
