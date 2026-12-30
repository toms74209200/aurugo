use crate::collections::{Changing, Reading, Taking, changing, reading, taking};
use crate::go;
use crate::lower::chars::to_ascii;
use crate::lower::places::Used;
use crate::lower::{Lifted, Lowering, ty};
use crate::maps::Combination;
use crate::method::Method;
use crate::names::{HelperName, Package};
use crate::primitive::{Derived, Equality, Integer, Limit, Operator, PartOf, Sign};
use crate::program::{Expr, Type};

pub(super) type Argument<'a> = (&'a Type, go::Expr);

pub(super) fn values<'a, Alone, With, WithTwo>(
    method: &'a Method<Alone, With, WithTwo, Argument<'_>>,
) -> impl Iterator<Item = &'a go::Expr> {
    method.arguments().iter().map(|(_, value)| value)
}

pub(super) fn used_by<A>(method: &Changing<A>) -> Used<'static> {
    match method {
        Changing::Alone(changing::Alone::ToAscii(_) | changing::Alone::TextToAscii(_))
        | Changing::With(
            changing::With::Push | changing::With::Extend | changing::With::ExtendCloned,
            _,
        ) => Used::Calculated,
        Changing::Alone(changing::Alone::Reverse | changing::Alone::Sort)
        | Changing::With(
            changing::With::AddMember
            | changing::With::DeleteKey
            | changing::With::CopyEntries
            | changing::With::InsertEntries
            | changing::With::InsertMembers
            | changing::With::RetainEntries
            | changing::With::RetainMembers,
            _,
        )
        | Changing::WithTwo(changing::WithTwo::SetValue | changing::WithTwo::Swap, _) => {
            Used::InPlace
        }
        Changing::With(
            changing::With::Truncate
            | changing::With::TruncateText
            | changing::With::Append
            | changing::With::Retain,
            _,
        )
        | Changing::WithTwo(changing::WithTwo::Insert | changing::WithTwo::InsertText, _) => {
            Used::Opened
        }
    }
}

pub(super) fn combined(by: Combination) -> HelperName {
    match by {
        Combination::Union => HelperName::UnionOf,
        Combination::Intersection => HelperName::IntersectionOf,
        Combination::Difference => HelperName::DifferenceOf,
        Combination::SymmetricDifference => HelperName::SymmetricDifferenceOf,
    }
}

fn extended(place: go::Target, read: go::Expr, values: go::Expr) -> go::Statement {
    let value = go::Expr::Call {
        callee: go::Callee::AppendAll,
        arguments: vec![read, values],
    };
    go::Statement::Assign { place, value }
}

fn may_hold_nan(ty: &Type) -> bool {
    let mut inside = ty.inside_of().into_iter();
    matches!(ty, Type::Float(_) | Type::Parameter(_)) || inside.any(may_hold_nan)
}

impl Lowering<'_, '_> {
    pub(super) fn read_by(
        &mut self,
        result: &Type,
        receiver: &Expr<Type>,
        method: &Reading<Box<Expr<Type>>>,
    ) -> Lifted {
        match method.borrowed() {
            Reading::Alone(method) => {
                let Lifted { before, value } = self.value(receiver);
                let value = self.read_alone(method, (&receiver.ty, value), result);
                Lifted { before, value }
            }
            Reading::With(method, argument) => {
                let (before, [receiver, value]) = self.pair(receiver, argument);
                let sought = &argument.ty;
                let argument = self.generic(sought, value);
                let helper = match method {
                    reading::With::Contains => {
                        let value = self.contains(sought, receiver, argument);
                        return Lifted { before, value };
                    }
                    reading::With::JoinTexts => {
                        let joined = vec![receiver, argument];
                        let value = self.of_strings(go::StringsFunction::Join, joined);
                        return Lifted { before, value };
                    }
                    reading::With::JoinSlices => {
                        let joined =
                            self.helped(HelperName::JoinSlices, None, vec![receiver, argument]);
                        let value = self.support.cloned_elements(result, joined);
                        return Lifted { before, value };
                    }
                    reading::With::OfText(method) => {
                        let value = self.read_text_with(method, receiver, argument);
                        return Lifted { before, value };
                    }
                    reading::With::Element => HelperName::GetElement,
                    reading::With::PartFrom(PartOf::Elements) => HelperName::GetSliceFrom,
                    reading::With::PartFrom(PartOf::Text) => HelperName::GetTextFrom,
                    reading::With::Value => HelperName::GetValue,
                    reading::With::HasKey => HelperName::HasKey,
                    reading::With::Combined(by) => combined(by),
                    reading::With::IsSubset => HelperName::IsSubset,
                    reading::With::IsSuperset => HelperName::IsSuperset,
                    reading::With::IsDisjoint => HelperName::IsDisjoint,
                };
                let value = self.helped(helper, None, vec![receiver, argument]);
                Lifted { before, value }
            }
            Reading::WithTwo(method, [first, second]) => {
                let (before, operands) = self.operands([receiver, first, second]);
                let helper = match method {
                    reading::WithTwo::ReplacedText(by) => {
                        let value = self.replaced_text(by, operands);
                        return Lifted { before, value };
                    }
                    reading::WithTwo::Part(PartOf::Elements, Limit::Excluded) => {
                        HelperName::GetSliceOf
                    }
                    reading::WithTwo::Part(PartOf::Elements, Limit::Included) => {
                        HelperName::GetSliceThrough
                    }
                    reading::WithTwo::Part(PartOf::Text, Limit::Excluded) => HelperName::GetTextOf,
                    reading::WithTwo::Part(PartOf::Text, Limit::Included) => {
                        HelperName::GetTextThrough
                    }
                };
                let value = self.helped(helper, None, operands);
                Lifted { before, value }
            }
        }
    }

