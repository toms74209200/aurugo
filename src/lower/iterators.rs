use std::rc::Rc;

use crate::collections::{Reading, reading};
use crate::go;
use crate::library::LastBy;
use crate::lower::integers::typed;
use crate::lower::loops::may_reach_surrogates;
use crate::lower::{Lifted, Lowering, converted, pointee, ty, type_argument};
use crate::method::Method;
use crate::names::{ExportedName, HelperName};
use crate::primitive::{Cut, Derived, Extreme, Integer, Limit};
use crate::program::{
    Adapter, AdapterAlone, AdapterWith, Consumer, ConsumerAlone, ConsumerWith, ConsumerWithTwo,
    Counted, Effect, Expr, InTurn, Kind, LentRange, Seeking, Total, Type, Walk,
};
use crate::texts;

fn numbers_between(limit: Limit) -> HelperName {
    match limit {
        Limit::Excluded => HelperName::IterRangeOf,
        Limit::Included => HelperName::IterInclusiveOf,
    }
}

fn without_stops(into: &Type) -> &Type {
    match into {
        Type::Option(inside) | Type::Result(inside, _) => without_stops(inside),
        into => into,
    }
}

impl Lowering<'_, '_> {
    pub(super) fn numbers(&mut self, of: Counted<Integer>, cut: &Cut<Box<Expr<Type>>>) -> Lifted {
        let (start, end, helper) = match cut {
            Cut::From(start) => return self.numbers_from(of, start),
            Cut::Between([start, end], Limit::Excluded) => (start, end, HelperName::IterRange),
            Cut::Between([start, end], Limit::Included) => (start, end, HelperName::IterInclusive),
        };
        let (before, ends) = self.pair(start, end);
        let value = match of {
            Counted::Integers(of) => self.helped(helper, None, typed(of, ends).into()),
            Counted::Chars => {
                let has_surrogates = may_reach_surrogates(&ends[0], &ends[1]);
                let numbers = self.helped(helper, None, ends.into());
                match has_surrogates {
                    true => self.only_chars(numbers),
                    false => numbers,
                }
            }
        };
        Lifted { before, value }
    }

    pub(super) fn numbers_of(&mut self, limit: Limit, range: &Expr<Type>) -> Lifted {
        let Lifted { before, value } = self.value(range);
        let numbers = self.helped(numbers_between(limit), None, vec![value]);
        let value = match &range.ty {
            Type::Range(_, end) if **end == Type::Char => self.only_chars(numbers),
            _ => numbers,
        };
        Lifted { before, value }
    }

    pub(super) fn numbers_lent(&mut self, lent: LentRange, range: &Expr<Type>) -> Lifted {
        let Lifted { before, value } = self.value(range);
        let helper = match lent {
            LentRange::Excluded => HelperName::LendRange,
            LentRange::From => HelperName::LendFrom,
        };
        let value = self.helped(helper, None, vec![value]);
        Lifted { before, value }
    }

    fn only_chars(&mut self, runes: go::Expr) -> go::Expr {
        let is_char = go::UnicodeFunction::IsValid;
        self.support.packages.insert(is_char.package());
        let arguments = vec![runes, go::Expr::Unicode(is_char)];
        self.helped(HelperName::FilterIter, None, arguments)
    }

    fn numbers_from(&mut self, of: Counted<Integer>, start: &Expr<Type>) -> Lifted {
        let Lifted { before, value } = self.value(start);
        let value = match of {
            Counted::Chars => self.helped(HelperName::IterRunesFrom, None, vec![value]),
            Counted::Integers(of) => {
                let ty = type_argument(&go::Type::Integer(of), std::slice::from_ref(&value));
                let start = match ty {
                    Some(ty) => converted(value, ty),
                    None => value,
                };
                self.helped(HelperName::IterFrom, None, vec![start])
            }
        };
        Lifted { before, value }
    }

    fn numbers_by(&mut self, of: Integer, cut: &Cut<Box<Expr<Type>>>, step: &Expr<Type>) -> Lifted {
        let helper = match cut {
            Cut::From(_) => HelperName::IterFromBy,
            Cut::Between(_, Limit::Excluded) => HelperName::IterRangeBy,
            Cut::Between(_, Limit::Included) => HelperName::IterInclusiveBy,
        };
        let ends = cut.ends().iter().map(|end| &**end);
        let (before, arguments) = self.operands(ends.chain([step]));
        let ty = type_argument(&go::Type::Integer(of), &arguments[..cut.ends().len()]);
        let mut arguments = arguments.into_iter();
        let start = arguments.next().map(|start| match ty {
            Some(ty) => converted(start, ty),
            None => start,
        });
        let arguments = start.into_iter().chain(arguments);
        let value = self.helped(helper, None, arguments.collect());
        Lifted { before, value }
    }

    pub(super) fn adapted(
        &mut self,
        into: &Type,
        iterator: &Expr<Type>,
        adapter: &Adapter<Box<Expr<Type>>>,
    ) -> Lifted {
        let (before, helper, values) = match adapter {
            Adapter::With(AdapterWith::StepBy, step)
                if let Kind::Counted {
                    of: Counted::Integers(of),
                    cut,
                } = &iterator.kind =>
            {
                return self.numbers_by(*of, cut, step);
            }
            Adapter::With(adapter, argument) => {
                let (before, values) = self.pair(iterator, argument);
                let helper = match adapter {
                    AdapterWith::Map => HelperName::MapIter,
                    AdapterWith::Filter => HelperName::FilterIter,
                    AdapterWith::FilterMap => HelperName::FilterMapIter,
                    AdapterWith::SkipWhile => HelperName::SkipWhileIter,
                    AdapterWith::TakeWhile => HelperName::TakeWhileIter,
                    AdapterWith::MapWhile => HelperName::MapWhileIter,
                    AdapterWith::Inspect => HelperName::InspectIter,
                    AdapterWith::Zip => HelperName::ZipIter,
                    AdapterWith::ZipIndexed => HelperName::ZipIndexed,
                    AdapterWith::Chain => HelperName::ChainIter,
                    AdapterWith::Skip => HelperName::SkipIter,
                    AdapterWith::Take => HelperName::TakeIter,
                    AdapterWith::StepBy => HelperName::StepByIter,
                };
                (before, helper, values)
            }
            Adapter::Alone(AdapterAlone::Enumerate) => {
                let Lifted { before, value } = self.value(iterator);
                let value = self.helped(HelperName::EnumerateIter, None, vec![value]);
                return Lifted { before, value };
            }
            Adapter::Alone(AdapterAlone::Fuse) => {
                let Lifted { before, value } = self.value(iterator);
                let value = self.helped(HelperName::FuseIter, None, vec![value]);
                return Lifted { before, value };
            }
            Adapter::Alone(AdapterAlone::Rev(last_by)) => {
                self.support.last_by = self.support.last_by.max(*last_by);
                let Lifted { before, value } = self.value(iterator);
                let value = self.helped(HelperName::RevIter, None, vec![value]);
                return Lifted { before, value };
            }
            Adapter::Alone(AdapterAlone::Flatten(in_turn)) => {
                let Lifted { before, value } = self.value(iterator);
                let made = match in_turn {
                    InTurn::Iterator => None,
                    InTurn::Elements => Some(HelperName::IterSlice),
                    InTurn::Option => Some(HelperName::IterOption),
                    InTurn::Range(limit) => Some(numbers_between(*limit)),
                };
                let value = made.into_iter().fold(value, |value, made| {
                    self.support.helpers.insert(made);
                    let made = go::Expr::Helper(made);
                    self.helped(HelperName::MapIter, None, vec![value, made])
                });
                let value = self.helped(HelperName::FlattenIter, None, vec![value]);
                return Lifted { before, value };
            }
            Adapter::Alone(AdapterAlone::Cloned) => {
                let source = self.value(iterator);
                let derived = Derived::Clone;
                let items = into.inside_of();
                let by = items
                    .into_iter()
                    .find_map(|item| self.support.derivation(derived, item));
                let Some(by) = by else {
                    return source;
                };
                let clone = go::Expr::Function { derived, by };
                (source.before, HelperName::MapIter, [source.value, clone])
            }
        };
        let value = self.helped(helper, None, values.into());
        Lifted { before, value }
    }

    fn gathered(
        &mut self,
        all: HelperName,
        (iterator, values): (&Type, Vec<go::Expr>),
        into: &Type,
    ) -> go::Expr {
        let (until, item, inside) = match (iterator, into) {
            (Type::Iterator(item, _), Type::Option(inside)) if let Type::Option(item) = &**item => {
                (HelperName::UntilNone, item, inside)
            }
            (Type::Iterator(item, _), Type::Result(inside, _))
                if let Type::Result(item, _) = &**item =>
            {
                (HelperName::UntilErr, item, inside)
            }
            _ => return self.helped(all, None, values),
        };
        let gather = match &**inside {
            Type::Option(_) | Type::Result(..) => {
                let outside = self.scope.enter();
                let name = self.scope.introduce("it");
                let iterator = Type::Iterator(Rc::clone(item), Effect::Nothing);
                let values = vec![go::Expr::Local(name.clone())];
                let gathered = self.gathered(all, (&iterator, values), inside);
                self.scope.leave(outside);
                let named = self.support.named;
                go::Expr::Closure(go::Closure {
                    parameters: vec![(name, ty(named, &iterator))],
                    result: Some(ty(named, inside)),
                    body: vec![go::Statement::Return(Some(gathered))],
                })
            }
            _ => {
                self.support.helpers.insert(all);
                go::Expr::Helper(all)
            }
        };
        let arguments = values.into_iter().chain([gather]);
        self.helped(until, None, arguments.collect())
    }

    fn whole(&mut self, into: &Type, iterator: &Expr<Type>) -> Option<Lifted> {
        match (&iterator.kind, &iterator.ty, into) {
            (Kind::Iterated(Walk::Chars, text), _, Type::Vec(_)) => {
                let Lifted { before, value } = self.value(text);
                let value = self.read_text_alone(texts::Alone::Chars, value);
                Some(Lifted { before, value })
            }
            (Kind::Iterated(Walk::Elements(_), parts), _, Type::Vec(_))
                if let Kind::Read {
                    method:
                        Reading::Alone(
                            reading::Alone::Members
                            | reading::Alone::Values
                            | reading::Alone::Entries
                            | reading::Alone::OfText(_),
                        )
                        | Reading::With(reading::With::Combined(_) | reading::With::OfText(_), _),
                    ..
                } = parts.kind =>
            {
                Some(self.value(parts))
            }
            (Kind::Iterated(Walk::Chars, text), _, Type::String) => Some(self.value(text)),
            (Kind::Iterated(Walk::Elements(_), parts), Type::Iterator(item, _), Type::String) => {
                let Lifted { before, value } = self.value(parts);
                let concat = match ty(self.support.named, item) {
                    go::Type::Rune => reading::Alone::ConcatChars,
                    _ => reading::Alone::ConcatTexts,
                };
                let value = self.read_alone(concat, (&parts.ty, value), into);
                Some(Lifted { before, value })
            }
            _ => None,
        }
    }

    fn read_behind(&mut self, pointer: &Type, behind: &Type) -> go::Expr {
        let outside = self.scope.enter();
        let name = self.scope.introduce("value");
        self.scope.leave(outside);
        let read = go::Expr::Pointee(Box::new(go::Expr::Local(name.clone())));
        let named = self.support.named;
        go::Expr::Closure(go::Closure {
            parameters: vec![(name, ty(named, pointer))],
            result: Some(ty(named, behind)),
            body: vec![go::Statement::Return(Some(read))],
        })
    }

