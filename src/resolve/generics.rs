use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::error::{Error, Reason};
use crate::primitive::{Ability, Derived};
use crate::program::{Constraint, FunctionId, ParameterId, TraitId, Type};
use crate::resolve::{Declaration, Inside, Sharing, Types};
use crate::syntax;

pub(super) struct Parameter {
    pub(super) name: String,
    pub(super) copying: Copying,
    pub(super) is_compared: bool,
    pub(super) constraint: Constraint,
}

#[derive(PartialEq, PartialOrd)]
pub(super) enum Copying {
    Never,
    WithClone,
    Always,
}

impl Parameter {
    pub(super) fn has(&self, derived: Derived) -> bool {
        match derived {
            Derived::Clone => self.copying > Copying::Never,
            Derived::Equality => self.is_compared,
        }
    }

    fn needs_function(&self, derived: Derived) -> bool {
        let is_plain = derived == Derived::Clone && self.copying == Copying::Always;
        self.constraint.ability == Ability::Any && !is_plain
    }

    fn with(mut self, bound: Meaning) -> Self {
        match bound {
            Meaning::Nothing => {}
            Meaning::Copying(copying) if self.copying < copying => self.copying = copying,
            Meaning::Copying(_) => {}
            Meaning::Equality => self.is_compared = true,
            Meaning::Ability(ability) => {
                self.is_compared |= ability == Ability::Ordered;
                self.constraint.ability = self.constraint.ability.max(ability);
            }
            Meaning::Trait(bound) if self.constraint.traits.contains(&bound) => {}
            Meaning::Trait(bound) => self.constraint.traits.push(bound),
        }
        self
    }
}

enum Meaning {
    Nothing,
    Copying(Copying),
    Equality,
    Ability(Ability),
    Trait(TraitId),
}

fn meaning(types: Types<'_>, of: &syntax::Name, bound: &syntax::Bound) -> Result<Meaning, Error> {
    let syntax::Bound { name, arguments } = bound;
    let unsupported = |construct| {
        let line = name.line;
        let name = name.text.clone();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    };
    let text = name.text.as_str();
    if let (Some(id), []) = (types.traits.get(text), arguments.as_slice()) {
        let mut methods = types.written_traits[id.0].functions.iter();
        let is_changing = |function: &syntax::AssociatedFunction<_>| {
            function.receiver == Some(syntax::Receiver::Changing)
        };
        return match methods.any(is_changing) {
            true => unsupported("bound on a trait with `&mut self`"),
            false => Ok(Meaning::Trait(*id)),
        };
    }
    let modules = ["std::ops::", "std::cmp::", "std::hash::", "std::fmt::"];
    let mut modules = modules.into_iter();
    let known = modules.find_map(|module| text.strip_prefix(module));
    let is_own = |ty: &syntax::Type| match ty {
        syntax::Type::Value(named) => named.name.text == of.text && named.arguments.is_empty(),
        _ => false,
    };
    match (known.unwrap_or(text), arguments.as_slice()) {
        ("Debug" | "Send" | "Sized" | "Sync", []) => Ok(Meaning::Nothing),
        ("Clone", []) => Ok(Meaning::Copying(Copying::WithClone)),
        ("Copy", []) => Ok(Meaning::Copying(Copying::Always)),
        ("Eq" | "PartialEq", []) => Ok(Meaning::Equality),
        ("Hash", []) => Ok(Meaning::Ability(Ability::Comparable)),
        ("Ord" | "PartialOrd", []) => Ok(Meaning::Ability(Ability::Ordered)),
        (
            "Add" | "Sub" | "Mul" | "Div" | "Rem" | "Neg",
            [syntax::Argument::Assigned(output, ty)],
        ) if output.text == "Output" && is_own(ty) => Ok(Meaning::Ability(Ability::Calculated)),
        ("AddAssign" | "SubAssign" | "MulAssign" | "DivAssign" | "RemAssign", []) => {
            Ok(Meaning::Ability(Ability::Calculated))
        }
        _ => unsupported("bound"),
    }
}

