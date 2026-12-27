use std::rc::Rc;

use crate::chains::Ends;
use crate::helpers::{
    Next, Reversed, any_iter, count_iter, last_iter, max_by_key_iter, nth_iter, values_of,
};
use crate::library::Values;
use crate::world::{COUNTS, Count, Event, Place, World};

const OF_COUNT: Place = 90;
const OF_CLOSURE: Place = 91;

type Rust = Box<dyn Fn(&str) -> String>;
type OnVariable<I> = Box<dyn Fn(&mut I, &Rc<World>)>;
type On<I> = Box<dyn Fn(I, &Rc<World>)>;

pub struct Ask {
    pub rust: Rust,
    pub helpers: &'static [&'static str],
    pub std: OnVariable<Values>,
    pub go: OnVariable<Next>,
}

pub fn next() -> Ask {
    Ask {
        rust: Box::new(|it| format!("{it}.next();")),
        helpers: &[],
        std: Box::new(|it, world| world.happens(Event::Given(it.next()))),
        go: Box::new(|it, world| world.happens(Event::Given(it.next()))),
    }
}

fn next_back() -> Ask {
    Ask {
        rust: Box::new(|it| format!("{it}.by_ref().rev().next();")),
        helpers: &["revIter"],
        std: Box::new(|it, world| world.happens(Event::Given(it.next_back()))),
        go: Box::new(|it, world| world.happens(Event::Given(it.next_back()))),
    }
}

pub fn nth(count: Count) -> Ask {
    let n = move |world: &Rc<World>| world.count(count, OF_COUNT);
    Ask {
        rust: Box::new(move |it| format!("{it}.nth({});", count.rust(OF_COUNT))),
        helpers: &["nthIter"],
        std: Box::new(move |it, world| world.happens(Event::Given(it.nth(n(world))))),
        go: Box::new(move |it, world| world.happens(Event::Given(nth_iter(&mut **it, n(world))))),
    }
}

fn any() -> Ask {
    Ask {
        rust: Box::new(|it| format!("{it}.any(|_| true);")),
        helpers: &["anyIter"],
        std: Box::new(|it, world| {
            world.happens(Event::Found(it.any(world.judging(OF_CLOSURE))));
        }),
        go: Box::new(|it, world| {
            world.happens(Event::Found(any_iter(&mut **it, world.judging(OF_CLOSURE))));
        }),
    }
}

fn nth_back(count: Count) -> Ask {
    let n = move |world: &Rc<World>| world.count(count, OF_COUNT);
    let rust = move |it: &str| format!("{it}.by_ref().rev().nth({});", count.rust(OF_COUNT));
    Ask {
        rust: Box::new(rust),
        helpers: &["nthIter", "revIter"],
        std: Box::new(move |it, world| {
            world.happens(Event::Given(it.by_ref().rev().nth(n(world))));
        }),
        go: Box::new(move |it, world| {
            world.happens(Event::Given(nth_iter(&mut Reversed(&mut **it), n(world))));
        }),
    }
}

fn any_back() -> Ask {
    Ask {
        rust: Box::new(|it| format!("{it}.by_ref().rev().any(|_| true);")),
        helpers: &["anyIter", "revIter"],
        std: Box::new(|it, world| {
            let found = it.by_ref().rev().any(world.judging(OF_CLOSURE));
            world.happens(Event::Found(found));
        }),
        go: Box::new(|it, world| {
            world.happens(Event::Found(any_iter(
                &mut Reversed(&mut **it),
                world.judging(OF_CLOSURE),
            )));
        }),
    }
}

pub struct Use {
    pub rust: Rust,
    pub before: Vec<&'static str>,
    pub after: Vec<&'static str>,
    pub std: On<Values>,
    pub go: On<Next>,
}

fn whole(
    rust: impl Fn(&str) -> String + 'static,
    helper: &'static str,
    std: impl Fn(Values, &Rc<World>) + 'static,
    go: impl Fn(Next, &Rc<World>) + 'static,
) -> Use {
    Use {
        rust: Box::new(rust),
        before: vec![helper],
        after: Vec::new(),
        std: Box::new(std),
        go: Box::new(go),
    }
}

