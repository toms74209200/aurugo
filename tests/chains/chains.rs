use std::cell::RefCell;
use std::fmt::Display;
use std::iter::Peekable;
use std::rc::Rc;

use crate::helpers::{
    Iterate, Next, chain_iter, enumerate_iter, filter_iter, filter_map_iter, flatten_iter,
    fuse_iter, inspect_iter, iter_from, iter_inclusive, iter_option, iter_range, iter_slice,
    map_iter, map_while_iter, rev_iter, skip_iter, skip_while_iter, step_by_iter, take_iter,
    take_while_iter, zip_indexed, zip_iter,
};
use crate::library::{Element, Std, Variable};
use crate::world::{COUNTS, Count, Place, Value, World, list_in, option_in, paired};

pub const OF_STEP: Place = 10;

#[derive(Clone)]
pub struct Lent<V> {
    pub world: Rc<World>,
    pub variable: V,
}

pub trait Side {
    fn world(&self) -> &Rc<World>;
}

impl Side for Rc<World> {
    fn world(&self) -> &Rc<World> {
        self
    }
}

impl<V> Side for Lent<V> {
    fn world(&self) -> &Rc<World> {
        &self.world
    }
}

#[derive(Clone)]
pub struct Go<S>(Rc<Node<S>>);

type Start<S> = Rc<dyn Fn(&S) -> Next>;

enum Node<S> {
    Start(&'static str, Start<S>),
    Stepped(Go<S>, GoStep),
    Fused(Go<S>),
}

type Helpers = &'static [&'static str];

struct GoStep {
    helper: &'static str,
    within: Helpers,
    over: Over,
    then: Helpers,
}

type OverOne = Rc<dyn Fn(Next, &Rc<World>) -> Next>;
type OverStd = Box<dyn Fn(Std, &Rc<World>) -> Std>;
type OverBoth = fn(Next, Next) -> Next;

enum Over {
    Alone(OverOne),
    Before(Go<Rc<World>>, OverBoth),
    After(Go<Rc<World>>, OverBoth),
    EachValue(Place, Go<Rc<World>>),
}

#[derive(Debug)]
pub struct Drift {
    pub modelled: &'static str,
    pub written: Option<&'static str>,
}

pub type Written = Peekable<std::vec::IntoIter<&'static str>>;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Wrapping {
    Plain,
    Fused,
}

impl Wrapping {
    fn before(helper: &'static str, written: &mut Written) -> Result<Self, Drift> {
        let fused = written.next_if_eq(&"fuseIter");
        all_written(&[helper], written)?;
        Ok(fused.map_or(Wrapping::Plain, |_| Wrapping::Fused))
    }

    fn around<S>(self, go: Go<S>) -> Go<S> {
        match self {
            Wrapping::Plain => go,
            Wrapping::Fused => Go(Rc::new(Node::Fused(go))),
        }
    }
}

