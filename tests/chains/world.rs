use std::cell::{Cell, RefCell};
use std::fmt::{Display, Formatter, Result};
use std::rc::Rc;
use std::sync::LazyLock;

pub type Value = u32;
pub type Place = u32;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Shown(Place, Value),
    Judged(Place, Value, bool),
    Listed(Place, Value, u32),
    Given(Option<Value>),
    Counted(usize),
    Found(bool),
    Position(Option<Value>),
}

impl Display for Event {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Event::Shown(place, value) => write!(f, "closure {place} is called with {value}"),
            Event::Judged(place, value, holds) => {
                write!(f, "closure {place} is called with {value}: {holds}")
            }
            Event::Listed(place, value, length) => {
                write!(f, "closure {place} is called with {value}: {length} values")
            }
            Event::Given(value) => write!(f, "gives {value:?}"),
            Event::Counted(count) => write!(f, "gives {count}"),
            Event::Found(found) => write!(f, "gives {found}"),
            Event::Position(position) => write!(f, "gives position {position:?}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Count {
    Zero,
    One,
    Two,
    Any,
}

pub const COUNTS: [Count; 4] = [Count::Zero, Count::One, Count::Two, Count::Any];

impl Count {
    pub fn rust(self, place: Place) -> String {
        match self {
            Count::Zero => "0".to_string(),
            Count::One => "1".to_string(),
            Count::Two => "2".to_string(),
            Count::Any => format!("n{place}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Input {
    Source(Place, u32),
    Count(Place, usize),
}

impl Display for Input {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Input::Source(place, length) => {
                write!(f, "source {place} has {:?}", numbered(*place, *length))
            }
            Input::Count(place, count) => write!(f, "n{place} is {count}"),
        }
    }
}

static VALUES: LazyLock<[Value; 256]> =
    LazyLock::new(|| std::array::from_fn(|index| index as Value));

fn numbered(place: Place, length: u32) -> Vec<Value> {
    (0..length).map(|index| place * 16 + index).collect()
}

#[derive(Default)]
pub struct World {
    seed: Cell<u64>,
    pub trace: RefCell<Vec<Event>>,
    pub input: RefCell<Vec<Input>>,
}

impl World {
    pub fn restart(&self, seed: u64) {
        self.seed.set(seed);
        self.trace.borrow_mut().clear();
        self.input.borrow_mut().clear();
    }

    pub fn happens(&self, event: Event) {
        self.trace.borrow_mut().push(event);
    }

    fn drawn(&self, place: Place, about: u32) -> u32 {
        let mixed = self.seed.get().wrapping_mul(0xd134_2543_de82_ef95)
            ^ (u64::from(place) << 32 | u64::from(about)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mixed = (mixed ^ mixed >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ mixed >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        (mixed >> 40) as u32
    }

    pub fn count(&self, count: Count, place: Place) -> usize {
        self.count_of(count, place, [0, 1, 2, 4])
    }

    pub fn step(&self, step: Count, place: Place) -> usize {
        self.count_of(step, place, [1, 2, 3, 5])
    }

    fn count_of(&self, count: Count, place: Place, any: [usize; 4]) -> usize {
        match count {
            Count::Zero => 0,
            Count::One => 1,
            Count::Two => 2,
            Count::Any => {
                let count = any[self.drawn(place, COUNT) as usize % 4];
                self.input.borrow_mut().push(Input::Count(place, count));
                count
            }
        }
    }

    fn length(&self, place: Place) -> u32 {
        let length = self.drawn(place, LENGTH) % 5;
        self.input.borrow_mut().push(Input::Source(place, length));
        length
    }

    pub fn source(&self, place: Place) -> Vec<Value> {
        numbered(place, self.length(place))
    }

    pub fn slice(&self, place: Place) -> &'static [Value] {
        let (first, length) = (place as usize * 16, self.length(place) as usize);
        &VALUES[first..first + length]
    }

    pub fn start(&self, place: Place) -> Value {
        let start = place * 16 + self.drawn(place, LENGTH) % 3;
        let count = Input::Count(place, start as usize);
        self.input.borrow_mut().push(count);
        start
    }

    pub fn ends(&self, place: Place) -> [Value; 2] {
        let first = [0, place * 16, Value::MAX - 4][self.drawn(place, HABIT) as usize % 3];
        let start = first + self.drawn(place, LENGTH) % 3;
        let end = first + self.drawn(place + 1, LENGTH) % 5;
        let inputs = [(place, start), (place + 1, end)];
        let inputs = inputs.map(|(place, end)| Input::Count(place, end as usize));
        self.input.borrow_mut().extend(inputs);
        [start, end]
    }

    pub fn showing(self: &Rc<Self>, place: Place) -> impl Fn(Value) + 'static + use<> {
        let world = Rc::clone(self);
        move |value| world.happens(Event::Shown(place, value))
    }

    pub fn judging(self: &Rc<Self>, place: Place) -> impl Fn(Value) -> bool + 'static + use<> {
        let world = Rc::clone(self);
        let is_for_all = self.drawn(place, HABIT) % 4 < 2;
        move |value| {
            let holds = is_for_all || !world.drawn(place, value).is_multiple_of(3);
            world.happens(Event::Judged(place, value, holds));
            holds
        }
    }

    pub fn keeping(
        self: &Rc<Self>,
        place: Place,
    ) -> impl Fn(Value) -> Option<Value> + 'static + use<> {
        let holds = self.judging(place);
        move |value| holds(value).then_some(value)
    }

    pub fn listing(self: &Rc<Self>, place: Place) -> impl Fn(Value) -> Vec<Value> + 'static {
        let world = Rc::clone(self);
        let habit = self.drawn(place, HABIT) % 4;
        move |value| {
            let length = match habit {
                0 => 1,
                1 => 2,
                2.. => world.drawn(place, value) % 3,
            };
            world.happens(Event::Listed(place, value, length));
            listed(value, length)
        }
    }
}

const COUNT: u32 = u32::MAX;
const LENGTH: u32 = u32::MAX - 1;
const HABIT: u32 = u32::MAX - 2;

fn listed(value: Value, length: u32) -> Vec<Value> {
    let first = value.wrapping_mul(3);
    (0..length).map(|k| first.wrapping_add(k)).collect()
}

pub fn list_in(value: Value) -> Vec<Value> {
    listed(value, value % 3)
}

pub fn option_in(value: Value) -> Option<Value> {
    (!value.is_multiple_of(3)).then_some(value)
}

pub fn paired(first: Value, second: Value) -> Value {
    first.wrapping_mul(31).wrapping_add(second)
}
