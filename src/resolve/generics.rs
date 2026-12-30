use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::Hash;

use crate::error::{Error, Reason};
use crate::parsed::IntErrorKind;
use crate::primitive::{Ability, Derived};
use crate::program::{
    Constraint, Effect, FunctionId, Held, ParameterId, ParameterName, TooManyParts, TraitId, Type,
    TypeId,
};
use crate::resolve::names::NamedItem;
use crate::resolve::{
    Declaration, Inside, Parameter, Sharing, Types, WrittenMethod, repeated, ty, written_tuple,
};
use crate::syntax;

#[derive(Clone)]
pub(super) struct BoundedParameter {
    pub(super) name: ParameterName,
    pub(super) bounds: BTreeSet<LibraryTrait>,
    pub(super) constraint: Constraint,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum LibraryTrait {
    Calculated,
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    Send,
    Sized,
    Sync,
}

impl LibraryTrait {
    pub(super) fn new(name: &str) -> Option<Self> {
        match name {
            "Clone" => Some(LibraryTrait::Clone),
            "Copy" => Some(LibraryTrait::Copy),
            "Debug" => Some(LibraryTrait::Debug),
            "Default" => Some(LibraryTrait::Default),
            "Eq" => Some(LibraryTrait::Eq),
            "Hash" => Some(LibraryTrait::Hash),
            "Ord" => Some(LibraryTrait::Ord),
            "PartialEq" => Some(LibraryTrait::PartialEq),
            "PartialOrd" => Some(LibraryTrait::PartialOrd),
            "Send" => Some(LibraryTrait::Send),
            "Sized" => Some(LibraryTrait::Sized),
            "Sync" => Some(LibraryTrait::Sync),
            _ => None,
        }
    }

    pub(super) fn derived(self) -> Option<Derived> {
        let mut derived = [Derived::Clone, Derived::Equality, Derived::Debug].into_iter();
        derived.find(|derived| LibraryTrait::from(*derived) == self)
    }

    pub(super) fn method(self) -> Option<&'static str> {
        match self {
            LibraryTrait::Clone => Some("clone"),
            LibraryTrait::Default => Some("default"),
            LibraryTrait::PartialEq => Some("eq"),
            _ => None,
        }
    }

    fn ability(self) -> Ability {
        match self {
            LibraryTrait::Calculated => Ability::Calculated,
            LibraryTrait::Ord | LibraryTrait::PartialOrd => Ability::Ordered,
            LibraryTrait::Hash => Ability::Comparable,
            _ => Ability::Any,
        }
    }

    fn requires(self) -> &'static [LibraryTrait] {
        match self {
            LibraryTrait::Copy => &[LibraryTrait::Clone],
            LibraryTrait::Eq | LibraryTrait::PartialOrd => &[LibraryTrait::PartialEq],
            LibraryTrait::Ord => &[LibraryTrait::Eq, LibraryTrait::PartialOrd],
            _ => &[],
        }
    }

    fn includes(self, other: LibraryTrait) -> bool {
        let mut required = self.requires().iter();
        self == other || required.any(|required| required.includes(other))
    }
}

impl From<Derived> for LibraryTrait {
    fn from(derived: Derived) -> Self {
        match derived {
            Derived::Clone => LibraryTrait::Clone,
            Derived::Equality => LibraryTrait::PartialEq,
            Derived::Debug => LibraryTrait::Debug,
        }
    }
}

impl BoundedParameter {
    pub(super) fn itself(implemented: TraitId) -> Self {
        let parameter = BoundedParameter::from(ParameterName::Named("Self".to_string()));
        parameter.with(Meaning::Trait(implemented))
    }

    pub(super) fn is(&self, bound: LibraryTrait) -> bool {
        self.bounds.iter().any(|written| written.includes(bound))
    }

    fn with(mut self, bound: Meaning) -> Self {
        match bound {
            Meaning::Library(bound) => {
                self.constraint.ability = self.constraint.ability.max(bound.ability());
                self.bounds.extend([bound]);
            }
            Meaning::Trait(bound) => self.constraint.traits.extend([bound]),
        }
        self
    }
}

impl From<ParameterName> for BoundedParameter {
    fn from(name: ParameterName) -> Self {
        BoundedParameter {
            name,
            bounds: BTreeSet::new(),
            constraint: Constraint::default(),
        }
    }
}

enum Meaning {
    Library(LibraryTrait),
    Trait(TraitId),
}

fn meaning(types: Types<'_>, of: &ParameterName, bound: &syntax::Bound) -> Result<Meaning, Error> {
    let syntax::Bound { name, arguments } = bound;
    let unsupported = |construct| {
        let line = name.line;
        let name = name.to_string();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    };
    let item = types.item(name);
    if let (NamedItem::Trait(id), syntax::BoundArguments::Listed(listed)) = (&item, arguments)
        && listed.is_empty()
    {
        let mut methods = types.written_traits[id.0].methods.iter();
        let is_changing =
            |method: &WrittenMethod| method.source.receiver == Some(syntax::Receiver::Changing);
        return match methods.any(is_changing) {
            true => unsupported("bound on a trait with `&mut self`"),
            false => Ok(Meaning::Trait(*id)),
        };
    }
    let NamedItem::Library(library) = item else {
        return unsupported("bound");
    };
    let is_own = |ty: &syntax::Type| match ty {
        syntax::Type::Value(named) => {
            named.arguments.is_empty() && *of == ParameterName::Named(named.name.to_string())
        }
        _ => false,
    };
    let syntax::BoundArguments::Listed(arguments) = arguments else {
        return unsupported("bound");
    };
    match (library.as_str(), arguments.as_slice()) {
        (
            "Add" | "Sub" | "Mul" | "Div" | "Rem" | "Neg",
            [syntax::BoundArgument::Assigned(output, ty)],
        ) if output.text == "Output" && is_own(ty) => {
            Ok(Meaning::Library(LibraryTrait::Calculated))
        }
        ("AddAssign" | "SubAssign" | "MulAssign" | "DivAssign" | "RemAssign", []) => {
            Ok(Meaning::Library(LibraryTrait::Calculated))
        }
        (library, []) => match LibraryTrait::new(library) {
            Some(LibraryTrait::Default) | None => unsupported("bound"),
            Some(bound) => Ok(Meaning::Library(bound)),
        },
        _ => unsupported("bound"),
    }
}