    pub(super) fn consumed(
        &mut self,
        into: &Type,
        iterator: &Expr<Type>,
        consumer: &Consumer<Box<Expr<Type>>>,
    ) -> Lifted {
        let helper = match consumer {
            Method::Alone(ConsumerAlone::Next) => {
                let Lifted { before, value } = self.value(iterator);
                let callee = go::Callee::Method {
                    receiver: Box::new(self.called_on(&iterator.ty, value)),
                    method: ExportedName::from("next").into(),
                };
                let arguments = Vec::new();
                let value = go::Expr::Call { callee, arguments };
                return Lifted { before, value };
            }
            Method::Alone(ConsumerAlone::NextBack(last_by)) => {
                self.support.last_by = self.support.last_by.max(*last_by);
                HelperName::NextBack
            }
            Method::Alone(ConsumerAlone::Count) => HelperName::CountIter,
            Method::Alone(ConsumerAlone::Len) => {
                self.support.last_by = LastBy::Counting;
                HelperName::LenOf
            }
            Method::Alone(ConsumerAlone::Last) => HelperName::LastIter,
            Method::Alone(ConsumerAlone::Extreme(extreme))
                if let Type::Iterator(item, _) = &iterator.ty
                    && let Some(behind) = pointee(item) =>
            {
                let helper = match extreme {
                    Extreme::Min => HelperName::MinByKeyIter,
                    Extreme::Max => HelperName::MaxByKeyIter,
                };
                let Lifted { before, value } = self.value(iterator);
                let read = self.read_behind(item, behind);
                let value = self.helped(helper, None, vec![value, read]);
                return Lifted { before, value };
            }
            Method::Alone(ConsumerAlone::Extreme(Extreme::Min)) => HelperName::MinIter,
            Method::Alone(ConsumerAlone::Extreme(Extreme::Max)) => HelperName::MaxIter,
            Method::Alone(ConsumerAlone::Total(total)) => match (total, without_stops(into)) {
                (Total::Sum, Type::Float(_)) => HelperName::SumFloats,
                (Total::Sum, _) => HelperName::SumIter,
                (Total::Product, Type::Float(_)) => HelperName::ProductFloats,
                (Total::Product, _) => HelperName::ProductIter,
            },
            Method::Alone(ConsumerAlone::Collect)
                if let Some(whole) = self.whole(into, iterator) =>
            {
                return whole;
            }
            Method::Alone(ConsumerAlone::Collect) => match without_stops(into) {
                Type::Unit => HelperName::ExhaustIter,
                Type::String => HelperName::CollectText,
                Type::HashMap(..) => HelperName::CollectMap,
                Type::HashSet(_) => HelperName::CollectSet,
                _ => HelperName::CollectIter,
            },
            Method::With(ConsumerWith::Nth, _) => HelperName::NthIter,
            Method::With(ConsumerWith::ForEach, _) => HelperName::ForEachIter,
            Method::With(ConsumerWith::ExtremeByKey(Extreme::Min), _) => HelperName::MinByKeyIter,
            Method::With(ConsumerWith::ExtremeByKey(Extreme::Max), _) => HelperName::MaxByKeyIter,
            Method::With(ConsumerWith::Seeking(seeking), _) => match seeking {
                Seeking::Any => HelperName::AnyIter,
                Seeking::All => HelperName::AllIter,
                Seeking::Find => HelperName::FindIter,
                Seeking::FindMap => HelperName::FindMapIter,
                Seeking::Position => HelperName::PositionIter,
            },
            Method::With(ConsumerWith::Rposition, _) => {
                self.support.last_by = LastBy::Counting;
                HelperName::RpositionIter
            }
            Method::WithTwo(ConsumerWithTwo::Fold, _) => HelperName::FoldIter,
        };
        let arguments = consumer.arguments().iter().map(|argument| &**argument);
        let operands: Vec<&Expr<Type>> = std::iter::once(iterator).chain(arguments).collect();
        let (before, values) = self.operands(operands.iter().copied());
        let values = operands.iter().zip(values);
        let values = values.map(|(operand, value)| self.generic(&operand.ty, value));
        let values = values.collect();
        let value = match consumer {
            Method::Alone(ConsumerAlone::Total(_) | ConsumerAlone::Collect) => {
                self.gathered(helper, (&iterator.ty, values), into)
            }
            _ => self.helped(helper, None, values),
        };
        Lifted { before, value }
    }
}

#[cfg(test)]
mod tests {
    use std::hash::{BuildHasher, RandomState};

    use crate::lower::{Shared, lower};
    use crate::modules::ModuleId;
    use crate::names::{HelperName, PackageName};
    use crate::parse::parse;
    use crate::resolve::resolve;

