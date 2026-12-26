use animals::{Duck, Swim, Walk};
use engines::Move as _;

pub mod animals {
    pub trait Walk {
        fn go(&self) -> u32;

        fn name(&self) -> u32 {
            self.go() + 1
        }

        fn end(self) -> u32;
    }

    pub trait Swim {
        fn go(&self) -> u32;

        fn name(&self) -> u32 {
            Self::go(self) * 2
        }
    }

    #[derive(Clone)]
    pub struct Duck {
        pub speed: u32,
        pub name: u32,
    }

    impl Duck {
        pub fn go(&self) -> u32 {
            self.speed * 100
        }

        pub fn end(&self) -> u32 {
            5000 + self.hidden()
        }

        pub fn move_by(&self, by: u32) -> u32 {
            by + 7
        }

        fn hidden(&self) -> u32 {
            1
        }
    }

    impl Walk for Duck {
        fn go(&self) -> u32 {
            self.name + 40
        }

        fn end(self) -> u32 {
            self.speed
        }
    }

    impl Swim for Duck {
        fn go(&self) -> u32 {
            self.go() + self.speed * 3 + Walk::go(self)
        }
    }
}

mod engines {
    use super::animals::Duck;

    pub trait Move {
        fn move_by(&mut self, by: u32) -> u32;

        fn hidden(&self) -> u32;
    }

    impl Move for Duck {
        fn move_by(&mut self, by: u32) -> u32 {
            self.speed += by;
            self.speed
        }

        fn hidden(&self) -> u32 {
            2
        }
    }

    pub trait Ended {
        fn end(self) -> u32;
    }

    impl Ended for Duck {
        fn end(self) -> u32 {
            60
        }
    }

    pub fn ends(duck: Duck) -> u32 {
        duck.clone().end() * 100 + super::animals::Walk::end(duck)
    }
}

mod boats {
    pub use super::engines::Ended as _;

    #[derive(Clone)]
    pub enum Boat {
        Still,
        Fast(u32),
    }

    impl Boat {
        pub fn go(&self) -> u32 {
            9
        }
    }
}

mod harbor {
    use super::animals::Duck;
    use super::boats::*;

    pub fn left(duck: Duck) -> u32 {
        let behind = &duck;
        let kept = behind.end();
        duck.end() + kept
    }

    pub fn moored(a: u32) -> Boat {
        match a % 2 {
            0 => Boat::Still,
            _ => Boat::Fast(a),
        }
    }
}

use boats::Boat;

impl Walk for Boat {
    fn go(&self) -> u32 {
        match self {
            Boat::Still => 1,
            Boat::Fast(speed) => *speed,
        }
    }

    fn end(self) -> u32 {
        8
    }
}

impl Swim for Boat {
    fn go(&self) -> u32 {
        self.go() + 70
    }

    fn name(&self) -> u32 {
        Walk::name(self) + Swim::go(self)
    }
}

fn of_both<T: Walk + Swim>(value: &T) -> u32 {
    Walk::go(value)
        + <T as Swim>::go(value) * 2
        + Walk::name(value) * 3
        + <T as Swim>::name(value) * 5
}

fn walked(value: &dyn Walk) -> u32 {
    value.go() + value.name() * 2
}

fn swum(value: &dyn Swim) -> u32 {
    value.go() + value.name() * 2
}

pub fn of_a_struct(a: u32) -> u32 {
    let duck = Duck { speed: a, name: 2 };
    let own = duck.go() + duck.name;
    own + Walk::go(&duck) * 3 + Swim::go(&duck) * 5 + Walk::name(&duck) * 7 + Swim::name(&duck)
}

pub fn of_an_enum(a: u32) -> u32 {
    let boat = harbor::moored(a);
    boat.go() + Walk::go(&boat) * 100 + Swim::go(&boat) * 1000 + boat.end()
}

pub fn of_bounds(a: u32) -> u32 {
    let duck = Duck { speed: a, name: 2 };
    let boxed: Box<dyn Swim> = Box::new(duck.clone());
    of_both(&duck) + walked(&duck) * 100 + swum(&duck) * 10000 + boxed.go()
}

pub fn first_by_value(a: u32) -> u32 {
    let duck = Duck { speed: a, name: 2 };
    let behind = &duck;
    let kept = behind.end();
    kept * 100 + (*behind).clone().end()
}

pub fn first_by_change(a: u32) -> u32 {
    let mut duck = Duck { speed: a, name: 2 };
    let own = duck.move_by(1);
    let behind = &mut duck;
    let changed = behind.move_by(10);
    let explicit = (*behind).move_by(100);
    own + changed * 1000 + explicit * 100000 + duck.speed + duck.hidden()
}

pub fn first_in_scope(a: u32) -> u32 {
    let duck = Duck { speed: a, name: 2 };
    engines::ends(duck.clone()) + harbor::left(duck) * 10000
}

struct Held<T> {
    value: T,
}

impl Held<u32> {
    fn go(&self) -> u32 {
        self.value + 1
    }
}

impl Swim for Held<bool> {
    fn go(&self) -> u32 {
        match self.value {
            true => 10,
            false => 20,
        }
    }
}