pub(super) type Bounds<'a> = Vec<&'a syntax::Bound>;

pub(super) fn bounds<'a>(
    generics: &[&'a syntax::Generics],
) -> Result<Vec<(&'a str, Bounds<'a>)>, Error> {
    let named = generics.iter().flat_map(|generics| &generics.parameters);
    let conditions = generics.iter().flat_map(|generics| &generics.conditions);
    let known = |condition: &&syntax::Bounded| {
        let mut named = named.clone();
        named.any(|parameter| parameter.name.text == condition.name.text)
    };
    if let Some(syntax::Bounded { name, .. }) = conditions.clone().find(|found| !known(found)) {
        let construct = "condition for";
        let line = name.line;
        let name = name.text.clone();
        let reason = Reason::Meaning { construct, name };
        return Err(Error { line, reason });
    }
    let named = named.clone().map(|declared| {
        let name = declared.name.text.as_str();
        let conditions = conditions.clone();
        let conditions = conditions.filter(|condition| condition.name.text == name);
        let bounds = std::iter::once(declared).chain(conditions);
        let bounds = bounds.flat_map(|bounded| &bounded.bounds);
        (name, bounds.collect())
    });
    Ok(named.collect())
}

pub(super) fn function_type<'a>(
    bounds: &Bounds<'a>,
) -> Option<(&'a syntax::Bound, &'a syntax::FunctionType)> {
    let mut bounds = bounds.iter();
    bounds.find_map(|bound| match &bound.arguments {
        syntax::BoundArguments::Function(written) => Some((*bound, written)),
        syntax::BoundArguments::Listed(_) => None,
    })
}

enum Known {
    Fn,
    OtherFunction,
    WithoutMethods,
    Duplicate,
}

fn known(library: &str) -> Option<Known> {
    match library {
        "Fn" => Some(Known::Fn),
        "FnMut" | "FnOnce" => Some(Known::OtherFunction),
        "Send" | "Sync" | "Sized" => Some(Known::WithoutMethods),
        "Clone" | "Copy" => Some(Known::Duplicate),
        _ => None,
    }
}

pub(super) fn function<P: Parameter>(
    types: Types<'_>,
    bounds: &Bounds<'_>,
) -> Result<Option<Type<P>>, Error> {
    let Some((called, syntax::FunctionType { parameters, result })) = function_type(bounds) else {
        return Ok(None);
    };
    let unsupported = |construct, bound: &syntax::Bound| {
        let line = bound.name.line;
        let name = bound.name.to_string();
        let reason = Reason::Meaning { construct, name };
        Error { line, reason }
    };
    let named = |bound: &syntax::Bound| match types.item(&bound.name) {
        NamedItem::Library(library) => known(&library),
        _ => None,
    };
    let has_fixed_captures = match named(called) {
        Some(Known::Fn) => true,
        Some(Known::OtherFunction) => false,
        _ => return Err(unsupported("bound", called)),
    };
    let mut others = bounds.iter().filter(|bound| !std::ptr::eq(**bound, called));
    let other = others.find(|bound| match named(bound) {
        Some(Known::WithoutMethods) => false,
        Some(Known::Duplicate) => !has_fixed_captures,
        Some(Known::Fn | Known::OtherFunction) | None => true,
    });
    if let Some(other) = other {
        return Err(unsupported("bound", other));
    }
    let inside = |ty: Type<P>| {
        let inside = P::inside(ty);
        inside.map_err(|TooManyParts| unsupported("size of the type inside", called))
    };
    let parameters = parameters.iter().map(|written| inside(ty(types, written)?));
    let parameters = parameters.collect::<Result<_, _>>()?;
    let result = result.as_ref().map(|written| ty(types, written));
    let result = result.transpose()?.filter(|ty| !matches!(ty, Type::Unit));
    let result = result.map(inside).transpose()?;
    let effect = Effect::Nothing;
    Ok(Some(Type::Function {
        parameters,
        result,
        effect,
    }))
}