pub(super) fn parameters(
    types: Types<'_>,
    generics: &syntax::Generics,
) -> Result<Vec<Parameter>, Error> {
    let syntax::Generics {
        parameters,
        conditions,
    } = generics;
    let known = |condition: &&syntax::Bounded| {
        let mut parameters = parameters.iter();
        parameters.any(|parameter| parameter.name.text == condition.name.text)
    };
    if let Some(syntax::Bounded { name, .. }) = conditions.iter().find(|found| !known(found)) {
        let construct = "condition for";
        let line = name.line;
        let name = name.text.clone();
        let reason = Reason::Meaning { construct, name };
        return Err(Error { line, reason });
    }
    let parameters = parameters.iter().map(|declared| {
        let name = &declared.name;
        let conditions = conditions.iter();
        let conditions = conditions.filter(|condition| condition.name.text == name.text);
        let mut bounds = std::iter::once(declared)
            .chain(conditions)
            .flat_map(|bounded| &bounded.bounds);
        let parameter = Parameter {
            name: name.text.clone(),
            copying: Copying::Never,
            is_compared: false,
            constraint: Constraint::default(),
        };
        bounds.try_fold(parameter, |parameter, bound| {
            Ok(parameter.with(meaning(types, name, bound)?))
        })
    });
    parameters.collect()
}

pub(super) fn raised<'a>(
    mut parameters: Vec<Parameter>,
    types: impl IntoIterator<Item = &'a Type>,
) -> Vec<Parameter> {
    for id in types.into_iter().flat_map(in_keys) {
        let ability = &mut parameters[id.0].constraint.ability;
        *ability = (*ability).max(Ability::Comparable);
    }
    parameters
}

fn in_keys(ty: &Type) -> Vec<ParameterId> {
    match ty {
        Type::HashMap(key, value) => key.mentioned().into_iter().chain(in_keys(value)).collect(),
        ty => ty.inside_of().into_iter().flat_map(in_keys).collect(),
    }
}