    pub(super) fn read_alone(
        &mut self,
        method: reading::Alone,
        (of, value): Argument<'_>,
        result: &Type,
    ) -> go::Expr {
        let zero = go::Expr::Integer {
            sign: Sign::Positive,
            magnitude: 0,
        };
        match method {
            reading::Alone::Len => go::Expr::Call {
                callee: go::Callee::Conversion(go::Type::Integer(Integer::Usize)),
                arguments: vec![self.length(of, value)],
            },
            reading::Alone::IsEmpty => go::Expr::Binary {
                operator: Operator::Equality(Equality::Equal),
                left: Box::new(self.length(of, value)),
                right: Box::new(zero),
            },
            reading::Alone::First => self.helped(HelperName::GetElement, None, vec![value, zero]),
            reading::Alone::Last => self.helped(HelperName::LastElement, None, vec![value]),
            reading::Alone::ToVec => self.support.cloned(result, value),
            reading::Alone::IsSorted if may_hold_nan(of) => {
                self.helped(HelperName::IsSorted, None, vec![value])
            }
            reading::Alone::IsSorted => {
                self.support.packages.insert(Package::Slices);
                go::Expr::Call {
                    callee: go::Callee::IsSorted,
                    arguments: vec![value],
                }
            }
            reading::Alone::ConcatTexts => {
                let joined = vec![value, go::Expr::Text(String::new())];
                self.of_strings(go::StringsFunction::Join, joined)
            }
            reading::Alone::ConcatSlices => {
                self.support.packages.insert(Package::Slices);
                let callee = go::Callee::ConcatSlices;
                let arguments = vec![value];
                let joined = go::Expr::Call { callee, arguments };
                self.support.cloned_elements(result, joined)
            }
            reading::Alone::ConcatChars => go::Expr::Call {
                callee: go::Callee::ConcatChars,
                arguments: vec![value],
            },
            reading::Alone::Members => self.helped(HelperName::KeysOf, None, vec![value]),
            reading::Alone::Values => self.helped(HelperName::ValuesOfMap, None, vec![value]),
            reading::Alone::Entries => self.helped(HelperName::EntriesOf, None, vec![value]),
            reading::Alone::OfText(method) => self.read_text_alone(method, value),
        }
    }

    fn length(&self, of: &Type, value: go::Expr) -> go::Expr {
        let callee = match ty(self.support.named, of) {
            go::Type::Map(..) => go::Callee::LenOfMap,
            _ => go::Callee::Len,
        };
        let arguments = vec![value];
        go::Expr::Call { callee, arguments }
    }

    fn contains(&mut self, element: &Type, values: go::Expr, sought: go::Expr) -> go::Expr {
        let derived = Derived::Equality;
        match self.support.derivation(derived, element) {
            None => {
                self.support.packages.insert(Package::Slices);
                go::Expr::Call {
                    callee: go::Callee::Contains,
                    arguments: vec![values, sought],
                }
            }
            Some(by) => {
                let equal = go::Expr::Function { derived, by };
                let arguments = vec![values, sought, equal];
                self.helped(HelperName::ContainsElement, None, arguments)
            }
        }
    }

    pub(super) fn deduplicated(&mut self, element: &Type, values: go::Expr) -> go::Expr {
        let derived = Derived::Equality;
        match self.support.derivation(derived, element) {
            None => {
                self.support.packages.insert(Package::Slices);
                go::Expr::Call {
                    callee: go::Callee::Compact,
                    arguments: vec![values],
                }
            }
            Some(by) => {
                let equal = go::Expr::Function { derived, by };
                self.helped(HelperName::DedupElements, None, vec![values, equal])
            }
        }
    }

