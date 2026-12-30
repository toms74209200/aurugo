use std::collections::BTreeSet;

use crate::collections::{Reading, reading};
use crate::error::{Error, Reason};
use crate::method::Method;
use crate::primitive::{Derived, Extreme, Limit, RangeKind};
use crate::program::{
    Adapter, AdapterAlone, AdapterWith, ConsumerAlone, ConsumerWith, ConsumerWithTwo, Counted,
    Expr, Given, InTurn, Kind, Seeking, Statement, Total, Walk,
};
use crate::resolve::at_end::{Asks, AtEnd, Passed};
use crate::resolve::from_end::{Follows, FromEnd, Order};
use crate::resolve::inference::postponed::{Gathered, Gathering, Postponed};
use crate::resolve::inference::references::is_temporary;
use crate::resolve::inference::statements::Evaluated;
use crate::resolve::inference::{Inference, Obligation, OpenExpr};
use crate::resolve::unending::{Ends, Start, Unending};
use crate::resolve::unknowns::{
    Asking, Back, Fused, Inferred, Origin, Ran, Running, Size, Slot, SlotOf, Unknowns, Value, Way,
};
use crate::syntax;
use crate::texts;

pub(super) enum Walked {
    Listed(Order, Walk, Box<OpenExpr>),
    Entries([Inferred; 2], Box<OpenExpr>),
    Values(Box<OpenExpr>),
}

pub(super) fn walked(unknowns: &Unknowns, iterator: OpenExpr, item: Slot) -> Walked {
    let Expr { ty, kind } = iterator;
    match kind {
        Kind::Iterated(walk, items) => match (walk, *items) {
            (
                Walk::Elements(Given::ByValue),
                Expr {
                    kind:
                        Kind::Read {
                            receiver,
                            method: Reading::Alone(reading::Alone::Entries),
                        },
                    ..
                },
            ) if let Inferred::Value(Value::Tuple(parts)) =
                unknowns.found(Inferred::Value(Value::Open(item)))
                && let Ok(entry) = parts.types().into_iter().collect::<Vec<_>>().try_into() =>
            {
                Walked::Entries(entry, receiver)
            }
            (walk, items) => Walked::Listed(Order::FromStart, walk, Box::new(items)),
        },
        Kind::Adapted {
            iterator,
            adapter: adapter @ Adapter::Alone(AdapterAlone::Rev(_)),
        } => match iterator.kind {
            Kind::Iterated(walk @ (Walk::Elements(_) | Walk::Enumerated(_)), items) => {
                Walked::Listed(Order::FromEnd, walk, items)
            }
            Kind::Iterated(Walk::Chars, receiver) => {
                let method = Reading::Alone(reading::Alone::OfText(texts::Alone::Chars));
                let items = Expr {
                    ty: Inferred::Value(Value::Vec(item)),
                    kind: Kind::Read { receiver, method },
                };
                let walk = Walk::Elements(Given::ByValue);
                Walked::Listed(Order::FromEnd, walk, Box::new(items))
            }
            kind => {
                let iterator = Box::new(Expr { kind, ..*iterator });
                let kind = Kind::Adapted { iterator, adapter };
                Walked::Values(Box::new(Expr { ty, kind }))
            }
        },
        kind => Walked::Values(Box::new(Expr { ty, kind })),
    }
}

pub(super) struct Asked {
    pub(super) iterator: OpenExpr,
    pub(super) item: Slot,
    pub(super) asking: Asking,
}

pub(super) struct CloneRun {
    pub(super) cloned: Slot,
    pub(super) refused: Error,
}

pub(super) struct AskedLess {
    pub(super) starts: BTreeSet<Start>,
    pub(super) refused: Error,
}

struct GivenInTurn {
    in_turn: InTurn,
    item: Inferred,
    asking: Asking,
}

struct Unequal<'a> {
    line: usize,
    by_closure: &'static str,
    by_clone: &'static str,
    name: &'a str,
}

impl<'a> Unequal<'a> {
    fn after_skip(line: usize, name: &'a str) -> Self {
        Unequal {
            line,
            by_closure: "closure before a skip that precedes",
            by_clone: "clone before a skip that precedes",
            name,
        }
    }

    fn in_pairs((line, name): (usize, &'a str)) -> Self {
        Unequal {
            line,
            by_closure: "closure before a skip or zip inside a zip before",
            by_clone: "clone before a skip or zip inside a zip before",
            name,
        }
    }
}

#[derive(Clone, Copy)]
enum ByClosure {
    Map,
    FlatMap,
    Filter,
    FilterMap,
    SkipWhile,
    TakeWhile,
    MapWhile,
    Inspect,
}

impl ByClosure {
    const ALL: [Self; 8] = [
        ByClosure::Map,
        ByClosure::FlatMap,
        ByClosure::Filter,
        ByClosure::FilterMap,
        ByClosure::SkipWhile,
        ByClosure::TakeWhile,
        ByClosure::MapWhile,
        ByClosure::Inspect,
    ];

    fn name(self) -> &'static str {
        match self {
            ByClosure::Map => "map",
            ByClosure::FlatMap => "flat_map",
            ByClosure::Filter => "filter",
            ByClosure::FilterMap => "filter_map",
            ByClosure::SkipWhile => "skip_while",
            ByClosure::TakeWhile => "take_while",
            ByClosure::MapWhile => "map_while",
            ByClosure::Inspect => "inspect",
        }
    }

    fn asks(self) -> Asks {
        match self {
            ByClosure::Filter | ByClosure::FilterMap | ByClosure::SkipWhile => Asks::AtOnce,
            ByClosure::Map
            | ByClosure::FlatMap
            | ByClosure::TakeWhile
            | ByClosure::MapWhile
            | ByClosure::Inspect => Asks::InSteps,
        }
    }

    fn named(name: &str) -> Option<Self> {
        ByClosure::ALL.into_iter().find(|by| by.name() == name)
    }
}

pub(super) struct Unasked {
    asking: Asking,
    running: Running,
}

impl Unasked {
    pub(super) fn by(self, (line, name): (usize, &str), asks: Asks) -> Result<Asking, Error> {
        asked_by(self.asking, (line, name), asks)
    }
}

fn asked_by(asking: Asking, (line, name): (usize, &str), asks: Asks) -> Result<Asking, Error> {
    match asking.at_end.refused(asks) {
        None => Ok(asking),
        Some(construct) => {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        }
    }
}

fn ending((line, name): (usize, &str), asking: &Asking) -> Result<(), Error> {
    match asking.unending.ends() {
        Ends::AtSomePoint => Ok(()),
        Ends::Never => {
            let construct = "range without an end before";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        }
    }
}