#[derive(Clone, Copy)]
pub(super) struct Context<'a> {
    pub(super) declarations: &'a [Declaration<'a>],
    pub(super) sharing: &'a Sharing,
    pub(super) parameters: &'a [Parameter],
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
            Type::Str | Type::String => "String".to_string(),
            Type::Defined(id) => self.declarations[id.0].rust_name.text.clone(),
            Type::Object(_) => "dyn".to_string(),
            Type::Parameter(id) => self.parameters[id.0].name.clone(),
            Type::Reference(to) => self.name(to),
            Type::Option(_) => "Option".to_string(),
            Type::Result(..) => "Result".to_string(),
            Type::Vec(_) => "Vec".to_string(),
            Type::Slice(_) => "&[_]".to_string(),
            Type::HashMap(..) => "HashMap".to_string(),
        }
    }

    pub(super) fn misfit(self, constraint: &Constraint, ty: &Type) -> Option<Misfit> {
        let shares = || {
            let construct = "key of a HashMap";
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
                Type::Defined(id) => match self.declarations[id.0].inside {
                    Inside::Struct(_) | Inside::Units(_) => true,
                    Inside::Variants(_) => false,
                },
                _ => false,
            });
            unless(implements, "trait bound for")
        })
    }

    fn is_ordered(self, ty: &Type) -> bool {
        match ty {
            Type::Integer(_) | Type::Str | Type::String => true,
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
        let key = match ty {
            Type::HashMap(key, _) => {
                let ability = Ability::Comparable;
                let traits = Vec::new();
                self.misfit(&Constraint { ability, traits }, key)
            }
            _ => None,
        };
        let mut inside = ty.inside_of().into_iter();
        key.or_else(|| inside.find_map(|ty| self.misfit_inside(ty)))
    }

    fn part_that_shares(self, ty: &Type) -> Option<String> {
        let is_plain = match ty {
            Type::Bool
            | Type::Integer(_)
            | Type::Str
            | Type::String
            | Type::Object(_)
            | Type::Reference(_)
            | Type::Option(_)
            | Type::Result(..) => true,
            Type::Defined(id) => !self.sharing.when_compared.contains(id),
            Type::Parameter(id) => self.parameters[id.0].constraint.ability > Ability::Any,
            Type::Vec(_) | Type::Slice(_) | Type::HashMap(..) => false,
        };
        let mut inside = ty.inside_of().into_iter();
        match is_plain {
            true => inside.find_map(|ty| self.part_that_shares(ty)),
            false => Some(self.name(ty)),
        }
    }

    pub(super) fn with_functions(self, derived: Derived, ty: &Type) -> Vec<ParameterId> {
        match (ty, derived) {
            (Type::Parameter(id), _) => {
                let needs = self.parameters[id.0].needs_function(derived);
                needs.then_some(*id).into_iter().collect()
            }
            (Type::Reference(_) | Type::Slice(_), Derived::Clone) => Vec::new(),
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

pub(super) fn grouped<N: Eq + Hash>(edges: impl IntoIterator<Item = (N, N)>) -> HashMap<N, Vec<N>> {
    let edges = edges.into_iter();
    edges.fold(HashMap::new(), |mut grouped, (from, to)| {
        grouped.entry(from).or_insert_with(Vec::new).push(to);
        grouped
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Node(pub(super) FunctionId, pub(super) ParameterId);

pub(super) struct Passed {
    pub(super) line: usize,
    pub(super) name: String,
    pub(super) from: Node,
    pub(super) to: Node,
    pub(super) is_inside: bool,
    pub(super) with_functions: Vec<Derived>,
}

pub(super) fn growing<'a>(passed: impl Iterator<Item = &'a Passed> + Clone) -> Option<&'a Passed> {
    let forth = grouped(passed.clone().map(|edge| (edge.from, edge.to)));
    let back = grouped(passed.clone().map(|edge| (edge.to, edge.from)));
    let nodes = passed.clone().map(|edge| edge.from);
    let start = (HashSet::new(), Vec::new());
    let (_, left) = nodes.fold(start, |state, node| in_order_left(&forth, state, node));
    let groups = left.iter().rev().fold(HashMap::new(), |groups, node| {
        in_group(&back, groups, *node, *node)
    });
    let mut growing = passed.filter(|edge| edge.is_inside);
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
    fn when_resolve_with_unsupported_generics_then_returns_construct_with_its_line() {
        let cases = [
            ("fn g<T: Default>(a: T) {}", "bound", "Default"),
            ("fn g<T: Into<u8>>(a: T) {}", "bound", "Into"),
            ("fn g<T: Add<Output = u8>>(a: T) {}", "bound", "Add"),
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
            ("fn g<T>(a: T) { key(a); }", "key of a HashMap", "T"),
            ("fn g(a: Vec<u8>) { key(a); }", "key of a HashMap", "Vec"),
            ("fn g(a: bool) { less(a); }", "ordering of", "bool"),
            ("fn g(a: &S) { less(a); }", "ordering of", "S"),
            ("fn g<T: Hash>(a: T) { less(a); }", "ordering of", "T"),
            ("fn g(a: &dyn A) { less(a); }", "ordering of", "dyn"),
            ("fn g(a: &str) { sum(a); }", "calculation with", "String"),
            ("fn g<T: Ord>(a: T) { sum(a); }", "calculation with", "T"),
            ("fn g(a: E) { of_a(a); }", "trait bound for", "E"),
            ("fn g(a: u8) { of_a(a); }", "trait bound for", "integer"),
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
            ("fn g() { none(); }", "type argument of", "N"),
        ];
        let before = usize::from(RandomState::new().hash_one("lines") as u8);
        for (source, construct, name) in cases {
            let used = "trait A {} trait C { fn c(&mut self); } struct S {} enum E { A(u8) } impl A for E {}
                fn key<T: Hash>(a: T) {} fn less<T: Ord>(a: T) {} fn sum<T: Add<Output = T>>(a: T) {}
                fn of_a<T: A>(a: T) {} fn none<N>() {}";
            let above = "\n".repeat(before);
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let line = before + 1;
            let expected = Err(Error { line, reason });
            let found = parse(&format!("{above}{source} {used}"));
            assert_eq!(resolve(&found.unwrap()), expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_type_arguments_that_fit_then_returns_program() {
        let cases = [
            "fn g<T: Copy>(a: T) { h(a, a); } fn h<T, U>(a: T, b: U) { h(b, a); }",
            "fn g<T>(a: T) { h(Some(a)); } fn h<T>(a: Option<T>) {}",
            "fn g(a: S, b: L, c: &dyn A) { of_a(a); of_a(b); }",
            "fn g<T: A>(a: T) -> Box<dyn A> { Box::new(a) }",
            "fn g<T: Ord>(a: T, b: &str, c: &u8) { less(a); less(b); less(c); }",
            "fn g<T: Sub<Output = T>>(a: T) -> T { sum(1u8); sum(-a) }",
            "fn g<T: SubAssign>(mut a: T, b: T) { a -= b; }",
            "fn g<T: Hash>(a: Option<&T>, b: S) { key(a); key(b); }",
            "use std::ops::Add; use std::hash::Hash; use std::ops::RemAssign; use std::fmt::Debug;",
        ];
        for source in cases {
            let used = "trait A {} struct S {} enum L { A } impl A for S {} impl A for L {}
                fn key<T: Hash>(a: T) {} fn less<T: Ord>(a: T) {} fn sum<T: Add<Output = T>>(a: T) -> T { a }
                fn of_a<T: A>(a: T) {}";
            let source = format!("{source} {used}");
            let resolved = resolve(&parse(&source).unwrap());
            assert_eq!(resolved.err(), None, "{source}");
        }
    }
}
