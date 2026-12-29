use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use crate::at_least_one::AtLeastOne;
use crate::go;
use crate::library::{LastBy, TupleFunction, TupleSize};
use crate::lower::matching::{impossible, joined};
use crate::lower::messages::without_references;
use crate::lower::{Named, boxed, member, ty};
use crate::names::{ExportedName, HelperName, LocalName, Package, Scope};
use crate::parsed::ParseError;
use crate::primitive::{Derived, Equality, Integer, Logical, Operator, RangeKind};
use crate::program::{
    ByHand, Content, Debugged, Definition, DerivedMethod, Needed, ParameterId, PassedFunctions,
    Position, Storage, StoredField, Type, TypeId, Written, WrittenFields,
};

#[derive(Default)]
pub(super) struct Support<'a> {
    pub(super) named: Named<'a>,
    pub(super) helpers: BTreeSet<HelperName>,
    pub(super) last_by: LastBy,
    pub(super) packages: BTreeSet<Package>,
    pub(super) of_tuples: BTreeSet<TupleFunction>,
    pub(super) functions: HashMap<(ParameterId, Derived), LocalName>,
    pub(super) debugged: BTreeSet<TypeId>,
}

impl Support<'_> {
    pub(super) fn add(&mut self, used: Self) {
        self.helpers.extend(used.helpers);
        self.last_by = self.last_by.max(used.last_by);
        self.packages.extend(used.packages);
        self.of_tuples.extend(used.of_tuples);
        self.debugged.extend(used.debugged);
    }

    pub(super) fn derivation(&mut self, derived: Derived, of: &Type) -> Option<go::Derivation> {
        let by = match (of, derived) {
            (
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
                | Type::MutableReference(_)
                | Type::Unit
                | Type::Function { .. }
                | Type::Iterator(..),
                _,
            )
            | (Type::Reference(_), Derived::Clone)
            | (Type::Range(..), Derived::Clone | Derived::Equality) => return None,
            (Type::Parameter(id), _) => {
                let function = self.functions.get(&(*id, derived))?;
                go::Derivation::Function(function.clone())
            }
            (Type::Defined(id, arguments), _)
                if let Some(by_hand) = self.named.definitions[id.0].by_hand(derived) =>
            {
                let ByHand {
                    function,
                    position,
                    parameters,
                    ..
                } = by_hand;
                let function = &self.named.functions[function.0];
                let given: BTreeMap<ParameterId, &Type> = parameters
                    .iter()
                    .copied()
                    .zip(arguments.iter().map(Rc::as_ref))
                    .collect();
                let functions = function.functions.iter();
                let functions = functions.map(|(id, _)| self.passed(derived, given[id]));
                let functions = functions.collect();
                let name = function.name.clone();
                let arguments = given.values().map(|argument| ty(self.named, argument));
                go::Derivation::Defined {
                    of: ty(self.named, of),
                    by: Box::new(match position {
                        Position::BeforeName => go::Definer::Method(name),
                        Position::FirstParameter => {
                            let arguments = arguments.collect();
                            go::Definer::Function(go::Instance { name, arguments })
                        }
                    }),
                    functions,
                }
            }
            (Type::Defined(id, arguments), Derived::Debug) => {
                self.debugged.insert(*id);
                let functions = arguments.iter().map(|ty| self.passed(derived, ty));
                go::Derivation::Defined {
                    by: Box::new(go::Definer::Derived),
                    functions: functions.collect(),
                    of: ty(self.named, of),
                }
            }
            (Type::Defined(id, arguments), _) => {
                let needed = self.named.definitions[id.0].content.needed(derived)?;
                let functions = needed.functions().into_iter().map(|ParameterId(index)| {
                    let argument = &arguments[index];
                    (argument, self.derivation(derived, argument))
                });
                let functions: Vec<_> = functions.collect();
                if matches!(needed, Needed::WithFunctions { .. })
                    && functions.iter().all(|(_, by)| by.is_none())
                {
                    return None;
                }
                let functions = functions.into_iter();
                let functions = functions
                    .map(|(argument, by)| by.unwrap_or_else(|| self.plain(derived, argument)));
                go::Derivation::Defined {
                    by: Box::new(go::Definer::Derived),
                    functions: functions.collect(),
                    of: ty(self.named, of),
                }
            }
            (Type::Reference(to), Derived::Equality | Derived::Debug) => {
                return self.derivation(derived, to);
            }
            (Type::Box(inside), _) => {
                let inside = self.passed(derived, inside);
                go::Derivation::Parts(go::Whole::Box(Box::new(inside)))
            }
            (Type::Option(value), _) => {
                let [value] = self.parts(derived, [value])?;
                go::Derivation::Parts(go::Whole::Option(value))
            }
            (Type::Result(value, error), _) => {
                let [value, error] = self.parts(derived, [value, error])?;
                go::Derivation::Parts(go::Whole::Result(value, error))
            }
            (Type::Range(kind, end), Derived::Debug) => {
                let helper = match kind {
                    RangeKind::From => HelperName::DebugRangesFrom,
                    RangeKind::Excluded => HelperName::DebugRanges,
                    RangeKind::Included => HelperName::DebugInclusiveRanges,
                };
                go::Derivation::Shown(helper, Box::new(self.passed(derived, end)))
            }
            (Type::Tuple(parts), _) => {
                let functions = parts.borrowed();
                let functions = functions.map(|part| (part, self.derivation(derived, part)));
                if derived != Derived::Debug && functions.iter().all(|(_, by)| by.is_none()) {
                    return None;
                }
                let functions =
                    functions.map(|(part, by)| by.unwrap_or_else(|| self.plain(derived, part)));
                go::Derivation::Tuple(Box::new(functions))
            }
            (Type::Vec(element) | Type::Slice(element), _) => {
                match self.parts(derived, [element]) {
                    Some([element]) => go::Derivation::Parts(go::Whole::Slice(element)),
                    None => go::Derivation::Slice(ty(self.named, element)),
                }
            }
            (Type::HashMap(key, value), Derived::Debug) => {
                let [key, value] =
                    [key, value].map(|inside| Box::new(self.passed(derived, inside)));
                let key = go::Key::Function(key);
                go::Derivation::Parts(go::Whole::Map { key, value })
            }
            (Type::HashMap(key, value), _) => match self.derivation(derived, value) {
                Some(value) => go::Derivation::Parts(go::Whole::Map {
                    key: go::Key::Type(ty(self.named, key)),
                    value: Box::new(value),
                }),
                None => {
                    let [key, value] = [key, value].map(|inside| ty(self.named, inside));
                    go::Derivation::Map(key, value)
                }
            },
            (Type::HashSet(member), Derived::Debug) => {
                let member = self.passed(derived, member);
                go::Derivation::Shown(HelperName::DebugSets, Box::new(member))
            }
            (Type::HashSet(member), _) => {
                go::Derivation::Map(ty(self.named, member), go::Type::Empty)
            }
        };
        match &by {
            go::Derivation::Defined { .. }
            | go::Derivation::Function(_)
            | go::Derivation::Plain { .. } => {}
            go::Derivation::Slice(_) => {
                self.packages.insert(Package::Slices);
            }
            go::Derivation::Map(..) => {
                self.packages.insert(Package::Maps);
            }
            go::Derivation::Tuple(functions) => {
                let size = TupleSize::of(functions);
                self.of_tuples.insert(TupleFunction { derived, size });
            }
            go::Derivation::Parts(whole) => {
                self.helpers.insert(whole.helper(derived));
            }
            go::Derivation::Shown(helper, _) => {
                self.helpers.insert(*helper);
            }
        }
        Some(by)
    }

    fn parts<const N: usize>(
        &mut self,
        derived: Derived,
        parts: [&Type; N],
    ) -> Option<[Box<go::Derivation>; N]> {
        let parts = parts.map(|part| (part, self.derivation(derived, part)));
        let is_plain = derived != Derived::Debug && parts.iter().all(|(_, by)| by.is_none());
        (!is_plain).then(|| {
            parts.map(|(part, by)| Box::new(by.unwrap_or_else(|| self.plain(derived, part))))
        })
    }

    fn plain(&mut self, derived: Derived, of: &Type) -> go::Derivation {
        let argument = || Some(ty(self.named, of));
        let (helper, of) = match (derived, of) {
            (Derived::Clone, _) => (HelperName::Itself, argument()),
            (Derived::Equality, _) => (HelperName::Same, argument()),
            (Derived::Debug, Type::Bool) => (HelperName::DebugBool, None),
            (Derived::Debug, Type::Integer(_)) => (HelperName::DebugInteger, argument()),
            (Derived::Debug, Type::Float(_)) => (HelperName::DebugFloat, argument()),
            (Derived::Debug, Type::Char) => (HelperName::DebugChar, None),
            (Derived::Debug, Type::ExitCode) => (HelperName::DebugExitCode, None),
            (Derived::Debug, Type::ParseError(error)) => {
                let helper = match error {
                    ParseError::Integer => HelperName::DebugParseIntError,
                    ParseError::Float => HelperName::DebugParseFloatError,
                    ParseError::Bool => HelperName::DebugParseBoolError,
                };
                (helper, None)
            }
            (Derived::Debug, Type::IntErrorKind) => (HelperName::DebugIntErrorKind, None),
            (Derived::Debug, Type::Str | Type::String) => (HelperName::DebugString, None),
            (Derived::Debug, Type::Reference(to)) => return self.plain(derived, to),
            (
                Derived::Debug,
                Type::Unit
                | Type::Parameter(_)
                | Type::Defined(..)
                | Type::Object(_)
                | Type::MutableReference(_)
                | Type::Slice(_)
                | Type::Vec(_)
                | Type::HashMap(..)
                | Type::HashSet(_)
                | Type::Option(_)
                | Type::Result(..)
                | Type::Box(_)
                | Type::Tuple(_)
                | Type::Function { .. }
                | Type::Iterator(..)
                | Type::Range(..),
            ) => (HelperName::DebugUnit, None),
        };
        self.helpers.insert(helper);
        go::Derivation::Plain { helper, of }
    }

    pub(super) fn passed(&mut self, derived: Derived, of: &Type) -> go::Derivation {
        let by = self.derivation(derived, of);
        by.unwrap_or_else(|| self.plain(derived, of))
    }

    pub(super) fn function(&mut self, derived: Derived, of: &Type) -> go::Expr {
        let by = self.passed(derived, of);
        go::Expr::Function { derived, by }
    }

    pub(super) fn cloned(&mut self, of: &Type, value: go::Expr) -> go::Expr {
        match self.derivation(Derived::Clone, of) {
            None => value,
            Some(by) => go::Expr::Call {
                callee: go::Callee::Derived {
                    derived: Derived::Clone,
                    by,
                },
                arguments: vec![value],
            },
        }
    }

    pub(super) fn cloned_elements(&mut self, of: &Type, values: go::Expr) -> go::Expr {
        let derived = Derived::Clone;
        let mut elements = without_references(of).inside_of().into_iter();
        match elements.find_map(|element| self.derivation(derived, element)) {
            None => values,
            Some(by) => {
                let whole = go::Whole::Slice(Box::new(by));
                self.helpers.insert(whole.helper(derived));
                let by = go::Derivation::Parts(whole);
                go::Expr::Call {
                    callee: go::Callee::Derived { derived, by },
                    arguments: vec![values],
                }
            }
        }
    }

    pub(super) fn taken(
        &mut self,
        scope: &mut Scope,
        functions: &PassedFunctions,
    ) -> Vec<(LocalName, go::Type)> {
        let functions = functions.iter().map(|(id, derived)| {
            let of = &self.named.parameters[id.0];
            let name = scope.introduce(&format!("{derived}{of}"));
            let of = Box::new(ty(self.named, &Type::Parameter(*id)));
            let derived = *derived;
            ((*id, derived), (name, go::Type::Function { derived, of }))
        });
        let functions: Vec<_> = functions.collect();
        let names = functions.iter().map(|(of, (name, _))| (*of, name.clone()));
        self.functions = names.collect();
        functions
            .into_iter()
            .map(|(_, parameter)| parameter)
            .collect()
    }

    pub(super) fn methods(&mut self, definition: &Definition) -> Vec<go::DerivedMethods> {
        let parameters = self.named.parameters.iter().cloned();
        let parameters = parameters.map(|name| go::Type::Named(name.into()));
        let parameters: Vec<go::Type> = parameters.collect();
        let item = |name: &ExportedName| go::Instance {
            name: name.clone(),
            arguments: parameters.clone(),
        };
        let of = &item(&definition.name);
        match &definition.content {
            Content::Struct { fields, methods } => {
                let fields = fields.iter();
                let fields: Vec<_> = fields.map(|(field, ty)| (field.clone(), ty)).collect();
                let methods = methods.iter().map(|method| match method {
                    DerivedMethod::Clone(needed) => {
                        let functions = self.taken_by(Derived::Clone, needed);
                        let method = self.clone_method(of, &fields);
                        let methods = go::Methods::Clone(vec![method]);
                        go::DerivedMethods { functions, methods }
                    }
                    DerivedMethod::Equality(needed) => {
                        let functions = self.taken_by(Derived::Equality, needed);
                        let mut scope = Scope::default();
                        let [receiver, other] = ["a", "b"].map(|name| scope.introduce(name));
                        let equal = self.equal_fields([&receiver, &other], &fields);
                        let equal = AtLeastOne::new(equal);
                        let equal = equal.map(|equal| joined(Logical::And, equal));
                        let method = go::Method {
                            of: of.clone(),
                            receiver,
                            body: vec![go::Statement::Return(equal)],
                        };
                        let method = go::EqualMethod { other, method };
                        let methods = go::Methods::Equality(vec![method]);
                        go::DerivedMethods { functions, methods }
                    }
                });
                methods.collect()
            }
            Content::Units(_) => Vec::new(),
            Content::Variants { variants, methods } => {
                let variants = variants.iter().map(|(name, fields)| {
                    let fields = fields.iter().map(|(field, ty)| {
                        let storage = Storage::Direct;
                        let name = field.clone();
                        (StoredField { name, storage }, ty)
                    });
                    (item(name), fields.collect::<Vec<_>>())
                });
                let variants: Vec<_> = variants.collect();
                let methods = methods.iter().map(|method| {
                    let variants = variants.iter();
                    match method {
                        DerivedMethod::Clone(needed) => {
                            let functions = self.taken_by(Derived::Clone, needed);
                            let methods =
                                variants.map(|(name, fields)| self.clone_method(name, fields));
                            let methods = go::Methods::Clone(methods.collect());
                            go::DerivedMethods { functions, methods }
                        }
                        DerivedMethod::Equality(needed) => {
                            let functions = self.taken_by(Derived::Equality, needed);
                            let methods =
                                variants.map(|(name, fields)| self.equal_variant(name, fields));
                            let methods = go::Methods::Equality(methods.collect());
                            go::DerivedMethods { functions, methods }
                        }
                    }
                });
                methods.collect()
            }
        }
    }

    pub(super) fn debug_methods(
        &mut self,
        definition: &Definition,
        debugged: &Debugged,
    ) -> go::DerivedMethods {
        let parameters = self.named.parameters.iter().cloned();
        let parameters = parameters.map(|name| go::Type::Named(name.into()));
        let parameters: Vec<go::Type> = parameters.collect();
        let item = |name: &ExportedName| go::Instance {
            name: name.clone(),
            arguments: parameters.clone(),
        };
        let functions = (0..parameters.len()).map(|index| (ParameterId(index), Derived::Debug));
        let functions = self.taken(&mut Scope::default(), &functions.collect());
        let mut scope = Scope::default();
        let [receiver, format] = ["a", "f"].map(|name| scope.introduce(name));
        let mut method = |name: &ExportedName, written: &Written| go::Method {
            of: item(name),
            receiver: receiver.clone(),
            body: vec![go::Statement::Return(Some(
                self.debug_text([&receiver, &format], written),
            ))],
        };
        let methods = match debugged {
            Debugged::Struct(written) => vec![method(&definition.name, written)],
            Debugged::Units(units) => {
                let cases = units.iter().map(|(unit, name)| {
                    let shown = go::Statement::Return(Some(go::Expr::Text(name.clone())));
                    let unit = go::Expr::Constant(unit.clone());
                    let more = Vec::new();
                    (AtLeastOne { first: unit, more }, vec![shown])
                });
                let cases: Vec<_> = cases.collect();
                let body = match cases.is_empty() {
                    true => impossible(),
                    false => go::Statement::Switch {
                        subject: go::Expr::Local(receiver.clone()),
                        cases,
                        otherwise: vec![impossible()],
                    },
                };
                vec![go::Method {
                    of: item(&definition.name),
                    receiver,
                    body: vec![body],
                }]
            }
            Debugged::Variants(variants) => {
                let variants = variants.iter();
                let methods = variants.map(|(name, written)| method(name, written));
                methods.collect()
            }
        };
        let methods = go::Methods::Debug { format, methods };
        go::DerivedMethods { functions, methods }
    }

    fn debug_text(&mut self, [receiver, format]: [&LocalName; 2], written: &Written) -> go::Expr {
        let mut text = |(field, ty): (&StoredField, &Type)| go::Expr::Call {
            callee: go::Callee::Derived {
                derived: Derived::Debug,
                by: self.passed(Derived::Debug, ty),
            },
            arguments: vec![
                member(go::Expr::Local(receiver.clone()), field),
                go::Expr::Local(format.clone()),
            ],
        };
        let (helper, texts): (_, Vec<go::Expr>) = match &written.fields {
            WrittenFields::Unnamed(fields) => {
                let texts = fields.iter().map(|(field, ty)| text((field, ty)));
                (HelperName::DebugValues, texts.collect())
            }
            WrittenFields::Named(fields) => {
                let texts = fields.iter().map(|(name, field, ty)| {
                    let left = Box::new(go::Expr::Text(format!("{name}: ")));
                    let right = Box::new(text((field, ty)));
                    go::Expr::Concatenated { left, right }
                });
                (HelperName::DebugFields, texts.collect())
            }
        };
        let name = go::Expr::Text(written.name.clone());
        if texts.is_empty() {
            return name;
        }
        self.helpers.insert(helper);
        let format = go::Expr::Local(format.clone());
        go::Expr::Call {
            callee: go::Callee::Helper {
                helper,
                type_argument: None,
            },
            arguments: [format, name].into_iter().chain(texts).collect(),
        }
    }

    fn taken_by(&mut self, derived: Derived, needed: &Needed) -> Vec<(LocalName, go::Type)> {
        let functions = needed.functions().into_iter().map(|id| (id, derived));
        let functions: PassedFunctions = functions.collect();
        self.taken(&mut Scope::default(), &functions)
    }

    fn clone_method(&mut self, of: &go::Instance, fields: &[(StoredField, &Type)]) -> go::Method {
        let receiver = Scope::default().introduce("a");
        let changes = fields.iter().filter_map(|(field, ty)| {
            let derived = Derived::Clone;
            let by = self.derivation(derived, ty)?;
            let value = go::Expr::Call {
                callee: go::Callee::Derived { derived, by },
                arguments: vec![member(go::Expr::Local(receiver.clone()), field)],
            };
            Some(go::Statement::Assign {
                place: go::Target::Field {
                    of: Box::new(receiver.clone().into()),
                    field: go::Member::Exported(field.name.clone()),
                },
                value: match field.storage {
                    Storage::Direct => value,
                    Storage::Boxed => boxed(value),
                },
            })
        });
        let changes: Vec<_> = changes.collect();
        let result = go::Statement::Return(Some(go::Expr::Local(receiver.clone())));
        go::Method {
            of: of.clone(),
            receiver,
            body: changes.into_iter().chain([result]).collect(),
        }
    }

    fn equal_variant(
        &mut self,
        of: &go::Instance,
        fields: &[(StoredField, &Type)],
    ) -> go::EqualMethod {
        let mut scope = Scope::default();
        let [receiver, other, same] = ["a", "other", "b"].map(|name| scope.introduce(name));
        let holds = scope.introduce(&format!("is{}", of.name));
        let is_variant = go::Expr::Local(holds.clone());
        let equal = self.equal_fields([&receiver, &same], fields);
        let assert = go::Statement::Assert {
            value: (!equal.is_empty()).then_some(same),
            holds,
            subject: go::Expr::Local(other.clone()),
            variant: of.clone(),
        };
        let equal = AtLeastOne {
            first: is_variant,
            more: equal,
        };
        let method = go::Method {
            of: of.clone(),
            receiver,
            body: vec![
                assert,
                go::Statement::Return(Some(joined(Logical::And, equal))),
            ],
        };
        go::EqualMethod { other, method }
    }

    fn equal_fields(
        &mut self,
        sides: [&LocalName; 2],
        fields: &[(StoredField, &Type)],
    ) -> Vec<go::Expr> {
        let (first, then): (Vec<_>, Vec<_>) =
            fields.iter().partition(|(_, ty)| is_compared_first(ty));
        let equal = first.into_iter().chain(then).map(|(field, ty)| {
            let sides = sides.map(|side| go::Expr::Local(side.clone()));
            let derived = Derived::Equality;
            if let Some(by) = self.derivation(derived, ty) {
                return go::Expr::Call {
                    callee: go::Callee::Derived { derived, by },
                    arguments: sides.map(|side| member(side, field)).into(),
                };
            }
            let [left, right] = sides.map(|side| {
                let place = go::Expr::Field {
                    receiver: Box::new(side),
                    field: go::Member::Exported(field.name.clone()),
                };
                Box::new(place)
            });
            go::Expr::Binary {
                operator: Operator::Equality(Equality::Equal),
                left,
                right,
            }
        });
        equal.collect()
    }
}