pub(super) fn parameters(
    types: Types<'_>,
    named: Vec<(&str, Bounds<'_>)>,
    parameters: &[syntax::Parameter],
) -> Result<Vec<BoundedParameter>, Error> {
    let named = named.into_iter();
    let named = named.map(|(name, bounds)| (ParameterName::Named(name.to_string()), bounds));
    let implementors = parameters.iter().filter_map(|parameter| {
        let (syntax::ParameterType::Implementor(bounds)
        | syntax::ParameterType::ReferenceToImplementor(bounds)) = &parameter.ty
        else {
            return None;
        };
        let bounds: Bounds<'_> = bounds.iter().collect();
        if function_type(&bounds).is_some() {
            return None;
        }
        let names = bounds.iter().map(|bound| bound.name.to_string());
        let name = ParameterName::Implementor {
            parameter: parameter.pattern.name()?.to_string(),
            written: format!("impl {}", names.collect::<Vec<_>>().join(" + ")),
        };
        Some((name, bounds))
    });
    let parameters = named.chain(implementors);
    let parameters = parameters.map(|(name, bounds): (_, Bounds<'_>)| {
        let parameter = BoundedParameter::from(name.clone());
        let traits = bounds
            .iter()
            .filter_map(|bound| match types.item(&bound.name) {
                NamedItem::Trait(id) => Some((id, bound.name.line)),
                _ => None,
            });
        let traits: BTreeMap<TraitId, usize> = traits.collect();
        let mut bounds = bounds.into_iter();
        let parameter = bounds.try_fold(parameter, |parameter, bound| {
            Ok(parameter.with(meaning(types, &name, bound)?))
        })?;
        let methods = traits.into_iter().flat_map(|(id, line)| {
            let methods = types.written_traits[id.0].methods.iter();
            methods.map(move |method| (&method.name, line))
        });
        match repeated(methods) {
            None => Ok(parameter),
            Some(repeated) => {
                let construct = "second method of the bounds named in Go";
                Err(repeated.clash(construct, repeated.name.to_string()))
            }
        }
    });
    parameters.collect()
}

pub(super) fn raised(
    mut parameters: Vec<BoundedParameter>,
    compared: impl IntoIterator<Item = ParameterId>,
) -> Vec<BoundedParameter> {
    for id in compared {
        let ability = &mut parameters[id.0].constraint.ability;
        *ability = (*ability).max(Ability::Comparable);
    }
    parameters
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum Keyed {
    Map,
    By(TypeId, ParameterId),
}

pub(super) fn in_keys(ty: &Type) -> Vec<(Keyed, ParameterId)> {
    let inside = ty.inside_of().into_iter().flat_map(in_keys);
    let keys: Vec<(Keyed, &Type)> = match ty {
        ty if let Some(key) = ty.key() => vec![(Keyed::Map, key)],
        Type::Defined(id, arguments) => {
            let arguments = arguments.iter().zip((0..).map(ParameterId));
            let arguments = arguments.map(|(ty, of)| (Keyed::By(*id, of), ty.as_ref()));
            arguments.collect()
        }
        _ => Vec::new(),
    };
    let keys = keys.into_iter().flat_map(|(keyed, ty)| {
        let mentioned = ty.mentioned().into_iter();
        mentioned.map(move |parameter| (keyed.clone(), parameter))
    });
    keys.chain(inside).collect()
}

pub(super) fn compared_in(declarations: &[Declaration<'_>], ty: &Type) -> HashSet<ParameterId> {
    let keys = in_keys(ty).into_iter().filter(|(keyed, _)| match keyed {
        Keyed::Map => true,
        Keyed::By(id, ParameterId(of)) => {
            let constraint = &declarations[id.0].parameters[*of].constraint;
            constraint.ability >= Ability::Comparable
        }
    });
    keys.map(|(_, parameter)| parameter).collect()
}

#[derive(Clone, Copy)]
pub(super) struct Context<'a> {
    pub(super) declarations: &'a [Declaration<'a>],
    pub(super) sharing: &'a Sharing,
    pub(super) by_functions: &'a HashSet<(TypeId, TraitId)>,
    pub(super) parameters: &'a [BoundedParameter],
}

pub(super) struct Misfit {
    construct: &'static str,
    name: String,
}

impl Misfit {
    pub(super) fn at(self, line: usize) -> Error {
        let Misfit { construct, name } = self;
        let reason = Reason::Meaning { construct, name };
        Error { line, reason }
    }
}

impl Context<'_> {
    pub(super) fn name(self, ty: &Type) -> String {
        match ty {
            Type::Bool => "bool".to_string(),
            Type::Integer(_) => "integer".to_string(),
            Type::Float(_) => "float".to_string(),
            Type::Char => "char".to_string(),
            Type::ExitCode => "ExitCode".to_string(),
            Type::ParseError(error) => error.name().to_string(),
            Type::IntErrorKind => IntErrorKind::NAME.to_string(),
            Type::Str => "str".to_string(),
            Type::String => "String".to_string(),
            Type::Defined(id, _) => self.declarations[id.0].rust_name.text.clone(),
            Type::Object(_) => "dyn".to_string(),
            Type::Parameter(id) => self.parameters[id.0].name.written().to_string(),
            Type::Reference(to) | Type::MutableReference(to) => self.name(to),
            Type::Box(_) => "Box".to_string(),
            Type::Option(_) => "Option".to_string(),
            Type::Result(..) => "Result".to_string(),
            Type::Vec(_) => "Vec".to_string(),
            Type::Slice(_) => "[_]".to_string(),
            Type::HashMap(..) => "HashMap".to_string(),
            Type::HashSet(_) => "HashSet".to_string(),
            Type::Unit => "()".to_string(),
            Type::Tuple(parts) => written_tuple(parts.iter().count()),
            Type::Function { .. } => "closure".to_string(),
            Type::Iterator(..) => "Iterator".to_string(),
            Type::Range(kind, _) => kind.name().to_string(),
        }
    }

    pub(super) fn misfit(self, constraint: &Constraint, ty: &Type) -> Option<Misfit> {
        let shares = || {
            let construct = "key of a HashMap or HashSet";
            let name = self.part_that_shares(ty)?;
            Some(Misfit { construct, name })
        };
        let unless = |fits: bool, construct| {
            let name = self.name(ty);
            (!fits).then_some(Misfit { construct, name })
        };
        let ability = match constraint.ability {
            Ability::Any => None,
            Ability::Comparable => shares(),
            Ability::Ordered => unless(self.is_ordered(ty), "ordering of"),
            Ability::Calculated => unless(self.is_calculated(ty), "calculation with"),
        };
        ability.or_else(|| {
            let mut traits = constraint.traits.iter();
            let implements = traits.all(|bound| match ty {
                Type::Parameter(id) => self.parameters[id.0].constraint.traits.contains(bound),
                Type::Defined(id, _) => self.implements(*id, *bound),
                _ => false,
            });
            unless(implements, "trait bound for")
        })
    }

    pub(super) fn without_total_order(self, ty: &Type) -> Option<Misfit> {
        match ty {
            Type::Float(_) => Some(Misfit {
                construct: "total ordering of",
                name: self.name(ty),
            }),
            Type::Reference(to) | Type::MutableReference(to) => self.without_total_order(to),
            _ => {
                let ability = Ability::Ordered;
                let traits = BTreeSet::new();
                self.misfit(&Constraint { ability, traits }, ty)
            }
        }
    }

    pub(super) fn held(self, ty: TypeId, by: TraitId) -> Result<Option<Held>, Misfit> {
        let declaration = &self.declarations[ty.0];
        match declaration.inside {
            Inside::Variants(_) if declaration.parameters.is_empty() => Ok(Some(Held { ty, by })),
            Inside::Struct(_) | Inside::Units(_) if self.implements(ty, by) => Ok(None),
            Inside::Struct(_) | Inside::Units(_) | Inside::Variants(_) => Err(Misfit {
                construct: "dyn of the generic type",
                name: declaration.rust_name.text.clone(),
            }),
        }
    }

    fn implements(self, ty: TypeId, implemented: TraitId) -> bool {
        match self.declarations[ty.0].inside {
            Inside::Struct(_) | Inside::Units(_) => !self.by_functions.contains(&(ty, implemented)),
            Inside::Variants(_) => false,
        }
    }

    fn is_ordered(self, ty: &Type) -> bool {
        match ty {
            Type::Integer(_) | Type::Float(_) | Type::Char | Type::Str | Type::String => true,
            Type::Reference(to) => self.is_ordered(to),
            Type::Parameter(id) => self.parameters[id.0].constraint.ability >= Ability::Ordered,
            _ => false,
        }
    }

    fn is_calculated(self, ty: &Type) -> bool {
        match ty {
            Type::Integer(_) => true,
            Type::Parameter(id) => self.parameters[id.0].constraint.ability >= Ability::Calculated,
            _ => false,
        }
    }

    pub(super) fn misfit_inside(self, ty: &Type) -> Option<Misfit> {
        let misfit = match ty {
            ty if let Some(key) = ty.key() => {
                let ability = Ability::Comparable;
                let traits = BTreeSet::new();
                self.misfit(&Constraint { ability, traits }, key)
            }
            Type::Defined(id, arguments) => {
                let parameters = &self.declarations[id.0].parameters;
                let mut arguments = arguments.iter().zip(parameters);
                arguments.find_map(|(ty, parameter)| self.misfit(&parameter.constraint, ty))
            }
            _ => None,
        };
        let mut inside = ty.inside_of().into_iter();
        misfit.or_else(|| inside.find_map(|ty| self.misfit_inside(ty)))
    }

    fn part_that_shares(self, ty: &Type) -> Option<String> {
        let is_plain = match ty {
            Type::Bool
            | Type::Integer(_)
            | Type::Float(_)
            | Type::Char
            | Type::ExitCode
            | Type::ParseError(_)
            | Type::IntErrorKind
            | Type::Str
            | Type::String
            | Type::Object(_)
            | Type::Reference(_)
            | Type::Option(_)
            | Type::Result(..)
            | Type::Unit
            | Type::Tuple(_)
            | Type::Range(..) => true,
            Type::Defined(id, _) => {
                !self.sharing.when_cloned.contains(id) && !self.sharing.when_compared.contains(id)
            }
            Type::Parameter(id) => self.parameters[id.0].constraint.ability > Ability::Any,
            Type::MutableReference(_)
            | Type::Box(_)
            | Type::Vec(_)
            | Type::Slice(_)
            | Type::HashMap(..)
            | Type::HashSet(_)
            | Type::Function { .. }
            | Type::Iterator(..) => false,
        };
        let mut inside = ty.inside_of().into_iter();
        match is_plain {
            true => inside.find_map(|ty| self.part_that_shares(ty)),
            false => Some(self.name(ty)),
        }
    }

    pub(super) fn is_cloned_by_hand(self, ty: &Type) -> bool {
        let mut cloned = self.cloned_inside(HashSet::new(), ty).into_iter();
        cloned.any(|TypeId(id)| {
            let by_hand = &self.declarations[id].by_hand;
            by_hand.contains_key(&LibraryTrait::Clone)
        })
    }

    fn cloned_inside(self, known: HashSet<TypeId>, ty: &Type) -> HashSet<TypeId> {
        let inside = match ty {
            Type::Reference(_) => return known,
            Type::Parameter(_) => return (0..self.declarations.len()).map(TypeId).collect(),
            ty => ty.inside_of().into_iter(),
        };
        let mut known = inside.fold(known, |known, ty| self.cloned_inside(known, ty));
        match ty {
            Type::Defined(id, _) if known.insert(*id) => {
                let fields = self.declarations[id.0].fields().into_iter();
                let given = fields.map(|field| field.ty.given(&|_| Type::Unit));
                given.fold(known, |known, ty| self.cloned_inside(known, &ty))
            }
            _ => known,
        }
    }

    pub(super) fn needs_function(self, derived: Derived, parameter: &BoundedParameter) -> bool {
        let is_plain = derived == Derived::Clone
            && parameter.is(LibraryTrait::Copy)
            && !self.sharing.has_copies_cloned_by_hand;
        parameter.constraint.ability == Ability::Any && !is_plain
    }

    pub(super) fn with_functions(self, derived: Derived, ty: &Type) -> HashSet<ParameterId> {
        match (ty, derived) {
            (_, Derived::Debug) => ty.mentioned().into_iter().collect(),
            (Type::Parameter(id), _) => {
                let needs = self.needs_function(derived, &self.parameters[id.0]);
                needs.then_some(*id).into_iter().collect()
            }
            (Type::Reference(_), Derived::Clone) => HashSet::new(),
            (Type::Defined(id, arguments), _) => {
                let Declaration {
                    parameters,
                    by_hand,
                    ..
                } = &self.declarations[id.0];
                let by_hand = by_hand.get(&derived.into());
                let arguments = arguments.iter().zip(parameters).enumerate();
                let arguments = arguments.filter(|(index, (_, parameter))| {
                    self.needs_function(derived, parameter)
                        && by_hand.is_none_or(|bounded| bounded[*index].is(derived.into()))
                });
                let arguments = arguments.flat_map(|(_, (ty, _))| self.with_functions(derived, ty));
                arguments.collect()
            }
            _ => {
                let inside = ty.inside_of().into_iter();
                let inside = inside.flat_map(|ty| self.with_functions(derived, ty));
                inside.collect()
            }
        }
    }
}