pub fn all_written(modelled: &[&'static str], written: &mut Written) -> Result<(), Drift> {
    modelled.iter().try_for_each(|modelled| {
        let written = written.next();
        match written {
            Some(helper) if helper == *modelled => Ok(()),
            Some(_) | None => Err(Drift { modelled, written }),
        }
    })
}

impl GoStep {
    fn new(helper: &'static str, over: Over) -> Self {
        GoStep {
            helper,
            within: &[],
            over,
            then: &[],
        }
    }

    fn alone(helper: &'static str, over: impl Fn(Next, &Rc<World>) -> Next + 'static) -> Self {
        GoStep::new(helper, Over::Alone(Rc::new(over)))
    }
}

impl<S: Side> Go<S> {
    pub fn as_written(&self, written: &mut Written) -> Result<Self, Drift> {
        match &*self.0 {
            Node::Start(helper, start) => {
                let wrapping = Wrapping::before(helper, written)?;
                let start = Node::Start(helper, Rc::clone(start));
                Ok(wrapping.around(Go(Rc::new(start))))
            }
            Node::Stepped(source, step)
                if step.helper == "stepByIter"
                    && matches!(*source.0, Node::Start("iterInclusive", _)) =>
            {
                let wrapping = Wrapping::before("iterInclusiveBy", written)?;
                Ok(wrapping.around(Go(Rc::clone(&self.0))))
            }
            Node::Stepped(source, step) => {
                let GoStep {
                    helper,
                    within,
                    ref over,
                    then,
                } = *step;
                let wrapping = Wrapping::before(helper, written)?;
                let of_source = within
                    .iter()
                    .try_fold(Wrapping::Plain, |wrapping, helper| {
                        Ok(wrapping.max(Wrapping::before(helper, written)?))
                    })?;
                let (source, over) = match over {
                    Over::Alone(over) => {
                        (source.as_written(written)?, Over::Alone(Rc::clone(over)))
                    }
                    Over::Before(second, over) => (
                        source.as_written(written)?,
                        Over::Before(second.as_written(written)?, *over),
                    ),
                    Over::After(first, over) => {
                        let first = first.as_written(written)?;
                        (source.as_written(written)?, Over::After(first, *over))
                    }
                    Over::EachValue(place, inner) => (
                        source.as_written(written)?,
                        Over::EachValue(*place, inner.as_written(written)?),
                    ),
                };
                all_written(then, written)?;
                let step = GoStep {
                    helper,
                    within,
                    over,
                    then,
                };
                let stepped = Node::Stepped(of_source.around(source), step);
                Ok(wrapping.around(Go(Rc::new(stepped))))
            }
            Node::Fused(source) => {
                all_written(&["fuseIter"], written)?;
                Ok(Wrapping::Fused.around(source.as_written(written)?))
            }
        }
    }

    pub fn start(&self, side: &S) -> Next {
        match &*self.0 {
            Node::Start(_, start) => start(side),
            Node::Fused(source) => fuse_iter(source.start(side)),
            Node::Stepped(source, step) => match &step.over {
                Over::Alone(over) => over(source.start(side), side.world()),
                Over::Before(second, over) => {
                    let first = source.start(side);
                    over(first, second.start(side.world()))
                }
                Over::After(first, over) => {
                    let first = first.start(side.world());
                    over(first, source.start(side))
                }
                Over::EachValue(place, inner) => {
                    let (world, inner) = (Rc::clone(side.world()), inner.clone());
                    let look = world.showing(*place);
                    flatten_iter(source.start(side), move |value| {
                        look(value);
                        inner.start(&world)
                    })
                }
            },
        }
    }

    pub fn names_in_a_plain_loop(&self) -> Option<&'static [&'static str]> {
        match &*self.0 {
            Node::Start("iterSlice", _) => Some(&[]),
            Node::Stepped(source, step) => match (step.helper, &*source.0) {
                ("enumerateIter" | "revIter", Node::Start("iterSlice", _)) => Some(&[]),
                ("stepByIter", Node::Start("iterInclusive", _)) => Some(&["i", "stepOf"]),
                ("revIter", Node::Stepped(source, step)) => {
                    let is_slice = matches!(*source.0, Node::Start("iterSlice", _));
                    (step.helper == "enumerateIter" && is_slice).then_some(&[])
                }
                _ => None,
            },
            Node::Start(..) | Node::Fused(_) => None,
        }
    }
}

struct Shared(Rc<RefCell<Next>>);

impl Iterate for Shared {
    fn len(&self) -> usize {
        self.0.borrow().len()
    }

    fn next(&mut self) -> Option<Value> {
        self.0.borrow_mut().next()
    }