    #[test]
    fn when_value_with_arguments_of_the_program_then_returns_an_iterator_over_them() {
        let cases = [
            (
                "std::env::args().collect()",
                "return collectIter(programArgs())",
            ),
            (
                "let a: Vec<String> = env::args().collect(); a",
                "var a []string = collectIter(programArgs())\nreturn a",
            ),
            (
                "args().filter(|a| a.len() == 1).collect::<Vec<String>>()",
                "return collectIter(filterIter(programArgs(), func(a string) bool { return uint(len(a)) == 1 }))",
            ),
            (
                "let mut a = args(); a.next(); vec![a.next().unwrap()]",
                "var a Iterator[string] = programArgs()\na.Next()\nreturn []string{unwrapOption(a.Next())}",
            ),
            (
                "for a in args() { print!(\"{a}\"); } vec![]",
                "for a := range valuesOf(programArgs()) {\nfmt.Print(a)\n}\nreturn []string{}",
            ),
        ];
        for (body, expected) in cases {
            let source =
                format!("use std::env::{{self, args}}; fn f() -> Vec<String> {{ {body} }}");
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
    fn when_lower_with_chain_then_returns_a_helper_for_each_part() {
        let cases = [
            (
                "let b = v.iter().map(|a| *a > n).next();",
                "var b Option[bool] = mapIter(iterSlice(v), func(a uint8) bool { return a > n }).Next()
                _ = b",
            ),
            (
                "let b: Vec<u8> = v.into_iter().filter(|a| *a > n).collect();",
                "var b []uint8 = collectIter(filterIter(iterSlice(v), func(a uint8) bool { return a > n }))
                _ = b",
            ),
            (
                "let b: Vec<&Vec<u8>> = (&w).into_iter().collect();",
                "var b [][]uint8 = collectIter(iterSlice(w))
                _ = b",
            ),
            (
                "let b: Vec<Vec<u8>> = Box::new(w).into_iter().collect();",
                "var b [][]uint8 = collectIter(iterSlice(*new(w)))
                _ = b",
            ),
            (
                "let b = v.iter().copied().sum::<u8>();",
                "var b uint8 = sumIter(iterSlice(v))
                _ = b",
            ),
            (
                "let b = v.iter().cloned().sum::<u8>();",
                "var b uint8 = sumIter(iterSlice(v))
                _ = b",
            ),
            (
                "let b = v.iter().product::<u8>();",
                "var b uint8 = productIter(iterSlice(v))
                _ = b",
            ),
            (
                "let b = v.iter().count();",
                "var b uint = countIter(iterSlice(v))
                _ = b",
            ),
            (
                "let b = v.iter().last();",
                "var b Option[uint8] = lastIter(iterSlice(v))
                _ = b",
            ),
            (
                "let mut b = v.iter(); b.nth(2); b.by_ref().count();",
                "var b Iterator[uint8] = iterSlice(v)
                nthIter(b, 2)
                countIter(b)",
            ),
            (
                "let b = v.iter().any(|a| *a > n) || v.iter().all(|a| *a > n);",
                "var b bool = anyIter(iterSlice(v), func(a uint8) bool { return a > n }) || allIter(iterSlice(v), func(a uint8) bool { return a > n })
                _ = b",
            ),
            (
                "let b = v.iter().find(|a| **a > n).copied();",
                "var b Option[uint8] = findIter(iterSlice(v), func(a uint8) bool { return a > n })
                _ = b",
            ),
            (
                "let b = v.iter().find_map(|a| Some(*a > n));",
                "var b Option[bool] = findMapIter(iterSlice(v), func(a uint8) Option[bool] { return Some(a > n) })
                _ = b",
            ),
            (
                "let b = v.iter().position(|&a| a > n);",
                "var b Option[uint] = positionIter(iterSlice(v), func(a uint8) bool { return a > n })
                _ = b",
            ),
            (
                "let b = v.iter().min();",
                "var b Option[uint8] = minIter(iterSlice(v))
                _ = b",
            ),
            (
                "let b = s.chars().max();",
                "var b Option[rune] = maxIter(iterChars(s))
                _ = b",
            ),
            (
                "let b = w.iter().min_by_key(|a| a.len());",
                "var b Option[[]uint8] = minByKeyIter(iterSlice(w), func(a []uint8) uint { return uint(len(a)) })
                _ = b",
            ),
            (
                "let b = v.iter().copied().max_by_key(|a| *a / n);",
                "var b Option[uint8] = maxByKeyIter(iterSlice(v), func(a uint8) uint8 { return div(a, n) })
                _ = b",
            ),
            (
                "let b: u8 = v.iter().fold(n, |a, c| a + c);",
                "var b uint8 = foldIter(iterSlice(v), n, func(a uint8, c uint8) uint8 { return add(a, c) })
                _ = b",
            ),
            (
                "let b = v.iter().fold(E::A(1), |a, _| a);",
                "var b E = foldIter(iterSlice(v), E(EA{Field0: 1}), func(a E, value uint8) E { return a })
                _ = b",
            ),
            (
                "if n > 1 { v.iter().for_each(|a| println!(\"{a}\")) }",
                "if n > 1 {
                forEachIter(iterSlice(v), func(a uint8) {
                fmt.Println(a)
                })
                }",
            ),
            (
                "let b: f32 = v.iter().map(|_| 1.5).sum();",
                "var b float32 = sumFloats(mapIter(iterSlice(v), func(value uint8) float32 { return 1.5 }))
                _ = b",
            ),
            (
                "let b = vec![0.5].iter().product::<f64>();",
                "var b float64 = productFloats(iterSlice([]float64{0.5}))
                _ = b",
            ),
            (
                "let b: Vec<Vec<u8>> = w.iter().cloned().collect();",
                "var b [][]uint8 = collectIter(mapIter(iterSlice(w), slices.Clone[[]uint8]))
                _ = b",
            ),
            (
                "let b: Vec<u8> = v.iter().filter_map(|a| Some(*a)).collect();",
                "var b []uint8 = collectIter(filterMapIter(iterSlice(v), func(a uint8) Option[uint8] { return Some(a) }))
                _ = b",
            ),
            (
                "let b = v.iter().map_while(|a| Some(*a > n)).next();",
                "var b Option[bool] = mapWhileIter(iterSlice(v), func(a uint8) Option[bool] { return Some(a > n) }).Next()
                _ = b",
            ),
            (
                "let b = v.iter().skip_while(|a| **a > n).next();",
                "var b Option[uint8] = skipWhileIter(iterSlice(v), func(a uint8) bool { return a > n }).Next()
                _ = b",
            ),
            (
                "let b = v.iter().take_while(|&&a| a > n).next();",
                "var b Option[uint8] = takeWhileIter(iterSlice(v), func(a uint8) bool { return a > n }).Next()
                _ = b",
            ),
            (
                "let b = v.iter().inspect(|a| n += **a).next();",
                "var iterator Iterator[uint8] = iterSlice(v)
                var b Option[uint8] = inspectIter(iterator, func(a uint8) {
                n = add(n, a)
                }).Next()
                _ = b",
            ),
            (
                "let b: Vec<u8> = s.as_bytes().iter().copied().collect();",
                "var b []uint8 = []uint8(s)
                _ = b",
            ),
            (
                "let b: Vec<u8> = s.into_bytes().into_iter().collect();",
                "var b []uint8 = []uint8(s)
                _ = b",
            ),
            (
                "v.extend(s.as_bytes().iter().copied());",
                "v = append(v, []uint8(s)...)",
            ),
            (
                "let b: String = s.chars().rev().collect();",
                "var b string = collectText(revIter(iterChars(s)))
                _ = b",
            ),
            (
                "let b: Vec<char> = s.chars().collect(); let c: String = s.chars().collect();",
                "var b []rune = []rune(s)
                _ = b
                var c string = s
                _ = c",
            ),
            (
                "let c = vec!['a']; let b: String = c.iter().collect(); let d: String = c.into_iter().collect();",
                "var c []rune = []rune{'a'}
                var b string = string(c)
                _ = b
                var d string = string(c)
                _ = d",
            ),
            (
                "let b: String = s.split_whitespace().collect();",
                "var b string = strings.Join(strings.Fields(s), \"\")
                _ = b",
            ),
            (
                "let c = vec![s]; let b: String = c.into_iter().collect();",
                "var c []string = []string{s}
                var b string = strings.Join(c, \"\")
                _ = b",
            ),
            (
                "let mut c = s; c.extend(v.iter().map(|a| a.to_string()));",
                "var c string = s
                c += collectText(mapIter(iterSlice(v), func(a uint8) string { return fmt.Sprint(a) }))",
            ),
            (
                "let mut c = s; let d = vec!['a']; c.extend(&d); c.extend(d);",
                "var c string = s
                var d []rune = []rune{'a'}
                c += string(d)
                c += string(d)",
            ),
            (
                "let mut c = s; let mut d = Vec::new(); c.extend(d.iter().copied()); d.push(\"a\");",
                "var c string = s
                var d []string = []string{}
                c += strings.Join(d, \"\")
                d = append(d, \"a\")",
            ),
            (
                "let b: String = v.iter().map(|a| a.to_string()).collect();",
                "var b string = collectText(mapIter(iterSlice(v), func(a uint8) string { return fmt.Sprint(a) }))
                _ = b",
            ),
            (
                "let b = &mut v.into_iter().collect::<Vec<u8>>(); b.push(1);",
                "var b *[]uint8 = new(collectIter(iterSlice(v)))
                *b = append(*b, 1)",
            ),
            (
                "let mut b = v.iter(); let c = &mut b; c.next();",
                "var b Iterator[uint8] = iterSlice(v)
                var c *Iterator[uint8] = &b
                Iterator[uint8](*c).Next()",
            ),
            (
                "let mut b = v.iter(); (&mut b).next();",
                "var b Iterator[uint8] = iterSlice(v)
                b.Next()",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), B }}
                fn f(mut v: Vec<u8>, w: Vec<Vec<u8>>, s: String, mut n: u8) {{ {body} }}"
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
    fn when_lower_with_iter_of_a_set_then_returns_its_members_in_the_order_of_a_loop() {
        let cases = [
            (
                "let b = s.iter().map(|a| a + n).max();",
                "var b Option[uint8] = maxIter(mapIter(iterSlice(keysOf(s)), func(a uint8) uint8 { return add(a, n) }))
                _ = b",
            ),
            (
                "let b: Vec<&u8> = r.iter().collect();",
                "var b []uint8 = keysOf(*r)
                _ = b",
            ),
            (
                "let b: String = t.iter().map(|a| a.clone()).collect(); let c: String = t.iter().cloned().collect();",
                "var b string = collectText(mapIter(iterSlice(keysOf(t)), func(a string) string { return a }))
                _ = b
                var c string = collectText(iterSlice(keysOf(t)))
                _ = c",
            ),
            (
                "for a in s.iter() { n = *a; }",
                "for _, a := range keysOf(s) {
                n = a
                }",
            ),
            (
                "for (i, a) in s.iter().enumerate() { println!(\"{i}{a}\"); }",
                "for index, a := range keysOf(s) {
                var i uint = uint(index)
                fmt.Printf(\"%d%d\\n\", i, a)
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashSet;
                fn f(s: HashSet<u8>, r: &mut HashSet<u8>, t: HashSet<String>, mut n: u8) {{ {body} }}"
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
    fn when_lower_with_items_of_a_map_then_returns_them_in_the_order_of_a_loop() {
        let cases = [
            (
                "let b = m.keys().max(); let c = r.values().map(|a| a + n).max();",
                "var b Option[uint8] = maxIter(iterSlice(keysOf(m)))
                _ = b
                var c Option[uint8] = maxIter(mapIter(iterSlice(valuesOfMap(r)), func(a uint8) uint8 { return add(a, n) }))
                _ = c",
            ),
            (
                "let b = m.iter().filter(|(_, a)| **a > n).count();",
                "var b uint = countIter(filterIter(iterSlice(entriesOf(m)), func(value Tuple2[uint8, uint8]) bool {
                var a uint8 = value.Field1
                return a > n
                }))
                _ = b",
            ),
            (
                "let b: Vec<&u8> = m.keys().collect(); let c: Vec<u8> = m.values().copied().collect();",
                "var b []uint8 = keysOf(m)
                _ = b
                var c []uint8 = valuesOfMap(m)
                _ = c",
            ),
            (
                "let mut b = Vec::new(); b.extend(m.iter());",
                "var b []Tuple2[uint8, uint8] = []Tuple2[uint8, uint8]{}
                b = append(b, entriesOf(m)...)",
            ),
            (
                "let b: String = t.values().cloned().collect();",
                "var b string = collectText(iterSlice(valuesOfMap(t)))
                _ = b",
            ),
            (
                "let mut b = r.values(); r = m; b.next();",
                "var b Iterator[uint8] = iterSlice(valuesOfMap(r))
                r = m
                b.Next()",
            ),
            (
                "for a in m.keys() { n = *a; } for &a in m.values() { n = a; }",
                "for _, a := range keysOf(m) {
                n = a
                }
                for _, a := range valuesOfMap(m) {
                n = a
                }",
            ),
            (
                "for (a, b) in r.iter() { n = a + b; } for (_, b) in t.iter() { println!(\"{b}\"); }",
                "for a, b := range inOrder(r) {
                n = add(a, b)
                }
                for _, b := range inOrder(t) {
                fmt.Println(b)
                }",
            ),
            (
                "for a in m.iter() { n = *a.0; }",
                "for value, value2 := range inOrder(m) {
                var a Tuple2[uint8, uint8] = Tuple2[uint8, uint8]{Field0: value, Field1: value2}
                n = a.Field0
                }",
            ),
            (
                "for (i, (a, b)) in m.iter().enumerate() { println!(\"{i}{a}{b}\"); }",
                "for index, value := range entriesOf(m) {
                var i uint = uint(index)
                var a uint8 = value.Field0
                var b uint8 = value.Field1
                fmt.Printf(\"%d%d%d\\n\", i, a, b)
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::collections::HashMap;
                fn f<'a>(m: &'a HashMap<u8, u8>, mut r: &'a HashMap<u8, u8>, t: HashMap<String, String>, mut n: u8) {{ {body} }}"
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
    fn when_gathered_twice_with_nested_options_then_returns_the_same_go_with_its_helpers() {
        let nested = "v.iter().map(|x| Some(Some(*x))).collect::<Option<Option<Vec<_>>>>();";
        let source = format!("fn f(v: &[u8]) {{ {nested} {nested} }}");
        let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let lowered = lower(&package, &program);
        for helper in [HelperName::UntilNone, HelperName::CollectIter] {
            assert!(lowered.shared.contains(&Shared::Helper(helper)));
        }
        let file = lowered.files[&ModuleId::ROOT].to_string();
        let (_, body) = file.split_once("func F(v []uint8) {\n").unwrap();
        let body = body.strip_suffix("}\n").unwrap();
        let (first, second) = body.split_at(body.len() / 2);
        assert!(first.contains("func(it Iterator[Option[uint8]])"), "{body}");
        assert_eq!(first, second);
    }

    #[test]
    fn when_gathered_with_option_or_result_then_returns_a_helper_that_stops_around_the_one_for_all()
    {
        let cases = [
            (
                "Vec<Option<u8>>",
                "Option<Vec<u8>>",
                "collect",
                "untilNone(iterSlice(v), collectIter)",
            ),
            (
                "Vec<Result<u8, bool>>",
                "Result<Vec<u8>, bool>",
                "collect",
                "untilErr(iterSlice(v), collectIter)",
            ),
            (
                "Vec<Option<char>>",
                "Option<String>",
                "collect",
                "untilNone(iterSlice(v), collectText)",
            ),
            (
                "Vec<Option<char>>",
                "Option<HashSet<char>>",
                "collect",
                "untilNone(iterSlice(v), collectSet)",
            ),
            (
                "Vec<Result<(u8, bool), u8>>",
                "Result<HashMap<u8, bool>, u8>",
                "collect",
                "untilErr(iterSlice(v), collectMap)",
            ),
            (
                "Vec<Result<String, u8>>",
                "Result<String, u8>",
                "collect",
                "untilErr(iterSlice(v), collectText)",
            ),
            (
                "Vec<Option<()>>",
                "Option<()>",
                "collect",
                "untilNone(iterSlice(v), exhaustIter)",
            ),
            (
                "Vec<Option<()>>",
                "Option<Vec<()>>",
                "collect",
                "untilNone(iterSlice(v), collectIter)",
            ),
            (
                "Vec<Option<Vec<u8>>>",
                "Option<Vec<Vec<u8>>>",
                "collect",
                "untilNone(iterSlice(v), collectIter)",
            ),
            (
                "Vec<Option<u8>>",
                "Option<u8>",
                "sum",
                "untilNone(iterSlice(v), sumIter)",
            ),
            (
                "Vec<Result<u8, bool>>",
                "Result<u8, bool>",
                "product",
                "untilErr(iterSlice(v), productIter)",
            ),
            (
                "Vec<Option<f32>>",
                "Option<f32>",
                "sum",
                "untilNone(iterSlice(v), sumFloats)",
            ),
            (
                "Vec<Result<f64, u8>>",
                "Result<f64, u8>",
                "product",
                "untilErr(iterSlice(v), productFloats)",
            ),
            (
                "Vec<Result<Option<u8>, bool>>",
                "Result<Option<Vec<u8>>, bool>",
                "collect",
                "untilErr(iterSlice(v), func(it2 Iterator[Option[uint8]]) Option[[]uint8] { return untilNone(it2, collectIter) })",
            ),
            (
                "Vec<Option<Option<Result<(), u8>>>>",
                "Option<Option<Result<(), u8>>>",
                "collect",
                "untilNone(iterSlice(v), func(it2 Iterator[Option[Result[struct{}, uint8]]]) Option[Result[struct{}, uint8]] { return untilNone(it2, func(it3 Iterator[Result[struct{}, uint8]]) Result[struct{}, uint8] { return untilErr(it3, exhaustIter) }) })",
            ),
            (
                "Vec<Option<Result<f64, u8>>>",
                "Option<Result<f64, u8>>",
                "sum",
                "untilNone(iterSlice(v), func(it2 Iterator[Result[float64, uint8]]) Result[float64, uint8] { return untilErr(it2, sumFloats) })",
            ),
        ];
        for (values, into, consumer, expected) in cases {
            let source =
                format!("fn f(it: u8, v: {values}) -> {into} {{ v.into_iter().{consumer}() }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: String = lines.map(str::trim).collect::<Vec<_>>().join(" ");
            assert_eq!(found, format!("return {expected}"), "{values}");
        }
    }

    #[test]
    fn when_lower_with_adapter_without_closure_then_returns_its_helper_around_the_iterator() {
        let cases = [
            (
                "let b: Vec<(usize, &u8)> = v.iter().enumerate().collect();",
                "var b []Tuple2[uint, uint8] = collectIter(enumerateIter(iterSlice(v)))",
            ),
            (
                "let b: Vec<(usize, char)> = s.chars().enumerate().collect();",
                "var b []Tuple2[uint, rune] = collectIter(enumerateIter(iterChars(s)))",
            ),
            (
                "let b: Vec<&u8> = v.iter().rev().collect();",
                "var b []uint8 = collectIter(revIter(iterSlice(v)))",
            ),
            (
                "let b: Vec<(usize, char)> = s.chars().rev().map(|a| a).rev().enumerate().collect();",
                "var b []Tuple2[uint, rune] = collectIter(enumerateIter(revIter(mapIter(revIter(iterChars(s)), func(a rune) rune { return a }))))",
            ),
            (
                "let mut c = v.iter(); let b: Vec<&u8> = c.by_ref().rev().collect();",
                "var c Iterator[uint8] = iterSlice(v)
                var b []uint8 = collectIter(revIter(c))",
            ),
            (
                "let b: Vec<&u8> = v.iter().skip(1).take(n as usize).collect();",
                "var b []uint8 = collectIter(takeIter(skipIter(iterSlice(v), 1), uint(n)))",
            ),
            (
                "let b: Vec<&u8> = v.iter().step_by(2).rev().step_by(n as usize).collect();",
                "var b []uint8 = collectIter(stepByIter(revIter(stepByIter(iterSlice(v), 2)), uint(n)))",
            ),
            (
                "let b: Vec<&u8> = v.iter().chain(&v).chain(&w[0]).chain(w[1].iter()).collect();",
                "var b []uint8 = collectIter(chainIter(chainIter(chainIter(iterSlice(v), iterSlice(v)), iterSlice(w[0])), iterSlice(w[1])))",
            ),
            (
                "let b: Vec<&u8> = v.iter().chain(&v[1..]).collect();",
                "var b []uint8 = collectIter(chainIter(iterSlice(v), iterSlice(v[1:])))",
            ),
            (
                "let b: Vec<u8> = v.into_iter().chain(vec![n]).collect();",
                "var b []uint8 = collectIter(chainIter(iterSlice(v), iterSlice([]uint8{n})))",
            ),
            (
                "let b: Vec<(&u8, u8)> = v.iter().zip(vec![n]).collect();",
                "var b []Tuple2[uint8, uint8] = collectIter(zipIter(iterSlice(v), iterSlice([]uint8{n})))",
            ),
            (
                "let b: Vec<(&u8, &u8)> = v.iter().zip(&w[0]).collect();",
                "var b []Tuple2[uint8, uint8] = collectIter(zipIndexed(iterSlice(v), iterSlice(w[0])))",
            ),
            (
                "let b: Vec<((char, usize), &u8)> = s.chars().zip(vec![1]).zip(&w[0]).collect();",
                "var b []Tuple2[Tuple2[rune, uint], uint8] = collectIter(zipIter(zipIter(iterChars(s), iterSlice([]uint{1})), iterSlice(w[0])))",
            ),
            (
                "let mut c = v.iter(); let b: Vec<&u8> = v.iter().chain(&mut c).collect();",
                "var c Iterator[uint8] = iterSlice(v)
                var b []uint8 = collectIter(chainIter(iterSlice(v), c))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(v: Vec<u8>, w: Vec<Vec<u8>>, s: &str, n: u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected = expected.lines().map(str::trim).chain(["_ = b"]);
            let expected: Vec<&str> = expected.collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_numbers_with_ends_then_returns_a_type_only_where_go_has_none() {
        let cases = [
            ("(0..n).count()", "countIter(iterRange(0, n))"),
            ("(n..9).count()", "countIter(iterRange(n, 9))"),
            ("(0..9u8).count()", "countIter(iterRange(uint8(0), 9))"),
            ("(-3..=3).count()", "countIter(iterInclusive(int32(-3), 3))"),
            (
                "(n..=n).rev().count()",
                "countIter(revIter(iterInclusive(n, n)))",
            ),
            (
                "(0..n).step_by(2).count()",
                "countIter(iterRangeBy(0, n, 2))",
            ),
            (
                "(0..9u8).step_by(v.len()).count()",
                "countIter(iterRangeBy(uint8(0), 9, uint(len(v))))",
            ),
            (
                "(n..=9).step_by(2).rev().count()",
                "countIter(revIter(iterInclusiveBy(n, 9, 2)))",
            ),
            ("(n..).step_by(2).count()", "countIter(iterFromBy(n, 2))"),
            (
                "(0..).step_by(2).count()",
                "countIter(iterFromBy(int32(0), 2))",
            ),
            (
                "(0..n).rev().step_by(2).count()",
                "countIter(stepByIter(revIter(iterRange(0, n)), 2))",
            ),
            (
                "('a'..='z').step_by(2).count()",
                "countIter(stepByIter(iterInclusive('a', 'z'), 2))",
            ),
            ("('a'..='z').count()", "countIter(iterInclusive('a', 'z'))"),
            ("(c..'z').count()", "countIter(iterRange(c, 'z'))"),
            ("(n..).count()", "countIter(iterFrom(n))"),
            ("(0..).count()", "countIter(iterFrom(int32(0)))"),
            ("(-3i64..).count()", "countIter(iterFrom(int64(-3)))"),
            (
                "(u8::MAX..).count()",
                "countIter(iterFrom(uint8(math.MaxUint8)))",
            ),
            ("(n + 1..).count()", "countIter(iterFrom(add(n, 1)))"),
            ("('a'..).count()", "countIter(iterRunesFrom('a'))"),
            ("(c..).count()", "countIter(iterRunesFrom(c))"),
            (
                "v.iter().map(|a| a).zip(1..).count()",
                "countIter(zipIter(mapIter(iterSlice(v), func(a uint8) uint8 { return a }), iterFrom(int32(1))))",
            ),
            (
                "(c..=char::MAX).count()",
                "countIter(filterIter(iterInclusive(c, '\\U0010ffff'), utf8.ValidRune))",
            ),
            (
                "('a'..c).rev().count()",
                "countIter(revIter(filterIter(iterRange('a', c), utf8.ValidRune)))",
            ),
            (
                "v.iter().zip(0..n).count()",
                "countIter(zipIndexed(iterSlice(v), iterRange(0, n)))",
            ),
            (
                "v.iter().zip(0..=n).count()",
                "countIter(zipIter(iterSlice(v), iterInclusive(0, n)))",
            ),
            (
                "v.iter().copied().chain(0..3).count()",
                "countIter(chainIter(iterSlice(v), iterRange(uint8(0), 3)))",
            ),
            (
                "(0..n).flat_map(|a| (0..a).map(|b| b)).count()",
                "countIter(flattenIter(mapIter(iterRange(0, n), func(a uint8) Iterator[uint8] { return mapIter(iterRange(0, a), func(b uint8) uint8 { return b }) })))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(v: &[u8], n: u8, c: char) -> usize {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            assert_eq!(found.join(" "), format!("return {expected}"), "{body}");
        }
    }

    #[test]
    fn when_numbers_of_with_value_then_returns_an_iterator_over_a_copy() {
        let cases = [
            ("r.count()", "return countIter(iterRangeOf(r))"),
            (
                "r.clone().rev().count()",
                "return countIter(revIter(iterRangeOf(r)))",
            ),
            ("r.into_iter().count()", "return countIter(iterRangeOf(r))"),
            (
                "r.step_by(2).count()",
                "return countIter(stepByIter(iterRangeOf(r), 2))",
            ),
            (
                "s.step_by(2).count()",
                "return countIter(iterFromBy(s.Start, 2))",
            ),
            ("i.count()", "return countIter(iterInclusiveOf(i))"),
            ("s.count()", "return countIter(iterFrom(s.Start))"),
            ("t.count()", "return countIter(iterRunesFrom(t.Start))"),
            (
                "c.count()",
                "return countIter(filterIter(iterRangeOf(c), utf8.ValidRune))",
            ),
            (
                "(1..n).clone().count()",
                "return countIter(iterRangeOf(Range[uint8]{Start: 1, End: n}))",
            ),
            ("g(s).count()", "return countIter(iterFrom(G(s).Start))"),
            (
                "{ let mut r = r; let a = r.clone().map(|a| a); r = 1..2; a.count() }",
                "var r2 Range[uint8] = r var a Iterator[uint8] = mapIter(iterRangeOf(r2), func(a uint8) uint8 { return a }) r2 = Range[uint8]{Start: 1, End: 2} return countIter(a)",
            ),
            (
                "{ for a in r { g(a..); } 1 }",
                "for a := range valuesOf(iterRangeOf(r)) { G(RangeFrom[uint8]{Start: a}) } return 1",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::ops::{{Range, RangeFrom, RangeInclusive}}; fn g(s: RangeFrom<u8>) -> RangeFrom<u8> {{ s }}
                fn f(n: u8, r: Range<u8>, i: RangeInclusive<u8>, s: RangeFrom<u8>, t: RangeFrom<char>, c: Range<char>) -> usize {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            assert_eq!(found.join(" "), expected, "{body}");
        }
    }

    #[test]
    fn when_numbers_lent_with_each_place_then_returns_an_iterator_over_the_range_itself() {
        let cases = [
            ("r.count()", "return countIter(iterRangeOf(r))"),
            ("r.by_ref().count()", "return countIter(lendRange(&r))"),
            ("(&mut r).count()", "return countIter(lendRange(&r))"),
            ("s.r.by_ref().count()", "return countIter(lendRange(&s.R))"),
            ("m.count()", "return countIter(lendRange(m))"),
            ("m.into_iter().count()", "return countIter(lendRange(m))"),
            (
                "r.by_ref().into_iter().count()",
                "return countIter(lendRange(&r))",
            ),
            (
                "b.0.by_ref().count()",
                "return countIter(lendRange(&b.Field0))",
            ),
            (
                "v[i()].by_ref().count()",
                "return countIter(lendRange(&v[I()]))",
            ),
            (
                "q.by_ref().take(2).count()",
                "return countIter(takeIter(lendFrom(&q), 2))",
            ),
            ("{ r.next(); 1 }", "lendRange(&r).Next() return 1"),
            (
                "{ r.rfind(|x| *x == 1); 1 }",
                "findIter(revIter(lendRange(&r)), func(x uint8) bool { return x == 1 }) return 1",
            ),
            (
                "r.rposition(|x| x == 1).unwrap()",
                "var option Option[uint] = rpositionIter(lendRange(&r), func(x uint8) bool { return x == 1 }) return unwrapOption(option)",
            ),
            (
                "{ s.r.next_back(); 1 }",
                "nextBack(lendRange(&s.R)) return 1",
            ),
            ("{ q.next(); 1 }", "lendFrom(&q).Next() return 1"),
            (
                "{ for a in r.by_ref() { h(a, 1); } 1 }",
                "for a := range valuesOf(lendRange(&r)) { H(a, 1) } return 1",
            ),
            (
                "{ for a in m { h(a, 1); } 1 }",
                "for a := range valuesOf(lendRange(m)) { H(a, 1) } return 1",
            ),
            (
                "{ let mut a = || r.next(); a(); 1 }",
                "var a func() Option[uint8] = func() Option[uint8] { return lendRange(&r).Next() } _ = a() return 1",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::ops::{{Range, RangeFrom}}; struct S {{ r: Range<u8> }} fn i() -> usize {{ 0 }} fn h(a: u8, b: u8) {{}}
                fn f(mut r: Range<u8>, mut q: RangeFrom<u8>, s: &mut S, m: &mut Range<u8>, mut b: (Range<u8>, u8), mut v: Vec<Range<u8>>) -> usize {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            assert_eq!(found.join(" "), expected, "{body}");
        }
    }

    #[test]
    fn when_consumed_with_a_lent_range_then_returns_values_in_the_order_of_rust() {
        let cases = [
            (
                "let a = (r.start, r.next(), r.start);",
                "var value uint8 = r.Start
                var option Option[uint8] = lendRange(r).Next()
                var a Tuple3[uint8, Option[uint8], uint8] = Tuple3[uint8, Option[uint8], uint8]{Field0: value, Field1: option, Field2: r.Start}
                _ = a",
            ),
            (
                "let mut n = 0; let a = (r.by_ref().map(|x| { n += 1; x }).next(), r.start);",
                "var n int32 = 0
                _ = n
                var iterator Iterator[uint8] = lendRange(r)
                var option Option[uint8] = mapIter(iterator, func(x uint8) uint8 {
                n = add(n, 1)
                return x
                }).Next()
                var a Tuple2[Option[uint8], uint8] = Tuple2[Option[uint8], uint8]{Field0: option, Field1: r.Start}
                _ = a",
            ),
            (
                "let a = (r.clone().next(), r.start);",
                "var a Tuple2[Option[uint8], uint8] = Tuple2[Option[uint8], uint8]{Field0: iterRangeOf(*r).Next(), Field1: r.Start}
                _ = a",
            ),
            (
                "v[r.start as usize] = r.by_ref().sum();",
                "var value uint8 = sumIter(lendRange(r))
                (*v)[uint(r.Start)] = value",
            ),
            (
                "let mut a = r.by_ref().map(|x| x); let mut b = || a.next(); g(b(), b());",
                "var a Iterator[uint8] = mapIter(lendRange(r), func(x uint8) uint8 { return x })
                var b func() Option[uint8] = func() Option[uint8] { return a.Next() }
                var option Option[uint8] = b()
                G(option, b())",
            ),
            (
                "(1..j(3)).chain({ let a = r; a.next(); a }).count();",
                "var iterator Iterator[uint8] = iterRange(1, J(3))
                var value *Range[uint8]
                {
                var a *Range[uint8] = r
                lendRange(a).Next()
                value = a
                }
                countIter(chainIter(iterator, lendRange(value)))",
            ),
            (
                "g(r.next(), r.next());",
                "var option Option[uint8] = lendRange(r).Next()
                var option2 Option[uint8] = lendRange(r).Next()
                G(option, option2)",
            ),
            (
                "let a = r.next() == Some(r.start);",
                "var option Option[uint8] = lendRange(r).Next()
                var a bool = option == Some(r.Start)
                _ = a",
            ),
            (
                "let a = r.start + r.by_ref().sum::<u8>();",
                "var value2 uint8 = r.Start
                var value uint8 = sumIter(lendRange(r))
                var a uint8 = add(value2, value)
                _ = a",
            ),
            (
                "let a = r.start > 1 && r.any(|x| x == 1);",
                "var a bool
                if r.Start > 1 {
                a = anyIter(lendRange(r), func(x uint8) bool { return x == 1 })
                } else {
                a = false
                }
                _ = a",
            ),
            (
                "v[i(1)] = r.by_ref().sum();",
                "var value uint8 = sumIter(lendRange(r))
                (*v)[I(1)] = value",
            ),
            (
                "let mut a = r.by_ref().map(|x| x); g(a.next(), a.next());",
                "var a Iterator[uint8] = mapIter(lendRange(r), func(x uint8) uint8 { return x })
                var option Option[uint8] = a.Next()
                var option2 Option[uint8] = a.Next()
                G(option, option2)",
            ),
            (
                "if let E::A(a) = e { a.next(); g(a.next_back(), None); }",
                "asEA, isEA := (*e).(EA)
                if isEA {
                var a *Range[uint8] = &asEA.Field0
                lendRange(a).Next()
                *e = asEA
                var option Option[uint8] = nextBack(lendRange(a))
                *e = asEA
                G(option, None[uint8]())
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "use std::ops::Range; enum E {{ A(Range<u8>), N }} fn g(a: Option<u8>, b: Option<u8>) {{}} fn i(a: usize) -> usize {{ a }} fn j(a: u8) -> u8 {{ a }}
                fn f(r: &mut Range<u8>, v: &mut Vec<u8>, e: &mut E) {{ {body} }}"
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
    fn when_numbers_with_ends_that_change_values_then_returns_the_start_before_the_end() {
        let source = "fn f(mut n: u8) -> usize { (n..{ n += 1; n }).count() }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
        let lines = lines.skip(1).take_while(|line| *line != "}");
        let found: Vec<&str> = lines.map(str::trim).collect();
        let expected = "var value2 uint8 = n
            var value uint8
            {
            n = add(n, 1)
            value = n
            }
            return countIter(iterRange(value2, value))";
        let expected: Vec<&str> = expected.lines().map(str::trim).collect();
        assert_eq!(found, expected);
    }

    #[test]
    fn when_lower_with_zip_then_returns_the_helper_for_how_rust_asks_both_sides() {
        let cases = [
            ("v.iter()", "zipIndexed("),
            ("&v[1..]", "zipIndexed("),
            ("(&v).into_iter()", "zipIndexed("),
            ("s.bytes().skip(1)", "zipIndexed("),
            ("v.iter().map(|a| a).enumerate()", "zipIndexed("),
            ("v.iter().copied().zip(&v)", "zipIndexed("),
            ("v.clone()", "zipIter("),
            ("v.clone().into_iter()", "zipIter("),
            ("v.iter().filter(|a| **a > 1)", "zipIter("),
            ("v.iter().filter_map(|a| Some(a))", "zipIter("),
            ("v.iter().skip_while(|a| **a > 1)", "zipIter("),
            ("v.iter().take_while(|a| **a > 1)", "zipIter("),
            ("v.iter().map_while(|a| Some(a))", "zipIter("),
            ("v.iter().inspect(|a| {})", "zipIter("),
            ("v.iter().flat_map(|a| Some(a))", "zipIter("),
            ("v.iter().map(|a| &v).flatten()", "zipIter("),
            ("v.iter().take(1)", "zipIter("),
            ("v.iter().chain(&v)", "zipIter("),
            ("s.chars()", "zipIter("),
            ("s.char_indices()", "zipIter("),
            ("s.lines()", "zipIter("),
            ("s.split_whitespace()", "zipIter("),
            ("s.split(',')", "zipIter("),
            ("s.split(|a| a == ',')", "zipIter("),
            ("std::env::args()", "zipIter("),
        ];
        for (right, expected) in cases {
            let source = format!("fn f(v: Vec<u8>, s: &str) {{ v.iter().zip({right}).next(); }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(
                file.contains(&format!("\t{expected}iterSlice(v), ")),
                "{file}"
            );
        }
    }

    #[test]
    fn when_lower_with_elements_that_change_then_returns_an_iterator_over_pointers() {
        let cases = [
            (
                "v.iter_mut().for_each(|x| *x += 1);",
                "forEachIter(iterPointers(v), func(x *int32) {
                *x = add(*x, 1)
                })",
            ),
            (
                "r.iter_mut().for_each(|x| *x += 1);",
                "forEachIter(iterPointers(*r), func(x *int32) {
                *x = add(*x, 1)
                })",
            ),
            (
                "l.iter_mut().for_each(|x| *x += 1);",
                "forEachIter(iterPointers(l), func(x *int32) {
                *x = add(*x, 1)
                })",
            ),
            (
                "v[1..].iter_mut().for_each(|x| *x += 1);",
                "forEachIter(iterPointers(v[1:]), func(x *int32) {
                *x = add(*x, 1)
                })",
            ),
            (
                "r.into_iter().for_each(|x| *x += 1);",
                "forEachIter(iterPointers(*r), func(x *int32) {
                *x = add(*x, 1)
                })",
            ),
            (
                "(&mut v).into_iter().for_each(|x| *x += 1);",
                "forEachIter(iterPointers(v), func(x *int32) {
                *x = add(*x, 1)
                })",
            ),
            (
                "for x in v.iter_mut().skip(1).take(1) { *x += 1; }",
                "for x := range valuesOf(takeIter(skipIter(iterPointers(v), 1), 1)) {
                *x = add(*x, 1)
                }",
            ),
            (
                "for x in v.iter_mut().step_by(2) { *x += 1; }",
                "for x := range valuesOf(stepByIter(iterPointers(v), 2)) {
                *x = add(*x, 1)
                }",
            ),
            (
                "for x in v.iter_mut().chain(&mut w) { *x += 1; }",
                "for x := range valuesOf(chainIter(iterPointers(v), iterPointers(w))) {
                *x = add(*x, 1)
                }",
            ),
            (
                "for x in v.iter_mut().chain(w.iter_mut()) { *x += 1; }",
                "for x := range valuesOf(chainIter(iterPointers(v), iterPointers(w))) {
                *x = add(*x, 1)
                }",
            ),
            (
                "for (x, y) in v.iter_mut().zip(&w) { *x += y; }",
                "for value := range valuesOf(zipIndexed(iterPointers(v), iterSlice(w))) {
                var x *int32 = value.Field0
                var y int32 = value.Field1
                *x = add(*x, y)
                }",
            ),
            (
                "for (x, y) in v.iter_mut().zip(&mut w) { *x += 1; *y += 1; }",
                "for value := range valuesOf(zipIndexed(iterPointers(v), iterPointers(w))) {
                var x *int32 = value.Field0
                var y *int32 = value.Field1
                *x = add(*x, 1)
                *y = add(*y, 1)
                }",
            ),
            (
                "for (x, y) in v.iter().zip(l) { *y += x; }",
                "for value := range valuesOf(zipIndexed(iterSlice(v), iterPointers(l))) {
                var x int32 = value.Field0
                var y *int32 = value.Field1
                *y = add(*y, x)
                }",
            ),
            (
                "for (i, x) in v.iter_mut().rev().enumerate() { *x += i as i32; }",
                "for value := range valuesOf(enumerateIter(revIter(iterPointers(v)))) {
                var i uint = value.Field0
                var x *int32 = value.Field1
                *x = add(*x, int32(i))
                }",
            ),
            (
                "for x in ps.iter_mut().map(|p| &mut p.x) { *x += 1; }",
                "for x := range valuesOf(mapIter(iterPointers(ps), func(p *P) *int32 { return &p.X })) {
                *x = add(*x, 1)
                }",
            ),
            (
                "let a = v.iter_mut().map(|x| { *x += 1; *x }).sum::<i32>();",
                "var a int32 = sumIter(mapIter(iterPointers(v), func(x *int32) int32 {
                *x = add(*x, 1)
                return *x
                }))
                _ = a",
            ),
            (
                "let a = v.iter_mut().fold(0, |a, x| { *x += 1; a + *x });",
                "var a int32 = foldIter(iterPointers(v), 0, func(a int32, x *int32) int32 {
                *x = add(*x, 1)
                return add(a, *x)
                })
                _ = a",
            ),
            (
                "let a = v.iter_mut().any(|x| { *x += 1; *x > 1 });",
                "var a bool = anyIter(iterPointers(v), func(x *int32) bool {
                *x = add(*x, 1)
                return *x > 1
                })
                _ = a",
            ),
            (
                "let a = v.iter_mut().position(|x| *x > 1);",
                "var a Option[uint] = positionIter(iterPointers(v), func(x *int32) bool { return *x > 1 })
                _ = a",
            ),
            (
                "let a = v.iter_mut().skip(1).count();",
                "var a uint = countIter(skipIter(iterPointers(v), 1))
                _ = a",
            ),
            (
                "v.iter_mut().enumerate().for_each(|(i, x)| *x += i as i32);",
                "forEachIter(enumerateIter(iterPointers(v)), func(value Tuple2[uint, *int32]) {
                var i uint = value.Field0
                var x *int32 = value.Field1
                *x = add(*x, int32(i))
                })",
            ),
            (
                "v.iter_mut().enumerate().for_each(|p| *p.1 += p.0 as i32);",
                "forEachIter(enumerateIter(iterPointers(v)), func(p Tuple2[uint, *int32]) {
                var value int32 = int32(p.Field0)
                var value2 *int32 = p.Field1
                *value2 = add(*value2, value)
                })",
            ),
            (
                "let a = h(v[0], v.iter_mut().map(|x| { *x += 1; *x }).sum());",
                "var value int32 = v[0]
                var value2 int32 = sumIter(mapIter(iterPointers(v), func(x *int32) int32 {
                *x = add(*x, 1)
                return *x
                }))
                var a int32 = H(value, value2)
                _ = a",
            ),
            (
                "let a = h(v[0], v.iter_mut().enumerate().map(|(i, x)| { *x += 1; *x }).sum());",
                "var value int32 = v[0]
                var value2 int32 = sumIter(mapIter(enumerateIter(iterPointers(v)), func(value2 Tuple2[uint, *int32]) int32 {
                var x *int32 = value2.Field1
                *x = add(*x, 1)
                return *x
                }))
                var a int32 = H(value, value2)
                _ = a",
            ),
            (
                "let mut c = || r.iter_mut().map(|x| { *x += 1; *x }).sum::<i32>(); let a = h(c(), c());",
                "var c func() int32 = func() int32 {
                return sumIter(mapIter(iterPointers(*r), func(x *int32) int32 {
                *x = add(*x, 1)
                return *x
                }))
                }
                var value int32 = c()
                var a int32 = H(value, c())
                _ = a",
            ),
            (
                "let a = vec![v[0], { for x in &mut v { *x += 1; } v[0] }];",
                "var value int32 = v[0]
                var value2 int32
                {
                for index := range v {
                var x *int32 = &v[index]
                *x = add(*x, 1)
                }
                value2 = v[0]
                }
                var a []int32 = []int32{value, value2}
                _ = a",
            ),
            (
                "let mut c = || for x in &mut v { *x += 1; }; c();",
                "var c func() = func() {
                for index := range v {
                var x *int32 = &v[index]
                *x = add(*x, 1)
                }
                }
                c()",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn h(a: i32, b: i32) -> i32 {{ a + b }} fn f(mut v: Vec<i32>, mut w: Vec<i32>, r: &mut Vec<i32>, l: &mut [i32], mut ps: Vec<P>) {{ {body} }} struct P {{ x: i32 }}"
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
    fn when_lower_with_closures_over_elements_that_change_then_returns_reads_through_the_pointer() {
        let cases = [
            (
                "",
                "v: &mut Vec<i32>",
                "v.iter_mut().filter(|x| **x > 1).for_each(|x| *x += 1);",
                "forEachIter(filterIter(iterPointers(*v), func(x *int32) bool { return *x > 1 }), func(x *int32) {
                *x = add(*x, 1)
                })",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                r#"v.iter_mut().inspect(|x| println!("{x}")).for_each(|x| *x += 1);"#,
                "forEachIter(inspectIter(iterPointers(*v), func(x *int32) {
                fmt.Println(*x)
                }), func(x *int32) {
                *x = add(*x, 1)
                })",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "v.iter_mut().skip_while(|x| *x == &1).for_each(|x| *x += 1);",
                "forEachIter(skipWhileIter(iterPointers(*v), func(x *int32) bool { return *x == 1 }), func(x *int32) {
                *x = add(*x, 1)
                })",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "v.iter_mut().take_while(|x| *x < &mut 3).for_each(|x| *x += 1);",
                "forEachIter(takeWhileIter(iterPointers(*v), func(x *int32) bool { return *x < 3 }), func(x *int32) {
                *x = add(*x, 1)
                })",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for (i, x) in v.iter_mut().enumerate().filter(|(i, x)| *i > 0 && **x > 1) { *x += i as i32; }",
                "for value := range valuesOf(filterIter(enumerateIter(iterPointers(*v)), func(value Tuple2[uint, *int32]) bool {
                var i uint = value.Field0
                var x *int32 = value.Field1
                return i > 0 && *x > 1
                })) {
                var i uint = value.Field0
                var x *int32 = value.Field1
                *x = add(*x, int32(i))
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for (_, x) in v.iter_mut().enumerate().filter(|&(i, ref x)| i > 0 && **x > 1) { *x = 0; }",
                "for value := range valuesOf(filterIter(enumerateIter(iterPointers(*v)), func(value Tuple2[uint, *int32]) bool {
                var i uint = value.Field0
                var x *int32 = value.Field1
                return i > 0 && *x > 1
                })) {
                var x *int32 = value.Field1
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>, w: &mut Vec<i32>",
                "for (x, y) in v.iter_mut().zip(w.iter_mut()).filter(|(x, y)| x < y) { *x += *y; }",
                "for value := range valuesOf(filterIter(zipIndexed(iterPointers(*v), iterPointers(*w)), func(value Tuple2[*int32, *int32]) bool {
                var x *int32 = value.Field0
                var y *int32 = value.Field1
                return *x < *y
                })) {
                var x *int32 = value.Field0
                var y *int32 = value.Field1
                *x = add(*x, *y)
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>, w: &mut Vec<i32>",
                "for (_, p) in v.iter_mut().zip(w.iter_mut()).enumerate().filter(|(i, p)| *i > 0 && p.0 == p.1) { *p.0 = 0; }",
                "for value := range valuesOf(filterIter(enumerateIter(zipIndexed(iterPointers(*v), iterPointers(*w))), func(value Tuple2[uint, Tuple2[*int32, *int32]]) bool {
                var i uint = value.Field0
                var p Tuple2[*int32, *int32] = value.Field1
                return i > 0 && *p.Field0 == *p.Field1
                })) {
                var p Tuple2[*int32, *int32] = value.Field1
                {
                var value2 int32 = 0
                var value3 *int32 = p.Field0
                *value3 = value2
                }
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|&&mut n| n > 1) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(value *int32) bool {
                var n int32 = *value
                return n > 1
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|ref x| ***x > 1) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool { return *x > 1 })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| matches!(x, 1 | 2)) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool { return *x == 1 || *x == 2 })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| { let y = x; let z: &i32 = x; **y > *z }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                var y *int32 = x
                var z int32 = *x
                return *y > z
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| { let y = x.clone(); y == x }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                var y *int32 = x
                return *y == *x
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| { let y = (**x).clone(); y > 1 }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                var y int32 = *x
                return y > 1
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| { let same = |a, b| a == b; same(x, x) }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                var same_ func(*int32, *int32) bool = func(a *int32, b *int32) bool { return *a == *b }
                return same_(x, x)
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| { let y = if **x > 1 { x } else { &5 }; *y > 1 }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                var y int32
                if *x > 1 {
                y = *x
                } else {
                y = 5
                }
                return y > 1
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| { let y = match x { 1 => &5, _ => x }; *y > 1 }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                var y int32
                switch *x {
                case 1:
                y = 5
                default:
                y = *x
                }
                return y > 1
                })) {
                *x = 0
                }",
            ),
            (
                "fn g(x: &i32) -> bool { *x > 1 }",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| g(x) || g(*x)) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool { return G(*x) || G(*x) })) {
                *x = 0
                }",
            ),
            (
                "fn g(x: &str) -> bool { x.is_empty() }",
                "v: &mut Vec<String>",
                "for x in v.iter_mut().filter(|x| g(x) || x.len() > 1) { x.push('a'); }",
                r#"for x := range valuesOf(filterIter(iterPointers(*v), func(x *string) bool { return G(*x) || uint(len(*x)) > 1 })) {
                *x += "a"
                }"#,
            ),
            (
                "struct P { x: i32 } impl P { fn g(&self) -> bool { self.x > 1 } }",
                "v: &mut Vec<P>",
                "for p in v.iter_mut().filter(|p| p.x > 0 && p.g()) { p.x += 1; }",
                "for p := range valuesOf(filterIter(iterPointers(*v), func(p *P) bool { return p.X > 0 && p.G() })) {
                p.X = add(p.X, 1)
                }",
            ),
            (
                "struct P { x: i32 }",
                "v: &mut Vec<P>",
                "for p in v.iter_mut().filter(|P { x }| *x > 0) { p.x += 1; }",
                "for p := range valuesOf(filterIter(iterPointers(*v), func(value *P) bool {
                var value2 P = *value
                var x int32 = value2.X
                return x > 0
                })) {
                p.X = add(p.X, 1)
                }",
            ),
            (
                "",
                "v: &mut Vec<Option<i32>>",
                "for x in v.iter_mut().filter(|x| if let Some(n) = x { *n > 1 } else { false }) { *x = None; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *Option[int32]) bool {
                if x.some {
                var n int32 = x.value
                return n > 1
                } else {
                return false
                }
                })) {
                *x = None[int32]()
                }",
            ),
            (
                "",
                "v: &mut Vec<Box<i32>>",
                "for x in v.iter_mut().filter(|x| { let y: &i32 = x; ***x > *y }) { **x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x **int32) bool {
                var y int32 = **x
                return **x > y
                })) {
                **x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|ref x| { let y = x.clone(); **y > 1 }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                var y *int32 = x
                return *y > 1
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| match *x { ref y => **y > 1 }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                var y *int32 = x
                return *y > 1
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| { let id = |y| y; **id(x) > 1 }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                var id func(*int32) *int32 = func(y *int32) *int32 { return y }
                var value *int32 = id(x)
                return *value > 1
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>, w: &Vec<i32>",
                "for x in v.iter_mut().filter(|x| w.iter().map(|_| x).any(|y| **y > 1)) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                return anyIter(mapIter(iterSlice(w), func(value int32) *int32 { return x }), func(y *int32) bool { return *y > 1 })
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>, w: &Vec<i32>",
                "for x in v.iter_mut().filter(|x| { for y in w.iter().map(|_| x) { if **y > 1 { return true; } } false }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                for y := range valuesOf(mapIter(iterSlice(w), func(value int32) *int32 { return x })) {
                if *y > 1 {
                return true
                }
                }
                return false
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>, w: &Vec<i32>",
                "for x in v.iter_mut().filter(|x| w.iter().filter(|y| y == x).count() > 1) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                return countIter(filterIter(iterSlice(w), func(y int32) bool { return y == *x })) > 1
                })) {
                *x = 0
                }",
            ),
            (
                "",
                "v: &mut Vec<i32>",
                "for x in v.iter_mut().filter(|x| { let y = x.to_owned(); **y > 1 }) { *x = 0; }",
                "for x := range valuesOf(filterIter(iterPointers(*v), func(x *int32) bool {
                var y *int32 = x
                return *y > 1
                })) {
                *x = 0
                }",
            ),
            (
                "struct P { x: i32 }",
                "v: &mut Vec<P>",
                "for (_, p) in v.iter_mut().enumerate().filter(|(i, P { x })| *i > 0 && x > &1) { p.x += 1; }",
                "for value := range valuesOf(filterIter(enumerateIter(iterPointers(*v)), func(value Tuple2[uint, *P]) bool {
                var i uint = value.Field0
                var x int32 = value.Field1.X
                return i > 0 && x > 1
                })) {
                var p *P = value.Field1
                p.X = add(p.X, 1)
                }",
            ),
            (
                "struct P { x: i32 }",
                "v: &mut Vec<P>",
                "for (_, p) in v.iter_mut().enumerate().filter(|(_, P { x })| Some(x) == Some(&1)) { p.x += 1; }",
                "for value := range valuesOf(filterIter(enumerateIter(iterPointers(*v)), func(value Tuple2[uint, *P]) bool {
                var x int32 = value.Field1.X
                return Some(x) == Some(int32(1))
                })) {
                var p *P = value.Field1
                p.X = add(p.X, 1)
                }",
            ),
        ];
        for (items, parameters, body, expected) in cases {
            let source = format!("fn f({parameters}) {{ {body} }} {items}");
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
    fn when_lower_with_option_of_an_element_that_changes_then_returns_its_pointer() {
        let cases = [
            (
                "*v.iter_mut().max().unwrap() = 0;",
                "{
                var value int32 = 0
                var option Option[*int32] = maxByKeyIter(iterPointers(*v), func(value2 *int32) int32 { return *value2 })
                var value2 *int32 = unwrapOption(option)
                *value2 = value
                }",
            ),
            (
                "*v.iter_mut().rev().min().unwrap() = 0;",
                "{
                var value int32 = 0
                var option Option[*int32] = minByKeyIter(revIter(iterPointers(*v)), func(value2 *int32) int32 { return *value2 })
                var value2 *int32 = unwrapOption(option)
                *value2 = value
                }",
            ),
            (
                "if let Some(value) = w.iter_mut().max() { value.push('a'); }",
                "var option Option[*string] = maxByKeyIter(iterPointers(*w), func(value *string) string { return *value })
                if option.some {
                var value *string = option.value
                *value += \"a\"
                }",
            ),
            (
                "if let Some((x, y)) = v.iter_mut().zip(u.iter_mut()).last() { *x = *y; }",
                "var option Option[Tuple2[*int32, *int32]] = lastIter(zipIndexed(iterPointers(*v), iterPointers(*u)))
                if option.some {
                var x *int32 = option.value.Field0
                var y *int32 = option.value.Field1
                *x = *y
                }",
            ),
            (
                "if let Some(x) = v.iter_mut().find(|x| **x > 1) { *x = 0; }",
                "var option Option[*int32] = findIter(iterPointers(*v), func(x *int32) bool { return *x > 1 })
                if option.some {
                var x *int32 = option.value
                *x = 0
                }",
            ),
            (
                "if let Some((i, x)) = v.iter_mut().enumerate().max_by_key(|(_, x)| **x) { *x = i as i32; }",
                "var option Option[Tuple2[uint, *int32]] = maxByKeyIter(enumerateIter(iterPointers(*v)), func(value Tuple2[uint, *int32]) int32 {
                var x *int32 = value.Field1
                return *x
                })
                if option.some {
                var i uint = option.value.Field0
                var x *int32 = option.value.Field1
                *x = int32(i)
                }",
            ),
            (
                "let mut i = v.iter_mut(); while let Some(x) = i.next() { *x += 1; }",
                "var i Iterator[*int32] = iterPointers(*v)
                for {
                var option Option[*int32] = i.Next()
                if !option.some {
                break
                }
                var x *int32 = option.value
                *x = add(*x, 1)
                }",
            ),
            (
                "let mut i = v.iter_mut(); let a = i.next().unwrap(); let b = i.next_back().unwrap(); *a += *b;",
                "var i Iterator[*int32] = iterPointers(*v)
                var option Option[*int32] = i.Next()
                var a *int32 = unwrapOption(option)
                var option2 Option[*int32] = nextBack(i)
                var b *int32 = unwrapOption(option2)
                *a = add(*a, *b)",
            ),
            (
                "let Some(x) = v.iter_mut().nth(1) else { return; }; *x = 0;",
                "var option Option[*int32] = nthIter(iterPointers(*v), 1)
                if !option.some {
                return
                }
                var x *int32 = option.value
                *x = 0",
            ),
            (
                "let o = v.iter_mut().last().and_then(|x| Some(x)); if let Some(x) = o { *x = 0; }",
                "var option Option[*int32] = lastIter(iterPointers(*v))
                var o Option[*int32] = andThenOption(option, func(x *int32) Option[*int32] { return Some(x) })
                if o.some {
                var x *int32 = o.value
                *x = 0
                }",
            ),
            (
                "let mut d = 5; *v.iter_mut().next().unwrap_or(&mut d) = 0;",
                "var d int32 = 5
                {
                var value int32 = 0
                var option Option[*int32] = iterPointers(*v).Next()
                var value2 *int32 = unwrapOptionOr(option, &d)
                *value2 = value
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn f(v: &mut Vec<i32>, u: &mut Vec<i32>, w: &mut Vec<String>) {{ {body} }}"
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
    fn when_lower_with_flatten_then_returns_what_makes_an_iterator_of_each_value() {
        let cases = [
            (
                "v.iter().flat_map(|a| a.iter()).next();",
                "flattenIter(mapIter(iterSlice(v), func(a []uint8) Iterator[uint8] { return iterSlice(a) })).Next()",
            ),
            (
                "v.iter().map(|a| a.iter()).flatten().next();",
                "flattenIter(mapIter(iterSlice(v), func(a []uint8) Iterator[uint8] { return iterSlice(a) })).Next()",
            ),
            (
                "v.iter().flat_map(|a| a).next();",
                "flattenIter(mapIter(mapIter(iterSlice(v), func(a []uint8) []uint8 { return a }), iterSlice)).Next()",
            ),
            (
                "v.iter().flatten().next();",
                "flattenIter(mapIter(iterSlice(v), iterSlice)).Next()",
            ),
            (
                "v.iter().flat_map(|a| a.first()).next();",
                "flattenIter(mapIter(mapIter(iterSlice(v), func(a []uint8) Option[uint8] { return getElement(a, 0) }), iterOption)).Next()",
            ),
            (
                "s.chars().flat_map(|a| Some(a)).next();",
                "flattenIter(mapIter(mapIter(iterChars(s), func(a rune) Option[rune] { return Some(a) }), iterOption)).Next()",
            ),
            (
                "s.bytes().flat_map(|a| 0..a).next();",
                "flattenIter(mapIter(mapIter(iterSlice([]uint8(s)), func(a uint8) Range[uint8] { return Range[uint8]{Start: 0, End: a} }), iterRangeOf)).Next()",
            ),
            (
                "vec![0..=1].into_iter().flatten().next();",
                "flattenIter(mapIter(iterSlice([]RangeInclusive[int32]{RangeInclusive[int32]{Start: 0, End: 1}}), iterInclusiveOf)).Next()",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(v: Vec<Vec<u8>>, s: &str) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert!(file.contains(&format!("\n\t{expected}\n")), "{file}");
        }
    }

    #[test]
    fn when_lower_with_flatten_then_returns_a_fused_source_where_rust_drops_an_audible_one() {
        let cases = [
            ("w", 1),
            ("w.map(|a| a)", 1),
            ("w.filter_map(|a| Some(a))", 1),
            ("w.take(1)", 1),
            ("w.enumerate()", 1),
            ("w.skip(1)", 1),
            ("w.take(1).filter(|a| true)", 1),
            ("w.zip(s.chars())", 1),
            ("v.iter().chain(w)", 1),
            ("std::env::args().map(|a| a).zip(s.chars())", 1),
            ("std::env::args().map(|a| a).zip(s.chars()).take(1)", 1),
            ("std::env::args().map(|a| a)", 0),
            ("w.chain(&v)", 0),
            ("w.chain(&v).map(|a| a).zip(s.chars())", 1),
            ("w.flat_map(|a| a)", 1),
            ("w.flat_map(|a| a).map(|a| a).zip(s.chars())", 2),
            ("std::env::args().flat_map(|a| Some(a)).map(|a| a)", 0),
            (
                "std::env::args().flat_map(|a| Some(a)).map(|a| a).zip(s.chars())",
                1,
            ),
            ("v.iter().map(|a| a).zip(s.chars())", 0),
            ("s.chars().zip(v.iter().map(|a| a))", 0),
            ("v.iter()", 0),
        ];
        for (chain, fused) in cases {
            let source = format!(
                "fn f(v: Vec<Vec<u8>>, s: &str) {{ let w = v.iter().map_while(|a| Some(a)); {chain}.flat_map(|a| Some(1)).next(); }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert_eq!(file.matches("(fuseIter(").count(), fused, "{chain}: {file}");
        }
    }

    #[test]
    fn when_lower_with_by_ref_then_returns_what_a_mutable_reference_gives() {
        let cases = [
            (
                "let a: Vec<u8> = REF.take(1).collect();",
                "var a []uint8 = collectIter(takeIter(i, 1))",
            ),
            (
                "let a = REF; a.next();",
                "var a *Iterator[uint8] = &i\nIterator[uint8](*a).Next()",
            ),
            (
                "for a in REF { n = a; }",
                "for a := range valuesOf(i) {\nn = a\n}",
            ),
            (
                "let a: u8 = v.iter().copied().chain(REF).sum();",
                "var a uint8 = sumIter(chainIter(iterSlice(v), i))",
            ),
            ("REF.next();", "i.Next()"),
        ];
        for (body, expected) in cases {
            for reference in ["i.by_ref()", "(&mut i)", "i.by_ref().by_ref()"] {
                let body = body.replace("REF", reference);
                let source = format!(
                    "fn f(v: Vec<u8>, mut n: u8) {{ let mut i = v.iter().copied(); {body} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
                let package = format!("p{}", RandomState::new().hash_one("package"));
                let package = PackageName::Library(package.parse().unwrap());
                let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
                let lines: Vec<&str> = file.lines().map(str::trim).collect();
                let expected = format!("\nvar i Iterator[uint8] = iterSlice(v)\n{expected}\n");
                assert!(lines.join("\n").contains(&expected), "{body}: {file}");
            }
        }
    }

    #[test]
    fn when_lower_with_asks_from_the_end_then_returns_helpers_for_every_form_of_receiver() {
        let cases = [
            ("next_back()", "var a Option[uint8] = nextBack(REF)"),
            (
                "nth_back(1)",
                "var a Option[uint8] = nthIter(revIter(REF), 1)",
            ),
            (
                "rfind(|x| *x > n)",
                "var a Option[uint8] = findIter(revIter(REF), func(x uint8) bool { return x > n })",
            ),
            (
                "rposition(|x| x > n)",
                "var a Option[uint] = rpositionIter(REF, func(x uint8) bool { return x > n })",
            ),
            (
                "rfold(n, |a, x| a / x)",
                "var a uint8 = foldIter(revIter(REF), n, func(a uint8, x uint8) uint8 { return div(a, x) })",
            ),
        ];
        let receivers = [
            ("i", "i"),
            ("i.by_ref()", "i"),
            ("(&mut i)", "i"),
            ("j", "*j"),
            ("v.iter().copied().skip(1)", "skipIter(iterSlice(v), 1)"),
            ("v.into_iter()", "iterSlice(v)"),
        ];
        for (asks, expected) in cases {
            for (receiver, iterator) in receivers {
                let source = format!(
                    "fn f(v: Vec<u8>, n: u8) {{ let mut i = v.iter().copied(); let j = &mut i; let a = {receiver}.{asks}; }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
                let package = format!("p{}", RandomState::new().hash_one("package"));
                let package = PackageName::Library(package.parse().unwrap());
                let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
                let expected = expected.replace("REF", iterator);
                assert!(file.contains(&expected), "{receiver}.{asks}: {file}");
            }
        }
    }

    #[test]
    fn when_lower_with_loop_over_elements_with_their_numbers_then_returns_a_range_over_both() {
        let cases = [
            (
                "for (a, b) in v.iter().enumerate() { h(a, *b); }",
                "for index, b := range v {
                var a uint = uint(index)
                H(a, b)
                }",
            ),
            (
                "for (_, b) in v.into_iter().enumerate() { h(1, b); }",
                "for _, b := range v {
                H(1, b)
                }",
            ),
            (
                "for (a, _) in v.iter().copied().enumerate() { h(a, 1); }",
                "for index := range v {
                var a uint = uint(index)
                H(a, 1)
                }",
            ),
            (
                "for _ in v.iter().enumerate() { h(1, 1); }",
                "for range v {
                H(1, 1)
                }",
            ),
            (
                "for (mut a, &b) in s.as_bytes().iter().enumerate() { a += 1; h(a, b); }",
                "for index, b := range []uint8(s) {
                var a uint = uint(index)
                a = add(a, 1)
                H(a, b)
                }",
            ),
            (
                "for a in s.bytes().enumerate() { h(a.0, a.1); }",
                "for index, value2 := range []uint8(s) {
                var value uint = uint(index)
                var a Tuple2[uint, uint8] = Tuple2[uint, uint8]{Field0: value, Field1: value2}
                H(a.Field0, a.Field1)
                }",
            ),
            (
                "for (a, _) in s.chars().enumerate() { h(a, 1); }",
                "for value := range valuesOf(enumerateIter(iterChars(s))) {
                var a uint = value.Field0
                H(a, 1)
                }",
            ),
        ];
        for (body, expected) in cases {
            let source =
                format!("fn h(a: usize, b: u8) {{}} fn f(v: Vec<u8>, s: &str) {{ {body} }}");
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
    fn when_lower_with_loop_over_chain_then_returns_a_range_over_its_values() {
        let cases = [
            (
                "for a in v.iter() { n = *a; }",
                "for _, a := range v {
                n = a
                }",
            ),
            (
                "for a in v.iter().copied() { n = a; }",
                "for _, a := range v {
                n = a
                }",
            ),
            (
                "for a in v.iter().filter(|a| **a > 1) { n = *a; }",
                "for a := range valuesOf(filterIter(iterSlice(v), func(a uint8) bool { return a > 1 })) {
                n = a
                }",
            ),
            (
                "for _ in v.iter().filter(|a| **a > 1) {}",
                "for range valuesOf(filterIter(iterSlice(v), func(a uint8) bool { return a > 1 })) {
                }",
            ),
            (
                "let mut b = v.iter(); 'c: for a in &mut b { for d in &mut b { if d > a { break 'c; } } }",
                "var b Iterator[uint8] = iterSlice(v)
                c:
                for a := range valuesOf(b) {
                for d := range valuesOf(b) {
                if d > a {
                break c
                }
                }
                }",
            ),
            (
                "for a in { n = 1; v.iter().map(|a| a + 1) } { n = a; }",
                "var iterator Iterator[uint8]
                {
                n = 1
                iterator = mapIter(iterSlice(v), func(a uint8) uint8 { return add(a, 1) })
                }
                for a := range valuesOf(iterator) {
                n = a
                }",
            ),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(v: Vec<u8>, mut n: u8) {{ {body} }}");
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
    fn when_lower_with_closure_that_changes_locals_then_returns_values_in_the_order_of_rust() {
        let cases = [
            (
                "g(n, v.iter().map(|a| { n += a; n }).sum(), n);",
                "var value uint8 = n
                var iterator Iterator[uint8] = iterSlice(v)
                var value2 uint8 = sumIter(mapIter(iterator, func(a uint8) uint8 {
                n = add(n, a)
                return n
                }))
                G(value, value2, n)",
            ),
            (
                "let mut b = v.iter().map(|a| { n += a; n }); k(b.next(), n);",
                "var iterator Iterator[uint8] = iterSlice(v)
                var b Iterator[uint8] = mapIter(iterator, func(a uint8) uint8 {
                n = add(n, a)
                return n
                })
                var option Option[uint8] = b.Next()
                K(option, n)",
            ),
            (
                "let mut b = v.iter().map(|a| { n += a; n }); let mut c = || b.next(); k(c(), n);",
                "var iterator Iterator[uint8] = iterSlice(v)
                var b Iterator[uint8] = mapIter(iterator, func(a uint8) uint8 {
                n = add(n, a)
                return n
                })
                var c func() Option[uint8] = func() Option[uint8] { return b.Next() }
                var option Option[uint8] = c()
                K(option, n)",
            ),
            (
                "let b = v.iter().filter(|a| { n += 1; true }).map(|a| *a); g(1, b.sum(), n);",
                "var iterator Iterator[uint8] = iterSlice(v)
                var b Iterator[uint8] = mapIter(filterIter(iterator, func(a uint8) bool {
                n = add(n, 1)
                return true
                }), func(a uint8) uint8 { return a })
                var value uint8 = sumIter(b)
                G(1, value, n)",
            ),
            (
                "g(1, v.iter().skip({ n += 1; n as usize }).copied().sum(), 1);",
                "var iterator Iterator[uint8] = iterSlice(v)
                var value uint
                {
                n = add(n, 1)
                value = uint(n)
                }
                G(1, sumIter(skipIter(iterator, value)), 1)",
            ),
            (
                "g(n, v.iter().copied().chain(v.iter().map(|a| { n += a; n })).sum(), n);",
                "var value uint8 = n
                var iterator Iterator[uint8] = iterSlice(v)
                var iterator2 Iterator[uint8] = iterSlice(v)
                var value2 uint8 = sumIter(chainIter(iterator, mapIter(iterator2, func(a uint8) uint8 {
                n = add(n, a)
                return n
                })))
                G(value, value2, n)",
            ),
            (
                "g(n, v.iter().fold(1, |a, c| { n += c; a }), n);",
                "var value uint8 = n
                var iterator Iterator[uint8] = iterSlice(v)
                var value2 uint8 = foldIter(iterator, 1, func(a uint8, c uint8) uint8 {
                n = add(n, c)
                return a
                })
                G(value, value2, n)",
            ),
            (
                "h(n, v.iter().max_by_key(|a| { n += **a; n }), n);",
                "var value uint8 = n
                var iterator Iterator[uint8] = iterSlice(v)
                var option Option[uint8] = maxByKeyIter(iterator, func(a uint8) uint8 {
                n = add(n, a)
                return n
                })
                H(value, option, n)",
            ),
            (
                "g(1, v.iter().fold({ n += 1; n }, |a, _| a), 1);",
                "var iterator Iterator[uint8] = iterSlice(v)
                var value uint8
                {
                n = add(n, 1)
                value = n
                }
                G(1, foldIter(iterator, value, func(a uint8, value2 uint8) uint8 { return a }), 1)",
            ),
            (
                "h(n, v.iter().filter(|a| { n += 1; **a > 1 }).next(), n);",
                "var value uint8 = n
                var iterator Iterator[uint8] = iterSlice(v)
                var option Option[uint8] = filterIter(iterator, func(a uint8) bool {
                n = add(n, 1)
                return a > 1
                }).Next()
                H(value, option, n)",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn g(a: u8, b: u8, c: u8) {{}} fn h(a: u8, b: Option<&u8>, c: u8) {{}}
                fn k(a: Option<u8>, b: u8) {{}}
                fn f(v: Vec<u8>, mut n: u8) {{ {body} }}"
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
    fn when_lower_with_replaced_reference_then_returns_a_copy_while_an_iterator_uses_it() {
        let cases = [
            (
                "let mut a = v.iter().map(|b| b + *r); r = o; a.next();",
                true,
            ),
            (
                "let b = |b: &u8| b + *r; let mut a = v.iter().map(b); r = o; a.next();",
                true,
            ),
            (
                "let a = v.iter().map(|b| b + *r).filter(|b| *b > 1); r = o; a.sum::<u8>();",
                true,
            ),
            (
                "let mut a = v.iter().map(|b| b + *r); let mut c = || a.next(); r = o; c();",
                true,
            ),
            (
                "let mut a = v.iter().map(|b| b + *r); let c = &mut a; r = o; c.next();",
                true,
            ),
            ("for a in v.iter().map(|b| b + *r) { r = o; }", true),
            ("for a in \"a\".split(|b| b as u8 == *r) { r = o; }", true),
            (
                "let mut a = \"a\".split(|b| b as u8 == *r); r = o; a.next();",
                true,
            ),
            (
                "v.iter().map(|b| b).next(); let mut a = v.iter().map(|b| b + *r); r = o; a.next();",
                true,
            ),
            (
                "let mut a = v.iter().map(|b| b + 1).map(|b| b + *r); r = o; a.next();",
                true,
            ),
            (
                "let mut a = v.iter().filter(|b| **b > *r).copied(); r = o; a.next();",
                true,
            ),
            (
                "let mut a = v.iter().filter(|b| **b > *r).cloned(); r = o; a.next();",
                true,
            ),
            (
                "v.iter().map(|b| b + *r).map({ r = o; |b| b }).sum::<u8>();",
                true,
            ),
            (
                "let mut a = v.iter().map(|b| b + *r).take(1).skip(1).enumerate(); r = o; a.next();",
                true,
            ),
            (
                "let mut a = v.iter().zip(v.iter().map(|b| b + *r)); r = o; a.next();",
                true,
            ),
            (
                "let mut a = v.iter().map(|b| b + *r).zip(&v); r = o; a.next();",
                true,
            ),
            (
                "let mut a = v.iter().map(|b| b + *r).chain(vec![1]); r = o; a.next();",
                true,
            ),
            (
                "let mut a = vec![1].into_iter().chain(v.iter().map(|b| b + *r)); r = o; a.next();",
                true,
            ),
            (
                "let a = v.iter().map(|b| b + *r); r = o; a.for_each(|b| {});",
                true,
            ),
            ("let a = v.iter().map(|b| b + *r); r = o; a.last();", true),
            ("let a = v.iter().map(|b| b + *r); r = o; a.max();", true),
            (
                "let a = |b: &u8| *b + *r; r = o; v.iter().copied().min_by_key(a);",
                true,
            ),
            (
                "v.iter().map(|b| b + *r).for_each({ r = o; |b| {} });",
                true,
            ),
            (
                "v.iter().map(|b| b + *r).fold({ r = o; 1 }, |a, b| a);",
                true,
            ),
            ("let a = |b: &u8| *b > *r; r = o; v.iter().any(a);", true),
            (
                "let a = |b: u8, c: &u8| b + *r; r = o; v.iter().fold(1, a);",
                true,
            ),
            (
                "let a = |b: &u8| { *r; }; r = o; v.iter().for_each(a);",
                true,
            ),
            ("v.iter().for_each(|b| { *r; }); r = o;", false),
            (
                "let a = v.iter().map(|b| b + *r).collect::<Vec<u8>>(); r = o;",
                false,
            ),
            (
                "let mut a = v.iter().map(|b| b + *r); a.next(); r = o;",
                false,
            ),
        ];
        for (body, is_copied) in cases {
            let source = format!("fn f(v: Vec<u8>, mut r: &u8, o: &u8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            assert_eq!(file.contains("var r2 uint8 = r\n"), is_copied, "{file}");
        }
    }
}