impl Inference<'_> {
    pub(super) fn method_of_iterator(
        &mut self,
        method: &syntax::Segment,
        (iterator, item): (OpenExpr, Slot),
        unasked: Unasked,
        arguments: &[syntax::Expr],
        expected: Option<Inferred>,
    ) -> Result<Evaluated, Error> {
        let line = method.name.line;
        let open = |slot| Inferred::Value(Value::Open(slot));
        let name = method.name.text.as_str();
        let written = method.arguments.as_slice();
        let (iterator, unasked) = match (name, written, arguments) {
            ("rev", [], []) | ("rfold", [], [_, _]) => {
                self.reversed((line, name), (iterator, item), unasked)?
            }
            ("nth_back" | "rfind", [], [_]) => {
                let unasked = self.left_by(unasked, &iterator, Order::FromEnd);
                self.reversed((line, name), (iterator, item), unasked)?
            }
            ("nth", [], [_]) => {
                let unasked = self.left_by(unasked, &iterator, Order::FromStart);
                (iterator, unasked)
            }
            _ => (iterator, unasked),
        };
        let itself = iterator.ty;
        let iterator = Box::new(iterator);
        let (ty, consumer) = match (name, written, arguments) {
            (_, [], [function]) if let Some(by) = ByClosure::named(name) => {
                let asking = unasked.by((line, name), by.asks())?;
                let iterator = Asked {
                    iterator: *iterator,
                    item,
                    asking,
                };
                return Ok(self
                    .adapted_by_closure((line, by), iterator, function)?
                    .into());
            }
            ("flatten", [], []) => {
                let asking = unasked.by((line, name), Asks::InSteps)?;
                let source = (*iterator, open(item));
                return Ok(self.flattened((line, name), source, asking)?.into());
            }
            ("copied" | "cloned", [], []) => {
                let asking = unasked.by((line, name), Asks::InSteps)?;
                let to = self.unknowns.slot(
                    Origin {
                        line,
                        of: SlotOf::Reference,
                    },
                    None,
                );
                self.same(line, open(item), Inferred::Reference(to))?;
                if name == "copied" {
                    let ty = self.unknowns.iterator(line, open(to), &[itself], asking);
                    let kind = iterator.kind;
                    return Ok(Expr { ty, kind }.into());
                }
                let (derived, ty) = (Derived::Clone, open(to));
                self.obligations.push(Obligation { line, derived, ty });
                let for_each = self.both(line, [asking.for_each, Ran::Clone(to)]);
                let asking = Asking {
                    for_each,
                    ..asking.each_end(AtEnd::mapped)
                };
                let adapter = Adapter::Alone(AdapterAlone::Cloned);
                return Ok(Expr {
                    ty: self.unknowns.iterator(line, ty, &[itself], asking),
                    kind: Kind::Adapted { iterator, adapter },
                }
                .into());
            }
            ("rev", [], []) => return Ok((*iterator).into()),
            ("into_iter", [], [])
                if let Kind::Counted { .. } | Kind::Ranged(..) | Kind::LentRange(..) =
                    iterator.kind =>
            {
                return Ok((*iterator).into());
            }
            ("enumerate", [], []) => {
                let asking = unasked.by((line, name), Asks::InSteps)?;
                let of = SlotOf::Enumerate;
                let parts = [Inferred::Value(Value::USIZE), open(item)];
                let pair = self.unknowns.pair(Origin { line, of }, parts);
                let asking = Asking {
                    at_end: asking.at_end.each(AtEnd::numbered),
                    from_end: asking.from_end.counted(),
                    ..asking
                };
                let ty = self.unknowns.iterator(line, pair, &[itself], asking);
                let kind = match iterator.kind {
                    Kind::Iterated(Walk::Elements(given), items) => {
                        Kind::Iterated(Walk::Enumerated(given), items)
                    }
                    kind => {
                        let iterator = Box::new(Expr { ty: itself, kind });
                        let adapter = Adapter::Alone(AdapterAlone::Enumerate);
                        Kind::Adapted { iterator, adapter }
                    }
                };
                return Ok(Expr { ty, kind }.into());
            }
            ("skip" | "take", [], [count]) => {
                let count = self.typed(count, Inferred::Value(Value::USIZE))?;
                let passed = passed(&count);
                let (asking, adapter) = match name {
                    "skip" => {
                        let asking = unasked.by((line, name), Asks::Skipping(passed))?;
                        let way = match asking.way {
                            Way::Stepped
                            | Way::Borrowed
                            | Way::Reversed
                            | Way::Taken
                            | Way::Chained
                            | Way::Spaced
                            | Way::Ranged => Way::Stepped,
                            way @ (Way::Owned | Way::ByIndex) => way,
                        };
                        let for_skipped = asking.for_each;
                        let asking = Asking {
                            way,
                            for_skipped,
                            at_end: asking.at_end.each(|at_end| at_end.skipped(passed)),
                            from_end: (asking.from_end.counted()).map(|back| {
                                back.following(|follows| follows.each(AtEnd::skipped_from_end))
                            }),
                            ..asking
                        };
                        (asking, AdapterWith::Skip)
                    }
                    _ => {
                        let asking = unasked.by((line, name), Asks::InSteps)?;
                        if asking.way == Way::ByIndex {
                            self.without(asking.for_skipped, Unequal::after_skip(line, "take"))?;
                        }
                        let way = asking.way.min(Way::Taken);
                        let taken = |follows: Follows| follows.taken(&asking.at_end, passed);
                        let asking = Asking {
                            way,
                            from_end: (asking.from_end.counted()).map(|back| back.following(taken)),
                            at_end: asking.at_end.each(|at_end| at_end.taken(passed)),
                            unending: asking.unending.cut_short(),
                            ..asking
                        };
                        (asking, AdapterWith::Take)
                    }
                };
                let adapter = Adapter::With(adapter, Box::new(count));
                let ty = self.unknowns.iterator(line, open(item), &[itself], asking);
                let kind = Kind::Adapted { iterator, adapter };
                return Ok(Expr { ty, kind }.into());
            }
            ("step_by", [], [step]) => {
                let step = self.typed(step, Inferred::Value(Value::USIZE))?;
                let asking = unasked.by((line, name), Asks::Spacing(passed(&step)))?;
                let way = match asking.way {
                    Way::Stepped
                    | Way::Borrowed
                    | Way::Reversed
                    | Way::Taken
                    | Way::Chained
                    | Way::Spaced
                    | Way::Ranged
                    | Way::Owned => Way::Stepped,
                    Way::ByIndex => Way::Spaced,
                };
                let for_skipped = asking.for_each;
                let asking = Asking {
                    way,
                    for_skipped,
                    at_end: asking.at_end.each(AtEnd::spaced),
                    from_end: (asking.from_end.counted()).map(|back| Back {
                        left_out: for_skipped,
                        ..back.following(Follows::spaced)
                    }),
                    unending: asking.unending.lent(),
                    ..asking
                };
                let adapter = Adapter::With(AdapterWith::StepBy, Box::new(step));
                let ty = self.unknowns.iterator(line, open(item), &[itself], asking);
                let kind = Kind::Adapted { iterator, adapter };
                return Ok(Expr { ty, kind }.into());
            }
            ("zip" | "chain", [], [other]) => {
                let asking = unasked.by((line, name), Asks::InSteps)?;
                let line_of_other = other.line;
                let other = self.iterated(&method.name, other)?;
                let least = asking.way.min(other.asking.way);
                let (item, way, at_end, from_end, unending, adapter) = match name {
                    "zip" => {
                        self.zipped(line, &asking, &other.asking)?;
                        let parts = [item, other.item].map(open);
                        let pair = self.unknowns.pair(
                            Origin {
                                line,
                                of: SlotOf::Zip,
                            },
                            parts,
                        );
                        let adapter = match least {
                            Way::ByIndex => AdapterWith::ZipIndexed,
                            Way::Stepped
                            | Way::Borrowed
                            | Way::Reversed
                            | Way::Taken
                            | Way::Chained
                            | Way::Spaced
                            | Way::Ranged
                            | Way::Owned => AdapterWith::Zip,
                        };
                        let unending = asking.unending.zipped(&other.asking.unending, least);
                        let way_at_end = match asking.unending.has_starts() {
                            true => Way::Stepped,
                            false => least,
                        };
                        let at_end = (asking.at_end).with(&other.asking.at_end, |left, right| {
                            left.zipped(right, way_at_end)
                        });
                        let sides = [&asking, &other.asking];
                        let ran = sides.map(|side| (side.for_each, side.for_skipped));
                        let counted = asking.from_end.counted();
                        let both = counted.and(other.asking.from_end.counted());
                        let from_end = both.map(|both| self.pairs_from_end(line, least, both, ran));
                        (pair, least, at_end, from_end, unending, adapter)
                    }
                    _ => {
                        self.same(line_of_other, open(other.item), open(item))?;
                        let way = least.min(Way::Chained);
                        let at_end = asking.at_end.with(&other.asking.at_end, AtEnd::chained);
                        let both = asking.from_end.and(other.asking.from_end);
                        let from_end = both.map(|(first, second)| {
                            let from_start = &other.asking.at_end;
                            self.in_turn_from_end((line, first, second), |first, second| {
                                first.chained(second, from_start)
                            })
                        });
                        let unending = asking.unending.chained(&other.asking.unending);
                        let item = open(item);
                        (item, way, at_end, from_end, unending, AdapterWith::Chain)
                    }
                };
                let asking = Asking {
                    way,
                    for_each: self.both(line, [asking.for_each, other.asking.for_each]),
                    for_skipped: self.both(line, [asking.for_skipped, other.asking.for_skipped]),
                    at_end,
                    from_end,
                    fused: match [asking.fused, other.asking.fused] {
                        [Fused::ByType, Fused::ByType] => Fused::ByType,
                        [Fused::Never, _] | [_, Fused::Never] => Fused::Never,
                    },
                    unending,
                };
                let made_of = [itself, other.iterator.ty];
                let adapter = Adapter::With(adapter, Box::new(other.iterator));
                let ty = self.unknowns.iterator(line, item, &made_of, asking);
                let kind = Kind::Adapted { iterator, adapter };
                return Ok(Expr { ty, kind }.into());
            }
            ("next", [], []) => {
                let source = (&*iterator, item);
                let next = self.one((line, name), source, unasked, Order::FromStart)?;
                (next, Method::Alone(ConsumerAlone::Next))
            }
            ("next_back", [], []) => {
                let source = (&*iterator, item);
                let (back, unasked) = self.asked_from_end((line, name), unasked)?;
                let last = self.one((line, name), source, unasked, Order::FromEnd)?;
                (last, Method::Alone(ConsumerAlone::NextBack(back.last_by)))
            }
            (_, written @ ([] | [_]), []) if let Some(total) = Total::named(name) => {
                let into = self.gathered_into(line, total.name(), written, expected)?;
                let gathered = Gathered {
                    line,
                    item: open(item),
                    into,
                    by: Gathering::Chain(Box::new(unasked)),
                };
                self.asked(Postponed::Total(total, gathered))?;
                (into, Method::Alone(ConsumerAlone::Total(total)))
            }
            ("collect", written @ ([] | [_]), []) => {
                let into = self.gathered_into(line, "collect", written, expected)?;
                let gathered = Gathered {
                    line,
                    item: open(item),
                    into,
                    by: Gathering::Chain(Box::new(unasked)),
                };
                self.asked(Postponed::Collected(gathered))?;
                (into, Method::Alone(ConsumerAlone::Collect))
            }
            ("count", [], []) => {
                self.at_once((line, name), unasked, Asks::Counting)?;
                let ty = Inferred::Value(Value::USIZE);
                (ty, Method::Alone(ConsumerAlone::Count))
            }
            ("last", [], []) => {
                self.at_once((line, name), unasked, Asks::AtOnce)?;
                let of = SlotOf::Found;
                let last = self.unknowns.slot(Origin { line, of }, Some(open(item)));
                let ty = Inferred::Value(Value::Option(last));
                (ty, Method::Alone(ConsumerAlone::Last))
            }
            (_, [], []) if let Some(extreme) = Extreme::named(name) => {
                self.at_once((line, name), unasked, Asks::NextThenAtOnce)?;
                self.totally_ordered.push((line, open(item)));
                let of = SlotOf::Found;
                let found = self.unknowns.slot(Origin { line, of }, Some(open(item)));
                let ty = Inferred::Value(Value::Option(found));
                (ty, Method::Alone(ConsumerAlone::Extreme(extreme)))
            }
            (_, [], [function])
                if let Some(extreme) = name.strip_suffix("_by_key").and_then(Extreme::named) =>
            {
                self.at_once((line, name), unasked, Asks::NextThenAtOnce)?;
                let name = match extreme {
                    Extreme::Min => "min_by_key",
                    Extreme::Max => "max_by_key",
                };
                let of = SlotOf::BuiltIn(name);
                let key = open(self.unknowns.slot(Origin { line, of }, None));
                let taken = vec![Inferred::Reference(item)];
                let function = self.function(line, function, (taken, Some(key)))?;
                self.totally_ordered.push((line, key));
                let of = SlotOf::Found;
                let found = self.unknowns.slot(Origin { line, of }, Some(open(item)));
                let ty = Inferred::Value(Value::Option(found));
                let with = ConsumerWith::ExtremeByKey(extreme);
                (ty, Method::With(with, Box::new(function)))
            }
            ("nth" | "nth_back", [], [number]) => {
                let number = self.typed(number, Inferred::Value(Value::USIZE))?;
                unasked.by((line, name), Asks::ByNumber(passed(&number)))?;
                let of = SlotOf::Found;
                let nth = self.unknowns.slot(Origin { line, of }, Some(open(item)));
                let ty = Inferred::Value(Value::Option(nth));
                (ty, Method::With(ConsumerWith::Nth, Box::new(number)))
            }
            ("fold" | "rfold", [], [start, function]) => {
                self.at_once((line, name), unasked, Asks::AtOnce)?;
                let of = match name {
                    "fold" => "fold",
                    _ => "rfold",
                };
                let into = self.gathered_into(line, of, &[], expected)?;
                let start = self.typed(start, into)?;
                let taken = vec![into, open(item)];
                let function = self.function(line, function, (taken, Some(into)))?;
                let arguments = [start, function].map(Box::new);
                (into, Method::WithTwo(ConsumerWithTwo::Fold, arguments))
            }
            ("for_each", [], [function]) => {
                self.at_once((line, name), unasked, Asks::AtOnce)?;
                let function = self.function(line, function, (vec![open(item)], None))?;
                self.uses.push(itself);
                let consumer = Method::With(ConsumerWith::ForEach, Box::new(function));
                let kind = Kind::Consumed { iterator, consumer };
                let ty = Inferred::UNIT;
                return Ok(Statement::Evaluate(Expr { ty, kind }).into());
            }
            (_, [], [function]) if let Some(seeking) = Seeking::named(name) => {
                let unasked = self.left_by(unasked, &iterator, Order::FromStart);
                unasked.by((line, name), Asks::AtOnce)?;
                let (ty, function) = self.sought((line, seeking), item, function)?;
                let with = ConsumerWith::Seeking(seeking);
                (ty, Method::With(with, Box::new(function)))
            }
            ("rfind", [], [function]) => {
                unasked.by((line, name), Asks::AtOnce)?;
                let (ty, function) = self.sought((line, Seeking::Find), item, function)?;
                let with = ConsumerWith::Seeking(Seeking::Find);
                (ty, Method::With(with, Box::new(function)))
            }
            ("rposition", [], [function]) => {
                let Unasked { asking, running } = self.left_by(unasked, &iterator, Order::FromEnd);
                let from_end = asking.from_end.counted();
                let asking = Asking { from_end, ..asking };
                let counted = Unasked { asking, running };
                let (_, unasked) = self.asked_from_end((line, name), counted)?;
                unasked.by((line, name), Asks::AtOnce)?;
                let (ty, function) = self.sought((line, Seeking::Position), item, function)?;
                (
                    ty,
                    Method::With(ConsumerWith::Rposition, Box::new(function)),
                )
            }
            _ => {
                let construct = match iterator.kind {
                    Kind::Counted { .. } | Kind::Ranged(..) | Kind::LentRange(..) => {
                        "method of a range"
                    }
                    _ => "method of an iterator",
                };
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
        };
        self.uses.push(itself);
        let kind = Kind::Consumed { iterator, consumer };
        Ok(Expr { ty, kind }.into())
    }

    pub(super) fn asking(&mut self, running: Running) -> Asking {
        match self.loops.is_empty() && !self.is_in_closure {
            true => self.unknowns.asking(running),
            false => self.unknowns.asking_each_time(running),
        }
    }

    pub(super) fn unasked(&mut self, layers: &[Inferred], running: Running) -> Unasked {
        let asking = self.asking(running);
        let unasked = Unasked { asking, running };
        let mut layers = layers.iter();
        match layers.any(|layer| matches!(layer, Inferred::MutableReference(_))) {
            true => self.left_in_place(unasked, Order::FromStart),
            false => unasked,
        }
    }

    fn at_once(&mut self, by: (usize, &str), unasked: Unasked, asks: Asks) -> Result<(), Error> {
        let asking = unasked.by(by, asks)?;
        self.asked_less(by, &asking.unending);
        Ok(())
    }

    fn asked_less(&mut self, (line, name): (usize, &str), unending: &Unending) {
        let construct = "range without an end in a zip that is asked one time less by";
        let name = name.to_string();
        let reason = Reason::Meaning { construct, name };
        self.asked_less.push(AskedLess {
            starts: unending.asked_less().clone(),
            refused: Error { line, reason },
        });
    }

    pub(super) fn kept_in_memory(
        &mut self,
        (line, name): (usize, &str),
        asking: &Asking,
    ) -> Result<(), Error> {
        ending((line, name), asking)?;
        match asking.way {
            Way::Stepped => {}
            Way::Borrowed
            | Way::Reversed
            | Way::Taken
            | Way::Chained
            | Way::Spaced
            | Way::Ranged
            | Way::Owned
            | Way::ByIndex => self.asked_less((line, name), &asking.unending),
        }
        Ok(())
    }

    pub(super) fn kept_at_once(
        &mut self,
        (line, name): (usize, &str),
        asking: &Asking,
    ) -> Result<(), Error> {
        ending((line, name), asking)?;
        self.asked_less((line, name), &asking.unending);
        Ok(())
    }

    pub(super) fn asks_for_text(&self, line: usize, item: Inferred) -> Result<Asks, Error> {
        match self.unknowns.behind(item) {
            (0, Value::String) => Ok(Asks::NextThenAtOnce),
            (0 | 1, Value::Char) | (1, Value::Str) => Ok(Asks::AtOnce),
            _ => {
                let reason = Reason::Types;
                Err(Error { line, reason })
            }
        }
    }

    fn left_by(&mut self, unasked: Unasked, iterator: &OpenExpr, order: Order) -> Unasked {
        match is_temporary(iterator) {
            true => unasked,
            false => self.left_in_place(unasked, order),
        }
    }

    fn left_in_place(&mut self, unasked: Unasked, order: Order) -> Unasked {
        let Unasked { asking, running } = unasked;
        self.unknowns.ask(running, order);
        let asking = Asking {
            way: asking.way.min(Way::Borrowed),
            unending: asking.unending.clone().lent(),
            ..asking.each_end(AtEnd::lent).asked_before(order)
        };
        Unasked { asking, running }
    }

    fn asked_from_end(
        &mut self,
        by: (usize, &str),
        Unasked { asking, running }: Unasked,
    ) -> Result<(Back, Unasked), Error> {
        let FromEnd::Asked(back) = &asking.from_end else {
            let (line, _) = by;
            let reason = Reason::Types;
            return Err(Error { line, reason });
        };
        self.without(back.in_pairs, Unequal::in_pairs(by))?;
        let reversed = asked_by(asking.reversed(back), by, Asks::InSteps)?;
        let unasked = Unasked {
            asking: reversed,
            running,
        };
        Ok((back.clone(), unasked))
    }

    fn reversed(
        &mut self,
        by: (usize, &str),
        (iterator, item): (OpenExpr, Slot),
        unasked: Unasked,
    ) -> Result<(OpenExpr, Unasked), Error> {
        let (line, _) = by;
        let (back, unasked) = self.asked_from_end(by, unasked)?;
        let item = Inferred::Value(Value::Open(item));
        let made_of = [iterator.ty];
        let asking = unasked.asking.clone();
        let ty = self.unknowns.iterator(line, item, &made_of, asking);
        let kind = Kind::Adapted {
            iterator: Box::new(iterator),
            adapter: Adapter::Alone(AdapterAlone::Rev(back.last_by)),
        };
        Ok((Expr { ty, kind }, unasked))
    }

    fn one(
        &mut self,
        by: (usize, &str),
        (iterator, item): (&OpenExpr, Slot),
        unasked: Unasked,
        order: Order,
    ) -> Result<Inferred, Error> {
        let asks = match is_temporary(iterator) {
            true => Asks::InSteps,
            false => {
                self.unknowns.ask(unasked.running, order);
                Asks::Again
            }
        };
        unasked.by(by, asks)?;
        let (line, _) = by;
        let of = SlotOf::Found;
        let item = Inferred::Value(Value::Open(item));
        let one = self.unknowns.slot(Origin { line, of }, Some(item));
        Ok(Inferred::Value(Value::Option(one)))
    }

    fn sought(
        &mut self,
        (line, seeking): (usize, Seeking),
        item: Slot,
        function: &syntax::Expr,
    ) -> Result<(Inferred, OpenExpr), Error> {
        let given = Inferred::Value(Value::Open(item));
        let bool = Inferred::Value(Value::Bool);
        let mut option = |inside| {
            let of = SlotOf::Found;
            let inside = self.unknowns.slot(Origin { line, of }, inside);
            Inferred::Value(Value::Option(inside))
        };
        let (taken, made, ty) = match seeking {
            Seeking::Any | Seeking::All => (given, bool, bool),
            Seeking::Position => (given, bool, option(Some(Inferred::Value(Value::USIZE)))),
            Seeking::Find => (Inferred::Reference(item), bool, option(Some(given))),
            Seeking::FindMap => {
                let found = option(None);
                (given, found, found)
            }
        };
        let function = self.function(line, function, (vec![taken], Some(made)))?;
        Ok((ty, function))
    }

    pub(super) fn function(
        &mut self,
        line: usize,
        source: &syntax::Expr,
        (parameters, result): (Vec<Inferred>, Option<Inferred>),
    ) -> Result<OpenExpr, Error> {
        let slots = self.unknowns.function(line, parameters, result);
        let expected = Value::Function(slots);
        self.typed(source, Inferred::Value(expected))
    }

    fn adapted_by_closure(
        &mut self,
        (line, by): (usize, ByClosure),
        Asked {
            iterator,
            item,
            asking,
        }: Asked,
        function: &syntax::Expr,
    ) -> Result<OpenExpr, Error> {
        let open = |slot| Inferred::Value(Value::Open(slot));
        let (given, shown) = (open(item), Inferred::Reference(item));
        let mut made = |of| self.unknowns.slot(Origin { line, of }, None);
        let (parameter, result, item) = match by {
            ByClosure::Map => {
                let changed = open(made(SlotOf::Map));
                (given, Some(changed), changed)
            }
            ByClosure::FlatMap => {
                let changed = open(made(SlotOf::FlatMap));
                (given, Some(changed), changed)
            }
            ByClosure::FilterMap | ByClosure::MapWhile => {
                let some = made(SlotOf::BuiltIn(by.name()));
                let result = Inferred::Value(Value::Option(some));
                (given, Some(result), open(some))
            }
            ByClosure::Filter | ByClosure::SkipWhile | ByClosure::TakeWhile => {
                (shown, Some(Inferred::Value(Value::Bool)), given)
            }
            ByClosure::Inspect => (shown, None, given),
        };
        let function = self.function(line, function, (vec![parameter], result))?;
        let stepped = |step: fn(AtEnd) -> AtEnd| {
            let asking = asking.clone().each_end(step);
            Asking {
                way: Way::Stepped,
                for_each: Ran::Nothing,
                for_skipped: Ran::Nothing,
                ..asking
            }
        };
        let searched = || {
            let asking = stepped(AtEnd::searched);
            Asking {
                from_end: asking.from_end.map(Back::with_unknown_size),
                unending: asking.unending.searched(),
                ..asking
            }
        };
        let cut_short = |step| {
            let asking = stepped(step);
            Asking {
                from_end: FromEnd::Never,
                unending: asking.unending.cut_short(),
                ..asking
            }
        };
        let (asking, adapter) = match by {
            ByClosure::Map | ByClosure::FlatMap => {
                let asking = Asking {
                    for_each: Ran::Closure,
                    ..asking.each_end(AtEnd::mapped)
                };
                (asking, AdapterWith::Map)
            }
            ByClosure::Filter => (searched(), AdapterWith::Filter),
            ByClosure::FilterMap => (searched(), AdapterWith::FilterMap),
            ByClosure::SkipWhile => {
                let asking = Asking {
                    from_end: FromEnd::Never,
                    ..searched()
                };
                (asking, AdapterWith::SkipWhile)
            }
            ByClosure::TakeWhile => (cut_short(AtEnd::mapped), AdapterWith::TakeWhile),
            ByClosure::Inspect => (stepped(AtEnd::mapped), AdapterWith::Inspect),
            ByClosure::MapWhile => {
                let asking = Asking {
                    fused: Fused::Never,
                    ..cut_short(AtEnd::mapped_while)
                };
                (asking, AdapterWith::MapWhile)
            }
        };
        let made_of = [iterator.ty, function.ty];
        let adapted = Expr {
            ty: self.unknowns.iterator(line, item, &made_of, asking.clone()),
            kind: Kind::Adapted {
                iterator: Box::new(iterator),
                adapter: Adapter::With(adapter, Box::new(function)),
            },
        };
        match by {
            ByClosure::FlatMap => self.flattened((line, by.name()), (adapted, item), asking),
            ByClosure::Map
            | ByClosure::Filter
            | ByClosure::FilterMap
            | ByClosure::SkipWhile
            | ByClosure::TakeWhile
            | ByClosure::MapWhile
            | ByClosure::Inspect => Ok(adapted),
        }
    }

    fn flattened(
        &mut self,
        by: (usize, &str),
        (source, item): (OpenExpr, Inferred),
        asking: Asking,
    ) -> Result<OpenExpr, Error> {
        let GivenInTurn {
            in_turn,
            item: inside,
            asking: inner,
        } = match self.unknowns.behind(item) {
            (0, Value::Range(kind, end)) => self.numbers_in_turn(by, (kind, end))?,
            _ => self.given_in_turn(by, item)?,
        };
        self.uses.push(item);
        let made_of = [source.ty];
        let (source, asking) = match (asking.fused, asking.is_heard_after_end()) {
            (Fused::ByType, _) => (source, asking),
            (Fused::Never, false) => (source, asking.unequal_when_empty()),
            (Fused::Never, true) => {
                let fused = Expr {
                    ty: source.ty,
                    kind: Kind::Adapted {
                        iterator: Box::new(source),
                        adapter: Adapter::Alone(AdapterAlone::Fuse),
                    },
                };
                (fused, asking.each_end(AtEnd::fused))
            }
        };
        let (line, _) = by;
        let fused = asking.fused;
        let both = asking.from_end.and(inner.from_end);
        let from_end = both.map(|(source, inner)| {
            self.in_turn_from_end((line, source, inner), |source, inner| {
                source.flattened(in_turn, inner)
            })
        });
        let asking = Asking {
            at_end: asking.at_end.with(&inner.at_end, |source, inner| {
                source.flattened(in_turn, inner)
            }),
            from_end,
            fused,
            unending: inner.unending.or(&asking.unending),
            ..Asking::from(Way::Stepped)
        };
        Ok(Expr {
            ty: self.unknowns.iterator(line, inside, &made_of, asking),
            kind: Kind::Adapted {
                iterator: Box::new(source),
                adapter: Adapter::Alone(AdapterAlone::Flatten(in_turn)),
            },
        })
    }

    fn numbers_in_turn(
        &mut self,
        (line, by): (usize, &str),
        (kind, end): (RangeKind, Slot),
    ) -> Result<GivenInTurn, Error> {
        let item = Inferred::Value(Value::Open(end));
        let of = self.counted_by(line, item, kind.operator())?;
        let limit = match (of, kind) {
            (Counted::Integers(_), RangeKind::Excluded) => Ok(Limit::Excluded),
            (Counted::Integers(_), RangeKind::Included) => Ok(Limit::Included),
            (Counted::Integers(_), RangeKind::From) => Err("ranges without an end in turn in"),
            (Counted::Chars, _) => Err("ranges of chars in turn in"),
        };
        let limit = limit.map_err(|construct| {
            let name = by.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        })?;
        Ok(GivenInTurn {
            in_turn: InTurn::Range(limit),
            item,
            asking: Way::Ranged.into(),
        })
    }

    fn given_in_turn(
        &mut self,
        (line, by): (usize, &str),
        items: Inferred,
    ) -> Result<GivenInTurn, Error> {
        let lent = |references, inside| match references {
            0 => Inferred::Value(Value::Open(inside)),
            _ => Inferred::Reference(inside),
        };
        let (construct, name) = match self.unknowns.behind(items) {
            (_, Value::Open(_)) => ("argument without a known type of", by),
            (
                0 | 1,
                Value::Iterator(..)
                | Value::Vec(_)
                | Value::Slice(_)
                | Value::Option(_)
                | Value::Range(..),
            ) if self.is_mutable(items) => ("iterator over", "&mut"),
            (0, Value::Iterator(item, running)) => {
                return Ok(GivenInTurn {
                    in_turn: InTurn::Iterator,
                    item: Inferred::Value(Value::Open(item)),
                    asking: self.asking(running),
                });
            }
            (references @ (0 | 1), Value::Vec(element) | Value::Slice(element)) => {
                return Ok(GivenInTurn {
                    in_turn: InTurn::Elements,
                    item: lent(references, element),
                    asking: Asking::from(match references {
                        0 => Way::Owned,
                        _ => Way::ByIndex,
                    }),
                });
            }
            (references @ (0 | 1), Value::Option(inside)) => {
                return Ok(GivenInTurn {
                    in_turn: InTurn::Option,
                    item: lent(references, inside),
                    asking: Asking::from(Way::Stepped),
                });
            }
            (0 | 1, Value::HashMap(..)) => ("iterator over", "HashMap"),
            (0 | 1, Value::HashSet(_)) => ("iterator over", "HashSet"),
            (0 | 1, Value::Result(..)) => ("iterator over", "Result"),
            _ => {
                let reason = Reason::Types;
                return Err(Error { line, reason });
            }
        };
        let name = name.to_string();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    fn pairs_from_end(
        &mut self,
        line: usize,
        way: Way,
        (left, right): (Back, Back),
        ran: [(Ran, Ran); 2],
    ) -> Back {
        let [(left_each, left_skipped), (right_each, right_skipped)] = ran;
        let by_index = match way {
            Way::ByIndex => vec![left_skipped, right_skipped, left.left_out, right.left_out],
            Way::Stepped
            | Way::Borrowed
            | Way::Reversed
            | Way::Taken
            | Way::Chained
            | Way::Spaced
            | Way::Ranged
            | Way::Owned => vec![],
        };
        let in_pairs = self.both(line, [left.in_pairs, right.in_pairs]);
        let by_index = by_index.into_iter();
        Back {
            in_pairs: by_index.fold(in_pairs, |ran, other| self.both(line, [ran, other])),
            left_out: self.both(line, [left_each, right_each]),
            follows: left.follows.zipped(right.follows, way),
            size: left.size,
            last_by: left.last_by,
        }
    }

    fn in_turn_from_end(
        &mut self,
        (line, first, second): (usize, Back, Back),
        both: impl FnOnce(Follows, Follows) -> Follows,
    ) -> Back {
        Back {
            size: Size::Unknown,
            last_by: first.last_by.max(second.last_by),
            follows: both(first.follows, second.follows),
            left_out: self.both(line, [first.left_out, second.left_out]),
            in_pairs: self.both(line, [first.in_pairs, second.in_pairs]),
        }
    }

    fn both(&mut self, line: usize, ran: [Ran; 2]) -> Ran {
        match ran {
            [Ran::Nothing, ran] | [ran, Ran::Nothing] => ran,
            [Ran::Closure, _] | [_, Ran::Closure] => Ran::Closure,
            [Ran::Clone(first), Ran::Clone(second)] => {
                let parts = [first, second].map(|slot| Inferred::Value(Value::Open(slot)));
                let pair = self.unknowns.pair(
                    Origin {
                        line,
                        of: SlotOf::BuiltIn("(..)"),
                    },
                    parts,
                );
                let of = SlotOf::BuiltIn("clone");
                Ran::Clone(self.unknowns.slot(Origin { line, of }, Some(pair)))
            }
        }
    }

    fn without(&mut self, ran: Ran, unequal: Unequal) -> Result<(), Error> {
        let Unequal {
            line,
            by_closure,
            by_clone,
            name,
        } = unequal;
        let refused = |construct| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        match ran {
            Ran::Nothing => Ok(()),
            Ran::Closure => Err(refused(by_closure)),
            Ran::Clone(cloned) => {
                let refused = refused(by_clone);
                self.clones_run.push(CloneRun { cloned, refused });
                Ok(())
            }
        }
    }

    fn zipped(&mut self, line: usize, left: &Asking, right: &Asking) -> Result<(), Error> {
        let name = match (left.way, left.way.min(right.way)) {
            (_, Way::Stepped | Way::ByIndex) => return Ok(()),
            (Way::Borrowed, _) => {
                let construct = "borrowed iterator on the left side of";
                let name = "zip".to_string();
                let reason = Reason::Meaning { construct, name };
                return Err(Error { line, reason });
            }
            (_, Way::Borrowed) => "&mut",
            (_, Way::Reversed) => "rev",
            (_, Way::Taken) => "take",
            (_, Way::Chained) => "chain",
            (_, Way::Spaced) => "step_by",
            (_, Way::Ranged) => "range",
            (_, Way::Owned) => "into_iter",
        };
        let on_the_left = Unequal {
            line,
            by_closure: "closure on the left side of a zip over",
            by_clone: "clone on the left side of a zip over",
            name,
        };
        let ran_on_the_left = match right.unending.ends() {
            Ends::Never => left.for_skipped,
            Ends::AtSomePoint => left.for_each,
        };
        self.without(ran_on_the_left, on_the_left)?;
        let on_the_right = Unequal {
            line,
            by_closure: "closure before a skip or step_by on the right side of a zip over",
            by_clone: "clone before a skip or step_by on the right side of a zip over",
            name,
        };
        self.without(right.for_skipped, on_the_right)
    }

    fn iterated(&mut self, by: &syntax::Name, source: &syntax::Expr) -> Result<Asked, Error> {
        let items = self.source_of_adapter(source)?;
        self.each_of((source.line, &by.text), items, Asks::InSteps)
    }

    pub(super) fn iterable(&mut self, line: usize, items: OpenExpr) -> Result<OpenExpr, Error> {
        let Some(element) = self.element_lent(items.ty) else {
            return Ok(items);
        };
        self.staying(line, &items)?;
        let item = Inferred::MutableReference(element);
        let way = Way::ByIndex.into();
        let ty = self.unknowns.iterator_behind(line, item, way);
        let items = self.as_slice(line, element, items);
        let kind = Kind::Iterated(Walk::Elements(Given::ByPointer), Box::new(items));
        Ok(Expr { ty, kind })
    }

    pub(super) fn each_of(
        &mut self,
        (line, by): (usize, &str),
        items: OpenExpr,
        asks: Asks,
    ) -> Result<Asked, Error> {
        let items = self.iterable(line, items)?;
        if let (_, Value::Iterator(item, running)) = self.unknowns.behind(items.ty) {
            let layers = self.unknowns.steps(items.ty).layers;
            let unasked = self.unasked(&layers, running);
            let asking = unasked.by((line, by), asks)?;
            return Ok(Asked {
                iterator: self.behind(items.into()),
                item,
                asking,
            });
        }
        let GivenInTurn {
            in_turn,
            item,
            asking,
        } = self.given_in_turn((line, by), items.ty)?;
        if let InTurn::Option = in_turn {
            let construct = "iterator over";
            let name = "Option".to_string();
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        let of = SlotOf::Iterator;
        Ok(Asked {
            iterator: Expr {
                ty: self
                    .unknowns
                    .iterator(line, item, &[items.ty], asking.clone()),
                kind: Kind::Iterated(Walk::Elements(Given::ByValue), Box::new(items)),
            },
            item: self.unknowns.slot(Origin { line, of }, Some(item)),
            asking,
        })
    }

    pub(super) fn text_of(
        &mut self,
        by: &syntax::Name,
        source: &syntax::Expr,
    ) -> Result<OpenExpr, Error> {
        let line = source.line;
        let items = self.source(source)?;
        let Asked {
            iterator,
            item,
            asking,
        } = self.each_of((line, &by.text), items, Asks::InSteps)?;
        let asking = asked_by(asking, (line, &by.text), Asks::AtOnce)?;
        self.kept_at_once((line, &by.text), &asking)?;
        let item = Inferred::Value(Value::Open(item));
        self.asked(Postponed::PartOfText { line, item })?;
        let kind = Kind::Consumed {
            iterator: Box::new(iterator),
            consumer: Method::Alone(ConsumerAlone::Collect),
        };
        let ty = Inferred::Value(Value::String);
        Ok(Expr { ty, kind })
    }

    fn gathered_into(
        &mut self,
        line: usize,
        of: &'static str,
        written: &[syntax::Type],
        expected: Option<Inferred>,
    ) -> Result<Inferred, Error> {
        match (written.first(), expected) {
            (Some(written), _) => self.written_type(written),
            (None, Some(expected)) => Ok(expected),
            (None, None) => {
                let of = SlotOf::BuiltIn(of);
                let into = self.unknowns.slot(Origin { line, of }, None);
                Ok(Inferred::Value(Value::Open(into)))
            }
        }
    }

    fn until_stopped(
        &mut self,
        name: &'static str,
        gathered: Gathered,
        again: impl FnOnce(Gathered) -> Postponed,
    ) -> Result<Option<Gathered>, Error> {
        let Gathered { line, into, .. } = gathered;
        let into = self.unknowns.found(into);
        let of = SlotOf::BuiltIn(name);
        let mut given = || self.unknowns.slot(Origin { line, of }, None);
        let (values, given, inside) = match into {
            Inferred::Value(Value::Option(inside)) => {
                let given = given();
                (Value::Option(given), given, inside)
            }
            Inferred::Value(Value::Result(inside, err)) => {
                let given = given();
                (Value::Result(given, err), given, inside)
            }
            _ => return Ok(Some(gathered)),
        };
        if let Gathering::Chain(unasked) = gathered.by {
            unasked.by((line, name), Asks::AtOnce)?;
        }
        self.same(line, gathered.item, Inferred::Value(values))?;
        let [item, into] = [given, inside].map(|slot| Inferred::Value(Value::Open(slot)));
        let by = Gathering::UntilStopped;
        let inside = Gathered {
            line,
            item,
            into,
            by,
        };
        self.asked(again(inside))?;
        Ok(None)
    }

    pub(super) fn total(&mut self, total: Total, gathered: Gathered) -> Result<(), Error> {
        let again = |inside| Postponed::Total(total, inside);
        let Some(gathered) = self.until_stopped(total.name(), gathered, again)? else {
            return Ok(());
        };
        let Gathered {
            line,
            item,
            into,
            by,
        } = gathered;
        if let Gathering::Chain(unasked) = by {
            self.at_once((line, total.name()), *unasked, Asks::AtOnce)?;
        }
        match (self.unknowns.behind(item), self.unknowns.found(into)) {
            (
                (0 | 1, summed),
                into @ Inferred::Value(
                    Value::Integer(_)
                    | Value::OpenInteger(_)
                    | Value::Float(_)
                    | Value::OpenFloat(_),
                ),
            ) => self.same(line, Inferred::Value(summed), into),
            _ => {
                let reason = Reason::Types;
                Err(Error { line, reason })
            }
        }
    }

    pub(super) fn collected(&mut self, gathered: Gathered) -> Result<(), Error> {
        let name = "collect";
        let gathered = self.until_stopped(name, gathered, Postponed::Collected)?;
        let Some(Gathered {
            line,
            item,
            into,
            by,
        }) = gathered
        else {
            return Ok(());
        };
        match (self.unknowns.found(into), by) {
            (Inferred::Value(Value::Vec(element)), by) => {
                if let Gathering::Chain(unasked) = by {
                    let asking = unasked.by((line, name), Asks::InSteps)?;
                    self.kept_in_memory((line, name), &asking)?;
                    if asking.way == Way::Owned {
                        self.without(asking.for_skipped, Unequal::after_skip(line, name))?;
                    }
                }
                self.same(line, item, Inferred::Value(Value::Open(element)))
            }
            (Inferred::Value(Value::String), by) => {
                let asks = self.asks_for_text(line, item)?;
                if let Gathering::Chain(unasked) = by {
                    let asking = unasked.by((line, name), asks)?;
                    self.kept_at_once((line, name), &asking)?;
                }
                Ok(())
            }
            (Inferred::Value(Value::HashMap(key, value)), by) => {
                self.gathered_at_once((line, name), by)?;
                let entry = [key, value].map(|slot| Inferred::Value(Value::Open(slot)));
                let origin = Origin {
                    line,
                    of: SlotOf::BuiltIn("(..)"),
                };
                let entry = self.unknowns.pair(origin, entry);
                self.same(line, item, entry)
            }
            (Inferred::Value(Value::HashSet(member)), by) => {
                self.gathered_at_once((line, name), by)?;
                self.same(line, item, Inferred::Value(Value::Open(member)))
            }
            (unit @ Inferred::Value(Value::Unit), Gathering::UntilStopped) => {
                self.same(line, item, unit)
            }
            (into, _) => Err(not_into(line, into)),
        }
    }

    fn gathered_at_once(&mut self, by: (usize, &str), gathering: Gathering) -> Result<(), Error> {
        match gathering {
            Gathering::Chain(unasked) => {
                let asking = unasked.by(by, Asks::AtOnce)?;
                self.kept_at_once(by, &asking)
            }
            Gathering::UntilStopped => Ok(()),
        }
    }
}

fn passed(count: &OpenExpr) -> Passed {
    match count.kind {
        Kind::Integer { magnitude: 0, .. } => Passed::Nothing,
        Kind::Integer { magnitude: 1, .. } => Passed::One,
        Kind::Integer { .. } => Passed::More,
        _ => Passed::Unknown,
    }
}

fn not_into(line: usize, into: Inferred) -> Error {
    let name = match into {
        Inferred::Value(Value::Box(_)) => "Box",
        Inferred::Value(Value::Unit) => "()",
        _ => {
            let reason = Reason::Types;
            return Error { line, reason };
        }
    };
    let construct = "collect into";
    let name = name.to_string();
    let reason = Reason::Meaning { construct, name };
    Error { line, reason }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::error::{Error, Reason};
    use crate::parse::parse;
    use crate::program::Type;
    use crate::resolve::{Integer, resolve};

    #[test]
    fn when_resolve_with_consumer_then_returns_the_type_that_rust_gives() {
        let (byte, int, long) = (Integer::U8, Integer::I32, Integer::U64);
        let size = Integer::Usize;
        let cases = [
            ("let b = v.iter().sum::<u8>();", byte),
            ("let b: u8 = v.iter().sum();", byte),
            ("let b = v.iter().sum(); k(b);", byte),
            ("let b = n(&v.iter().map(|a| 1).collect::<Vec<_>>());", long),
            ("let b = v.iter().sum::<_>(); k(b);", byte),
            ("let b = v.iter().product(); k(b);", byte),
            ("let b = v.iter().count();", size),
            ("let b = *v.iter().last().unwrap();", byte),
            ("let b = *v.iter().nth(1).unwrap();", byte),
            ("let b = 1; v.iter().nth(b);", size),
            ("let b = *v.iter().max().unwrap();", byte),
            ("let b = v.iter().map(|a| 1).min().unwrap();", int),
            ("let b = v.iter().map(|a| 1).max().unwrap(); l(b);", long),
            ("let b = *v.iter().max_by_key(|a| a.pow(2)).unwrap();", byte),
            ("let b = w.iter().min_by_key(|a| a.1).unwrap().1;", long),
            ("let b = 1; v.iter().max_by_key(|a| **a + b);", byte),
            ("let b = 1; v.iter().min_by_key(|a| b);", int),
            (
                "let mut c = Vec::new(); c.iter().max_by_key(|&&a| a); let b = 1; c.push(b); l(b);",
                long,
            ),
            ("let b = v.iter().position(|a| *a > 1).unwrap();", size),
            ("let b = *v.iter().find(|a| **a > 1).unwrap();", byte),
            ("let b = w.iter().find_map(|a| Some(a.1)).unwrap();", long),
            ("let b = v.iter().find_map(o).unwrap();", long),
            ("let b = 1; v.iter().any(|a| *a > b);", byte),
            ("let b = 1; v.iter().all(|&a| a > b);", byte),
            ("let b = v.iter().fold(0, |a, _| a);", int),
            ("let b = v.iter().fold(0, |a, c| a + c);", byte),
            ("let b: u64 = v.iter().fold(0, |a, _| a + 1);", long),
            ("let b = w.iter().fold(0, |a, c| a + c.1);", long),
            (
                "let b = w.iter().fold((1, 0), |(_, a), c| (2, a + c.1)).1;",
                long,
            ),
            (
                "let b = v.iter().fold(None, |_, a| Some(*a)).unwrap();",
                byte,
            ),
            (
                "let b = w.iter().fold(vec![], |mut a, c| { a.push(c.1); a })[0];",
                long,
            ),
            ("let b = v.iter().map(|a| 1).product::<u64>();", long),
            (
                "let mut c = Vec::new(); let b: u8 = c.iter().copied().sum(); c.push(&b);",
                byte,
            ),
            ("let mut a: _ = v.iter(); let b = *a.next().unwrap();", byte),
            ("let mut a; a = v.iter(); let b = *a.next().unwrap();", byte),
            (
                "let mut a = v; let b = *(&mut a).iter().next().unwrap();",
                byte,
            ),
            ("let b = v.iter().map(|a| 1).sum::<i32>();", int),
            ("let b = v.iter().map(|a| *a as u64).sum::<u64>();", long),
            ("let b = vec![1, 2].iter().copied().sum(); l(b);", long),
            (
                "let c = vec![1, 2]; let b = c.iter().map(|a| a + 1).sum(); l(b);",
                long,
            ),
            (
                "let c = vec![1, 2]; let b = c[0]; let d: u64 = c.iter().sum();",
                long,
            ),
            (
                "let b = v.iter().map(|&a| a).filter(|a| *a > 1).next().unwrap();",
                byte,
            ),
            ("let b = v.iter().map(|a| 1).collect::<Vec<_>>()[0];", int),
            (
                "let c: Vec<u64> = v.iter().map(|a| 1).collect(); let b = c[0];",
                long,
            ),
            (
                "let c: Vec<_> = v.iter().map(|a| 1).collect(); let b = c[0]; l(b);",
                long,
            ),
            (
                "let c = v.iter().map(|a| 1).collect(); m(&c); let b = c[0];",
                long,
            ),
            (
                "let c = v.iter().map(|a| Some(1)).collect::<Option<Vec<_>>>(); let b = c.unwrap()[0];",
                int,
            ),
            (
                "let c: Option<Vec<u64>> = v.iter().map(|a| Some(1)).collect(); let b = c.unwrap()[0];",
                long,
            ),
            (
                "let c: Result<_, u8> = v.iter().map(|a| Ok(1)).collect(); let d: Vec<u64> = c.unwrap(); let b = d[0];",
                long,
            ),
            (
                "let c = v.iter().map(|a| Err(1)).collect(); let d: Result<Vec<u8>, u64> = c; let b = d.unwrap_err();",
                long,
            ),
            (
                "let c = v.iter().map(|a| Some(Ok(1))).collect(); let d: Option<Result<Vec<u64>, u8>> = c; let b = d.unwrap().unwrap()[0];",
                long,
            ),
            (
                "let b = v.iter().map(|a| Some(1)).sum::<Option<_>>().unwrap(); l(b);",
                long,
            ),
            (
                "let c = v.iter().map(|a| Ok(a)).product(); let d: Result<u8, bool> = c; let b = d.unwrap();",
                byte,
            ),
            (
                "let c: Option<Option<u64>> = v.iter().map(|a| Some(Some(1))).sum(); let b = c.unwrap().unwrap();",
                long,
            ),
            (
                "let b = w.iter().filter(|(a, _)| *a).map(|(_, a)| *a).next().unwrap();",
                long,
            ),
            (
                "let b = w.into_iter().map(|(_, a)| a).next().unwrap();",
                long,
            ),
            (
                "let b = v.iter().filter_map(|a| Some(1)).next().unwrap();",
                int,
            ),
            (
                "let b = v.iter().filter_map(|&a| Some(a)).next().unwrap();",
                byte,
            ),
            ("let b = v.iter().filter_map(o).next().unwrap();", long),
            (
                "let b: u64 = v.iter().filter_map(|a| if *a > 1 { None } else { Some(1) }).sum();",
                long,
            ),
            (
                "let b = w.into_iter().map_while(|(a, b)| if a { Some(b) } else { None }).next().unwrap();",
                long,
            ),
            (
                "let b = *v.iter().skip_while(|&&a| a > 1).next().unwrap();",
                byte,
            ),
            (
                "let b = w.into_iter().take_while(|(a, _)| *a).next().unwrap().1;",
                long,
            ),
            (
                "let b = v.iter().copied().inspect(p).next().unwrap();",
                byte,
            ),
            (
                "let b = v.iter().flat_map(|a| vec![1]).next().unwrap();",
                int,
            ),
            ("let b = *v.iter().flat_map(|a| &v).next().unwrap();", byte),
            (
                "let b = *w.iter().flat_map(|a| v.iter()).next().unwrap();",
                byte,
            ),
            (
                "let b = w.into_iter().flat_map(|(a, b)| if a { None } else { Some(b) }).next().unwrap();",
                long,
            ),
            ("let b = v.iter().flat_map(o).next().unwrap();", long),
            (
                "let b = w.iter().map(|a| v.iter()).map(|a| a.sum::<u8>()).next().unwrap();",
                byte,
            ),
            (
                "let c: Vec<u64> = v.iter().flat_map(|a| Vec::new()).collect(); let b = c[0];",
                long,
            ),
            (
                "let g = |a: &u8| v.iter(); let b = *w.iter().map(|a| &1).flat_map(g).next().unwrap();",
                byte,
            ),
            (
                "let c = vec![vec![1]]; let b = c[0][0]; l(c.into_iter().flatten().sum());",
                long,
            ),
            (
                "let b = *vec![vec![1u8]].iter().flatten().next().unwrap();",
                byte,
            ),
            (
                "let b = *vec![Some(1u8)].iter().flatten().next().unwrap();",
                byte,
            ),
            (
                "let b = vec![None, Some(1u8)].into_iter().flatten().next().unwrap();",
                byte,
            ),
            (
                "let b = *w.iter().map(|a| v.iter()).skip(1).flatten().next().unwrap();",
                byte,
            ),
            ("let b = v.iter().enumerate().next().unwrap().0;", size),
            ("let b = *v.iter().enumerate().next().unwrap().1;", byte),
            (
                "let b = w.iter().enumerate().map(|(_, &(_, a))| a).next().unwrap();",
                long,
            ),
            ("let b = *v.iter().zip(&w).next().unwrap().0;", byte),
            (
                "let b = w.iter().zip(&v).map(|(&(_, a), _)| a).next().unwrap();",
                long,
            ),
            (
                "let b = v.iter().zip(vec![1]).zip(&w).map(|((_, a), _)| a).next().unwrap();",
                int,
            ),
            ("let b = 1; v.iter().skip(b);", size),
            ("let b = 1; v.iter().take(b);", size),
            (
                "let c = vec![1]; let b = c[0]; c.iter().chain(&v).next();",
                byte,
            ),
            (
                "let c = vec![1]; let b = c[0]; v.iter().chain(&c).next();",
                byte,
            ),
            (
                "let c = Vec::new(); v.iter().chain(&c).next(); let b = c[0];",
                byte,
            ),
            (
                "let c = vec![1]; let b = c[0]; l(c.into_iter().chain(vec![2]).sum());",
                long,
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn k(a: u8) {{}} fn l(a: u64) {{}} fn m(a: &Vec<u64>) {{}} fn n(a: &[u64]) -> u64 {{ 1 }}
                fn o(a: &u8) -> Option<u64> {{ None }} fn p(a: &u8) {{}}
                fn f(v: Vec<u8>, w: Vec<(bool, u64)>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[6].locals.iter();
            let b = locals.rfind(|local| local.name == "b").unwrap();
            assert_eq!(b.ty, Type::Integer(expected), "{body}");
        }
    }

    #[test]
    fn when_collected_with_text_then_returns_a_string_wherever_rust_finds_its_type() {
        let string = Type::String;
        let option = Type::Option(Rc::new(Type::String));
        let result = Type::Result(Rc::new(Type::String), Rc::new(Type::Bool));
        let cases = [
            ("let b = s.chars().collect::<String>();", &string),
            ("let b: String = c.iter().collect();", &string),
            ("let b = s.lines().collect(); g(b);", &string),
            ("let b; b = t.into_iter().collect(); g(b);", &string),
            ("let b = S { text: s.chars().collect() }.text;", &string),
            (
                "let h = || -> String { s.chars().collect() }; let b = h();",
                &string,
            ),
            (
                "let mut a = Vec::new(); let b: String = a.iter().collect(); a.push('a');",
                &string,
            ),
            (
                "let mut a = Vec::new(); let b = a.into_iter().collect(); a = vec![\"a\"]; g(b);",
                &string,
            ),
            (
                "let b = s.chars().take(3).collect::<String>() + s;",
                &string,
            ),
            (
                "let b = c.iter().map(|x| Some(x)).collect::<Option<String>>();",
                &option,
            ),
            (
                "let mut a = Vec::new(); let b: Option<String> = a.iter().map(|x| Some(*x)).collect(); a.push(s);",
                &option,
            ),
            (
                "let b: Result<String, _> = t.into_iter().map(|x| if x == s { Ok(x) } else { Err(true) }).collect();",
                &result,
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "struct S {{ text: String }} fn g(a: String) {{}}
                fn f(s: &str, c: &[char], t: Vec<String>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[1].locals.iter();
            let b = locals.rfind(|local| local.name == "b").unwrap();
            assert_eq!(b.ty, *expected, "{body}");
        }
    }

    #[test]
    fn when_asking_with_iterator_that_comes_later_then_returns_error_if_it_reaches_the_use() {
        let flat = "take that may give no values over a skip, take, flat_map or flatten before";
        let cases = [
            (
                "let mut i = GOOD; for _ in 0..2 {\ni.nth(1); i = BAD; }",
                Some("nth"),
            ),
            (
                "let mut i = GOOD; while c {\ni.nth(1); i = BAD; }",
                Some("nth"),
            ),
            (
                "let mut i = GOOD; loop {\nif i.nth(1) == None { break; } i = BAD; }",
                Some("nth"),
            ),
            (
                "let mut i = GOOD; loop { let j = i; i = BAD;\nj.skip(1); }",
                Some("skip"),
            ),
            (
                "let mut i = GOOD; let mut j = GOOD; loop {\ni.nth(1); i = j; j = BAD; }",
                Some("nth"),
            ),
            (
                "let mut i = GOOD; let mut j = GOOD; loop {\ni.nth(1); let k = v.iter().chain(j); j = BAD; i = v.iter().chain(k); }",
                Some("nth"),
            ),
            (
                "let mut i = GOOD; let mut f = |j| {\nlet a = i.nth(1); i = j; a }; f(BAD);",
                Some("nth"),
            ),
            ("let mut i = GOOD; loop { i.next(); i = BAD; }", None),
            ("let mut i = GOOD; loop { i.nth(1); i = GOOD; }", None),
            ("let mut i = GOOD; loop { for a in i {} i = BAD; }", None),
            ("let mut i = GOOD; i.nth(1); i = BAD;", None),
            (
                "let mut i = GOOD; i.nth(1); loop { i.next(); i = BAD; }",
                None,
            ),
            (
                "let mut i = GOOD; i.nth(1); let j = if c { i } else { BAD };",
                None,
            ),
            (
                "let f = |a: u8| a; let mut i = GOOD; i.nth(1); i = BAD;",
                None,
            ),
        ];
        for (body, name) in cases {
            let body = body.replace(
                "GOOD",
                "v.iter().chain(v.iter().flat_map(g).take(2)).chain(v)",
            );
            let body = body.replace(
                "BAD",
                "v.iter().chain(v.iter().flat_map(g).take(n)).chain(v)",
            );
            let source = format!(
                "fn g(x: &u8) -> Vec<&u8> {{ vec![x] }} fn f(v: &[u8], c: bool, n: usize) {{ {body} }}"
            );
            let expected = name.map(|name| {
                let (construct, name) = (flat, name.to_string());
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_what_iterators_do_not_do_then_returns_its_name_with_its_line() {
        let of_iterator = "method of an iterator";
        let ordering = "ordering of";
        let cases = [
            ("v.iter().skip_while(|a| true)\n.rev();", "", ""),
            ("v.iter().take_while(|a| true)\n.rev();", "", ""),
            ("v.iter().map_while(|a| Some(a))\n.rev();", "", ""),
            ("\"a\".split(\"a\")\n.rev();", "", ""),
            (
                "v.iter().take_while(|a| true).skip(1).map(|a| a)\n.rev();",
                "",
                "",
            ),
            ("v.iter().take_while(|a| true).zip(&v)\n.rev();", "", ""),
            (
                "v.iter().zip(v.iter().take_while(|a| true))\n.rev();",
                "",
                "",
            ),
            (
                "v.iter().skip(1).chain(v.iter().take_while(|a| true))\n.rev();",
                "",
                "",
            ),
            (
                "v.iter().take(1).flat_map(|a| v.iter().take_while(|a| true))\n.rev();",
                "",
                "",
            ),
            ("\"a\".chars().enumerate()\n.rev();", "", ""),
            ("\"a\".char_indices().skip(1)\n.rev();", "", ""),
            ("\"a\".lines().take(1)\n.rev();", "", ""),
            ("\"a\".lines().zip(&v)\n.rev();", "", ""),
            ("v.iter().zip(\"a\".split_whitespace())\n.rev();", "", ""),
            ("\"a\".split('a').enumerate()\n.rev();", "", ""),
            ("\"a\".split(|a| true).enumerate()\n.rev();", "", ""),
            ("v.iter().filter(|a| true).enumerate()\n.rev();", "", ""),
            ("v.iter().filter_map(|a| Some(a)).skip(1)\n.rev();", "", ""),
            ("v.iter().chain(&v).take(1)\n.rev();", "", ""),
            ("v.iter().flat_map(|a| &v).zip(&v)\n.rev();", "", ""),
            (
                "v.iter().map(|a| &v).flatten().map(|a| a).enumerate()\n.rev();",
                "",
                "",
            ),
            ("for a in \"a\".chars().enumerate()\n.rev() {}", "", ""),
            (
                "v.iter().flat_map(|a| \"a\".chars().enumerate())\n.rev();",
                "",
                "",
            ),
            ("v.iter()\n.clone();", of_iterator, "clone"),
            ("v.iter()\n.map();", of_iterator, "map"),
            ("v.iter()\n.map::<u8, u8>(|a| *a);", of_iterator, "map"),
            ("v.iter()\n.next(1);", of_iterator, "next"),
            ("v.iter()\n.filter_map();", of_iterator, "filter_map"),
            ("v.iter()\n.by_ref(1);", of_iterator, "by_ref"),
            ("v.iter()\n.flatten(1);", of_iterator, "flatten"),
            ("v.iter()\n.flat_map();", of_iterator, "flat_map"),
            ("v.iter()\n.flatten();", "", ""),
            ("v.iter()\n.flat_map(|a| 1);", "", ""),
            (
                "v.iter()\n.flat_map(|a| HashMap::new());",
                "iterator over",
                "HashMap",
            ),
            (
                "v.iter()\n.flat_map(|a| HashSet::new());",
                "iterator over",
                "HashSet",
            ),
            (
                "v.iter()\n.flat_map(|a| w.first().ok_or(1));",
                "iterator over",
                "Result",
            ),
            ("v.iter()\n.flat_map(|a| &mut w);", "iterator over", "&mut"),
            (
                "let mut a = v.iter(); v.iter()\n.flat_map(|b| &mut a);",
                "iterator over",
                "&mut",
            ),
            (
                "let mut a = None; v.iter()\n.flat_map(|b| &mut a);",
                "iterator over",
                "&mut",
            ),
            (
                "let a = None; v.iter()\n.flat_map(|b| a.unwrap());",
                "argument without a known type of",
                "flat_map",
            ),
            (
                "let a = Vec::new(); a.iter()\n.flatten();",
                "argument without a known type of",
                "flatten",
            ),
            (
                "v.iter().map(|a| v.iter())\n.next();",
                "iterator inside",
                "Option",
            ),
            (
                "v.iter().map(|a| v.iter())\n.enumerate().count();",
                "iterator inside",
                "enumerate",
            ),
            (
                "v.iter().map(|a| v.iter())\n.zip(1..3).count();",
                "iterator inside",
                "zip",
            ),
            (
                "for a in\nv.iter().map(|a| v.iter()) {}",
                "iterator inside",
                "for",
            ),
            (
                "let a = |b: u8| v.iter();\na(1);",
                "iterator inside",
                "call",
            ),
            (
                "v.iter().map(|a| v.iter())\n.collect::<Vec<_>>();",
                "iterator inside",
                "Vec",
            ),
            ("v.iter()\n.inspect::<u8>(|a| {});", of_iterator, "inspect"),
            (
                "v.iter()\n.filter_map(|a| Some(v.iter()));",
                "iterator inside",
                "filter_map",
            ),
            (
                "v.iter()\n.map_while(|a| None);",
                "type argument of",
                "map_while",
            ),
            (
                "v.iter()\n.min_by_key(|a| None);",
                "type argument of",
                "None",
            ),
            (
                "v.iter()\n.min_by_key(|a| panic!());",
                "type argument of",
                "min_by_key",
            ),
            (
                "v.iter()\n.max_by_key(|a| panic!());",
                "type argument of",
                "max_by_key",
            ),
            ("v.iter().filter_map(\n|a| 1);", "", ""),
            ("v.iter().map_while(\n|a| true);", "", ""),
            ("v.iter().take_while(\n|a| 1);", "", ""),
            ("v.iter()\n.sum::<u8, u8>();", of_iterator, "sum"),
            ("v.iter()\n.count(1);", of_iterator, "count"),
            ("v.iter()\n.last(1);", of_iterator, "last"),
            ("v.iter()\n.nth();", of_iterator, "nth"),
            ("v.iter()\n.fold(1);", of_iterator, "fold"),
            ("v.iter()\n.for_each();", of_iterator, "for_each"),
            (
                "v.iter()\n.find_map::<u8>(|a| None);",
                of_iterator,
                "find_map",
            ),
            ("v.iter()\n.max(1);", of_iterator, "max"),
            ("v.iter()\n.min::<u8>();", of_iterator, "min"),
            ("v.iter()\n.max_by_key();", of_iterator, "max_by_key"),
            (
                "v.iter()\n.min_by_key::<u8>(|a| **a);",
                of_iterator,
                "min_by_key",
            ),
            ("v.iter()\n.max_by(|a, b| a.cmp(b));", of_iterator, "max_by"),
            ("v.iter().map(|a| *a > 1)\n.max();", ordering, "bool"),
            ("v.iter().enumerate()\n.min();", ordering, "(_, _)"),
            ("v.iter()\n.max_by_key(|a| Some(**a));", ordering, "Option"),
            ("v.iter()\n.min_by_key(|a| {});", ordering, "()"),
            ("v.iter()\n.min_by_key(|a| (**a, 1));", ordering, "(_, _)"),
            (
                "v.iter().map(|a| 1.5)\n.max();",
                "total ordering of",
                "float",
            ),
            (
                "v.iter()\n.min_by_key(|a| &0.5);",
                "total ordering of",
                "float",
            ),
            ("\"a\".chars()\n.rposition(|a| true);", "", ""),
            ("v.iter().filter(|a| true)\n.rposition(|a| true);", "", ""),
            ("v.iter().chain(&v)\n.rposition(|a| true);", "", ""),
            ("v.iter().flat_map(|a| &v)\n.rposition(|a| true);", "", ""),
            ("\"a\".split(\"a\")\n.next_back();", "", ""),
            ("\"a\".chars().enumerate()\n.next_back();", "", ""),
            ("v.iter().take_while(|a| true)\n.nth_back(1);", "", ""),
            (
                "v.iter().filter(|a| true).skip(1)\n.rfind(|a| true);",
                "",
                "",
            ),
            (
                "v.iter().skip_while(|a| true)\n.rfold(1, |a, b| a);",
                "",
                "",
            ),
            (
                "v.iter().map_while(|a| Some(a))\n.rposition(|a| true);",
                "",
                "",
            ),
            ("v.iter()\n.next_back(1);", of_iterator, "next_back"),
            ("v.iter()\n.nth_back();", of_iterator, "nth_back"),
            ("v.iter()\n.rfold(1);", of_iterator, "rfold"),
            ("v.iter()\n.rfind();", of_iterator, "rfind"),
            ("v.iter()\n.rposition();", of_iterator, "rposition"),
            ("v.iter()\n.rfind::<u8>(|a| true);", of_iterator, "rfind"),
            (
                "v.iter()\n.rfold(v.iter(), |a, b| a);",
                "iterator inside",
                "rfold",
            ),
            (
                "v.iter()\n.try_fold(1, |a, b| Some(a));",
                of_iterator,
                "try_fold",
            ),
            (
                "v.iter()\n.fold(v.iter(), |a, b| a);",
                "iterator inside",
                "fold",
            ),
            (
                "v.iter()\n.fold(&mut w, |a, b| a);",
                "mutable reference inside",
                "fold",
            ),
            (
                "v.iter().map(|a| v.iter())\n.last();",
                "iterator inside",
                "Option",
            ),
            (
                "v.iter().map(|a| v.iter())\n.find(|a| true);",
                "iterator inside",
                "Option",
            ),
            (
                "v.iter()\n.find_map(|a| Some(v.iter()));",
                "iterator inside",
                "Option",
            ),
            ("v.iter()\n.collect::<u8, u8>();", of_iterator, "collect"),
            ("v.iter()\n.enumerate(1);", of_iterator, "enumerate"),
            ("v.iter()\n.skip();", of_iterator, "skip"),
            ("v.iter()\n.step_by();", of_iterator, "step_by"),
            ("v.iter()\n.step_by::<u8>(1);", of_iterator, "step_by"),
            ("v.iter().step_by(\n1u8);", "", ""),
            ("v.iter().filter(|a| true).step_by(1)\n.rev();", "", ""),
            ("v.iter()\n.chain::<u8>(1);", of_iterator, "chain"),
            ("v.iter()\n.zip();", of_iterator, "zip"),
            (
                "v.iter().chain(\nHashMap::new());",
                "iterator over",
                "HashMap",
            ),
            ("v.iter().chain(\nv.first());", "iterator over", "Option"),
            (
                "v.iter().chain(\nw.pop().ok_or(1));",
                "iterator over",
                "Result",
            ),
            (
                "let a = None; v.iter().chain(\na.unwrap());",
                "argument without a known type of",
                "chain",
            ),
            (
                "let mut a = String::new(); a.extend(\nSome('a'));",
                "iterator over",
                "Option",
            ),
            ("v\n.len::<u8>();", "type arguments of the method", "len"),
            ("let a: f64 = v.iter()\n.sum();", "", ""),
            ("let a: u8 = v.iter().map(|a| 1.0)\n.product();", "", ""),
            ("let a: f64 = v.iter().map(|a| 1.0)\n.collect();", "", ""),
            (
                "let a: Box<Vec<u8>> = v.into_iter()\n.collect();",
                "collect into",
                "Box",
            ),
            (
                "let a: () = v.iter().map(|a| ())\n.collect();",
                "collect into",
                "()",
            ),
            ("let a = v.iter()\n.sum();", "type argument of", "sum"),
            (
                "let a = v.iter().map(|a| Some(*a))\n.sum::<Option<_>>();",
                "type argument of",
                "_",
            ),
            (
                "let a = v.iter()\n.collect();",
                "type argument of",
                "collect",
            ),
            ("let a =\nSome(v.iter());", "iterator inside", "Some"),
            ("let a =\nvec![v.iter()];", "iterator inside", "Vec"),
            ("let a =\nv.iter() == v.iter();", "equality of", "Iterator"),
            ("let a =\nv.iter() < v.iter();", "", ""),
            ("let a = v.iter();\n!a;", "", ""),
            ("let a = v.iter(); a\n.b;", "field of an iterator", "b"),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn f(mut v: Vec<u8>, mut w: Vec<u8>) {{ {body} }}"
            );
            let name = name.to_string();
            let reason = match construct {
                "" => Reason::Types,
                construct => Reason::Meaning { construct, name },
            };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 2, reason }), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_elements_that_change_then_returns_what_is_refused_with_its_line() {
        let cases = [
            (
                "v.iter_mut().filter(|x| {\nlet q = Some(x); true }).count();",
                "mutable reference inside",
                "Some",
            ),
            (
                "v.iter_mut().filter(|x| {\nlet q = vec![x]; true }).count();",
                "mutable reference inside",
                "Vec",
            ),
            (
                "v.iter_mut().filter(|x| {\nlet q = (x, 1); true }).count();",
                "mutable reference inside",
                "(..)",
            ),
            (
                "v.iter_mut().filter(|ref x| {\nlet q = Some(x); true }).count();",
                "mutable reference inside",
                "Some",
            ),
            (
                "v.iter_mut().filter(|x| { let a = vec![1];\na.iter().map(|_| x).enumerate().count() > 0 }).count();",
                "mutable reference inside",
                "enumerate",
            ),
            (
                "v.iter_mut().filter(|x| { let a = vec![1];\na.iter().map(|_| x).zip(1..).count() > 0 }).count();",
                "mutable reference inside",
                "zip",
            ),
            (
                "v.iter_mut().filter(|x| { let c = |y:\n&_| true; c(x) }).count();",
                "mutable reference inside",
                "&",
            ),
            (
                "v.iter_mut().filter(|x| {\nlet q = &*x; true }).count();",
                "operator on a reference",
                "&",
            ),
            (
                "v.iter_mut().filter(|x| {\nlet q = vec![x, &5]; true }).count();",
                "shared reference beside one to",
                "&mut",
            ),
            (
                "v.iter_mut().filter(|x| {\nlet q = vec![&5, x]; true }).count();",
                "shared reference beside one to",
                "&mut",
            ),
            (
                "let c = |x:\n&_| true; v.iter_mut().filter(c).count();",
                "mutable reference inside",
                "&",
            ),
            (
                "v.iter_mut()\n.filter_map(|x| Some(x)).count();",
                "mutable reference inside",
                "filter_map",
            ),
            (
                "v.iter_mut()\n.collect::<Vec<_>>();",
                "mutable reference inside",
                "Vec",
            ),
            (
                "let a:\nVec<(usize, &mut i32)> = v.iter_mut().enumerate().collect();",
                "mutable reference inside",
                "(_, _)",
            ),
            (
                "let mut a =\nVec::new(); for x in &mut v { a.push(x); }",
                "mutable reference inside",
                "Vec",
            ),
            (
                "for p in v.iter_mut().enumerate() {\nlet q = Some(p); }",
                "mutable reference inside",
                "Some",
            ),
            (
                "for (i, x) in v.iter_mut().enumerate() {\nlet q = (i, x); }",
                "mutable reference inside",
                "(..)",
            ),
            ("g.iter_mut()\n.flatten().count();", "iterator over", "&mut"),
            (
                "g.iter_mut()\n.flat_map(|a| a).count();",
                "iterator over",
                "&mut",
            ),
            (
                "let mut c = HashMap::new(); c.insert(1, vec![1]); for x in\nif v.is_empty() { c.get_mut(&1).unwrap() } else { &mut v } {}",
                "reference to a value of a HashMap that is returned, stored or the value of a branch",
                "&mut",
            ),
            (
                "let mut c = HashMap::new(); c.insert(1, 0..5); for x in\nc.get_mut(&1).unwrap() {}",
                "reference to a value of a HashMap that is returned, stored or the value of a branch",
                "&mut",
            ),
            (
                "for\nx in &mut m { *x.1 += 1; }",
                "reference to a value of a HashMap that is returned, stored or the value of a branch",
                "&mut",
            ),
            (
                "\nvec![v.iter_mut().next()];",
                "mutable reference inside",
                "Vec",
            ),
            (
                "\nvec![v.iter_mut().next().ok_or(1)];",
                "mutable reference inside",
                "Vec",
            ),
            (
                "\n(v.iter_mut().next(), 1);",
                "mutable reference inside",
                "(..)",
            ),
            (
                "let a = v.iter_mut().next(); let b =\n&a;",
                "mutable reference inside",
                "&",
            ),
            (
                "let a:\nOption<&mut i32> = v.iter_mut().next();",
                "mutable reference inside",
                "Option",
            ),
            (
                "let mut a =\nNone; a = v.iter_mut().next();",
                "mutable reference inside",
                "None",
            ),
            (
                "let mut a = v.iter_mut().next(); if let Some(b) = m.get_mut(&1) { a =\nSome(b); }",
                "reference to a value of a HashMap that is returned, stored or the value of a branch",
                "&mut",
            ),
            (
                "let mut a = v.iter_mut().next().ok_or(1); if let Some(b) = m.get_mut(&1) { a =\nOk(b); }",
                "reference to a value of a HashMap that is returned, stored or the value of a branch",
                "&mut",
            ),
            (
                "let a = m.get_mut(&1).unwrap(); v.iter_mut().next()\n.unwrap_or(a);",
                "reference to a value of a HashMap that is returned, stored or the value of a branch",
                "&mut",
            ),
            (
                "let a = m.get_mut(&1).unwrap(); v.iter_mut().next().ok_or(1)\n.unwrap_or(a);",
                "reference to a value of a HashMap that is returned, stored or the value of a branch",
                "&mut",
            ),
            (
                "let a = v.iter_mut().next();\nprintln!(\"{a:?}\");",
                "Debug text of",
                "&mut",
            ),
            ("\nv.iter_mut().max() == None;", "equality of", "&mut"),
            ("for x in\n&mut o {}", "loop over", "Option"),
            ("for x in\n&mut e {}", "loop over", "Result"),
            (
                "for p in v.iter_mut().enumerate() {\nprintln!(\"{p:?}\"); }",
                "Debug text of",
                "&mut",
            ),
            (
                "for p in v.iter_mut().zip(1..) { for q in g[0].iter_mut().zip(1..) {\np < q; } }",
                "ordering of",
                "&mut",
            ),
            (
                "for p in v.iter_mut().enumerate() { for q in g[0].iter_mut().enumerate() {\np == q; } }",
                "equality of",
                "&mut",
            ),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "use std::collections::HashMap;
                fn f(mut v: Vec<i32>, mut g: Vec<Vec<i32>>, mut m: HashMap<i32, i32>, mut o: Option<i32>, mut e: Result<i32, i32>) {{ {body} }}"
            );
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 3, reason }), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_type_parameter_of_any_name_then_returns_it_with_the_line_of_the_call() {
        for name in ["T", "zip", "call", "map", "enumerate", "Iterator", "Option"] {
            let cases = [
                (
                    "for (x, y) in v.iter_mut().zip(&mut w) {\ng(x, y); }",
                    "mutable reference inside",
                ),
                (
                    "for (x, y) in v.iter_mut().enumerate().zip(w.iter_mut().enumerate()) {\ng(x, y); }",
                    "mutable reference inside",
                ),
                ("\ng(v.iter(), v.iter());", "iterator inside"),
                ("let c = || 1;\ng(c, c);", "closure inside"),
            ];
            for (body, construct) in cases {
                let source = format!(
                    "fn g<{name}>(a: {name}, b: {name}) {{}} fn f(mut v: Vec<u8>, mut w: Vec<u8>) {{ {body} }}"
                );
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                let found = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(found.err(), Some(Error { line: 2, reason }), "{source}");
            }
        }
    }

    #[test]
    fn when_resolve_with_collect_into_a_map_or_set_then_returns_the_type_of_its_entries() {
        let cases = [
            ("v.iter().copied().collect::<HashSet<_>>()", "HashSet<u8>"),
            ("v.iter().collect()", "HashSet<&'a u8>"),
            ("t.iter().copied().collect()", "HashSet<&'a str>"),
            (
                "t.iter().map(|x| *x).collect::<HashSet<_>>()",
                "HashSet<&'a str>",
            ),
            ("vec![1, 2].into_iter().collect()", "HashSet<u64>"),
            ("v.iter().map(|x| (x, 1)).collect()", "HashMap<&'a u8, u64>"),
            (
                "v.iter().map(|x| (*x, Vec::new())).collect::<HashMap<_, _>>()",
                "HashMap<u8, Vec<char>>",
            ),
            (
                "v.iter().copied().zip(t.iter().copied()).collect()",
                "HashMap<u8, &'a str>",
            ),
            (
                "v.iter().map(|x| Some((*x, true))).collect()",
                "Option<HashMap<u8, bool>>",
            ),
            (
                "v.iter().map(|x| if *x > 1 { Ok(*x) } else { Err(\"a\") }).collect::<Result<HashSet<_>, _>>()",
                "Result<HashSet<u8>, &'a str>",
            ),
            (
                "{ let c = v.iter().map(|x| (1, *x)).collect(); r(&c); c }",
                "HashMap<u64, u8>",
            ),
        ];
        for (value, ty) in cases {
            for (written, is_resolved) in [(ty, true), ("Vec<HashSet<i8>>", false)] {
                let source = format!(
                    "use std::collections::{{HashMap, HashSet}}; fn r(m: &HashMap<u64, u8>) {{}}
                    fn f<'a>(v: &'a [u8], t: &'a [&'a str]) -> {written} {{ {value} }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into());
                assert_eq!(
                    program.is_ok(),
                    is_resolved,
                    "{value} as {written}: {program:?}"
                );
            }
        }
    }

    #[test]
    fn when_resolve_with_collect_into_a_map_or_set_then_returns_its_line_for_what_rust_refuses() {
        let key = "key of a HashMap or HashSet";
        let cases = [
            ("v.iter()\n.collect::<HashMap<_, _>>().len();", "", ""),
            (
                "v.iter().map(|x| (x, 1, 2))\n.collect::<HashMap<_, _>>().len();",
                "",
                "",
            ),
            ("let a: HashSet<u8> = v.iter()\n.collect();", "", ""),
            (
                "let a: HashMap<u8, u8> = v.iter().map(|x| (*x, true))\n.collect();",
                "",
                "",
            ),
            (
                "v.iter().map(|x| vec![x])\n.collect::<HashSet<_>>().len();",
                key,
                "Vec",
            ),
            (
                "v.iter().map(|x| (vec![x], 1))\n.collect::<HashMap<_, _>>().len();",
                key,
                "Vec",
            ),
        ];
        for (body, construct, name) in cases {
            let source =
                format!("use std::collections::{{HashMap, HashSet}}; fn f(v: &[u8]) {{ {body} }}");
            let name = name.to_string();
            let reason = match construct {
                "" => Reason::Types,
                construct => Reason::Meaning { construct, name },
            };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line: 2, reason }), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_collect_into_a_map_or_set_then_returns_error_if_rust_asks_a_chain_at_once_otherwise()
     {
        let twice = "zip or map_while that is asked at its end twice by";
        let zipped = "v.iter().filter_map(o).zip(v).flat_map(p).skip(1)";
        let paired = "v.iter().filter_map(o).zip(v).flat_map(p).skip(1).map(|x| (x, 1))";
        let owned = "w.into_iter().map(|x| (x, 1)).skip(1)";
        let endless = "(1u8..).map(|x| (x, 1))";
        let unending = "range without an end before";
        let cases = [
            (zipped, "HashSet<_>", Some(twice)),
            (paired, "HashMap<_, _>", Some(twice)),
            (zipped, "Vec<_>", None),
            (owned, "HashSet<_>", None),
            (owned, "HashMap<_, _>", None),
            (endless, "HashSet<_>", Some(unending)),
            (endless, "HashMap<_, _>", Some(unending)),
            (
                "v.iter().map(|x| Some((x, 1)))",
                "Option<HashMap<_, _>>",
                None,
            ),
        ];
        for (chain, into, refused) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn o(x: &u8) -> Option<u8> {{ None }} fn p(x: (u8, &u8)) -> Vec<u8> {{ vec![] }}
                fn f(v: &[u8], w: Vec<u8>) {{ let a = {chain}.collect::<{into}>(); }}"
            );
            let expected = refused.map(|construct| {
                let name = "collect".to_string();
                let reason = Reason::Meaning { construct, name };
                Error { line: 2, reason }
            });
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), expected, "{chain} into {into}");
        }
    }

    #[test]
    fn when_resolve_with_what_rust_runs_for_some_consumers_only_then_returns_error_with_its_line() {
        let on_the_left = "closure on the left side of a zip over";
        let clone_on_the_left = "clone on the left side of a zip over";
        let borrowed = "borrowed iterator on the left side of";
        let on_the_right = "closure before a skip or step_by on the right side of a zip over";
        let before_skip = "closure before a skip that precedes";
        let cases = [
            ("a.iter().map(|x| x)\n.zip(v)", on_the_left, "into_iter"),
            (
                "a.iter().map(|x| x)\n.zip(v.into_iter().skip(1))",
                on_the_left,
                "into_iter",
            ),
            (
                "a.iter().map(|x| x)\n.zip(a.iter().chain(a))",
                on_the_left,
                "chain",
            ),
            (
                "a.iter().map(|x| x)\n.zip(a.iter().take(1))",
                on_the_left,
                "take",
            ),
            ("a.iter().map(|x| x)\n.zip(&mut i)", on_the_left, "&mut"),
            (
                "a.iter().map(|x| x)\n.zip(a.iter().rev())",
                on_the_left,
                "rev",
            ),
            ("a.iter().map(|x| x)\n.zip(r)", on_the_left, "&mut"),
            (
                "v.into_iter().map(|x| x)\n.zip(a)",
                on_the_left,
                "into_iter",
            ),
            (
                "v.into_iter().map(|x| x).skip(1)\n.zip(a)",
                on_the_left,
                "into_iter",
            ),
            (
                "a.iter().map(|x| x).enumerate()\n.zip(v)",
                on_the_left,
                "into_iter",
            ),
            (
                "a.iter().map(|x| x).copied()\n.zip(v)",
                on_the_left,
                "into_iter",
            ),
            ("a.iter().map(|x| x).take(1)\n.zip(v)", on_the_left, "take"),
            (
                "a.iter().zip(a.iter().map(|x| x))\n.zip(v)",
                on_the_left,
                "into_iter",
            ),
            (
                "a.iter().chain(a.iter().map(|x| x))\n.zip(v)",
                on_the_left,
                "chain",
            ),
            (
                "l.iter().map(|x| x).cloned()\n.zip(v)",
                on_the_left,
                "into_iter",
            ),
            (
                "l.iter().cloned().map(|x| x)\n.zip(v)",
                on_the_left,
                "into_iter",
            ),
            ("l.iter().cloned()\n.zip(v)", clone_on_the_left, "into_iter"),
            ("h.iter().cloned()\n.zip(v)", clone_on_the_left, "into_iter"),
            ("o.iter().cloned()\n.zip(v)", clone_on_the_left, "into_iter"),
            ("t.iter().cloned()\n.zip(v)", clone_on_the_left, "into_iter"),
            (
                "l.iter().cloned().zip(q.iter().cloned())\n.zip(v)",
                clone_on_the_left,
                "into_iter",
            ),
            (
                "q.iter().cloned().zip(l.iter().cloned())\n.zip(v)",
                clone_on_the_left,
                "into_iter",
            ),
            ("(&mut i)\n.zip(a)", borrowed, "zip"),
            ("(&mut i).take(1)\n.zip(a)", borrowed, "zip"),
            ("r.enumerate()\n.zip(a)", borrowed, "zip"),
            ("a.iter().chain(&mut i)\n.zip(a)", borrowed, "zip"),
            ("a.iter().zip(&mut i)\n.zip(a)", borrowed, "zip"),
            (
                "a.iter()\n.zip(v.into_iter().map(|x| x).skip(1))",
                on_the_right,
                "into_iter",
            ),
            (
                "a.iter().take(1)\n.zip(a.iter().map(|x| x).skip(1).skip(1))",
                on_the_right,
                "take",
            ),
            (
                "a.iter().take(1)\n.zip(a.iter().zip(a.iter().map(|x| x).skip(1)))",
                on_the_right,
                "take",
            ),
            (
                "a.iter().take(1)\n.zip(a.iter().map(|x| x).step_by(2))",
                on_the_right,
                "take",
            ),
            (
                "a.iter().step_by(2)\n.zip(a.iter().map(|x| x).step_by(2))",
                on_the_right,
                "step_by",
            ),
            (
                "a.iter().take(1)\n.zip(a.iter().map(|x| x).step_by(2).rev())",
                on_the_right,
                "rev",
            ),
            (
                "a.iter().map(|x| x)\n.zip(a.iter().step_by(2))",
                on_the_left,
                "step_by",
            ),
            (
                "a.iter().map(|x| x)\n.zip(a.iter().step_by(2).chain(a))",
                on_the_left,
                "chain",
            ),
            (
                "a.iter()\n.zip(a.iter().map(|x| x).skip(1).chain(a))",
                on_the_right,
                "chain",
            ),
            (
                "a.iter()\n.zip(v.into_iter().zip(a.iter().map(|x| x)).rev())",
                on_the_right,
                "rev",
            ),
            (
                "a.iter()\n.zip(a.iter().map(|x| x).skip(1).rev().rev())",
                on_the_right,
                "rev",
            ),
            (
                "a.iter().zip(l.iter().cloned().skip(1))\n.rev()",
                "clone before a skip or zip inside a zip before",
                "rev",
            ),
            (
                "a.iter().zip(l.iter().cloned()).zip(a)\n.rev()",
                "clone before a skip or zip inside a zip before",
                "rev",
            ),
            (
                "a.iter().take(1)\n.zip(l.iter().cloned().skip(1))",
                "clone before a skip or step_by on the right side of a zip over",
                "take",
            ),
            ("a.iter().map(|x| x).skip(1)\n.take(1)", before_skip, "take"),
            (
                "a.iter().map(|x| x).skip(1).enumerate()\n.take(1)",
                before_skip,
                "take",
            ),
            (
                "a.iter().zip(a.iter().map(|x| x).skip(1))\n.take(1)",
                before_skip,
                "take",
            ),
            (
                "l.iter().cloned().skip(1)\n.take(1)",
                "clone before a skip that precedes",
                "take",
            ),
            (
                "v.into_iter().map(|x| x).skip(1)\n.collect::<Vec<_>>()",
                before_skip,
                "collect",
            ),
            (
                "v.into_iter().zip(a.iter().map(|x| x)).skip(1)\n.collect::<Vec<_>>()",
                before_skip,
                "collect",
            ),
        ];
        for (body, construct, name) in cases {
            let source = format!(
                "
                struct Loud(u8);
                impl Clone for Loud {{ fn clone(&self) -> Loud {{ println!(); Loud(self.0) }} }}
                #[derive(Clone)]
                struct Quiet {{ inside: Vec<Quiet>, name: String }}
                #[derive(Clone)]
                struct Holder {{ inside: Vec<Holder>, loud: Option<Loud> }}
                #[derive(Clone)]
                struct Around<T>(T);
                fn f<T: Clone>(
                    a: &[u8], v: Vec<u8>, s: &str, l: &[Loud], h: &[Holder], q: &[Quiet],
                    o: &[Around<Around<Loud>>], p: &[Around<u8>], k: &[&Loud], t: &[T],
                ) {{
                    let mut i = a.iter();
                    let mut j = a.iter();
                    let r = &mut j;
                    let mut c = s.chars();
                    {body};
                }}"
            );
            let line = source.lines().count() - 1;
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), Some(Error { line, reason }), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_what_rust_runs_for_every_consumer_alike_then_returns_program() {
        let cases = [
            "a.iter().map(|x| x).zip(a)",
            "a.iter().zip(q.iter().cloned().skip(1)).rev()",
            "a.iter().map(|x| x).zip(v.into_iter().step_by(2))",
            "a.iter().map(|x| x).zip(a.iter().step_by(2).step_by(2))",
            "a.iter().map(|x| x).zip(a.iter().step_by(2).skip(1))",
            "a.iter().map(|x| x).zip(a.iter().take(2).step_by(2))",
            "a.iter().map(|x| x).zip(s.chars().step_by(2))",
            "v.into_iter().map(|x| x).step_by(2).zip(s.chars())",
            "v.into_iter().map(|x| x).step_by(2).collect::<Vec<_>>()",
            "a.iter().map(|x| x).step_by(2).take(1)",
            "s.chars().zip(a.iter().map(|x| x).step_by(2))",
            "a.iter().zip(l.iter().cloned()).rev()",
            "a.iter().zip(a.iter().map(|x| x).zip(a).rev())",
            "a.iter().zip(v.into_iter().map(|x| x).skip(1).rev())",
            "a.iter().map(|x| x).enumerate().skip(1).zip(s.bytes().map(|x| x).skip(1))",
            "l.iter().cloned().zip(l)",
            "a.iter().map(|x| x).zip(s.chars())",
            "a.iter().map(|x| x).zip(s.char_indices())",
            "a.iter().map(|x| x).zip(s.lines())",
            "a.iter().map(|x| x).zip(s.split_whitespace())",
            "a.iter().map(|x| x).zip(s.split(','))",
            "a.iter().map(|x| x).zip(s.split(|x| x == ','))",
            "a.iter().map(|x| x).zip(a.iter().filter(|x| **x > 1))",
            "a.iter().map(|x| x).zip(std::env::args())",
            "a.iter().map(|x| x).zip(s.chars().rev())",
            "v.into_iter().map(|x| x).zip(s.chars())",
            "s.chars().map(|x| x).zip(v)",
            "(&mut c).zip(v)",
            "a.iter().map(|x| x).chain(a).skip(1).zip(v)",
            "a.iter().map(|x| x).take(1).skip(1).zip(v)",
            "(&mut i).map(|x| x).skip(1).zip(v)",
            "a.iter().zip(v.into_iter().map(|x| x))",
            "a.iter().take(1).zip(a.iter().skip(1).map(|x| x))",
            "a.iter().skip(1).map(|x| x).take(1)",
            "a.iter().map(|x| x).take(1).skip(1)",
            "a.iter().map(|x| x).skip(1).chain(a).take(1)",
            "v.into_iter().map(|x| x).skip(1).take(1)",
            "v.into_iter().map(|x| x).skip(1).sum::<u8>()",
            "v.into_iter().skip(1).map(|x| x).collect::<Vec<_>>()",
            "a.iter().map(|x| x).skip(1).collect::<Vec<_>>()",
            "a.iter().cloned().zip(v)",
            "p.iter().cloned().zip(v)",
            "q.iter().cloned().zip(p.iter().cloned()).zip(v)",
            "q.iter().cloned().skip(1).take(1)",
            "k.iter().cloned().zip(v)",
            "v.into_iter().map(|x| Some(x)).skip(1).collect::<Option<Vec<_>>>()",
            "v.into_iter().zip(a.iter().map(|x| x)).skip(1).map(|x| Ok(x)).collect::<Result<Vec<_>, u8>>()",
        ];
        for body in cases {
            let source = format!(
                "
                struct Loud(u8);
                impl Clone for Loud {{ fn clone(&self) -> Loud {{ println!(); Loud(self.0) }} }}
                #[derive(Clone)]
                struct Quiet {{ inside: Vec<Quiet>, name: String }}
                #[derive(Clone)]
                struct Holder {{ inside: Vec<Holder>, loud: Option<Loud> }}
                #[derive(Clone)]
                struct Around<T>(T);
                fn f<T: Clone>(
                    a: &[u8], v: Vec<u8>, s: &str, l: &[Loud], h: &[Holder], q: &[Quiet],
                    o: &[Around<Around<Loud>>], p: &[Around<u8>], k: &[&Loud], t: &[T],
                ) {{
                    let mut i = a.iter();
                    let mut j = a.iter();
                    let r = &mut j;
                    let mut c = s.chars();
                    {body};
                }}"
            );
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found.err(), None, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_items_of_another_type_then_returns_error_with_its_line() {
        let cases = [
            "v.into_iter()\n.copied();",
            "v.into_iter()\n.cloned();",
            "v.iter().map(\n1);",
            "v.iter().filter(|a|\n1);",
            "let a: u16 = v.iter()\n.sum();",
            "let a: u8 =\nv.iter().map(|a| 1).sum::<u64>();",
            "let a: u8 =\nv.iter().count();",
            "let a: u8 =\nv.iter().last();",
            "v.iter().nth(\n1u8);",
            "v.iter().any(|a|\n1);",
            "v.iter().find(\n|a| 1);",
            "v.iter().position(\n|a| 1);",
            "v.iter().find_map(\n|a| true);",
            "v.iter().for_each(\n|a| 1);",
            "v.iter().fold(1u8,\n|a, b| true);",
            "let a: bool = v.iter().fold(\n1, |a, b| a);",
            "let a: u8 =\nv.iter().for_each(|a| {});",
            "let a: bool = v.iter()\n.sum();",
            "w.iter()\n.sum::<u8>();",
            "v.iter().skip(\n1u8);",
            "v.iter().take(\ntrue);",
            "v.iter().chain(\nv);",
            "v.iter().chain(\n&w);",
            "v.iter().chain(\n1);",
            "v.iter().zip(\n1);",
            "let a = vec![&v]; v.iter().chain(\na.iter().next().unwrap());",
            "let a: Vec<u8> = v.iter()\n.collect();",
            "let a: Vec<u8> = v.iter().map(|a| true)\n.collect();",
            "let a: bool = v.iter()\n.collect();",
            "let a: Option<bool> = v.iter().map(|a| Some(true))\n.collect();",
            "let a: String = v.iter()\n.collect();",
            "let a: String = vec![\"a\".to_string()].iter()\n.collect();",
            "let a: String = vec![\"a\"].iter()\n.collect();",
            "let a: Option<String> = v.iter().map(|a| Some(true))\n.collect();",
            "let mut a = String::new(); a.extend(\nv.iter());",
            "let c = vec![&'a']; let a = c.iter()\n.collect::<String>();",
            "let a: Option<()> = v.iter().map(|a| Some(*a))\n.collect();",
            "let a: Option<Vec<u8>> = v.iter()\n.collect();",
            "let a: Option<Vec<u8>> = v.iter().map(|a| Some(true))\n.collect();",
            "let a: Option<Vec<u8>> = v.iter().map(|a| Ok(*a))\n.collect();",
            "let a: Result<Vec<u8>, u8> = v.iter().map(|a| Some(*a))\n.collect();",
            "let a: Result<Vec<u8>, bool> = v.iter().map(|a| Err(*a))\n.collect();",
            "let a: Option<Vec<u8>> = vec![Some(1)].iter()\n.collect();",
            "let a: Option<u8> = v.iter()\n.sum();",
            "let a: Option<u8> = vec![Some(1)].iter()\n.sum();",
            "let a: Result<u8, bool> = v.iter().map(|a| Err(*a))\n.product();",
            "let a: Result<String, u8> = v.iter().map(|a| Ok(*a))\n.product();",
        ];
        for body in cases {
            let source = format!("fn f(v: Vec<u8>, w: Vec<&u8>) {{ {body} }}");
            let (line, reason) = (2, Reason::Types);
            let found = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(found, Err(Error { line, reason }), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_cloned_value_without_clone_then_returns_error_with_its_line() {
        let source = "struct S {} fn f(v: Vec<S>) { v.iter()\n.cloned(); }";
        let construct = "clone of";
        let name = "S".to_string();
        let reason = Reason::Meaning { construct, name };
        let found = resolve(&parse(0, source).unwrap().items.into());
        assert_eq!(found, Err(Error { line: 2, reason }));
    }

    #[test]
    fn when_resolve_with_item_named_iterator_then_returns_error_only_beside_iterators() {
        let construct = "second item named in Go";
        let name = "Iterator".to_string();
        let clash = Reason::Meaning { construct, name };
        let cases = [
            ("v.iter().next();", Some(clash)),
            ("for a in v.iter() {}", None),
            ("v.len();", None),
        ];
        for (body, expected) in cases {
            let source = format!("fn f(v: Vec<u8>) {{ {body} }}\nstruct Iterator {{}}");
            let found = resolve(&parse(0, &source).unwrap().items.into());
            let found = found.err().map(|error| (error.line, error.reason));
            assert_eq!(found, expected.map(|reason| (2, reason)), "{body}");
        }
    }
}