pub(super) fn spread<N: Clone + Eq + Hash>(
    users: &HashMap<N, Vec<N>>,
    mut known: HashSet<N>,
    from: N,
) -> HashSet<N> {
    if !known.insert(from.clone()) {
        return known;
    }
    let users_of = users.get(&from).into_iter().flatten().cloned();
    users_of.fold(known, |known, user| spread(users, known, user))
}

pub(super) fn grouped<N: Eq + Hash, M>(
    edges: impl IntoIterator<Item = (N, M)>,
) -> HashMap<N, Vec<M>> {
    let edges = edges.into_iter();
    edges.fold(HashMap::new(), |mut grouped, (from, to)| {
        grouped.entry(from).or_insert_with(Vec::new).push(to);
        grouped
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Of {
    Type(TypeId),
    Function(FunctionId),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Node(pub(super) Of, pub(super) ParameterId);

pub(super) struct Instance {
    pub(super) line: usize,
    pub(super) of: Of,
    pub(super) arguments: Vec<Type>,
}

pub(super) struct Passed {
    pub(super) line: usize,
    pub(super) name: String,
    pub(super) from: Node,
    pub(super) to: Node,
    pub(super) is_inside: bool,
}

pub(super) fn mentions(ty: &Type) -> Vec<(TypeId, ParameterId, &Type)> {
    let own = match ty {
        Type::Defined(id, arguments) => {
            let arguments = arguments.iter().zip((0..).map(ParameterId));
            let arguments = arguments.map(|(ty, of)| (*id, of, ty.as_ref()));
            arguments.collect()
        }
        _ => Vec::new(),
    };
    let inside = ty.inside_of().into_iter().flat_map(mentions);
    own.into_iter().chain(inside).collect()
}

pub(super) fn growing(passed: &[Passed]) -> Option<&Passed> {
    let forth = grouped(passed.iter().map(|edge| (edge.from, edge.to)));
    let back = grouped(passed.iter().map(|edge| (edge.to, edge.from)));
    let nodes = passed.iter().map(|edge| edge.from);
    let start = (HashSet::new(), Vec::new());
    let (_, left) = nodes.fold(start, |state, node| in_order_left(&forth, state, node));
    let groups = left.iter().rev().fold(HashMap::new(), |groups, node| {
        in_group(&back, groups, *node, *node)
    });
    let mut growing = passed.iter().filter(|edge| edge.is_inside);
    growing.find(|edge| groups.get(&edge.from) == groups.get(&edge.to))
}

fn in_order_left(
    next: &HashMap<Node, Vec<Node>>,
    (mut entered, left): (HashSet<Node>, Vec<Node>),
    node: Node,
) -> (HashSet<Node>, Vec<Node>) {
    if !entered.insert(node) {
        return (entered, left);
    }
    let nodes = next.get(&node).into_iter().flatten();
    let (entered, mut left) = nodes.fold((entered, left), |state, node| {
        in_order_left(next, state, *node)
    });
    left.push(node);
    (entered, left)
}

fn in_group(
    next: &HashMap<Node, Vec<Node>>,
    mut groups: HashMap<Node, Node>,
    node: Node,
    group: Node,
) -> HashMap<Node, Node> {
    if groups.contains_key(&node) {
        return groups;
    }
    groups.insert(node, group);
    let nodes = next.get(&node).into_iter().flatten();
    nodes.fold(groups, |groups, node| in_group(next, groups, *node, group))
}

#[cfg(test)]
mod tests {
    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_resolve_with_two_bounds_with_a_method_of_one_go_name_then_returns_the_line_of_both() {
        let cases = [
            ("fn f<T: A +\nB>(a: T) {}", "X"),
            ("fn f(a: impl A +\nB) {}", "X"),
            ("fn f<T: A>(a: T) where T:\nB {}", "X"),
            (
                "struct S<T: A> { a: T } impl<T: A> S<T> { fn f(&self) where T:\nB {} }",
                "X",
            ),
            ("fn f<T: B +\nC>(a: T) {}", "GetZ"),
            ("fn f<T: C +\nD>(a: T) {}", "GetZ"),
        ];
        for (source, name) in cases {
            let types = "trait A { fn x(&self); } trait B { fn x(&self) -> u8; fn get_z(&self); }
                trait C { fn z(&self); } struct Z { z: u8 } impl C for Z { fn z(&self) {} } trait D { fn getZ(&self); }";
            let line = types.lines().count() + 1;
            let found = resolve(&parse(0, &format!("{types} {source}")).unwrap().items.into());
            let construct = "second method of the bounds named in Go";
            let name = name.to_string();
            let reason = Reason::Clash {
                construct,
                name,
                first: line - 1,
            };
            assert_eq!(found, Err(Error { line, reason }), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_unsupported_generics_then_returns_construct_with_its_line() {
        let cases = [
            ("fn g<T: Default>(a: T) {}", "bound", "Default"),
            ("fn g<T: Into<u8>>(a: T) {}", "bound", "Into"),
            ("fn g<T: S>(a: T) {}", "bound", "S"),
            ("fn g<T: Add<Output = u8>>(a: T) {}", "bound", "Add"),
            ("fn g<T: A<'static, u8>>(a: T) {}", "bound", "A"),
            ("fn g(a: impl A<'_, u8>) {}", "bound", "A"),
            (
                "fn g<T>(a: T) where for<'a> T: PartialEq<&'a T> {}",
                "bound",
                "PartialEq",
            ),
            ("fn g<T: Add<Output = &T>>(a: T) {}", "bound", "Add"),
            (
                "fn g<T: C>(a: T) {}",
                "bound on a trait with `&mut self`",
                "C",
            ),
            ("fn g<T>(a: T) where U: Clone {}", "condition for", "U"),
            (
                "trait D { fn g<T>(&self, a: T); }",
                "type parameter of a trait function",
                "T",
            ),
            ("trait D<T> {}", "generic trait", "D"),
            ("fn g(a: &dyn A<u8>) {}", "dyn of the generic trait", "A"),
            (
                "fn g(a: Box<dyn A + m::Send>) {}",
                "dyn of several traits",
                "A + m::Send",
            ),
            (
                "fn g<'a>(a: Box<dyn A + for<'b> F<'b> + 'a>) {}",
                "dyn of several traits",
                "A + F",
            ),
            (
                "trait D { fn g(&self, a: &impl A); }",
                "`impl` parameter of a trait function",
                "a",
            ),
            ("fn g(a: impl Add<Output = S>) {}", "bound", "Add"),
            ("fn g(a: impl S(u8)) {}", "bound", "S"),
            ("fn g(a: impl Hash(u8)) {}", "bound", "Hash"),
            ("fn g(a: impl FnMut() + Clone) {}", "bound", "Clone"),
            ("fn g(a: impl FnOnce() + Copy) {}", "bound", "Copy"),
            ("fn g(a: impl A + Fn()) {}", "bound", "A"),
            ("fn g(a: impl Fn() + FnMut()) {}", "bound", "FnMut"),
            ("fn g(a: impl Fn) {}", "bound", "Fn"),
            ("struct N<T: Fn()> { a: T }", "bound", "Fn"),
            ("impl<T: FnMut(u8)> P<T> {}", "bound", "FnMut"),
            (
                "trait D { fn g<T: Fn()>(&self, a: T); }",
                "type parameter of a trait function",
                "T",
            ),
            (
                "fn g(_: impl A) {}",
                "pattern for a parameter of type",
                "impl",
            ),
            (
                "fn g(a: impl Sized) { g(Some(a)); }",
                "type argument that grows for",
                "impl Sized",
            ),
            ("fn g<T>(a: &T) { a.clone(); }", "clone of", "T"),
            ("fn g<T>(a: Vec<T>) -> bool { a == a }", "equality of", "T"),
            (
                "fn g<T: PartialEq>(a: T) -> bool { a < a }",
                "ordering of",
                "T",
            ),
            ("fn g<T: Ord>(a: T) -> T { a + a }", "calculation with", "T"),
            (
                "fn g<T: Ord>(a: T) -> T { a.max(a) }",
                "method of a type parameter",
                "max",
            ),
            (
                "fn g<T>(a: T) -> u8 { a.b }",
                "field of a type parameter",
                "b",
            ),
            (
                "fn g<T>(a: T) { key(a); }",
                "key of a HashMap or HashSet",
                "T",
            ),
            (
                "fn g(a: Vec<u8>) { key(a); }",
                "key of a HashMap or HashSet",
                "Vec",
            ),
            (
                "fn g(a: Box<u8>) { key(a); }",
                "key of a HashMap or HashSet",
                "Box",
            ),
            ("fn g(a: bool) { less(a); }", "ordering of", "bool"),
            ("fn g(a: (u8, u8)) { less(a); }", "ordering of", "(_, _)"),
            ("fn g(a: ()) { less(a); }", "ordering of", "()"),
            ("fn g(a: &S) { less(a); }", "ordering of", "S"),
            ("fn g<T: Hash>(a: T) { less(a); }", "ordering of", "T"),
            ("fn g(a: &dyn A) { less(a); }", "ordering of", "dyn"),
            ("fn g(a: &str) { sum(a); }", "calculation with", "str"),
            ("fn g<T: Ord>(a: T) { sum(a); }", "calculation with", "T"),
            ("fn g(a: E) { of_a(a); }", "trait bound for", "E"),
            ("fn g(a: u8) { of_a(a); }", "trait bound for", "integer"),
            ("fn g(a: char) { sum(a); }", "calculation with", "char"),
            ("fn g(a: f64) { sum(a); }", "calculation with", "float"),
            ("fn g<T>(a: T) { of_a(a); }", "trait bound for", "T"),
            (
                "fn g<T>(a: T) { g(Some(a)); }",
                "type argument that grows for",
                "T",
            ),
            (
                "fn g<T, U>(a: T, b: U) { h(b, a); } fn h<V, W>(a: V, b: W) { g(vec![a], b); }",
                "type argument that grows for",
                "V",
            ),
            (
                "fn g() { less::<u8, u8>(1); }",
                "number of type arguments for",
                "less",
            ),
            (
                "fn g(a: S) { any::<S>(a); }",
                "number of type arguments for",
                "any",
            ),
            (
                "fn g(a: S) { with::<u8, S>(1, a); }",
                "number of type arguments for",
                "with",
            ),
            (
                "fn g<T, U>(a: T, b: U, c: impl Sized) { g::<u8>(1, 2, 3); }",
                "number of type arguments for",
                "g",
            ),
            (
                "impl<T> P<T> { fn g(a: T, b: impl Sized) { P::g::<T>(a, b); } }",
                "number of type arguments for",
                "g",
            ),
            (
                "fn g(a: &dyn D) { a.g::<u8>(); }",
                "number of type arguments for",
                "g",
            ),
            (
                "fn g<T: D>(a: &T) { D::g::<u8>(a); }",
                "number of type arguments for",
                "g",
            ),
            ("fn g(a: &dyn D) { D::<u8>::g(a); }", "type", "D"),
            (
                "fn g(a: P<u8>) { <P<u8> as F<u8>>::f(&a); }",
                "path",
                "F::f",
            ),
            ("fn g<T: D>(a: &T) { T::<u8>::g(a); }", "type", "T"),
            (
                "fn g(a: Option<u8>) { a.ok_or::<u64>(1); }",
                "type arguments of the method",
                "ok_or",
            ),
            (
                "fn g(a: Box<u8>) { a.as_ref::<u8>(); }",
                "type arguments of the method",
                "as_ref",
            ),
            (
                "fn g() { String::from::<u8>(\"\"); }",
                "type arguments after",
                "from",
            ),
            (
                "fn g() { None::<u8, u8>; }",
                "number of type arguments for",
                "Option",
            ),
            (
                "fn g() { Option::None::<u8>; }",
                "type arguments after",
                "None",
            ),
            ("fn g() { U::<u8>::A; }", "type", "U"),
            ("fn g() { less::<u8>; }", "function as a value", "less"),
            ("fn g() { none(); }", "type argument of", "N"),
            (
                "struct N<T> { a: Vec<N<Vec<T>>>, b: T }",
                "type argument that grows for",
                "T",
            ),
            (
                "impl<T> P<T> { fn g(self) -> P<Vec<T>> { P { a: vec![self.a] } } }",
                "type argument that grows for",
                "T",
            ),
            (
                "struct N { a: M<Vec<u8>> }",
                "key of a HashMap or HashSet",
                "Vec",
            ),
            (
                "fn g(a: M<Vec<u8>>) {}",
                "key of a HashMap or HashSet",
                "Vec",
            ),
            (
                "struct N { a: HashMap<P<Vec<u8>>, u8> }",
                "key of a HashMap or HashSet",
                "Vec",
            ),
            (
                "fn g(a: P<u8>) -> Box<dyn F> { Box::new(a) }",
                "dyn of the generic type",
                "P",
            ),
            (
                "fn g(a: O<u8>) -> Box<dyn A> { Box::new(a) }",
                "dyn of the generic type",
                "O",
            ),
            (
                "fn g(a: P<u8>) { of_f(a); } fn of_f<T: F>(a: T) {}",
                "trait bound for",
                "P",
            ),
            (
                "impl<T: Clone> D for P<T> { fn g(&self) { self.a.clone(); } }",
                "clone in a trait function of",
                "T",
            ),
            (
                "impl<T: PartialEq> D for P<T> { fn g(&self) { self.a == self.a; } }",
                "equality in a trait function of",
                "T",
            ),
            (
                "impl<T: std::fmt::Debug> D for P<T> { fn g(&self) { Err::<u8, _>(&self.a).unwrap(); } }",
                "Debug text in a trait function of",
                "T",
            ),
            (
                "impl<T> From<Vec<T>> for S { fn from(a: Vec<T>) -> Self { S {} } }",
                "type parameter of an impl of From",
                "T",
            ),
            (
                "impl From<u8> for P<u8> { fn from(a: u8) -> Self { P { a } } }",
                "impl block for",
                "P",
            ),
        ];
        let before = usize::from(RandomState::new().hash_one("lines") as u8);
        for (source, construct, name) in cases {
            let used = "trait D { fn g(&self); } trait F { fn f(&self); } struct P<T> { a: T } impl F for P<u8> { fn f(&self) {} }
                struct M<K> { a: HashMap<K, u8> }
                trait A {} trait C { fn c(&mut self); } struct S {} enum E { A(u8) } impl A for E {}
                enum O<T> { A(T) } impl A for O<u8> {}
                fn key<T: Hash>(a: T) {} fn less<T: Ord>(a: T) {} fn sum<T: Add<Output = T>>(a: T) {}
                fn of_a<T: A>(a: T) {} fn none<N>() {}
                fn any(a: impl Sized) {} fn with<T>(a: T, b: impl Sized) {}";
            let above = "\n".repeat(before);
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let line = before + 1;
            let expected = Err(Error { line, reason });
            let found = parse(0, &format!("{above}{source} {used}"));
            assert_eq!(resolve(&found.unwrap().items.into()), expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_type_arguments_that_fit_then_returns_program() {
        let cases = [
            "struct P<T> { a: T } impl<T> P<T> { fn g(self) -> P<T> { P { a: self.a } } }",
            "struct M<K> { a: HashMap<K, u8> } fn g<T>(a: M<T>) { h(a); } fn h<T>(a: M<T>) {}",
            "struct P<T> { a: T } fn g<T: Hash>(a: HashMap<P<T>, u8>) {}",
            "fn g<T: Copy>(a: T) { h(a, a); } fn h<T, U>(a: T, b: U) { h(b, a); }",
            "fn g<T>(a: T) { h(Some(a)); } fn h<T>(a: Option<T>) {}",
            "fn g(a: S, b: L, c: &dyn A) { of_a(a); of_a(b); }",
            "fn g<T: A>(a: T) -> Box<dyn A> { Box::new(a) }",
            "fn g<T: Ord>(a: T, b: &str, c: &u8) { less(a); less(b); less(c); }",
            "fn g<T: PartialOrd>(a: T) { less(a); }",
            "fn g<T: Sub<Output = T>>(a: T) -> T { sum(1u8); sum(-a) }",
            "fn g<T: SubAssign>(mut a: T, b: T) { a -= b; }",
            "fn g<T: Hash>(a: Option<&T>, b: S) { key(a); key(b); }",
            "fn g(a: impl Fn(u8) -> bool + Send + Sync + Sized + 'static) -> bool { a(1) }",
            "fn g(a: &impl Fn(u8) -> bool) -> bool { a(1) }",
            "fn g(a: impl std::ops::Fn(u8) + Copy) { a(1); }",
            "fn g<T, U, V: std::ops::FnOnce(T) -> U>(a: T, b: V) -> U { b(a) }",
            "fn g<T, U>(a: T, mut b: U) where U: FnMut(&T) -> () { b(&a); }",
            "fn g<T: Fn() + Copy>(a: T, b: impl Fn() + Clone) { let c = a; a(); c(); b(); }",
            "trait D { fn g(&self, a: impl Fn(u8)); }",
            "fn g(a: impl Fn() -> ()) { h(a); } fn h(a: impl Fn()) {}",
            "fn g(a: Box<S>) -> Box<dyn A> { h(Some(a)); Box::new(S {}) } fn h<T>(a: Option<Box<T>>) {}",
            "fn g<T>(a: impl Fn() -> T, b: T) { h(a, b); } fn h<U>(a: impl Fn() -> U, b: U) {}",
            "fn g(a: S) { h::<u8>(1, a); } fn h<T>(a: T, b: impl A) { h::<T>(a, b); }",
            "fn g<T, U>(a: T, b: impl Fn(T) -> U) -> U { b(a) } fn h() { let a = g::<u8, u16>(1, |a| 5); }",
            "impl S { fn g<T>(&self, a: T, b: &impl A) { self.g::<bool>(true, b); S::g::<u8>(self, 1, b); } }",
            "impl<'a, T> P<'a, T> { fn g<U>(a: U, b: impl Sized) { P::<'a, T>::g::<U>(a, b); } } struct P<'a, T> { a: &'a T }",
            "fn g(a: S) { any::<'static>(a); } fn any<'a: 'a>(a: impl Sized + 'a) {}",
            "fn g(a: Option<S>) { a.map(any); } fn any(a: impl Sized) {}",
            "fn g(a: Option<S>, b: impl Fn(u8, S)) { g(a, h::<u8>); } fn h<T>(a: T, b: impl A) {}",
            "use std::ops::Add; use std::hash::Hash; use std::ops::RemAssign; use std::fmt::Debug;",
        ];
        for source in cases {
            let used = "trait A {} struct S {} enum L { A } impl A for S {} impl A for L {}
                fn key<T: Hash>(a: T) {} fn less<T: Ord>(a: T) {} fn sum<T: Add<Output = T>>(a: T) -> T { a }
                fn of_a<T: A>(a: T) {}";
            let source = format!("{source} {used}");
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(resolved.err(), None, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_other_type_arguments_than_expected_then_returns_types_with_its_line() {
        let cases = [
            "P::g(a);",
            "let b: P<bool> = a;",
            "let b: P<bool> = P::new(1);",
            "P::<bool>::new(1);",
            "P::<u8>::h::<bool>(1);",
            "with::<bool>(1, a);",
            "with::<u8>(a, 1);",
            "P::<bool>::g(a);",
        ];
        for body in cases {
            let source = format!(
                "struct P<T> {{ a: T }} impl P<u8> {{ fn g(self) {{}} }}
                impl<T> P<T> {{ fn new(a: T) -> Self {{ P {{ a }} }} fn h<U>(a: U) {{}} }}
                fn with<T>(a: T, b: impl Sized) {{}} fn f(a: P<u16>) {{\n{body} }}"
            );
            let reason = Reason::Types;
            let expected = Error { line: 4, reason };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{body}"
            );
        }
    }
}
