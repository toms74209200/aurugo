use std::cell::RefCell;
use std::iter::Peekable;
use std::rc::Rc;

use crate::helpers::{
    Next, chain_iter, enumerate_iter, filter_iter, filter_map_iter, flatten_iter, fuse_iter,
    inspect_iter, iter_option, iter_slice, map_while_iter, skip_iter, skip_while_iter, take_iter,
    take_while_iter, zip_iter,
};
use crate::library::{Std, Variable};
use crate::world::{Count, Place, World, list_in, option_in, paired};

pub const OF_STEP: Place = 10;

pub struct Side<V> {
    pub world: Rc<World>,
    pub variable: Option<V>,
}

pub type OfStd = Side<Variable>;
pub type OfGo = Side<Rc<RefCell<Next>>>;

impl<V> Side<V> {
    pub fn alone(world: &Rc<World>) -> Self {
        let world = Rc::clone(world);
        let variable = None;
        Side { world, variable }
    }

    pub fn variable(&self) -> &V {
        let variable = self.variable.as_ref();
        variable.expect("a chain over `i` runs where `i` is")
    }
}

#[derive(Clone)]
pub struct Go(Rc<Node>);

struct Node {
    helper: &'static str,
    within: &'static [&'static str],
    sources: Sources,
    then: &'static [&'static str],
}

type Start = Rc<dyn Fn(&OfGo) -> Next>;
type Over = Rc<dyn Fn(Next, &Rc<World>) -> Next>;
type OverBoth = fn(Next, Next) -> Next;

enum Sources {
    Nothing(Start),
    One(Go, Over),
    Both(Go, Go, OverBoth),
    OnePerValue(Go, Place, Go),
}

#[derive(Debug)]
pub struct Drift {
    pub modelled: &'static str,
    pub written: Option<&'static str>,
}

pub type Written = Peekable<std::vec::IntoIter<&'static str>>;

const FUSE: &str = "fuseIter";