fn is_compared_first(ty: &Type) -> bool {
    match ty {
        Type::Bool | Type::Char | Type::Float(_) => true,
        Type::Integer(integer) => !matches!(integer, Integer::Isize | Integer::Usize),
        Type::Reference(to) => is_compared_first(to),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::library::Shared;
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::{HelperName, PackageName};
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_cloned_with_each_type_then_returns_a_copy_only_of_what_go_shares() {
        let cases = [
            ("u8", "var b uint8 = a
                _ = b"),
            ("&'static str", "var b string = a
                _ = b"),
            ("&String", "var b string = a
                _ = b"),
            ("U", "var b U = a
                _ = b"),
            ("Option<u8>", "var b Option[uint8] = a
                _ = b"),
            ("&Vec<u8>", "var b []uint8 = slices.Clone(a)
                _ = b"),
            ("Vec<U>", "var b []U = slices.Clone(a)
                _ = b"),
            ("&[u8]", "var b []uint8 = a
                _ = b"),
            ("Vec<Vec<u8>>", "var b [][]uint8 = cloneSlices(slices.Clone[[]uint8])(a)
                _ = b"),
            ("S", "var b S = a.clone()
                _ = b"),
            ("Option<S>", "var b Option[S] = cloneOptions(S.clone)(a)
                _ = b"),
            ("Vec<S>", "var b []S = cloneSlices(S.clone)(a)
                _ = b"),
            ("Result<u8, Vec<u8>>", "var b Result[uint8, []uint8] = cloneResults(itself[uint8], slices.Clone[[]uint8])(a)
                _ = b"),
            ("Result<Vec<u8>, u8>", "var b Result[[]uint8, uint8] = cloneResults(slices.Clone[[]uint8], itself[uint8])(a)
                _ = b"),
            ("Box<u8>", "var b *uint8 = cloneBoxes(itself[uint8])(a)
                _ = b"),
            ("&Box<S>", "var b *S = cloneBoxes(S.clone)(a)
                _ = b"),
            ("Option<Box<Vec<u8>>>", "var b Option[*[]uint8] = cloneOptions(cloneBoxes(slices.Clone[[]uint8]))(a)
                _ = b"),
            ("&Box<dyn T>", "var b T = a
                _ = b"),
            ("HashMap<u8, bool>", "var b map[uint8]bool = maps.Clone(a)
                _ = b"),
            ("HashMap<u8, Vec<u8>>", "var b map[uint8][]uint8 = cloneMaps[uint8](slices.Clone[[]uint8])(a)
                _ = b"),
            ("HashMap<String, Option<Vec<u8>>>", "var b map[string]Option[[]uint8] = cloneMaps[string](cloneOptions(slices.Clone[[]uint8]))(a)
                _ = b"),
            ("HashSet<u8>", "var b map[uint8]struct{} = maps.Clone(a)
                _ = b"),
            ("Vec<HashSet<U>>", "var b []map[U]struct{} = cloneSlices(maps.Clone[map[U]struct{}])(a)
                _ = b"),
            ("Option<HashMap<u8, bool>>", "var b Option[map[uint8]bool] = cloneOptions(maps.Clone[map[uint8]bool])(a)
                _ = b"),
            ("Option<&'static Vec<u8>>", "var b Option[[]uint8] = a
                _ = b"),
            ("(u8, bool)", "var b Tuple2[uint8, bool] = a
                _ = b"),
            ("(u8, Vec<u8>)", "var b Tuple2[uint8, []uint8] = cloneTuple2(itself[uint8], slices.Clone[[]uint8])(a)
                _ = b"),
            ("(S,)", "var b Tuple1[S] = cloneTuple1(S.clone)(a)
                _ = b"),
            ("Range<u8>", "var b Range[uint8] = a
                _ = b"),
            ("Vec<Range<u8>>", "var b []Range[uint8] = slices.Clone(a)
                _ = b"),
            ("()", "var b struct{} = a
                _ = b"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; use std::ops::Range; #[derive(Clone, PartialEq)] struct S {{ v: Vec<u8> }} #[derive(Clone, PartialEq)] enum U {{ A, B }} trait T {{}} fn f(a: {body}) {{ let b = a.clone(); }}"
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
    fn when_equal_with_each_type_then_returns_the_operator_where_go_means_the_same() {
        let cases = [
            (
                "u8",
                "var c bool = a == b
                _ = c",
            ),
            (
                "U",
                "var c bool = a == b
                _ = c",
            ),
            (
                "Option<U>",
                "var c bool = a == b
                _ = c",
            ),
            (
                "&String",
                "var c bool = a == b
                _ = c",
            ),
            (
                "Vec<u8>",
                "var c bool = slices.Equal(a, b)
                _ = c",
            ),
            (
                "&[u8]",
                "var c bool = slices.Equal(a, b)
                _ = c",
            ),
            (
                "Box<u8>",
                "var c bool = equalBoxes(same[uint8])(a, b)
                _ = c",
            ),
            (
                "Option<Box<S>>",
                "var c bool = equalOptions(equalBoxes(S.equal))(a, b)
                _ = c",
            ),
            (
                "Vec<Vec<u8>>",
                "var c bool = equalSlices(slices.Equal[[]uint8])(a, b)
                _ = c",
            ),
            (
                "S",
                "var c bool = a.equal(b)
                _ = c",
            ),
            (
                "&S",
                "var c bool = a.equal(b)
                _ = c",
            ),
            (
                "Option<S>",
                "var c bool = equalOptions(S.equal)(a, b)
                _ = c",
            ),
            (
                "Vec<S>",
                "var c bool = equalSlices(S.equal)(a, b)
                _ = c",
            ),
            (
                "Result<u8, Vec<u8>>",
                "var c bool = equalResults(same[uint8], slices.Equal[[]uint8])(a, b)
                _ = c",
            ),
            (
                "Result<&'static [u8], S>",
                "var c bool = equalResults(slices.Equal[[]uint8], S.equal)(a, b)
                _ = c",
            ),
            (
                "HashMap<u8, bool>",
                "var c bool = maps.Equal(a, b)
                _ = c",
            ),
            (
                "HashMap<u8, Vec<u8>>",
                "var c bool = equalMaps[uint8](slices.Equal[[]uint8])(a, b)
                _ = c",
            ),
            (
                "HashMap<u8, HashMap<u8, bool>>",
                "var c bool = equalMaps[uint8](maps.Equal[map[uint8]bool, map[uint8]bool])(a, b)
                _ = c",
            ),
            (
                "HashSet<String>",
                "var c bool = maps.Equal(a, b)
                _ = c",
            ),
            (
                "HashMap<u8, HashSet<u8>>",
                "var c bool = equalMaps[uint8](maps.Equal[map[uint8]struct{}, map[uint8]struct{}])(a, b)
                _ = c",
            ),
            (
                "Option<&'static Vec<u8>>",
                "var c bool = equalOptions(slices.Equal[[]uint8])(a, b)
                _ = c",
            ),
            (
                "&(u8, bool)",
                "var c bool = a == b
                _ = c",
            ),
            (
                "(Vec<u8>, u8)",
                "var c bool = equalTuple2(slices.Equal[[]uint8], same[uint8])(a, b)
                _ = c",
            ),
            (
                "Range<f64>",
                "var c bool = a == b
                _ = c",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; use std::ops::Range; #[derive(Clone, PartialEq)] struct S {{ v: Vec<u8> }} #[derive(Clone, PartialEq)] enum U {{ A, B }} fn f(a: {body}, b: {body}) {{ let c = a == b; }}"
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
    fn when_equal_with_fields_then_returns_numbers_of_a_fixed_size_before_the_others() {
        let cases = [
            ("bool", "a.B == b.B && a.A.equal(b.A)"),
            ("char", "a.B == b.B && a.A.equal(b.A)"),
            ("f32", "a.B == b.B && a.A.equal(b.A)"),
            ("i64", "a.B == b.B && a.A.equal(b.A)"),
            ("&'static u8", "a.B == b.B && a.A.equal(b.A)"),
            ("isize", "a.A.equal(b.A) && a.B == b.B"),
            ("usize", "a.A.equal(b.A) && a.B == b.B"),
            ("String", "a.A.equal(b.A) && a.B == b.B"),
            ("Option<u8>", "a.A.equal(b.A) && a.B == b.B"),
        ];
        for (ty, expected) in cases {
            let source = format!(
                "#[derive(PartialEq)] struct S {{ v: Vec<u8> }}
                #[derive(PartialEq)] struct A {{ a: S, b: {ty} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("func (a A) equal(b A) bool {{\n\treturn {expected}\n}}\n");
            assert!(file.contains(&expected), "{file}");
        }
    }

    #[test]
    fn when_derivation_with_impl_by_hand_then_returns_its_function_also_inside_other_types() {
        let cases = [
            ("a: S", "a.clone()", "a.Clone()"),
            ("a: &S", "a.clone()", "a.Clone()"),
            ("a: Q", "a", "a"),
            ("a: N", "a.clone()", "a.Clone()"),
            ("a: E", "a.clone()", "EClone(a)"),
            ("a: Vec<E>", "a.clone()", "cloneSlices(EClone)(a)"),
            ("a: Vec<N>", "a.clone()", "cloneSlices(N.Clone)(a)"),
            ("a: Option<&Q>", "a.cloned()", "cloneOptions(Q.Clone)(a)"),
            ("a: Option<&Q>", "a.copied()", "a"),
            ("a: &Q", "*a", "a"),
            ("a: S", "vec![a; 2]", "cloneRepeated[S](S.Clone, a, 2)"),
            ("a: Whole", "a.clone()", "a"),
            ("a: Later", "a.clone()", "a.clone()"),
            ("a: OfQ", "a.clone()", "a.clone()"),
            ("a: OfS", "a.clone()", "a.clone()"),
            (
                "a: P<u8, S>",
                "a.clone()",
                "a.Clone(S.Clone, itself[uint8])",
            ),
            (
                "a: Vec<P<u8, S>>",
                "a.clone()",
                "cloneSlices(func(a P[uint8, S]) P[uint8, S] { return a.Clone(S.Clone, itself[uint8]) })(a)",
            ),
            ("a: G<S>", "a.clone()", "GClone[S](a, S.Clone)"),
            (
                "a: Vec<G<S>>",
                "a.clone()",
                "cloneSlices(func(a G[S]) G[S] { return GClone[S](a, S.Clone) })(a)",
            ),
            ("a: S, b: S", "a == b", "a.Eq(b)"),
            ("a: &S, b: &S", "a != b", "!a.Eq(b)"),
            ("a: N, b: N", "a == b", "a.Eq(b)"),
            ("a: E, b: E", "a == b", "EEq(a, b)"),
            (
                "a: (S, u8), b: (S, u8)",
                "a == b",
                "equalTuple2(S.Eq, same[uint8])(a, b)",
            ),
            ("a: OfS, b: OfS", "a == b", "a.equal(b)"),
            ("a: G<S>, b: G<S>", "a == b", "GEq[S](a, b, S.Eq)"),
            (
                "a: G<u8>, b: G<u8>",
                "a == b",
                "GEq[uint8](a, b, same[uint8])",
            ),
            ("a: OfV, b: OfV", "a == b", "a.equal(b)"),
            ("a: Any<u8>", "a.clone()", "a.clone(itself[uint8])"),
            (
                "a: Vec<G<S>>, b: Vec<G<S>>",
                "a == b",
                "equalSlices(func(a, b G[S]) bool { return GEq[S](a, b, S.Eq) })(a, b)",
            ),
        ];
        for (parameters, value, expected) in cases {
            let source = format!(
                "#[derive(PartialEq)] struct Q {{ a: u8 }} impl std::marker::Copy for Q {{}}
                impl Clone for Q {{ fn clone(&self) -> Q {{ *self }} }}
                struct S {{ a: u8 }} impl Clone for S {{ fn clone(&self) -> S {{ S {{ a: 1 }} }} }}
                impl PartialEq for S {{ fn eq(&self, b: &S) -> bool {{ true }} }}
                #[derive(Clone, Copy)] struct V {{ a: u8 }}
                impl PartialEq for V {{ fn eq(&self, b: &V) -> bool {{ true }} }} impl std::cmp::Eq for V {{}}
                #[derive(Clone, Copy, PartialEq)] struct OfV {{ v: V }}
                #[derive(Clone, Copy)] struct Any<T> {{ a: T, q: Q }}
                enum N {{ A }} impl std::clone::Clone for N {{ fn clone(&self) -> N {{ N::A }} }}
                impl PartialEq for N {{ fn eq(&self, b: &N) -> bool {{ true }} }}
                enum E {{ A(u8) }} impl Clone for E {{ fn clone(&self) -> E {{ E::A(1) }} }}
                impl PartialEq for E {{ fn eq(&self, b: &E) -> bool {{ true }} }}
                #[derive(Clone, Copy)] struct Whole {{ q: Q }}
                #[derive(Clone)] #[derive(Copy)] struct Later {{ q: Q }}
                #[derive(Clone)] struct OfQ {{ q: Q }}
                #[derive(Clone, PartialEq)] struct OfS {{ s: S }}
                struct P<A, B> {{ a: A, b: B }}
                impl<Y: Clone, X: Clone> Clone for P<X, Y> {{
                    fn clone(&self) -> Self {{ P {{ a: self.a.clone(), b: self.b.clone() }} }}
                }}
                enum G<T> {{ A(T) }}
                impl<T: Clone> Clone for G<T> {{
                    fn clone(&self) -> Self {{ match self {{ G::A(a) => G::A(a.clone()) }} }}
                }}
                impl<T: PartialEq> PartialEq for G<T> {{
                    fn eq(&self, b: &Self) -> bool {{ match (self, b) {{ (G::A(a), G::A(b)) => a == b }} }}
                }}
                fn f({parameters}) {{ let found = {value}; }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let line = file.lines().find(|line| line.starts_with("\tvar found "));
            let (_, found) = line.unwrap().split_once(" = ").unwrap();
            assert_eq!(found, expected, "{parameters} {value}");
        }
    }

    #[test]
    fn when_comparison_with_an_argument_that_go_compares_then_returns_the_helper_for_it() {
        let source = "enum G<T> { A(T) }
            impl<T: PartialEq> PartialEq for G<T> {
                fn eq(&self, b: &Self) -> bool { match self { G::A(a) => match b { G::A(b) => a == b } } }
            }
            fn f(a: &G<u8>) -> bool { a == a }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let shared = lower(&PackageName::Library(package.parse().unwrap()), &program).shared;
        assert_eq!(shared, [Shared::Helper(HelperName::Same)].into());
    }

    #[test]
    fn when_clone_with_impl_by_hand_without_a_bound_then_returns_no_function_for_the_parameter() {
        let source = "struct A<T> { a: Vec<T> }
            impl<T> Clone for A<T> { fn clone(&self) -> Self { A { a: Vec::new() } } }
            fn f<T>(a: &A<T>) -> A<T> { a.clone() }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "F[T any](a A[T]) A[T] {\n\treturn a.Clone()\n";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_clone_with_copy_parameter_then_returns_a_function_only_if_one_is_written_by_hand() {
        let copy = "#[derive(PartialEq)] struct Q; impl Copy for Q {}";
        let by_hand = "impl Clone for Q { fn clone(&self) -> Q { *self } }";
        let cases = [
            (
                format!("{copy} {by_hand}"),
                "F[T any](a T, cloneT func(T) T) T {\n\treturn cloneT(a)\n",
            ),
            (
                format!("struct Q; {by_hand}").replace("*self", "Q"),
                "F[T any](a T) T {\n\treturn a\n",
            ),
            (
                "#[derive(Clone, Copy)] struct Q;".to_string(),
                "F[T any](a T) T {\n\treturn a\n",
            ),
        ];
        for (items, expected) in cases {
            let source = format!("{items} fn f<T: Copy>(a: &T) -> T {{ a.clone() }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(expected), "{file}");
        }
    }

    #[test]
    fn when_methods_with_definitions_then_returns_them_only_where_go_shares_or_cannot_compare() {
        let cases = [
            (
                "#[derive(Clone)] struct A { a: u8, s: S, p: P, m: HashMap<u8, u8> }",
                "func (a A) clone() A {
                a.S = a.S.clone()
                a.M = maps.Clone(a.M)
                return a
                }",
            ),
            (
                "#[derive(PartialEq)] struct A { a: u8, s: S, p: P, m: HashMap<u8, u8> }",
                "func (a A) equal(b A) bool {
                return a.A == b.A && a.S.equal(b.S) && a.P == b.P && maps.Equal(a.M, b.M)
                }",
            ),
            (
                "#[derive(Clone)] enum A { B, C(u8, S), D { v: Vec<A> } }",
                "func (a AB) clone() A {
                return a
                }
                func (a AC) clone() A {
                a.Field1 = a.Field1.clone()
                return a
                }
                func (a AD) clone() A {
                a.V = cloneSlices(A.clone)(a.V)
                return a
                }",
            ),
            (
                "#[derive(PartialEq)] enum A { B, C(u8, S), D { v: Vec<A> } }",
                "func (a AB) equal(other A) bool {
                _, isAB := other.(AB)
                return isAB
                }
                func (a AC) equal(other A) bool {
                b, isAC := other.(AC)
                return isAC && a.Field0 == b.Field0 && a.Field1.equal(b.Field1)
                }
                func (a AD) equal(other A) bool {
                b, isAD := other.(AD)
                return isAD && equalSlices(A.equal)(a.V, b.V)
                }",
            ),
            ("#[derive(Clone, PartialEq)] struct A { p: P }", ""),
            ("#[derive(Clone)] struct A { s: &'static S }", ""),
            (
                "#[derive(Clone, PartialEq)] struct A { a: Option<&'static A>, v: Vec<u8> }",
                "func (a A) clone() A {
                a.V = slices.Clone(a.V)
                return a
                }
                func (a A) equal(b A) bool {
                return equalOptions(A.equal)(a.A.Get(), b.A.Get()) && slices.Equal(a.V, b.V)
                }",
            ),
            (
                "#[derive(Clone, PartialEq)] struct A { a: Option<&'static A> }",
                "",
            ),
            (
                "#[derive(Clone)] struct B { a: Option<&'static A>, v: Vec<u8> } #[derive(Clone)] struct A { b: B }",
                "func (a A) clone() A {
                a.B = NewBox(a.B.Get().clone())
                return a
                }",
            ),
            (
                "#[derive(Clone, PartialEq)] enum A { B, C(Box<A>) }",
                "func (a AB) clone() A {
                return a
                }
                func (a AC) clone() A {
                a.Field0 = cloneBoxes(A.clone)(a.Field0)
                return a
                }
                func (a AB) equal(other A) bool {
                _, isAB := other.(AB)
                return isAB
                }
                func (a AC) equal(other A) bool {
                b, isAC := other.(AC)
                return isAC && equalBoxes(A.equal)(a.Field0, b.Field0)
                }",
            ),
            ("struct A { s: S }", ""),
        ];
        for (definition, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; #[derive(Clone, PartialEq)] struct S {{ v: Vec<u8> }}
                #[derive(Clone, PartialEq)] struct P {{ a: u8 }} {definition}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let methods = file
                .split("\n\n")
                .filter(|part| part.starts_with("func (a A"));
            let found: Vec<&str> = methods.flat_map(str::lines).map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{definition}");
        }
    }

    #[test]
    fn when_unwrap_with_error_of_each_type_then_returns_the_function_that_shows_it() {
        let cases = [
            ("bool", "debugBool"),
            ("u8", "debugInteger[uint8]"),
            ("f32", "debugFloat[float32]"),
            ("char", "debugChar"),
            ("std::num::ParseIntError", "debugParseIntError"),
            ("std::num::ParseFloatError", "debugParseFloatError"),
            ("std::str::ParseBoolError", "debugParseBoolError"),
            ("std::num::IntErrorKind", "debugIntErrorKind"),
            ("&'static str", "debugString"),
            ("&'static String", "debugString"),
            ("()", "debugUnit"),
            ("U", "U.debug"),
            ("&'static S", "S.debug"),
            ("Box<u8>", "debugBoxes(debugInteger[uint8])"),
            ("Option<U>", "debugOptions(U.debug)"),
            (
                "Result<u8, S>",
                "debugResults(debugInteger[uint8], S.debug)",
            ),
            ("Vec<char>", "debugSlices(debugChar)"),
            ("&'static [Vec<()>]", "debugSlices(debugSlices(debugUnit))"),
            ("HashMap<U, S>", "debugMaps(U.debug, S.debug)"),
            ("HashSet<U>", "debugSets(U.debug)"),
            (
                "HashSet<Option<char>>",
                "debugSets(debugOptions(debugChar))",
            ),
            (
                "HashMap<u8, ()>",
                "debugMaps(debugInteger[uint8], debugUnit)",
            ),
            ("(char,)", "debugTuple1(debugChar)"),
            ("(bool, S)", "debugTuple2(debugBool, S.debug)"),
            ("T", "debugT"),
            ("Option<T>", "debugOptions(debugT)"),
            (
                "G<T, S>",
                "func(a G[T, S], f debugFormat) string { return a.debug(f, debugT, S.debug) }",
            ),
        ];
        for (error, expected) in cases {
            let source = format!(
                "use std::collections::HashMap;
                #[derive(Debug)] struct S {{ v: Vec<u8> }}
                #[derive(Debug, PartialEq, Eq, Hash)] enum U {{ A, B }}
                #[derive(Debug)] struct G<A, B>(A, B);
                fn f<T: std::fmt::Debug>(a: Result<u8, {error}>) -> u8 {{ a.unwrap() }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn unwrapResult(a, {expected})\n");
            assert!(
                file.ends_with(&format!("{expected}}}\n")),
                "{error}: {file}"
            );
        }
    }

    #[test]
    fn when_lower_with_type_that_is_shown_then_returns_a_method_with_its_names_in_rust() {
        let cases = [
            (
                "struct A;",
                "func (a A) debug(f debugFormat) string {
                return \"A\"
                }",
            ),
            (
                "struct A {}",
                "func (a A) debug(f debugFormat) string {
                return \"A\"
                }",
            ),
            (
                "struct A(u8, Box<A>);",
                "func (a A) debug(f debugFormat) string {
                return debugValues(f, \"A\", debugInteger(a.Field0, f), debugBoxes(A.debug)(a.Field1, f))
                }",
            ),
            (
                "struct A { r#type: String, a_b: Option<A> }",
                "func (a A) debug(f debugFormat) string {
                return debugFields(f, \"A\", \"type: \"+debugString(a.Type, f), \"a_b: \"+debugOptions(A.debug)(a.AB.Get(), f))
                }",
            ),
            (
                "enum A { B, C() }",
                "func (a A) debug(f debugFormat) string {
                switch a {
                case AB:
                return \"B\"
                case AC:
                return \"C\"
                default:
                panic(\"unreachable\")
                }
                }",
            ),
            (
                "enum A {}",
                "func (a A) debug(f debugFormat) string {
                panic(\"unreachable\")
                }",
            ),
            (
                "enum A { B, C(u8), D { a: char } }",
                "func (a AB) debug(f debugFormat) string {
                return \"B\"
                }

                func (a AC) debug(f debugFormat) string {
                return debugValues(f, \"C\", debugInteger(a.Field0, f))
                }

                func (a AD) debug(f debugFormat) string {
                return debugFields(f, \"D\", \"a: \"+debugChar(a.A, f))
                }",
            ),
        ];
        for (definition, expected) in cases {
            let source = format!(
                "#[derive(Debug)] {definition} fn f(a: Result<u8, A>) -> u8 {{ a.unwrap() }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines: Vec<&str> = file.lines().map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            let found = lines.windows(expected.len()).any(|lines| lines == expected);
            assert!(found, "{definition}: {file}");
        }
    }

    #[test]
    fn when_lower_with_generic_type_that_is_shown_then_returns_a_function_for_each_parameter() {
        let source = "#[derive(Debug)] enum E<T, U> { A(T), B { u: Vec<U> } }
            fn f<T: std::fmt::Debug>(a: Result<u8, E<T, bool>>) -> u8 { a.unwrap() }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let file = &lower(&PackageName::Library(package.parse().unwrap()), &program).files
            [&ModuleId::ROOT];
        let taken = "debugT func(T, debugFormat) string, debugU func(U, debugFormat) string";
        let expected = [
            "\tdebug(debugFormat, func(T, debugFormat) string, func(U, debugFormat) string) string\n",
            &format!("func (a EA[T, U]) debug(f debugFormat, {taken}) string {{\n"),
            "\treturn debugValues(f, \"A\", debugT(a.Field0, f))\n",
            &format!("func (a EB[T, U]) debug(f debugFormat, {taken}) string {{\n"),
            "\treturn debugFields(f, \"B\", \"u: \"+debugSlices(debugU)(a.U, f))\n",
        ];
        for expected in expected {
            assert!(file.to_string().contains(expected), "{expected}: {file}");
        }
    }

    #[test]
    fn when_lower_with_types_then_returns_debug_methods_only_of_those_that_are_shown() {
        let source = "#[derive(Debug)] struct A { b: Vec<B> }
            #[derive(Debug)] struct B(u8);
            #[derive(Debug)] struct C(A);
            #[derive(Debug)] struct D(u8);
            fn f(a: Result<D, A>, c: C) -> D { a.unwrap() }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let shown = ["A", "B", "C", "D"].map(|of| file.contains(&format!("func (a {of}) debug(")));
        assert_eq!(shown, [true, true, false, false], "{file}");
    }
}
