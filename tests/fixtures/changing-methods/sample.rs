#[derive(Clone, PartialEq)]
pub struct Counter {
    pub turns: u32,
    pub seen: Vec<u32>,
}

impl Counter {
    pub fn new(turns: u32) -> Self {
        Counter {
            turns,
            seen: Vec::new(),
        }
    }

    pub fn turn(&mut self) {
        self.turns += 1;
    }

    pub fn turned(&mut self, by: u32) -> u32 {
        self.turns += by;
        self.seen.push(self.turns);
        self.turns
    }

    pub fn twice(&mut self, by: u32) -> u32 {
        self.turn();
        let first = self.turned(by);
        first * 10 + self.turned(by + 1)
    }

    pub fn count(&self) -> u32 {
        self.turns
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.turns / 2);
    }

    pub fn last(&mut self) -> Option<u32> {
        self.seen.pop()
    }

    pub fn swap_first(&mut self, with: u32) -> bool {
        if self.seen.is_empty() {
            return false;
        }
        self.seen[0] = with;
        (*self).turns = with;
        true
    }

    pub fn counted_down(&mut self) -> u32 {
        if self.turns == 0 {
            return 0;
        }
        self.turns -= 1;
        self.counted_down() + 1
    }

    pub fn copied(&mut self) -> Counter {
        let copy = self.clone();
        self.turn();
        self.seen.push(1);
        copy
    }

    pub fn is_same(&mut self, other: &Counter) -> bool {
        *self == *other && read(self) == other.count()
    }

    pub fn with(mut self, by: u32) -> Self {
        self.turned(by);
        self
    }
}

fn read(counter: &Counter) -> u32 {
    counter.turns
}

#[derive(Clone, Copy, PartialEq)]
pub enum Light {
    Red,
    Green,
}

impl Light {
    pub fn switch(&mut self) -> Light {
        *self = match self {
            Light::Red => Light::Green,
            Light::Green => Light::Red,
        };
        *self
    }

    pub fn is_red(&self) -> bool {
        *self == Light::Red
    }