pub fn all_written(modelled: &[&'static str], written: &mut Written) -> Result<(), Drift> {
    modelled.iter().try_for_each(|modelled| {
        let written = written.next();
        match written {
            Some(helper) if helper == *modelled => Ok(()),
            Some(_) | None => Err(Drift { modelled, written }),
        }
    })
}

fn is_fused_before(modelled: &'static str, written: &mut Written) -> Result<bool, Drift> {
    let is_fused = written.next_if_eq(&FUSE).is_some();
    match written.next() {
        Some(found) if found == modelled => Ok(is_fused),
        written => Err(Drift { modelled, written }),
    }
}

impl Go {
    fn new(helper: &'static str, sources: Sources) -> Self {
        Go(Rc::new(Node {
            helper,
            within: &[],
            sources,
            then: &[],
        }))
    }

    fn fused_if(self, is_fused: bool) -> Self {
        match is_fused {
            true => Go::new(
                FUSE,
                Sources::One(self, Rc::new(|source, _| fuse_iter(source))),
            ),
            false => self,
        }
    }

    pub fn as_written(&self, written: &mut Written) -> Result<Self, Drift> {
        let Node { helper, within, .. } = *self.0;
        let is_fused = is_fused_before(helper, written)?;
        let is_source_fused = within.iter().try_fold(false, |is_fused, helper| {
            Ok(is_fused_before(helper, written)? || is_fused)
        })?;
        let sources = match &self.0.sources {
            Sources::Nothing(start) => Sources::Nothing(Rc::clone(start)),
            Sources::One(source, over) => {
                let source = source.as_written(written)?.fused_if(is_source_fused);
                Sources::One(source, Rc::clone(over))
            }
            Sources::Both(first, second, over) => {
                let first = first.as_written(written)?;
                Sources::Both(first, second.as_written(written)?, *over)
            }
            Sources::OnePerValue(source, place, inner) => {
                let source = source.as_written(written)?.fused_if(is_source_fused);
                Sources::OnePerValue(source, *place, inner.as_written(written)?)
            }
        };
        let then = self.0.then;
        all_written(then, written)?;
        let read = Go(Rc::new(Node {
            helper,
            within,
            sources,
            then,
        }));
        Ok(read.fused_if(is_fused))
    }

    pub fn start(&self, side: &OfGo) -> Next {
        match &self.0.sources {
            Sources::Nothing(start) => start(side),
            Sources::One(source, over) => over(source.start(side), &side.world),
            Sources::Both(first, second, over) => over(first.start(side), second.start(side)),
            Sources::OnePerValue(source, place, inner) => {
                let (within, inner) = (Side::alone(&side.world), inner.clone());
                let look = side.world.showing(*place);
                flatten_iter(source.start(side), move |value| {
                    look(value);
                    inner.start(&within)
                })
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Elements {
    Values,
    Options,
    Lists,
}

#[derive(Clone)]
pub struct Iterated {
    pub rust: String,
    pub elements: Elements,
    pub std: Rc<dyn Fn(&OfStd) -> Std>,
    pub go: Go,
}

impl Iterated {
    pub fn by_ref(elements: Elements) -> Self {
        let start = |side: &OfGo| {
            let variable = Rc::clone(side.variable());
            Box::new(move || variable.borrow_mut()()) as Next
        };
        Iterated {
            rust: "i.by_ref()".to_string(),
            elements,
            std: Rc::new(|side| side.variable().by_ref()),
            go: Go::new("i", Sources::Nothing(Rc::new(start))),
        }
    }

    fn adapted(
        &self,
        call: &str,
        std: impl Fn(Std, &Rc<World>) -> Std + 'static,
        helper: &'static str,
        go: impl Fn(Next, &Rc<World>) -> Next + 'static,
    ) -> Self {
        let source = Rc::clone(&self.std);
        Iterated {
            rust: format!("{}.{call}", self.rust),
            elements: self.elements,
            std: Rc::new(move |side| std(source(side), &side.world)),
            go: Go::new(helper, Sources::One(self.go.clone(), Rc::new(go))),
        }
    }

    fn flat(
        &self,
        call: &str,
        std: impl Fn(Std, &Rc<World>) -> Std + 'static,
        (within, then): (&'static [&'static str], &'static [&'static str]),
        go: impl Fn(Next, &Rc<World>) -> Next + 'static,
    ) -> Self {
        let sources = Sources::One(self.go.clone(), Rc::new(go));
        let go = Go(Rc::new(Node {
            helper: "flattenIter",
            within,
            sources,
            then,
        }));
        let adapted = self.adapted(call, std, "flattenIter", |source, _| source);
        Iterated { go, ..adapted }
    }

    fn joined(
        &self,
        second: &Self,
        call: &str,
        std: fn(Std, Std) -> Std,
        helper: &'static str,
        go: OverBoth,
    ) -> Self {
        let (first_std, second_std) = (Rc::clone(&self.std), Rc::clone(&second.std));
        Iterated {
            rust: format!("{}.{call}({})", self.rust, second.rust),
            elements: self.elements,
            std: Rc::new(move |side| std(first_std(side), second_std(side))),
            go: Go::new(
                helper,
                Sources::Both(self.go.clone(), second.go.clone(), go),
            ),
        }
    }
}

fn slice(rust: &str, elements: Elements, place: Place) -> Iterated {
    let start = move |side: &OfGo| iter_slice(side.world.source(place));
    Iterated {
        rust: rust.to_string(),
        elements,
        std: Rc::new(move |side| Std::fused(side.world.source(place).into_iter())),
        go: Go::new("iterSlice", Sources::Nothing(Rc::new(start))),
    }
}

fn inspected(source: &Iterated, place: Place) -> Iterated {
    source.adapted(
        "inspect(|_| {})",
        move |it, world| {
            let look = world.showing(place);
            it.adapted(|it| it.inspect(move |value| look(*value)))
        },
        "inspectIter",
        move |source, world| inspect_iter(source, world.showing(place)),
    )
}

fn filtered(source: &Iterated, place: Place) -> Iterated {
    source.adapted(
        "filter(|_| true)",
        move |it, world| {
            let holds = world.judging(place);
            it.adapted(|it| it.filter(move |value| holds(*value)))
        },
        "filterIter",
        move |source, world| filter_iter(source, world.judging(place)),
    )
}

fn filter_mapped(source: &Iterated, place: Place, closure: &str) -> Iterated {
    source.adapted(
        &format!("filter_map({closure})"),
        move |it, world| it.adapted(|it| it.filter_map(world.keeping(place))),
        "filterMapIter",
        move |source, world| filter_map_iter(source, world.keeping(place)),
    )
}

fn mapped_while(source: &Iterated, place: Place, closure: &str) -> Iterated {
    source.adapted(
        &format!("map_while({closure})"),
        move |it, world| Std::unfused(it.values().map_while(world.keeping(place))),
        "mapWhileIter",
        move |source, world| map_while_iter(source, world.keeping(place)),
    )
}

fn taken_while(source: &Iterated, place: Place) -> Iterated {
    source.adapted(
        "take_while(|_| true)",
        move |it, world| {
            let holds = world.judging(place);
            it.adapted(|it| it.take_while(move |value| holds(*value)))
        },
        "takeWhileIter",
        move |source, world| take_while_iter(source, world.judging(place)),
    )
}

fn skipped_while(source: &Iterated, place: Place) -> Iterated {
    source.adapted(
        "skip_while(|_| true)",
        move |it, world| {
            let holds = world.judging(place);
            it.adapted(|it| it.skip_while(move |value| holds(*value)))
        },
        "skipWhileIter",
        move |source, world| skip_while_iter(source, world.judging(place)),
    )
}

fn enumerated(source: &Iterated) -> Iterated {
    source.adapted(
        "enumerate()",
        |it, _| it.adapted(Iterator::enumerate),
        "enumerateIter",
        |source, _| enumerate_iter(source, paired),
    )
}

fn skipped(source: &Iterated, place: Place, count: Count) -> Iterated {
    source.adapted(
        &format!("skip({})", count.rust(place)),
        move |it, world| it.adapted(|it| it.skip(world.count(count, place))),
        "skipIter",
        move |source, world| skip_iter(source, world.count(count, place)),
    )
}

fn taken(source: &Iterated, place: Place, count: Count) -> Iterated {
    source.adapted(
        &format!("take({})", count.rust(place)),
        move |it, world| it.adapted(|it| it.take(world.count(count, place))),
        "takeIter",
        move |source, world| take_iter(source, world.count(count, place)),
    )
}

fn chained(first: &Iterated, second: &Iterated) -> Iterated {
    first.joined(
        second,
        "chain",
        |first, second| first.joined(second, |first, second| first.chain(second)),
        "chainIter",
        chain_iter,
    )
}

fn zipped(left: &Iterated, right: &Iterated) -> Iterated {
    left.joined(
        right,
        "zip",
        |left, right| left.joined(right, |left, right| left.zip(right)),
        "zipIter",
        |left, right| zip_iter(left, right, paired),
    )
}

fn flat_mapped_to_lists(source: &Iterated, place: Place, closure: &str) -> Iterated {
    source.flat(
        &format!("flat_map({closure})"),
        move |it, world| it.flat_mapped(world.listing(place)),
        (&["mapIter", "mapIter"], &["iterSlice"]),
        move |source, world| {
            let list = world.listing(place);
            flatten_iter(source, move |value| iter_slice(list(value)))
        },
    )
}

fn flat_mapped_to_options(source: &Iterated, place: Place) -> Iterated {
    source.flat(
        "flat_map(|x| Some(x))",
        move |it, world| it.flat_mapped(world.keeping(place)),
        (&["mapIter", "mapIter"], &["iterOption"]),
        move |source, world| {
            let keep = world.keeping(place);
            flatten_iter(source, move |value| iter_option(keep(value)))
        },
    )
}

fn flat_mapped_to_nested(source: &Iterated, place: Place) -> Iterated {
    let elements = Elements::Options;
    let flat = flat_mapped_to_lists(source, place, "|_| vec![Some(1)]");
    Iterated { elements, ..flat }
}

fn flat_mapped_to_chains(source: &Iterated, place: Place, inner: &Iterated) -> Iterated {
    let (outer, std) = (Rc::clone(&source.std), Rc::clone(&inner.std));
    let go = Sources::OnePerValue(source.go.clone(), place, inner.go.clone());
    Iterated {
        rust: format!("{}.flat_map(|_| {})", source.rust, inner.rust),
        elements: Elements::Values,
        std: Rc::new(move |side| {
            let (within, std) = (Side::alone(&side.world), Rc::clone(&std));
            let look = side.world.showing(place);
            outer(side).flat_mapped(move |value| {
                look(value);
                std(&within).values()
            })
        }),
        go: Go(Rc::new(Node {
            helper: "flattenIter",
            within: &["mapIter"],
            sources: go,
            then: &[],
        })),
    }
}

fn flattened(source: &Iterated) -> Option<Iterated> {
    let flat = match source.elements {
        Elements::Values => return None,
        Elements::Options => source.flat(
            "flatten()",
            |it, _| it.flattened(option_in),
            (&["mapIter"], &["iterOption"]),
            |source, _| flatten_iter(source, |value| iter_option(option_in(value))),
        ),
        Elements::Lists => source.flat(
            "flatten()",
            |it, _| it.flattened(list_in),
            (&["mapIter"], &["iterSlice"]),
            |source, _| flatten_iter(source, |value| iter_slice(list_in(value))),
        ),
    };
    let elements = Elements::Values;
    Some(Iterated { elements, ..flat })
}

fn values(place: Place) -> Iterated {
    slice("w.iter()", Elements::Values, place)
}

fn options(place: Place) -> Iterated {
    slice("o.iter()", Elements::Options, place)
}

fn lists(place: Place) -> Iterated {
    slice("l.iter()", Elements::Lists, place)
}

fn others(place: Place) -> Iterated {
    slice("v.iter()", Elements::Values, place)
}

fn others_shown(place: Place) -> Iterated {
    inspected(&others(place), place + 1)
}

fn pairs(place: Place) -> Iterated {
    let left = inspected(&values(place), place + 1);
    zipped(&left, &others_shown(place + 2))
}

pub const BASES: [fn(Place) -> Iterated; 4] = [values, pairs, options, lists];

fn flat_pairs(place: Place, closure: &str) -> Iterated {
    flat_mapped_to_lists(&pairs(place), place + 4, closure)
}

pub type Adapter = Box<dyn Fn(&Iterated, Place) -> Option<Iterated>>;

fn of_any(adapt: impl Fn(&Iterated, Place) -> Iterated + 'static) -> Adapter {
    Box::new(move |source, place| Some(adapt(source, place)))
}

fn of_values(adapt: impl Fn(&Iterated, Place) -> Iterated + 'static) -> Adapter {
    Box::new(move |source, place| match source.elements {
        Elements::Values => Some(adapt(source, place)),
        Elements::Options | Elements::Lists => None,
    })
}

const COUNTS: [Count; 4] = [Count::Zero, Count::One, Count::Two, Count::Any];

pub fn frequent() -> Vec<Adapter> {
    let alone = [
        of_any(inspected),
        of_values(|source, _| enumerated(source)),
        of_any(|source, place| flat_mapped_to_lists(source, place, "|x| vec![x]")),
        of_any(flat_mapped_to_options),
        of_any(flat_mapped_to_nested),
        Box::new(|source, _| flattened(source)),
        of_any(|source, place| chained(source, &nothing(place + 1))),
        of_any(|source, place| chained(&nothing(place + 1), source)),
        of_any(|source, place| chained(&dropped(place + 1), source)),
    ];
    let skips = COUNTS.map(|count| of_any(move |source, place| skipped(source, place, count)));
    let takes = COUNTS.map(|count| of_any(move |source, place| taken(source, place, count)));
    alone.into_iter().chain(skips).chain(takes).collect()
}

fn nothing(place: Place) -> Iterated {
    slice("vec![].into_iter()", Elements::Values, place)
}

fn dropped(place: Place) -> Iterated {
    filter_mapped(&others(place), place + 1, "|_| None")
}

pub fn rare() -> Vec<Adapter> {
    let alone = [
        of_any(filtered),
        of_any(|source, place| mapped_while(source, place, "|x| Some(x)")),
        of_any(taken_while),
        of_any(skipped_while),
        of_values(|source, place| zipped(source, &others_shown(place + 1))),
        of_values(|source, place| zipped(&others_shown(place + 1), source)),
        of_any(|source, place| chained(source, &dropped(place + 1))),
    ];
    let parts: [fn(Place) -> Iterated; 5] = [
        |place| skipped(&dropped(place), place + 2, Count::Two),
        |place| mapped_while(&others(place), place + 1, "|_| None"),
        |place| flat_pairs(place, "|_| vec![]"),
        |place| skipped(&flat_pairs(place, "|_| vec![]"), place + 5, Count::One),
        |place| taken(&flat_pairs(place, "|_| vec![]"), place + 5, Count::Any),
    ];
    let before = parts.map(|part| of_any(move |source, place| chained(&part(place + 1), source)));
    let after = parts.map(|part| of_any(move |source, place| chained(source, &part(place + 1))));
    let inner: [fn(Place) -> Iterated; 6] = [
        others_shown,
        pairs,
        |place| flat_pairs(place, "|x| vec![x]"),
        |place| skipped(&flat_pairs(place, "|x| vec![x]"), place + 5, Count::One),
        |place| taken(&flat_pairs(place, "|x| vec![x]"), place + 5, Count::Any),
        |place| taken(&flat_pairs(place, "|x| vec![x]"), place + 5, Count::Two),
    ];
    let flat = inner.map(|inner| {
        of_values(move |source, place| flat_mapped_to_chains(source, place, &inner(place + 1)))
    });
    let both = before.into_iter().chain(after);
    alone.into_iter().chain(both).chain(flat).collect()
}