pub fn of_instances(a: u32) -> u32 {
    let own = Held { value: a };
    let other = Held { value: a > 2 };
    own.go() * 100 + other.go() + other.name()
}

trait Named {
    fn named(&self) -> u32;
}

#[derive(Clone, Copy)]
struct Label {
    number: u32,
}

struct Secret {
    number: u32,
}

struct Wrapped<T> {
    inside: T,
}

impl Named for Label {
    fn named(&self) -> u32 {
        self.number + 1
    }
}

impl<T: Named> Named for Wrapped<T> {
    fn named(&self) -> u32 {
        self.inside.named() * 2
    }
}

struct Crate<T> {
    content: T,
}

trait Weigh {
    fn weigh(&self) -> u32;

    fn weigh_twice(&self) -> u32 {
        self.weigh() * 2
    }
}

trait Measure {
    fn weigh(&self) -> u32;

    fn measured(&self) -> u32 {
        self.weigh() + 5
    }
}

trait Count {
    fn weigh(&self) -> u32;
}

impl<T: Copy> Weigh for Crate<T> {
    fn weigh(&self) -> u32 {
        1
    }
}

impl Weigh for Crate<Secret> {
    fn weigh(&self) -> u32 {
        self.content.number + 10
    }
}

impl Measure for Crate<String> {
    fn weigh(&self) -> u32 {
        self.content.len() as u32 + 100
    }
}

impl<T> Crate<Vec<T>>
where
    T: Clone + PartialEq,
{
    fn weigh(&self) -> u32 {
        self.content.len() as u32 + 1000
    }
}

impl Count for Crate<Vec<Secret>> {
    fn weigh(&self) -> u32 {
        self.content.len() as u32 + 2000
    }
}

pub fn of_copied_types(a: u32) -> u32 {
    let text = Crate {
        content: String::from("ab"),
    };
    let label = Crate {
        content: Label { number: a },
    };
    let secret = Crate {
        content: Secret { number: a },
    };
    let own = text.weigh() + label.weigh() * 1000 + secret.weigh() * 10000;
    own + text.measured() + label.weigh_twice() * 1000 + secret.weigh_twice() * 1000000
}

pub fn of_types_in_a_path(a: u32) -> u32 {
    let label = Crate {
        content: Label { number: a },
    };
    let secret = Crate {
        content: Secret { number: a },
    };
    let own = Weigh::weigh(&label) + Crate::<Secret>::weigh(&secret) * 10;
    let secrets = Some(secret);
    let labels = Some(label);
    let of_secrets = secrets.map(|kept| <Crate<Secret> as Weigh>::weigh(&kept));
    let of_labels = labels.map(|kept| Weigh::weigh_twice(&kept));
    own + of_secrets.unwrap_or(0) * 1000 + of_labels.unwrap_or(0) * 100000
}

pub fn of_types_inside(a: u32) -> u32 {
    let numbers = Crate { content: vec![a] };
    let secrets = Crate {
        content: vec![Secret { number: a }],
    };
    let mut open = Crate { content: 250 };
    let copied = open.weigh();
    for _ in 0..a {
        open.content = open.content ^ (open.content << 1);
    }
    let left: u8 = open.content;
    numbers.weigh() + secrets.weigh() * 10 + copied * 100000 + left as u32 * 1000000
}

struct Shelf<T> {
    held: T,
}

impl<T: Named> Weigh for Shelf<T> {
    fn weigh(&self) -> u32 {
        self.held.named()
    }
}

impl<T> Measure for Shelf<Wrapped<T>> {
    fn weigh(&self) -> u32 {
        7
    }
}

fn weigh_any<T: Named>(held: T) -> u32 {
    Shelf { held }.weigh()
}

pub fn of_bounds_through_impls(a: u32) -> u32 {
    let label = Label { number: a };
    let secret = Wrapped {
        inside: Secret { number: a },
    };
    let own = Shelf { held: label }.weigh() + Shelf { held: secret }.weigh() * 100;
    own + weigh_any(label) * 1000
}

struct Pair<T, U> {
    first: T,
    second: U,
}

impl<T> Weigh for Pair<T, T> {
    fn weigh(&self) -> u32 {
        1
    }
}

impl Measure for Pair<u32, bool> {
    fn weigh(&self) -> u32 {
        self.first + 2
    }
}

trait Holds {
    fn held(&self) -> u32;
}

impl Holds for Label {
    fn held(&self) -> u32 {
        self.number * 2
    }
}

struct Kept {
    inside: Box<dyn Holds>,
}

struct Sent<T> {
    content: T,
}

impl<T: Send> Weigh for Sent<T> {
    fn weigh(&self) -> u32 {
        3
    }
}

impl Measure for Sent<Kept> {
    fn weigh(&self) -> u32 {
        self.content.inside.held()
    }
}

pub fn of_impls_that_rust_rules_out(a: u32) -> u32 {
    let mixed = Pair { first: a, second: a > 3 };
    let equal = Pair { first: a, second: a };
    let kept = Sent {
        content: Kept { inside: Box::new(Label { number: a }) },
    };
    mixed.weigh() + equal.weigh() * 100 + kept.weigh() * 1000
}
