use std::rc::Rc;

use crate::chains::Ends;
use crate::helpers::{
    Next, Reversed, any_iter, collect_iter, collect_text, count_iter, find_iter, last_iter,
    max_by_key_iter, nth_iter, rev_iter, rposition_iter, sum_iter, until_none, values_of,
};
use crate::library::Values;
use crate::world::{COUNTS, Count, Event, Place, Value, World};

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

pub fn next_back() -> Ask {
    Ask {
        rust: Box::new(|it| format!("{it}.next_back();")),
        helpers: &["nextBack"],
        std: Box::new(|it, world| world.happens(Event::Given(it.next_back()))),
        go: Box::new(|it, world| world.happens(Event::Given(it.next_back()))),
    }
}

fn next_of_rev() -> Ask {
    Ask {
        rust: Box::new(|it| format!("{it}.by_ref().rev().next();")),
        helpers: &["revIter"],
        ..next_back()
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

fn nth_of_rev(count: Count) -> Ask {
    let rust = move |it: &str| format!("{it}.by_ref().rev().nth({});", count.rust(OF_COUNT));
    Ask {
        rust: Box::new(rust),
        ..nth_back(count)
    }
}

fn nth_back(count: Count) -> Ask {
    let n = move |world: &Rc<World>| world.count(count, OF_COUNT);
    Ask {
        rust: Box::new(move |it| format!("{it}.nth_back({});", count.rust(OF_COUNT))),
        helpers: &["nthIter", "revIter"],
        std: Box::new(move |it, world| {
            world.happens(Event::Given(it.nth_back(n(world))));
        }),
        go: Box::new(move |it, world| {
            world.happens(Event::Given(nth_iter(&mut Reversed(&mut **it), n(world))));
        }),
    }
}

fn rfind() -> Ask {
    Ask {
        rust: Box::new(|it| format!("{it}.rfind(|_| true);")),
        helpers: &["findIter", "revIter"],
        std: Box::new(|it, world| {
            let holds = world.judging(OF_CLOSURE);
            world.happens(Event::Given(it.rfind(|value| holds(*value))));
        }),
        go: Box::new(|it, world| {
            let holds = world.judging(OF_CLOSURE);
            let found = find_iter(&mut Reversed(&mut **it), holds);
            world.happens(Event::Given(found));
        }),
    }
}

fn rposition() -> Ask {
    Ask {
        rust: Box::new(|it| format!("{it}.rposition(|_| true);")),
        helpers: &["rpositionIter"],
        std: Box::new(|it, world| {
            let position = it.rposition(world.judging(OF_CLOSURE));
            world.happens(Event::Position(position.map(|position| position as Value)));
        }),
        go: Box::new(|it, world| {
            let position = rposition_iter(&mut **it, world.judging(OF_CLOSURE));
            world.happens(Event::Position(position.map(|position| position as Value)));
        }),
    }
}

fn any_of_rev() -> Ask {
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
    pub needed: Ends,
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
        needed: Ends::Front,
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
        needed: Ends::Front,
        rust,
        before: helpers.to_vec(),
        after: Vec::new(),
        std: Box::new(move |mut it, world| std(&mut it, world)),
        go: Box::new(move |mut it, world| go(&mut it, world)),
    }
}

pub fn held(asks: Vec<Ask>) -> Use {
    let after = asks.iter().flat_map(|ask| ask.helpers).copied().collect();
    let asks = Rc::new(asks);
    let (of_std, of_go) = (Rc::clone(&asks), Rc::clone(&asks));
    Use {
        needed: Ends::Front,
        rust: Box::new(move |it| format!("let mut a = {it}; {}", all_on("a", &asks))),
        before: Vec::new(),
        after,
        std: Box::new(move |mut it, world| of_std.iter().for_each(|ask| (ask.std)(&mut it, world))),
        go: Box::new(move |mut it, world| of_go.iter().for_each(|ask| (ask.go)(&mut it, world))),
    }
}

impl Use {
    fn of(self, needed: Ends) -> Self {
        Use { needed, ..self }
    }

    fn after(self, ask: Ask) -> Self {
        let used = self;
        Use {
            needed: used.needed,
            rust: Box::new(move |it| {
                format!("let mut a = {it}; {} {}", (ask.rust)("a"), (used.rust)("a"))
            }),
            before: Vec::new(),
            after: [ask.helpers, &used.before].concat(),
            std: Box::new(move |mut it, world| {
                (ask.std)(&mut it, world);
                (used.std)(it, world);
            }),
            go: Box::new(move |mut it, world| {
                (ask.go)(&mut it, world);
                (used.go)(it, world);
            }),
        }
    }
}

fn collected() -> Use {
    let given = |world: &World, collected: Option<Vec<Value>>| match collected {
        Some(values) => {
            let values = values.into_iter().map(Some);
            values.for_each(|value| world.happens(Event::Given(value)));
        }
        None => world.happens(Event::Given(None)),
    };
    let used = whole(
        |it| format!("{it}.map(|x| Some(x)).collect::<Option<Vec<_>>>();"),
        "untilNone",
        move |it, world| given(world, it.map(world.keeping(OF_CLOSURE)).collect()),
        move |mut it, world| {
            let kept = world.keeping(OF_CLOSURE);
            given(world, until_none(|| it.next().map(&kept), collect_iter));
        },
    );
    Use {
        before: vec!["untilNone", "mapIter"],
        after: vec!["collectIter"],
        ..used
    }
}

fn written() -> Use {
    let part = |world: &Rc<World>| {
        let kept = world.keeping(OF_CLOSURE);
        move |value| kept(value).map(|_| "a".to_string())
    };
    let given = |world: &World, text: Option<String>| match text {
        Some(text) => world.happens(Event::Counted(text.len())),
        None => world.happens(Event::Given(None)),
    };
    let used = whole(
        |it| format!("{it}.map(|_| Some(\"a\".to_string())).collect::<Option<String>>();"),
        "untilNone",
        move |it, world| given(world, it.map(part(world)).collect()),
        move |mut it, world| {
            let part = part(world);
            given(world, until_none(|| it.next().map(&part), collect_text));
        },
    );
    Use {
        before: vec!["untilNone", "mapIter"],
        after: vec!["collectText"],
        ..used
    }
}

fn summed() -> Use {
    let one = |world: &Rc<World>| {
        let kept = world.keeping(OF_CLOSURE);
        move |value| kept(value).map(|_| 1)
    };
    let given = |world: &World, sum: Option<usize>| match sum {
        Some(sum) => world.happens(Event::Counted(sum)),
        None => world.happens(Event::Given(None)),
    };
    let used = whole(
        |it| format!("{it}.map(|_| Some(1)).sum::<Option<u8>>();"),
        "untilNone",
        move |it, world| given(world, it.map(one(world)).sum()),
        move |mut it, world| {
            let one = one(world);
            given(world, until_none(|| it.next().map(&one), sum_iter));
        },
    );
    Use {
        before: vec!["untilNone", "mapIter"],
        after: vec!["sumIter"],
        ..used
    }
}

fn rfold() -> Use {
    let given = |world: &World, value| world.happens(Event::Given(Some(value)));
    let used = whole(
        |it| format!("{it}.rfold(1, |a, _| a);"),
        "foldIter",
        move |it, world| it.rfold((), |(), value| given(world, value)),
        move |it, world| values_of(&mut rev_iter(it), |value| given(world, value)),
    );
    let before = vec!["foldIter", "revIter"];
    Use { before, ..used }.of(Ends::Both)
}

fn from_end() -> Vec<Use> {
    let any = || nth_back(Count::Any);
    let of_both = [
        once(next_back()),
        once(nth_back(Count::One)),
        once(rfind()),
        rfold(),
        rfold().after(next()),
        held(vec![next_back(), next()]),
        held(vec![next_back(), any(), any(), next_back()]),
        held(vec![rfind(), rfind(), next_back()]),
        held(in_turn(next_back, next)),
    ];
    let counted = [
        once(rposition()),
        held(vec![rposition(), next(), rposition()]),
    ];
    let of_both = of_both.map(|used| used.of(Ends::Both));
    let counted = counted.map(|used| used.of(Ends::Counted));
    of_both.into_iter().chain(counted).collect()
}

fn in_turn(first: fn() -> Ask, second: fn() -> Ask) -> Vec<Ask> {
    (0..8)
        .map(|turn| if turn % 2 == 0 { first() } else { second() })
        .collect()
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
        collected(),
        written(),
        summed(),
    ];
    let asks = COUNTS.map(nth).into_iter().chain([next(), any()]);
    let twice = COUNTS.map(|count| held(vec![next(), nth(count), nth(count), next()]));
    let others = [held(vec![next(), next()]), held(vec![any(), any(), next()])];
    let held = twice.into_iter().chain(others);
    whole
        .into_iter()
        .chain(asks.map(once))
        .chain(held)
        .chain(from_end())
        .collect()
}

pub fn resumed(ends: Ends) -> Vec<Vec<Ask>> {
    let from_end = match ends {
        Ends::Front => vec![],
        Ends::Both | Ends::Counted => vec![
            vec![next_back(), next(), next_back()],
            in_turn(next, next_of_rev),
            vec![
                nth_back(Count::Zero),
                nth(Count::One),
                nth_of_rev(Count::Two),
            ],
            vec![
                next(),
                nth_of_rev(Count::Any),
                next(),
                nth_back(Count::Zero),
            ],
            vec![rfind(), any(), next_back(), next()],
            vec![any(), any_of_rev(), next(), next_back()],
        ],
    };
    let counted = match ends {
        Ends::Front | Ends::Both => vec![],
        Ends::Counted => vec![vec![rposition(), next(), rposition(), next_back()]],
    };
    let forwards = vec![
        vec![next(), next()],
        vec![nth(Count::Zero), next(), nth(Count::Zero)],
        vec![nth(Count::Two), next(), nth(Count::Two)],
    ];
    let every = forwards.into_iter().chain(from_end).chain(counted);
    every.collect()
}