    fn next_back(&mut self) -> Option<Value> {
        self.0.borrow_mut().next_back()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ends {
    Front,
    Both,
    Counted,
}

impl Ends {
    pub fn allows(self, needed: Self) -> bool {
        self.and(needed) == needed
    }

    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Ends::Counted, Ends::Counted) => Ends::Counted,
            (Ends::Both | Ends::Counted, Ends::Both) | (Ends::Both, Ends::Counted) => Ends::Both,
            (Ends::Front, _) | (_, Ends::Front) => Ends::Front,
        }
    }

    fn uncounted(self) -> Self {
        match self {
            Ends::Front => Ends::Front,
            Ends::Both | Ends::Counted => Ends::Both,
        }
    }

    fn if_counted(self) -> Self {
        match self {
            Ends::Front | Ends::Both => Ends::Front,
            Ends::Counted => Ends::Counted,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Elements {
    Values,
    Options,
    Lists,
}

pub struct Iterated<S, G> {
    pub rust: String,
    pub elements: Elements,
    pub ends: Ends,
    pub std: Rc<dyn Fn(&S) -> Std>,
    pub go: Go<G>,
}

pub type OverSource = Iterated<Rc<World>, Rc<World>>;
pub type OverVariable = Iterated<Lent<Variable>, Lent<Rc<RefCell<Next>>>>;

pub struct Step {
    rust: Box<dyn Fn(&str) -> String>,
    elements: fn(Elements) -> Elements,
    ends: Box<dyn Fn(Ends) -> Ends>,
    std: OverStd,
    go: GoStep,
}

impl OverVariable {
    pub fn by_ref(elements: Elements, ends: Ends) -> Self {
        let start = |side: &Lent<Rc<RefCell<Next>>>| {
            let variable = Rc::clone(&side.variable);
            Box::new(Shared(variable)) as Next
        };
        Iterated {
            rust: "i.by_ref()".to_string(),
            elements,
            ends,
            std: Rc::new(|side| side.variable.by_ref()),
            go: Go(Rc::new(Node::Start("i", Rc::new(start)))),
        }
    }
}

impl<S: Side + 'static, G: Clone> Iterated<S, G> {
    pub fn with(&self, step: Step) -> Self {
        let (source, std) = (Rc::clone(&self.std), step.std);
        Iterated {
            rust: (step.rust)(&self.rust),
            elements: (step.elements)(self.elements),
            ends: (step.ends)(self.ends),
            std: Rc::new(move |side| std(source(side), side.world())),
            go: Go(Rc::new(Node::Stepped(self.go.clone(), step.go))),
        }
    }
}

impl Step {
    fn new(
        rust: impl Fn(&str) -> String + 'static,
        std: impl Fn(Std, &Rc<World>) -> Std + 'static,
        go: GoStep,
    ) -> Self {
        Step {
            rust: Box::new(rust),
            elements: |elements| elements,
            ends: Box::new(|ends| ends),
            std: Box::new(std),
            go,
        }
    }

    fn giving(self, elements: fn(Elements) -> Elements) -> Self {
        Step { elements, ..self }
    }

    fn asked(self, ends: impl Fn(Ends) -> Ends + 'static) -> Self {
        let ends = Box::new(ends);
        Step { ends, ..self }
    }
}

fn called(call: impl Display + 'static) -> impl Fn(&str) -> String + 'static {
    move |it| format!("{it}.{call}")
}

fn slice(rust: &str, elements: Elements, place: Place) -> OverSource {
    let start = move |world: &Rc<World>| iter_slice(world.source(place));
    Iterated {
        rust: rust.to_string(),
        elements,
        ends: Ends::Counted,
        std: Rc::new(move |world| Std::fused(world.source(place).into_iter())),
        go: Go(Rc::new(Node::Start("iterSlice", Rc::new(start)))),
    }
}

fn excluded(place: Place) -> OverSource {
    let start = move |world: &Rc<World>| {
        let [start, end] = world.ends(place);
        iter_range(start, end)
    };
    Iterated {
        rust: format!("(n{place}..n{})", place + 1),
        elements: Elements::Values,
        ends: Ends::Counted,
        std: Rc::new(move |world| Std::fused(range(world, place))),
        go: Go(Rc::new(Node::Start("iterRange", Rc::new(start)))),
    }
}

fn range(world: &World, place: Place) -> std::ops::Range<Value> {
    let [start, end] = world.ends(place);
    start..end
}

fn included(place: Place) -> OverSource {
    let start = move |world: &Rc<World>| {
        let [start, end] = world.ends(place);
        iter_inclusive(start, end)
    };
    Iterated {
        rust: format!("(n{place}..=n{}).into_iter()", place + 1),
        elements: Elements::Values,
        ends: Ends::Counted,
        std: Rc::new(move |world| {
            let [start, end] = world.ends(place);
            Std::fused(start..=end)
        }),
        go: Go(Rc::new(Node::Start("iterInclusive", Rc::new(start)))),
    }
}

fn inspected(place: Place) -> Step {
    Step::new(
        called("inspect(|_| {})"),
        move |it, world| {
            let look = world.showing(place);
            it.adapted(|it| it.inspect(move |value| look(*value)))
        },
        GoStep::alone("inspectIter", move |source, world| {
            inspect_iter(source, world.showing(place))
        }),
    )
}

fn filtered(place: Place) -> Step {
    Step::new(
        called("filter(|_| true)"),
        move |it, world| {
            let holds = world.judging(place);
            it.adapted(|it| it.filter(move |value| holds(*value)))
        },
        GoStep::alone("filterIter", move |source, world| {
            filter_iter(source, world.judging(place))
        }),
    )
    .asked(Ends::uncounted)
}

fn filter_mapped(place: Place, closure: &str) -> Step {
    Step::new(
        called(format!("filter_map({closure})")),
        move |it, world| it.adapted(|it| it.filter_map(world.keeping(place))),
        GoStep::alone("filterMapIter", move |source, world| {
            filter_map_iter(source, world.keeping(place))
        }),
    )
    .asked(Ends::uncounted)
}

fn mapped_while(place: Place, closure: &str) -> Step {
    Step::new(
        called(format!("map_while({closure})")),
        move |it, world| Std::unfused(it.values().map_while(world.keeping(place))),
        GoStep::alone("mapWhileIter", move |source, world| {
            map_while_iter(source, world.keeping(place))
        }),
    )
    .asked(|_| Ends::Front)
}

fn taken_while(place: Place) -> Step {
    Step::new(
        called("take_while(|_| true)"),
        move |it, world| {
            let holds = world.judging(place);
            it.adapted_forwards(|it| it.take_while(move |value| holds(*value)))
        },
        GoStep::alone("takeWhileIter", move |source, world| {
            take_while_iter(source, world.judging(place))
        }),
    )
    .asked(|_| Ends::Front)
}

fn skipped_while(place: Place) -> Step {
    Step::new(
        called("skip_while(|_| true)"),
        move |it, world| {
            let holds = world.judging(place);
            it.adapted_forwards(|it| it.skip_while(move |value| holds(*value)))
        },
        GoStep::alone("skipWhileIter", move |source, world| {
            skip_while_iter(source, world.judging(place))
        }),
    )
    .asked(|_| Ends::Front)
}

fn reversed(ends: Ends) -> Option<Step> {
    match ends {
        Ends::Front => None,
        Ends::Both | Ends::Counted => Some(Step::new(
            called("rev()"),
            |it, _| it.adapted(Iterator::rev),
            GoStep::alone("revIter", |source, _| rev_iter(source)),
        )),
    }
}

fn enumerated(_: Place) -> Step {
    Step::new(
        called("enumerate()"),
        |it, _| it.adapted(Iterator::enumerate),
        GoStep::alone("enumerateIter", |source, _| enumerate_iter(source, paired)),
    )
    .asked(Ends::if_counted)
}

fn skipped(place: Place, count: Count) -> Step {
    Step::new(
        called(format!("skip({})", count.rust(place))),
        move |it, world| it.adapted(|it| it.skip(world.count(count, place))),
        GoStep::alone("skipIter", move |source, world| {
            skip_iter(source, world.count(count, place))
        }),
    )
    .asked(Ends::if_counted)
}

fn taken(place: Place, count: Count) -> Step {
    Step::new(
        called(format!("take({})", count.rust(place))),
        move |it, world| it.adapted(|it| it.take(world.count(count, place))),
        GoStep::alone("takeIter", move |source, world| {
            take_iter(source, world.count(count, place))
        }),
    )
    .asked(Ends::if_counted)
}

fn spaced(place: Place, step: Count) -> Step {
    Step::new(
        called(format!("step_by({})", step.rust(place))),
        move |it, world| it.adapted(|it| it.step_by(world.step(step, place))),
        GoStep::alone("stepByIter", move |source, world| {
            step_by_iter(source, world.step(step, place))
        }),
    )
    .asked(Ends::if_counted)
}

fn mapped(place: Place) -> Step {
    Step::new(
        called("map(|x| x)"),
        move |it, world| {
            let look = world.showing(place);
            it.adapted(|it| it.inspect(move |value| look(*value)))
        },
        GoStep::alone("mapIter", move |source, world| {
            let look = world.showing(place);
            map_iter(source, move |value| {
                look(value);
                value
            })
        }),
    )
}

fn zipped_by_index(right: OverSource) -> Step {
    Step {
        go: GoStep::new(
            "zipIndexed",
            Over::Before(right.go.clone(), zipped_by_index_go),
        ),
        ..zipped_before(right)
    }
}

fn zipped_by_index_go(left: Next, right: Next) -> Next {
    zip_indexed(left, right, paired)
}

fn zipped_go(left: Next, right: Next) -> Next {
    zip_iter(left, right, paired)
}

fn chained_before(second: OverSource) -> Step {
    Step::new(
        called(format!("chain({})", second.rust)),
        move |first, world| first.chained((second.std)(world)),
        GoStep::new("chainIter", Over::Before(second.go, chain_iter)),
    )
    .asked(move |ends| ends.and(second.ends).uncounted())
}

fn chained_after(first: OverSource) -> Step {
    let (rust, std) = (first.rust, first.std);
    Step::new(
        move |second| format!("{rust}.chain({second})"),
        move |second, world| std(world).chained(second),
        GoStep::new("chainIter", Over::After(first.go, chain_iter)),
    )
    .asked(move |ends| ends.and(first.ends).uncounted())
}

fn zipped_before(right: OverSource) -> Step {
    Step::new(
        called(format!("zip({})", right.rust)),
        move |left, world| left.zipped((right.std)(world)),
        GoStep::new("zipIter", Over::Before(right.go, zipped_go)),
    )
    .asked(move |ends| ends.and(right.ends).if_counted())
}

fn zipped_after(left: OverSource) -> Step {
    let (rust, std) = (left.rust, left.std);
    Step::new(
        move |right| format!("{rust}.zip({right})"),
        move |right, world| std(world).zipped(right),
        GoStep::new("zipIter", Over::After(left.go, zipped_go)),
    )
    .asked(move |ends| ends.and(left.ends).if_counted())
}

fn flat(
    (within, then): (Helpers, Helpers),
    over: impl Fn(Next, &Rc<World>) -> Next + 'static,
) -> GoStep {
    GoStep {
        within,
        then,
        ..GoStep::alone("flattenIter", over)
    }
}

fn flat_mapped_to_lists(place: Place, closure: &str) -> Step {
    Step::new(
        called(format!("flat_map({closure})")),
        move |it, world| it.flat_mapped(world.listing(place)),
        flat(
            (&["mapIter", "mapIter"], &["iterSlice"]),
            move |source, world| {
                let list = world.listing(place);
                flatten_iter(source, move |value| iter_slice(list(value)))
            },
        ),
    )
    .asked(Ends::uncounted)
}

fn flat_mapped_to_options(place: Place) -> Step {
    Step::new(
        called("flat_map(|x| Some(x))"),
        move |it, world| it.flat_mapped(world.keeping(place)),
        flat(
            (&["mapIter", "mapIter"], &["iterOption"]),
            move |source, world| {
                let keep = world.keeping(place);
                flatten_iter(source, move |value| iter_option(keep(value)))
            },
        ),
    )
    .asked(Ends::uncounted)
}

fn flat_mapped_to_nested(place: Place) -> Step {
    flat_mapped_to_lists(place, "|_| vec![Some(1)]").giving(|_| Elements::Options)
}

fn flat_mapped_to_chains(place: Place, inner: OverSource) -> Step {
    let std = inner.std;
    let go = GoStep {
        within: &["mapIter"],
        ..GoStep::new("flattenIter", Over::EachValue(place, inner.go))
    };
    let step = Step::new(
        called(format!("flat_map(|_| {})", inner.rust)),
        move |outer, world| {
            let (look, world, std) = (world.showing(place), Rc::clone(world), Rc::clone(&std));
            outer.flat_mapped(move |value| {
                look(value);
                std(&world).values()
            })
        },
        go,
    );
    let step = step.giving(|_| Elements::Values);
    step.asked(move |ends| ends.and(inner.ends).uncounted())
}

fn flattened(elements: Elements) -> Option<Step> {
    let step = match elements {
        Elements::Values => return None,
        Elements::Options => Step::new(
            called("flatten()"),
            |it, _| it.flattened(option_in),
            flat((&["mapIter"], &["iterOption"]), |source, _| {
                flatten_iter(source, |value| iter_option(option_in(value)))
            }),
        ),
        Elements::Lists => Step::new(
            called("flatten()"),
            |it, _| it.flattened(list_in),
            flat((&["mapIter"], &["iterSlice"]), |source, _| {
                flatten_iter(source, |value| iter_slice(list_in(value)))
            }),
        ),
    };
    let step = step.giving(|_| Elements::Values);
    Some(step.asked(Ends::uncounted))
}

fn values(place: Place) -> OverSource {
    slice("w.iter()", Elements::Values, place)
}

fn options(place: Place) -> OverSource {
    slice("o.iter()", Elements::Options, place)
}

fn lists(place: Place) -> OverSource {
    slice("l.iter()", Elements::Lists, place)
}

fn others(place: Place) -> OverSource {
    slice("v.iter()", Elements::Values, place)
}

fn others_shown(place: Place) -> OverSource {
    others(place).with(inspected(place + 1))
}

fn flat_others(place: Place) -> OverSource {
    others(place).with(flat_mapped_to_lists(place + 1, "|x| vec![x]"))
}

fn pairs(place: Place) -> OverSource {
    let left = values(place).with(inspected(place + 1));
    left.with(zipped_before(others_shown(place + 2)))
}

trait Counted: DoubleEndedIterator<Item: Element + Copy> + ExactSizeIterator + 'static {}

impl<I: DoubleEndedIterator<Item: Element + Copy> + ExactSizeIterator + 'static> Counted for I {}

fn by_index<I: Counted>(
    composed: OverSource,
    std: impl Fn(&Rc<World>) -> I + 'static,
) -> OverSource {
    let std = Rc::new(move |world: &Rc<World>| Std::fused(std(world)));
    Iterated { std, ..composed }
}

fn others_mapped(place: Place) -> OverSource {
    others(place).with(mapped(place + 1))
}

fn mapped_slice(world: &Rc<World>, place: Place) -> impl Counted + Iterator<Item = Value> + use<> {
    let look = world.showing(place + 1);
    world.slice(place).iter().map(move |value| {
        look(*value);
        *value
    })
}

fn mapped_pairs(place: Place) -> OverSource {
    let left = values(place).with(mapped(place + 1));
    by_index(
        left.with(zipped_by_index(others_mapped(place + 2))),
        move |world| {
            let left = mapped_slice(world, place);
            left.zip(mapped_slice(world, place + 2))
        },
    )
}

fn pairs_after_skip(place: Place) -> OverSource {
    let left = values(place).with(mapped(place + 1));
    let left = left.with(skipped(place + 4, Count::One));
    by_index(
        left.with(zipped_by_index(others_mapped(place + 2))),
        move |world| {
            let left = mapped_slice(world, place).skip(1);
            left.zip(mapped_slice(world, place + 2))
        },
    )
}

fn pairs_of_pairs(place: Place) -> OverSource {
    let left = values(place).with(zipped_by_index(others_mapped(place + 1)));
    by_index(
        left.with(zipped_by_index(others_mapped(place + 3))),
        move |world| {
            let left = world.slice(place).iter().copied();
            let left = left.zip(mapped_slice(world, place + 1));
            left.zip(mapped_slice(world, place + 3))
        },
    )
}

fn pairs_of_arguments(place: Place) -> OverSource {
    let start = move |world: &Rc<World>| iter_slice(world.source(place));
    let arguments: OverSource = Iterated {
        rust: "std::env::args()".to_string(),
        elements: Elements::Values,
        ends: Ends::Counted,
        std: Rc::new(move |world| Std::unfused_from_both_ends(world.source(place).into_iter())),
        go: Go(Rc::new(Node::Start("programArgs", Rc::new(start)))),
    };
    let left = arguments.with(inspected(place + 1));
    left.with(zipped_before(others_shown(place + 2)))
}

fn pairs_with_a_range(place: Place) -> OverSource {
    let left = values(place).with(mapped(place + 1));
    by_index(
        left.with(zipped_by_index(excluded(place + 2).with(mapped(place + 4)))),
        move |world| {
            let left = mapped_slice(world, place);
            let look = world.showing(place + 4);
            let shown = move |value| {
                look(value);
                value
            };
            left.zip(range(world, place + 2).map(shown))
        },
    )
}

fn without_an_end(place: Place) -> OverSource {
    let start = move |world: &Rc<World>| iter_from(world.start(place), world.showing(place));
    Iterated {
        rust: format!("(n{place}..)"),
        elements: Elements::Values,
        ends: Ends::Front,
        std: Rc::new(move |world| Std::fused_forwards(asked_without_an_end(world, place))),
        go: Go(Rc::new(Node::Start("iterFrom", Rc::new(start)))),
    }
}

fn asked_without_an_end(world: &Rc<World>, place: Place) -> impl Iterator<Item = Value> + use<> {
    let look = world.showing(place);
    let ask = move |value| {
        look(value);
        value
    };
    (world.start(place)..).map(ask)
}

fn at_once<I: Iterator<Item: Element + Copy> + 'static>(
    composed: OverSource,
    std: impl Fn(&Rc<World>) -> I + 'static,
) -> OverSource {
    let std = Rc::new(move |world: &Rc<World>| Std::fused_forwards(std(world)));
    Iterated { std, ..composed }
}

fn numbered_from(place: Place) -> OverSource {
    let mapped = values(place + 1).with(mapped(place + 2));
    let right = mapped.with(zipped_before(without_an_end(place + 3)));
    let left = without_an_end(place);
    at_once(left.with(zipped_before(right)), move |world| {
        let left = asked_without_an_end(world, place);
        let right = mapped_slice(world, place + 1);
        left.zip(right.zip(asked_without_an_end(world, place + 3)))
    })
}

fn before_numbered(place: Place) -> OverSource {
    let left = without_an_end(place + 1);
    let right = left.with(zipped_before(others(place + 2)));
    at_once(values(place).with(zipped_before(right)), move |world| {
        let left = asked_without_an_end(world, place + 1);
        let right = left.zip(world.slice(place + 2).iter().copied());
        world.slice(place).iter().copied().zip(right)
    })
}

pub const OVER_RANGES: [fn(Place) -> OverSource; 4] =
    [included, pairs_with_a_range, numbered_from, before_numbered];

pub const BASES: [fn(Place) -> OverSource; 8] = [
    values,
    pairs,
    options,
    lists,
    mapped_pairs,
    pairs_after_skip,
    pairs_of_pairs,
    pairs_of_arguments,
];

fn flat_pairs(place: Place, closure: &str) -> OverSource {
    pairs(place).with(flat_mapped_to_lists(place + 4, closure))
}

fn no_flat_pairs(place: Place) -> OverSource {
    flat_pairs(place, "|_| vec![]")
}

fn all_flat_pairs(place: Place) -> OverSource {
    flat_pairs(place, "|x| vec![x]")
}

pub type Adapter = Box<dyn Fn((Elements, Ends), Place) -> Option<Step>>;

fn of_any(step: impl Fn(Place) -> Step + 'static) -> Adapter {
    Box::new(move |_, place| Some(step(place)))
}

fn of_values(step: impl Fn(Place) -> Step + 'static) -> Adapter {
    Box::new(move |(elements, _), place| match elements {
        Elements::Values => Some(step(place)),
        Elements::Options | Elements::Lists => None,
    })
}

pub fn frequent() -> Vec<Adapter> {
    let alone = [
        of_any(inspected),
        of_values(enumerated),
        of_any(|place| flat_mapped_to_lists(place, "|x| vec![x]")),
        of_any(flat_mapped_to_options),
        of_any(flat_mapped_to_nested),
        Box::new(|(elements, _), _| flattened(elements)),
        Box::new(|(_, ends), _| reversed(ends)),
        of_any(|place| chained_before(nothing(place + 1))),
        of_any(|place| chained_after(nothing(place + 1))),
        of_any(|place| chained_after(dropped(place + 1))),
        of_any(|place| spaced(place, Count::Two)),
    ];
    let skips = COUNTS.map(|count| of_any(move |place| skipped(place, count)));
    let takes = COUNTS.map(|count| of_any(move |place| taken(place, count)));
    alone.into_iter().chain(skips).chain(takes).collect()
}

fn nothing(place: Place) -> OverSource {
    slice("vec![].into_iter()", Elements::Values, place)
}

fn dropped(place: Place) -> OverSource {
    others(place).with(filter_mapped(place + 1, "|_| None"))
}

pub fn rare() -> Vec<Adapter> {
    let alone = [
        of_any(filtered),
        of_any(|place| mapped_while(place, "|x| Some(x)")),
        of_any(taken_while),
        of_any(skipped_while),
        of_values(|place| zipped_before(others_shown(place + 1))),
        of_values(|place| zipped_after(others_shown(place + 1))),
        of_any(|place| chained_before(dropped(place + 1))),
        of_any(|place| spaced(place, Count::One)),
        of_any(|place| spaced(place, Count::Any)),
    ];
    let parts: [fn(Place) -> OverSource; 5] = [
        |place| dropped(place).with(skipped(place + 2, Count::Two)),
        |place| others(place).with(mapped_while(place + 1, "|_| None")),
        no_flat_pairs,
        |place| no_flat_pairs(place).with(skipped(place + 5, Count::One)),
        |place| no_flat_pairs(place).with(taken(place + 5, Count::Any)),
    ];
    let before = parts.map(|part| of_any(move |place| chained_after(part(place + 1))));
    let after = parts.map(|part| of_any(move |place| chained_before(part(place + 1))));
    let inner: [fn(Place) -> OverSource; 7] = [
        others_shown,
        flat_others,
        pairs,
        all_flat_pairs,
        |place| all_flat_pairs(place).with(skipped(place + 5, Count::One)),
        |place| all_flat_pairs(place).with(taken(place + 5, Count::Any)),
        |place| all_flat_pairs(place).with(taken(place + 5, Count::Two)),
    ];
    let flat =
        inner.map(|inner| of_values(move |place| flat_mapped_to_chains(place, inner(place + 1))));
    let both = before.into_iter().chain(after);
    alone.into_iter().chain(both).chain(flat).collect()
}