    pub(super) fn arguments<'s, Alone: Copy, With: Copy, WithTwo: Copy>(
        &mut self,
        method: &'s Method<Alone, With, WithTwo, Box<Expr<Type>>>,
    ) -> (
        Vec<go::Statement>,
        Method<Alone, With, WithTwo, Argument<'s>>,
    ) {
        match method.borrowed() {
            Method::Alone(method) => (Vec::new(), Method::Alone(method)),
            Method::With(method, source) => {
                let Lifted { before, value } = self.value(source);
                (before, Method::With(method, (&source.ty, value)))
            }
            Method::WithTwo(method, [first, second]) => {
                let (before, [one, other]) = self.pair(first, second);
                let arguments = [(&first.ty, one), (&second.ty, other)];
                (before, Method::WithTwo(method, arguments))
            }
        }
    }

    pub(super) fn changed_by(
        &mut self,
        method: Changing<Argument<'_>>,
        place: go::Target,
        read: go::Expr,
    ) -> go::Statement {
        match method {
            Changing::Alone(changing::Alone::ToAscii(case)) => go::Statement::Assign {
                place,
                value: self.helped(to_ascii(case), None, vec![read]),
            },
            Changing::Alone(changing::Alone::TextToAscii(case)) => go::Statement::Assign {
                place,
                value: self.text_to_ascii(case, read),
            },
            Changing::Alone(changing::Alone::Reverse) => {
                self.support.packages.insert(Package::Slices);
                go::Statement::Call {
                    callee: go::Callee::Reverse,
                    arguments: vec![read],
                }
            }
            Changing::Alone(changing::Alone::Sort) => {
                self.support.packages.insert(Package::Slices);
                go::Statement::Call {
                    callee: go::Callee::Sort,
                    arguments: vec![read],
                }
            }
            Changing::With(changing::With::Truncate, (_, count)) => {
                self.called(HelperName::TruncateSlice, vec![read.address(), count])
            }
            Changing::With(changing::With::TruncateText, (_, length)) => {
                self.called(HelperName::TruncateText, vec![read.address(), length])
            }
            Changing::WithTwo(changing::WithTwo::InsertText, [(_, index), (_, inserted)]) => self
                .called(
                    HelperName::InsertText,
                    vec![read.address(), index, inserted],
                ),
            Changing::WithTwo(changing::WithTwo::Insert, [(_, index), (ty, value)]) => {
                let arguments = vec![read.address(), index, self.generic(ty, value)];
                self.called(HelperName::InsertElement, arguments)
            }
            Changing::WithTwo(changing::WithTwo::Swap, [(_, first), (_, second)]) => {
                self.called(HelperName::SwapElements, vec![read, first, second])
            }
            Changing::With(changing::With::Push, (_, value)) => go::Statement::Assign {
                place,
                value: go::Expr::Call {
                    callee: go::Callee::Append,
                    arguments: vec![read, value],
                },
            },
            Changing::With(changing::With::Extend, (_, values)) => extended(place, read, values),
            Changing::With(changing::With::ExtendCloned, (ty, values)) => {
                extended(place, read, self.support.cloned_elements(ty, values))
            }
            Changing::With(changing::With::Append, (_, from)) => {
                self.called(HelperName::MoveElements, vec![read.address(), from])
            }
            Changing::With(changing::With::Retain, (_, keep)) => {
                self.called(HelperName::RetainElements, vec![read.address(), keep])
            }
            Changing::With(changing::With::RetainEntries, (_, keep)) => {
                self.called(HelperName::RetainEntries, vec![read, keep])
            }
            Changing::With(changing::With::RetainMembers, (_, keep)) => {
                self.called(HelperName::RetainMembers, vec![read, keep])
            }
            Changing::With(changing::With::CopyEntries, (_, from)) => {
                self.support.packages.insert(Package::Maps);
                go::Statement::Call {
                    callee: go::Callee::CopyEntries,
                    arguments: vec![read, from],
                }
            }
            Changing::With(changing::With::InsertEntries, (_, iterator)) => {
                self.called(HelperName::InsertEntries, vec![read, iterator])
            }
            Changing::With(changing::With::InsertMembers, (_, iterator)) => {
                self.called(HelperName::InsertMembers, vec![read, iterator])
            }
            Changing::With(changing::With::AddMember, (_, index)) => {
                let of = Box::new(place);
                go::Statement::Assign {
                    place: go::Target::Element { of, index },
                    value: go::Expr::Literal {
                        ty: go::Type::Empty,
                        values: Vec::new(),
                    },
                }
            }
            Changing::With(changing::With::DeleteKey, (_, key)) => go::Statement::Call {
                callee: go::Callee::Delete,
                arguments: vec![read, key],
            },
            Changing::WithTwo(changing::WithTwo::SetValue, [(_, index), (_, value)]) => {
                let of = Box::new(place);
                let place = go::Target::Element { of, index };
                go::Statement::Assign { place, value }
            }
        }
    }

    pub(super) fn taken_by(
        &mut self,
        method: Taking<Argument<'_>>,
        place: &go::Target,
    ) -> (go::Callee, Vec<go::Expr>) {
        let read = go::Expr::from(place);
        let (helper, arguments) = match method {
            Taking::Alone(taking::Alone::Last) => (HelperName::PopLast, vec![read.address()]),
            Taking::Alone(taking::Alone::LastChar) => (HelperName::PopChar, vec![read.address()]),
            Taking::Alone(taking::Alone::Entries) => (HelperName::TakeEntries, vec![read]),
            Taking::With(taking::With::Char, (_, index)) => {
                (HelperName::RemoveChar, vec![read.address(), index])
            }
            Taking::With(taking::With::Entry, (ty, key)) => {
                (HelperName::RemoveKey, vec![read, self.generic(ty, key)])
            }
            Taking::With(taking::With::Added, (ty, member)) => (
                HelperName::InsertMember,
                vec![read, self.generic(ty, member)],
            ),
            Taking::With(taking::With::Member, (ty, member)) => (
                HelperName::RemoveMember,
                vec![read, self.generic(ty, member)],
            ),
            Taking::With(taking::With::Element, (_, index)) => {
                (HelperName::RemoveElement, vec![read.address(), index])
            }
            Taking::With(taking::With::ElementBySwap, (_, index)) => {
                (HelperName::SwapRemove, vec![read.address(), index])
            }
            Taking::WithTwo(taking::WithTwo::Replaced, entry) => {
                let [key, value] = entry.map(|(ty, part)| self.generic(ty, part));
                (HelperName::InsertValue, vec![read, key, value])
            }
        };
        (self.helper(helper, None), arguments)
    }

    fn called(&mut self, helper: HelperName, arguments: Vec<go::Expr>) -> go::Statement {
        let callee = self.helper(helper, None);
        go::Statement::Call { callee, arguments }
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_read_by_with_each_method_then_returns_the_expression_of_go() {
        let cases = [
            ("Option<&u8>", "v.first()", "getElement(v, 0)"),
            ("Option<&u8>", "m.last()", "lastElement(*m)"),
            ("bool", "v.contains(&2)", "slices.Contains(v, 2)"),
            ("bool", "v.contains(b)", "slices.Contains(v, b)"),
            (
                "bool",
                "w.contains(v)",
                "containsElement(w, v, slices.Equal[[]uint8])",
            ),
            (
                "bool",
                "s.contains(&S::A)",
                "containsElement(s, S(SA{}), S.equal)",
            ),
            ("bool", "v.is_sorted()", "slices.IsSorted(v)"),
            ("bool", "o.is_sorted()", "slices.IsSorted(o)"),
            ("bool", "m[1..].is_sorted()", "slices.IsSorted((*m)[1:])"),
            ("bool", "t.is_sorted()", "slices.IsSorted(t)"),
            ("bool", "vec![0.5].is_sorted()", "isSorted([]float64{0.5})"),
            ("bool", "vec![&0.5].is_sorted()", "isSorted([]float64{0.5})"),
            ("Vec<u8>", "v.to_vec()", "slices.Clone(v)"),
            ("Vec<S>", "s.to_vec()", "cloneSlices(S.clone)(s)"),
            ("String", "t.join(\", \")", "strings.Join(t, \", \")"),
            ("String", "t.concat()", "strings.Join(t, \"\")"),
            ("Vec<u8>", "w.join(b)", "joinSlices(w, []uint8{b})"),
            ("Vec<u8>", "w.join(o)", "joinSlices(w, o)"),
            ("Vec<u8>", "w.concat()", "slices.Concat(w...)"),
            (
                "Vec<S>",
                "vec![s].join(&S::A)",
                "cloneSlices(S.clone)(joinSlices([][]S{s}, []S{SA{}}))",
            ),
            (
                "Vec<S>",
                "vec![s].concat()",
                "cloneSlices(S.clone)(slices.Concat([][]S{s}...))",
            ),
            ("Vec<u8>", "Vec::with_capacity(i)", "make([]uint8, 0, i)"),
            (
                "Vec<u8>",
                "Vec::with_capacity(usize::MAX)",
                "make([]uint8, 0, itself[uint](math.MaxUint))",
            ),
            (
                "Vec<u8>",
                "Vec::with_capacity(i + 1)",
                "make([]uint8, 0, add(i, 1))",
            ),
            (
                "Vec<u8>",
                "Vec::with_capacity(4_294_967_296)",
                "make([]uint8, 0, itself[uint](4294967296))",
            ),
        ];
        for (ty, value, expected) in cases {
            let source = format!(
                "#[derive(Clone, PartialEq)] enum S {{ A, B(Vec<u8>) }}
                fn f<'a>(v: &'a Vec<u8>, m: &'a mut Vec<u8>, w: Vec<Vec<u8>>, s: &[S], b: &u8, i: usize, t: Vec<&str>, o: &[u8]) -> {ty} {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn {expected}");
            assert!(file.lines().any(|line| line == expected), "{value}: {file}");
        }
    }

    #[test]
    fn when_read_by_with_order_of_a_parameter_then_returns_a_helper_as_it_may_be_a_float() {
        let source = "fn f<T: PartialOrd>(v: &[T]) -> bool { v.is_sorted() }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let mut lines = file.lines();
        assert!(lines.any(|line| line == "\treturn isSorted(v)"), "{file}");
    }

    #[test]
    fn when_read_by_with_another_set_then_returns_the_helper_with_both_sets_in_their_order() {
        let cases = [
            ("bool", "s.is_subset(r)", "isSubset(s, r)"),
            ("bool", "r.is_superset(&s)", "isSuperset(r, s)"),
            ("bool", "s.is_disjoint(m)", "isDisjoint(s, *m)"),
            ("Vec<&u8>", "r.union(m).collect()", "unionOf(r, *m)"),
            (
                "Vec<&u8>",
                "m.intersection(r).collect()",
                "intersectionOf(*m, r)",
            ),
            (
                "Vec<u8>",
                "s.difference(r).copied().collect()",
                "differenceOf(s, r)",
            ),
            (
                "Vec<&u8>",
                "r.symmetric_difference(&w[0]).collect()",
                "symmetricDifferenceOf(r, w[0])",
            ),
            (
                "usize",
                "s.union(r).count()",
                "countIter(iterSlice(unionOf(s, r)))",
            ),
            ("HashSet<u8>", "&s | r", "setOf(unionOf(s, r))"),
            ("HashSet<u8>", "r & &s", "setOf(intersectionOf(r, s))"),
            ("HashSet<u8>", "&*m - r", "setOf(differenceOf(*m, r))"),
            (
                "HashSet<u8>",
                "g(r) ^ g(&s)",
                "setOf(symmetricDifferenceOf(G(r), G(s)))",
            ),
            (
                "HashSet<u8>",
                "&(&s | r) - r",
                "setOf(differenceOf(setOf(unionOf(s, r)), r))",
            ),
        ];
        for (ty, value, expected) in cases {
            let source = format!(
                "use std::collections::HashSet; fn g(a: &HashSet<u8>) -> &HashSet<u8> {{ a }}
                fn f<'a>(s: HashSet<u8>, r: &'a HashSet<u8>, m: &'a mut HashSet<u8>, w: &'a [HashSet<u8>]) -> {ty} {{ {value} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn {expected}");
            assert!(file.lines().any(|line| line == expected), "{value}: {file}");
        }
    }

    #[test]
    fn when_changed_by_with_each_method_then_returns_the_statement_of_go() {
        let cases = [
            ("v.insert(1, 2);", "insertElement(&v, 1, 2)"),
            ("m.insert(i, 2);", "insertElement(m, i, 2)"),
            ("w[i].insert(0, 2);", "insertElement(&w[i], 0, 2)"),
            ("v.truncate(i);", "truncateSlice(&v, i)"),
            ("m.truncate(1);", "truncateSlice(m, 1)"),
            ("v.swap(i, 1);", "swapElements(v, i, 1)"),
            ("m.swap(0, i);", "swapElements(*m, 0, i)"),
            ("v.reverse();", "slices.Reverse(v)"),
            ("m.reverse();", "slices.Reverse(*m)"),
            ("w[g(i)].reverse();", "slices.Reverse(w[G(i)])"),
            ("v.sort();", "slices.Sort(v)"),
            ("v.sort_unstable();", "slices.Sort(v)"),
            ("m.sort();", "slices.Sort(*m)"),
            ("m[1..].sort();", "slices.Sort((*m)[1:])"),
            ("w[g(i)].sort();", "slices.Sort(w[G(i)])"),
            (
                "for r in &mut w { r.sort(); }",
                "for index := range w {
                var r *[]uint8 = &w[index]
                slices.Sort(*r)
                }",
            ),
            (
                "if let E::V(a, _) = e { a.sort(); }",
                "asEV, isEV := (*e).(EV)
                if isEV {
                var a *[]uint8 = &asEV.Field0
                slices.Sort(*a)
                *e = asEV
                }",
            ),
            ("v.extend(o);", "v = append(v, o...)"),
            ("m.extend(&o);", "*m = append(*m, o...)"),
            (
                "v.extend(o.iter());",
                "v = append(v, collectIter(iterSlice(o))...)",
            ),
            (
                "w[g(i)].extend(o);",
                "var index uint = G(i)
                w[index] = append(w[index], o...)",
            ),
            ("v.extend_from_slice(&o);", "v = append(v, o...)"),
            (
                "s.extend_from_slice(&p);",
                "s = append(s, cloneSlices(S.clone)(p)...)",
            ),
            ("v.append(m);", "moveElements(&v, m)"),
            ("m.append(&mut w[i]);", "moveElements(m, &w[i])"),
            (
                "v.append(&mut vec![1]);",
                "moveElements(&v, new([]uint8{1}))",
            ),
            (
                "v.retain(|x| *x > 1);",
                "retainElements(&v, func(x uint8) bool { return x > 1 })",
            ),
            (
                "if let E::V(a, b) = e { a.append(b) }",
                "asEV, isEV := (*e).(EV)
                if isEV {
                var a *[]uint8 = &asEV.Field0
                var b *[]uint8 = &asEV.Field1
                moveElements(a, b)
                *e = asEV
                }",
            ),
            (
                "if let E::V(_, b) = e { v.append(b) }",
                "asEV, isEV := (*e).(EV)
                if isEV {
                var b *[]uint8 = &asEV.Field1
                moveElements(&v, b)
                *e = asEV
                }",
            ),
            (
                "w[g(i)].swap(g(0), 1);",
                "var index uint = G(i)
                _ = w[index]
                swapElements(w[index], G(0), 1)",
            ),
            (
                "v.insert(i, { i = 2; 3 });",
                "var value2 uint = i
                var value uint8
                {
                i = 2
                value = 3
                }
                insertElement(&v, value2, value)",
            ),
            ("s.insert(0, S::A);", "insertElement(&s, 0, S(SA{}))"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "#[derive(Clone)] enum S {{ A, B(Vec<u8>) }} enum E {{ V(Vec<u8>, Vec<u8>), W }}
                fn g(a: usize) -> usize {{ a }}
                fn f(mut v: Vec<u8>, m: &mut Vec<u8>, mut w: Vec<Vec<u8>>, mut s: Vec<S>, mut i: usize, o: Vec<u8>, p: Vec<S>, e: &mut E) {{ {body} }}"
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
    fn when_change_with_sort_of_a_value_in_a_map_then_returns_no_store_as_it_is_sorted_in_place() {
        let cases = [
            (
                "use std::collections::HashMap; fn f(m: &mut HashMap<u8, Vec<u8>>) { m.get_mut(&1).unwrap().sort(); }",
                "var value []uint8 = unwrapOption(getValue(*m, 1))
                slices.Sort(value)",
            ),
            (
                "use std::collections::HashMap; struct S { v: Vec<u8> } fn f(m: &mut HashMap<u8, S>) { m.get_mut(&1).unwrap().v.sort(); }",
                "var value S = unwrapOption(getValue(*m, 1))
                slices.Sort(value.V)",
            ),
        ];
        for (source, expected) in cases {
            let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{source}");
        }
    }

    #[test]
    fn when_change_with_dedup_in_each_place_then_returns_the_vector_stored_there() {
        let cases = [
            (
                "fn f(mut v: Vec<u8>) { v.dedup(); }",
                "v = slices.Compact(v)",
            ),
            (
                "fn f(v: &mut Vec<u8>) { v.dedup(); }",
                "*v = slices.Compact(*v)",
            ),
            (
                "fn f(mut v: Box<Vec<u8>>) { v.dedup(); }",
                "*v = slices.Compact(*v)",
            ),
            (
                "struct S { v: Vec<u8> } fn f(s: &mut S) { s.v.dedup(); }",
                "s.V = slices.Compact(s.V)",
            ),
            (
                "fn f(mut v: Vec<Vec<u8>>) { v[0].dedup(); }",
                "v[0] = slices.Compact(v[0])",
            ),
            (
                "fn g() -> usize { 0 } fn f(mut v: Vec<Vec<u8>>) { v[g()].dedup(); }",
                "var index uint = G()
                v[index] = slices.Compact(v[index])",
            ),
            (
                "use std::collections::HashMap; fn g() -> u8 { 0 } fn f(m: &mut HashMap<u8, Vec<u8>>) { m.get_mut(&g()).unwrap().dedup(); }",
                "var key uint8 = G()
                (*m)[key] = slices.Compact(unwrapOption(getValue(*m, key)))",
            ),
            (
                "fn f(mut o: Option<Vec<u8>>) { if let Some(v) = &mut o { v.dedup(); } }",
                "if o.some {
                var v *[]uint8 = &o.value
                *v = slices.Compact(*v)
                }",
            ),
            (
                "enum E { A(Vec<u8>), B } fn f(e: &mut E) { match e { E::A(v) => v.dedup(), E::B => {} } }",
                "switch variant := (*e).(type) {
                case EA:
                var v *[]uint8 = &variant.Field0
                *v = slices.Compact(*v)
                *e = variant
                case EB:
                default:
                panic(\"unreachable\")
                }",
            ),
            (
                "fn f(mut v: Vec<Vec<u8>>) { for w in &mut v { w.dedup(); } }",
                "for index := range v {
                var w *[]uint8 = &v[index]
                *w = slices.Compact(*w)
                }",
            ),
        ];
        for (source, expected) in cases {
            let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{source}");
        }
    }

    #[test]
    fn when_deduplicated_with_each_element_then_returns_a_helper_for_an_equality_of_its_own() {
        let by_hand = "struct H { n: u8 } impl PartialEq for H { fn eq(&self, other: &H) -> bool { self.n / 2 == other.n / 2 } }";
        let cases = [
            ("", "f(v: &mut Vec<f32>)", "slices.Compact(*v)"),
            ("", "f(v: &mut Vec<()>)", "slices.Compact(*v)"),
            ("", "f(v: &mut Vec<&(u8, char)>)", "slices.Compact(*v)"),
            (
                "",
                "f(v: &mut Vec<Vec<u8>>)",
                "dedupElements(*v, slices.Equal[[]uint8])",
            ),
            (
                "",
                "f(v: &mut Vec<Box<u8>>)",
                "dedupElements(*v, equalBoxes(same[uint8]))",
            ),
            (
                "",
                "f<T: PartialEq>(v: &mut Vec<T>)",
                "dedupElements(*v, equalT)",
            ),
            (by_hand, "f(v: &mut Vec<H>)", "dedupElements(*v, H.Eq)"),
            (by_hand, "f(v: &mut Vec<&H>)", "dedupElements(*v, H.Eq)"),
            (
                by_hand,
                "f(v: &mut Vec<Option<H>>)",
                "dedupElements(*v, equalOptions(H.Eq))",
            ),
        ];
        for (declared, header, expected) in cases {
            let source = format!("{declared} fn {header} {{ v.dedup(); }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\t*v = {expected}");
            assert!(
                file.lines().any(|line| line == expected),
                "{header}: {file}"
            );
        }
    }

    #[test]
    fn when_changed_by_with_retain_of_a_map_then_returns_a_call_with_a_pointer_to_the_value() {
        let cases = [
            (
                "m.retain(|k, v| *k < *v);",
                "retainEntries(m, func(k uint8, v *uint8) bool { return k < *v })",
            ),
            ("m.retain(kept);", "retainEntries(m, Kept)"),
            (
                "r.retain(|&k, v| k > 1);",
                "retainEntries(*r, func(k uint8, v *[]uint8) bool { return k > 1 })",
            ),
            (
                "r.retain(|_, v| { v.push(1); v.len() > 2 });",
                "retainEntries(*r, func(value uint8, v *[]uint8) bool {
                *v = append(*v, 1)
                return uint(len(*v)) > 2
                })",
            ),
            (
                "n.get_mut(&1).unwrap().retain(kept);",
                "var value map[uint8]uint8 = unwrapOption(getValue(n, 1))
                retainEntries(value, Kept)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn kept(k: &u8, v: &mut u8) -> bool {{ *v += *k; *v > 1 }}
                fn f(mut m: HashMap<u8, u8>, r: &mut HashMap<u8, Vec<u8>>, mut n: HashMap<u8, HashMap<u8, u8>>) {{ {body} }}"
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
    fn when_changed_by_with_extend_of_a_map_or_set_then_returns_the_place_before_what_is_added() {
        let cases = [
            ("m.extend(n);", "maps.Copy(m, n)"),
            ("m.extend(&n);", "maps.Copy(m, n)"),
            ("r.extend(r.clone());", "maps.Copy(*r, maps.Clone(*r))"),
            ("s.extend(s.clone());", "maps.Copy(s, maps.Clone(s))"),
            ("m.extend(p);", "insertEntries(m, iterSlice(p))"),
            (
                "r.extend(p.iter().copied());",
                "insertEntries(*r, iterSlice(p))",
            ),
            ("m.extend(t);", "insertEntries(m, iterSlice(keysOf(t)))"),
            ("s.extend(&v);", "insertMembers(s, iterSlice(v))"),
            (
                "s.extend(v.iter().map(|y| y + 1));",
                "insertMembers(s, mapIter(iterSlice(v), func(y uint8) uint8 { return add(y, 1) }))",
            ),
            (
                "w[g(i)].extend(vec![a]);",
                "var index uint = G(i)
                _ = w[index]
                insertMembers(w[index], iterSlice([]uint8{a}))",
            ),
            (
                "w[i].extend({ i = 1; v });",
                "var value2 uint = i
                _ = w[value2]
                var value []uint8
                {
                i = 1
                value = v
                }
                insertMembers(w[value2], iterSlice(value))",
            ),
            (
                "x.entry(a).or_default().extend(p);",
                "var value map[uint8]uint8 = orInsert(x, a, map[uint8]uint8{})
                insertEntries(value, iterSlice(p))",
            ),
            (
                "o.entry(a).or_default().extend(&s);",
                "var value map[uint8]struct{} = orInsert(o, a, map[uint8]struct{}{})
                maps.Copy(value, s)",
            ),
            (
                "o.get_mut(&a).unwrap().extend(v);",
                "var value map[uint8]struct{} = unwrapOption(getValue(o, a))
                insertMembers(value, iterSlice(v))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn g(a: usize) -> usize {{ a }}
                fn f(mut m: HashMap<u8, u8>, n: HashMap<u8, u8>, r: &mut HashMap<u8, u8>, mut s: HashSet<u8>, p: Vec<(u8, u8)>, t: HashSet<(u8, u8)>,
                    v: Vec<u8>, mut w: Vec<HashSet<u8>>, mut x: HashMap<u8, HashMap<u8, u8>>, mut o: HashMap<u8, HashSet<u8>>, a: u8, mut i: usize) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let has_import = file.contains("import \"maps\"");
            assert_eq!(has_import, file.contains("maps."), "{body}: {file}");
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_taken_by_with_each_method_then_returns_the_helper_that_changes_the_vector() {
        let cases = [
            ("v.remove(i);", "removeElement(&v, i)"),
            ("m.remove(1);", "removeElement(m, 1)"),
            ("w[0].swap_remove(i);", "swapRemove(&w[0], i)"),
            ("i = m.swap_remove(1);", "i = swapRemove(m, 1)"),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn f(mut v: Vec<u8>, m: &mut Vec<usize>, mut w: Vec<Vec<u8>>, mut i: usize) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let found: Vec<&str> = lines.skip(1).take_while(|line| *line != "}").collect();
            assert_eq!(found, [format!("\t{expected}")], "{body}");
        }
    }

    #[test]
    fn when_taken_by_with_entries_of_a_map_then_returns_them_in_their_order_after_it_is_empty() {
        let cases = [
            (
                "a = m.drain().count();",
                "var value map[uint8]uint8 = takeEntries(m)
                a = countIter(iterSlice(entriesOf(value)))",
            ),
            (
                "for (k, v) in r.drain() { a = g(k, v); }",
                "var value map[uint8]uint8 = takeEntries(*r)
                for k, v := range inOrder(value) {
                a = G(k, v)
                }",
            ),
            (
                "n.entry(1).or_default().drain();",
                "var value map[uint8]uint8 = orInsert(n, 1, map[uint8]uint8{})
                var value2 map[uint8]uint8 = takeEntries(value)
                iterSlice(entriesOf(value2))",
            ),
            (
                "for (k, mut v) in m.into_iter() { v += 1; a = g(k, v); }",
                "for k, v := range inOrder(m) {
                v = add(v, 1)
                a = G(k, v)
                }",
            ),
            (
                "a = m.into_keys().count() + n.into_values().count();",
                "a = add(countIter(iterSlice(keysOf(m))), countIter(iterSlice(valuesOfMap(n))))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap; fn g(k: u8, v: u8) -> usize {{ 1 }}
                fn f(mut m: HashMap<u8, u8>, r: &mut HashMap<u8, u8>, mut n: HashMap<u8, HashMap<u8, u8>>, mut a: usize) {{ {body} }}"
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
    fn when_changed_with_member_of_a_set_then_returns_a_helper_only_for_a_used_answer() {
        let cases = [
            ("s.insert(a);", "s[a] = struct{}{}"),
            ("let _ = s.insert(a);", "s[a] = struct{}{}"),
            ("r.insert(1);", "(*r)[1] = struct{}{}"),
            ("e.insert(E::B(a));", "e[EB{Field0: a}] = struct{}{}"),
            (
                "s.retain(|c| *c > 1);",
                "retainMembers(s, func(c uint8) bool { return c > 1 })",
            ),
            (
                "r.retain(|&c| c > 1);",
                "retainMembers(*r, func(c uint8) bool { return c > 1 })",
            ),
            ("s.remove(&a);", "delete(s, a)"),
            ("e.remove(&E::A);", "delete(e, EA{})"),
            ("b = s.insert(a);", "b = insertMember(s, a)"),
            ("b = r.remove(&a);", "b = removeMember(*r, a)"),
            (
                "b = e.insert(E::B(a));",
                "b = insertMember(e, E(EB{Field0: a}))",
            ),
            ("b = e.remove(&E::A);", "b = removeMember(e, E(EA{}))"),
            (
                "s.insert({ r.remove(&1); a });",
                "var value uint8
                {
                delete(*r, 1)
                value = a
                }
                s[value] = struct{}{}",
            ),
            (
                "m.entry(a).or_default().insert(1);",
                "var value map[uint8]struct{} = orInsert(m, a, map[uint8]struct{}{})
                value[1] = struct{}{}",
            ),
            (
                "m.get_mut(&a).unwrap().retain(|c| *c > 1);",
                "var value map[uint8]struct{} = unwrapOption(getValue(m, a))
                retainMembers(value, func(c uint8) bool { return c > 1 })",
            ),
            (
                "b = m.entry(a).or_default().insert(1);",
                "var value map[uint8]struct{} = orInsert(m, a, map[uint8]struct{}{})
                b = insertMember(value, 1)",
            ),
            (
                "b = s.len() == 1 && s.insert(1);",
                "if uint(len(s)) == 1 {
                b = insertMember(s, 1)
                } else {
                b = false
                }",
            ),
            (
                "g(s.len(), s.insert(1), s.contains(&1));",
                "var value uint = uint(len(s))
                var value2 bool = insertMember(s, 1)
                G(value, value2, hasKey(s, 1))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; #[derive(PartialEq, Eq, Hash)] enum E {{ A, B(u8) }}
                fn g(a: usize, b: bool, c: bool) {{}}
                fn f(mut s: HashSet<u8>, r: &mut HashSet<u8>, mut e: HashSet<E>, mut m: HashMap<u8, HashSet<u8>>, a: u8, mut b: bool) {{ {body} }}"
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
}