pub fn once(ask: Ask) -> Use {
    let Ask {
        rust,
        helpers,
        std,
        go,
    } = ask;
    Use {
        rust,
        before: helpers.to_vec(),
        after: Vec::new(),
        std: Box::new(move |mut it, world| std(&mut it, world)),
        go: Box::new(move |mut it, world| go(&mut it, world)),
    }
}

fn held(asks: Vec<Ask>) -> Use {
    let after = asks.iter().flat_map(|ask| ask.helpers).copied().collect();
    let asks = Rc::new(asks);
    let (of_std, of_go) = (Rc::clone(&asks), Rc::clone(&asks));
    Use {
        rust: Box::new(move |it| format!("let mut a = {it}; {}", all_on("a", &asks))),
        before: Vec::new(),
        after,
        std: Box::new(move |mut it, world| of_std.iter().for_each(|ask| (ask.std)(&mut it, world))),
        go: Box::new(move |mut it, world| of_go.iter().for_each(|ask| (ask.go)(&mut it, world))),
    }
}

pub fn all_on(variable: &str, asks: &[Ask]) -> String {
    let asks = asks.iter().map(|ask| (ask.rust)(variable));
    asks.collect::<Vec<_>>().join(" ")
}

pub fn uses() -> Vec<Use> {
    let given = |world: &World, value| world.happens(Event::Given(Some(value)));
    let whole = [
        whole(
            |it| format!("for _ in {it} {{}}"),
            "valuesOf",
            move |it, world| {
                for value in it {
                    given(world, value);
                }
            },
            move |mut it, world| values_of(&mut it, |value| given(world, value)),
        ),
        whole(
            |it| format!("{it}.fold(1, |a, _| a);"),
            "foldIter",
            move |it, world| it.fold((), |(), value| given(world, value)),
            move |mut it, world| values_of(&mut it, |value| given(world, value)),
        ),
        whole(
            |it| format!("{it}.count();"),
            "countIter",
            |it, world| world.happens(Event::Counted(it.count())),
            |mut it, world| world.happens(Event::Counted(count_iter(&mut it))),
        ),
        whole(
            |it| format!("{it}.last();"),
            "lastIter",
            |it, world| world.happens(Event::Given(it.last())),
            |mut it, world| world.happens(Event::Given(last_iter(&mut it))),
        ),
        whole(
            |it| format!("{it}.max_by_key(|_| 1);"),
            "maxByKeyIter",
            |it, world| {
                let key = world.judging(OF_CLOSURE);
                world.happens(Event::Given(it.max_by_key(|value| key(*value))));
            },
            |mut it, world| {
                let largest = max_by_key_iter(&mut it, world.judging(OF_CLOSURE));
                world.happens(Event::Given(largest));
            },
        ),
    ];
    let asks = COUNTS.map(nth).into_iter().chain([next(), any()]);
    let twice = COUNTS.map(|count| held(vec![next(), nth(count), nth(count), next()]));
    let others = [held(vec![next(), next()]), held(vec![any(), any(), next()])];
    let held = twice.into_iter().chain(others);
    whole
        .into_iter()
        .chain(asks.map(once))
        .chain(held)
        .collect()
}

pub fn resumed(ends: Ends) -> Vec<Vec<Ask>> {
    let from_end = match ends {
        Ends::Front => vec![],
        Ends::Both | Ends::Counted => vec![
            vec![next_back(), next(), next_back()],
            vec![next(), next_back(), next(), next_back()],
            vec![nth_back(Count::Zero), nth(Count::One), nth_back(Count::Two)],
            vec![next(), nth_back(Count::Any), next(), nth_back(Count::Zero)],
            vec![any_back(), any(), next_back(), next()],
            vec![any(), any_back(), next(), next_back()],
        ],
    };
    let forwards = vec![
        vec![],
        vec![next(), next()],
        vec![nth(Count::Zero), next(), nth(Count::Zero)],
        vec![nth(Count::Two), next(), nth(Count::Two)],
    ];
    forwards.into_iter().chain(from_end).collect()
}