    pub fn stop(&mut self) {
        if !self.is_red() {
            self.switch();
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum Shape {
    Empty,
    Square(u32),
    Path(Vec<u32>),
}

impl Shape {
    pub fn grow(&mut self, by: u32) -> u32 {
        *self = match self {
            Shape::Empty => Shape::Square(by),
            Shape::Square(side) => Shape::Square(*side + by),
            Shape::Path(steps) => {
                let mut steps = steps.clone();
                steps.push(by);
                Shape::Path(steps)
            }
        };
        self.size()
    }

    pub fn size(&self) -> u32 {
        match self {
            Shape::Empty => 0,
            Shape::Square(side) => *side,
            Shape::Path(steps) => {
                let mut size = 0;
                for step in steps {
                    size += *step;
                }
                size
            }
        }
    }

    pub fn grow_twice(&mut self) {
        self.grow(1);
        self.grow(2);
    }

    pub fn is_empty(&mut self) -> bool {
        *self == Shape::Empty
    }
}

pub struct Room {
    pub light: Light,
    pub counters: Vec<Counter>,
    pub shape: Shape,
    pub counter: Counter,
}

impl Room {
    pub fn new(turns: u32) -> Self {
        Room {
            light: Light::Red,
            counters: vec![Counter::new(turns), Counter::new(1)],
            shape: Shape::Empty,
            counter: Counter::new(turns + 1),
        }
    }

    pub fn change(&mut self, index: usize) -> u32 {
        self.light.switch();
        self.shape.grow_twice();
        self.counter.turn();
        self.counters[index].turned(3) + self.counters[index].count() * 10 + self.shape.grow(4)
    }

    pub fn seconds(&self) -> u32 {
        if self.light.is_red() { 30 } else { 0 }
    }

    fn at(&mut self, step: u32) -> usize {
        self.counter.turned(step);
        1
    }
}

pub struct Link {
    pub next: Option<&'static Chain>,
    pub value: u32,
}

pub struct Chain {
    pub first: Link,
    pub count: u32,
}

impl Link {
    pub fn raise(&mut self, by: u32) -> u32 {
        self.value += by;
        self.value
    }
}

impl Chain {
    pub fn raise(&mut self) -> u32 {
        self.first.raise(1);
        self.first.raise(self.count) + self.first.value
    }
}

struct Pointer {
    at: usize,
}

impl Pointer {
    fn moved(&mut self, value: u32) -> u32 {
        self.at += 1;
        value
    }
}

pub fn of_variable(a: u32) -> u32 {
    let mut counter = Counter::new(a);
    counter.turn();
    let turned = counter.turned(2);
    counter.twice(turned) + counter.count()
}

pub fn of_parameter(mut counter: Counter, by: u32) -> Counter {
    counter.turned(by);
    counter.turned(by);
    counter
}

pub fn read_before(a: u32) -> u32 {
    let mut counter = Counter::new(a);
    counter.turns * 100 + counter.turned(2) * 10 + counter.turns
}

pub fn in_arguments(a: u32) -> u32 {
    let mut counter = Counter::new(a);
    sum(counter.turns, counter.turned(1), counter.count(), counter.turned(1))
}

fn sum(a: u32, b: u32, c: u32, d: u32) -> u32 {
    a * 1000 + b * 100 + c * 10 + d
}

pub fn with_itself(a: u32) -> u32 {
    let mut counter = Counter::new(a);
    counter.turned(counter.count());
    counter.turned(counter.turns * 2)
}

pub fn of_elements(a: u32, index: usize, other: usize) -> Vec<Counter> {
    let mut counters = vec![Counter::new(a), Counter::new(a + 1)];
    let sum = counters[index].turned(1) + counters[other].turned(2);
    counters[index].turned(sum);
    counters[0].turn();
    counters
}

pub fn order_of_index(room: Room, index: usize, zero: u32) -> u32 {
    let mut room = room;
    room.counters[index].turned(10 / zero)
}

pub fn order_of_places(a: u32) -> u32 {
    let mut room = Room::new(a);
    let mut counters = vec![Counter::new(5), Counter::new(6)];
    counters[room.at(1)].turned(room.counter.turned(10)) + room.counter.turns
}

pub fn place_after_value(a: u32) -> u32 {
    let mut pointer = Pointer { at: 0 };
    let mut values = vec![a, a, a];
    values[pointer.at] = pointer.moved(7);
    values[pointer.at] += pointer.moved(5);
    values[0] + values[1] * 10 + values[2] * 100
}

pub fn in_conditions(a: u32) -> u32 {
    let mut counter = Counter::new(a);
    let mut rounds = 0;
    while counter.turned(1) < 8 {
        rounds += 1;
        if counter.turned(1) % 3 == 0 && counter.turned(1) > 4 {
            rounds += 10;
        }
    }
    rounds * 100 + counter.turns
}

pub fn in_match(a: u32) -> u32 {
    let mut counter = Counter::new(a);
    match counter.turned(1) {
        1 => counter.turned(5),
        2 => counter.turns,
        turned => turned * counter.turned(1),
    }
}

pub fn returned(a: u32) -> Option<u32> {
    let mut counter = Counter::new(a);
    counter.turned(1);
    counter.last()?;
    counter.turned(2);
    counter.last()
}

pub fn copies(a: u32) -> bool {
    let mut counter = Counter::new(a);
    counter.turned(1);
    let copy = counter.copied();
    counter.seen[0] = 0;
    let mut same = counter.clone();
    copy.seen[0] == a + 1 && copy.seen.len() == 1 && same.is_same(&counter)
}

pub fn lights(a: u32) -> u32 {
    let mut light = Light::Red;
    let mut red = 0;
    for _ in 0..a {
        if light.switch() == Light::Red {
            red += 1;
        }
    }
    let mut other = light;
    other.stop();
    if other.is_red() && !light.is_red() { red + 100 } else { red }
}

pub fn shapes(a: u32) -> u32 {
    let mut shape = Shape::Path(vec![a]);
    let old = shape.clone();
    shape.grow_twice();
    let mut shapes = vec![Shape::Empty, shape];
    shapes[0].grow(5);
    let grown = shapes[1].grow(shapes_size(&old)) + shapes[0].size();
    if Shape::is_larger(&shapes[1], &old) { grown } else { 0 }
}

fn shapes_size(shape: &Shape) -> u32 {
    shape.size()
}

impl Shape {
    fn is_larger(&self, other: &Self) -> bool {
        self.size() > other.size()
    }
}

pub fn rooms(a: u32, index: usize) -> u32 {
    let mut room = Room::new(a);
    room.change(index) + room.seconds() + room.counter.count() * 1000
}

pub fn chains(a: u32) -> u32 {
    let mut chain = Chain {
        first: Link {
            next: None,
            value: a,
        },
        count: 2,
    };
    let raised = chain.first.raise(chain.count);
    chain.raise() * 100 + raised * 10 + chain.first.value
}

pub fn chained(a: u32) -> u32 {
    let mut counter = Counter::new(a).with(1).with(2);
    counter.reset();
    counter.swap_first(4);
    counter.turned(3);
    counter.swap_first(a);
    counter.counted_down() + counter.count()
}

pub fn overwritten(a: u32) -> bool {
    let mut shape = Shape::Empty;
    let empty = shape.is_empty();
    shape.grow(a);
    empty && !shape.is_empty()
}
