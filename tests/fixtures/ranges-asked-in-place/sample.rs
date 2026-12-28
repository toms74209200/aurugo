use std::ops::{Range, RangeFrom};

#[derive(Debug, Clone, PartialEq)]
pub struct Ids {
    pub fresh: RangeFrom<u8>,
    pub left: Range<i8>,
    pub parts: Vec<Range<i8>>,
    pub pair: (Range<i8>, u8),
    pub state: State,
}

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Counting(Range<i8>, usize),
    Done,
}

fn seen<T: std::fmt::Debug>(name: &str, value: T) -> T {
    println!("  {name} {value:?}");
    value
}

impl Ids {
    pub fn new(start: i8, end: i8) -> Ids {
        Ids {
            fresh: 252..,
            left: start..end,
            parts: vec![start..end, end..start],
            pair: (start..end, 0),
            state: State::Counting(start..end, 0),
        }
    }

    pub fn fresh(&mut self) -> u8 {
        self.fresh.next().unwrap()
    }

    fn ends(&mut self) -> (i8, Option<i8>, i8, Option<i8>, i8) {
        (
            self.left.start,
            self.left.next(),
            self.left.start,
            self.left.next_back(),
            self.left.end,
        )
    }

    fn several(&mut self, count: usize) -> Vec<i8> {
        self.left.by_ref().take(count).collect()
    }

    fn first_two(&mut self) -> Option<(i8, i8)> {
        let first = self.left.next()?;
        Some((first, self.left.next()?))
    }

    fn slot(&mut self) -> &mut Range<i8> {
        println!("  slot");
        &mut self.left
    }

    fn through_a_method(&mut self) -> Option<i8> {
        self.slot().next();
        self.slot().next_back()
    }

    pub fn of_a_field(&mut self) {
        println!("{:?}", self.ends());
        println!("{:?} {:?}", self.several(2), self.left);
        println!("{:?} {:?}", self.first_two(), self.left);
        println!("{:?} {:?}", self.through_a_method(), self.left);
    }

    pub fn of_a_part(&mut self) {
        let first = self.parts[seen("index", 1)].next();
        let second = self.parts[seen("index", 0)].by_ref().count();
        println!("{first:?} {second} {:?}", self.parts);
        println!("{:?} {:?}", self.pair.0.next_back(), self.pair.0.next());
        println!("{:?}", self.pair);
    }
}

impl State {
    fn step(&mut self) -> Option<i8> {
        match self {
            State::Counting(range, steps) => {
                *steps += 1;
                range.next();
                range.next()
            }
            State::Done => None,
        }
    }

    fn seek(&mut self, wanted: i8) -> bool {
        if let State::Counting(range, steps) = self {
            *steps += 10;
            return range.any(|number| number == wanted) && range.next_back().is_some();
        }
        false
    }

    pub fn run(&mut self, wanted: i8) {
        let mut copy = self.clone();
        println!("{:?} {}", copy.step(), copy == *self);
        println!("{:?}", self.step());
        println!("{self:?}");
        println!("{}", self.seek(wanted));
        println!("{self:?}");
        *self = State::Done;
        println!("{:?} {}", self.step(), self.seek(wanted));
    }
}

fn both(first: Option<i8>, second: Option<i8>) -> i8 {
    println!("  both {first:?} {second:?}");
    first.unwrap_or(0) / 2 - second.unwrap_or(1) / 2
}

pub fn in_the_order_written(range: &mut Range<i8>) {
    println!("{}", both(range.next(), range.next()));
    println!("{}", range.next() == Some(range.start));
    println!("{}", Some(range.start) == range.next());
    println!(
        "{:?} {range:?}",
        vec![range.next(), Some(range.start), range.next()]
    );
}

pub fn in_conditions(mut range: Range<i8>, limit: i8) {
    if range.start < limit && range.next().is_some() {
        println!("asked {range:?}");
    }
    if range.next().is_none() || range.next_back().is_none() {
        println!("at its end {range:?}");
    }
    match range.next() {
        Some(number) if number < range.start => println!("{number} before {}", range.start),
        Some(number) => println!("{number}"),
        None => println!("nothing at {}", range.start),
    }
    while let Some(number) = range.next() {
        println!("{number} {range:?}");
        range.end = range.end / 2 + 1;
    }
    println!("{range:?}");
}

pub fn in_loops(mut range: Range<i8>, limit: i8) {
    let before = range.clone();
    for number in range.by_ref() {
        if seen("first", number) >= limit {
            break;
        }
    }
    println!("{range:?} {}", range == before);
    for number in &mut range {
        if seen("second", number) > limit {
            break;
        }
    }
    println!("{range:?} {before:?}");
    for number in range {
        seen("rest", number);
    }
}

pub fn sought(range: &mut Range<i8>, wanted: i8) {
    println!("{}", range.any(|number| seen("any", number) == wanted));
    println!("{range:?}");
    println!("{:?}", range.find(|number| number % 2 == 0));
    println!("{:?}", range.position(|number| number % 3 == 0));
    println!("{range:?}");
    println!("{}", range.all(|number| number > wanted));
    println!("{range:?}");
}

pub fn through_chains(range: &mut Range<i8>, values: &[i8]) {
    println!("{:?}", range.by_ref().take(0).next());
    let pairs: Vec<(&i8, i8)> = values.iter().zip(range.by_ref()).collect();
    println!("{pairs:?} {range:?}");
    let small: Vec<i8> = range
        .by_ref()
        .take_while(|number| seen("number", *number) < 3)
        .collect();
    println!("{small:?} {range:?}");
    println!("{:?} {range:?}", range.by_ref().rev().take(1).last());
    println!(
        "{:?} {range:?}",
        range.by_ref().filter(|number| number % 2 != 0).min()
    );
    println!("{} {range:?}", range.by_ref().chain(0..2).count());
}

pub fn by_their_count(range: &mut Range<i8>, values: &[i8]) {
    println!("{} {}", range.by_ref().len(), range.len());
    println!("{:?} {range:?}", range.by_ref().enumerate().next_back());
    println!(
        "{:?} {range:?}",
        values.iter().zip(range.by_ref()).next_back()
    );
    println!(
        "{:?} {range:?}",
        range
            .by_ref()
            .chain(5..7)
            .rev()
            .filter(|number| *number < 5)
            .nth(1)
    );
}

pub fn captured(range: Range<i8>) {
    let mut lent = range.clone();
    let mut ask = |more: i8| lent.next().map(|number| number / 2 + more);
    println!("{:?} {:?}", ask(1), ask(2));
    println!("{lent:?}");
    let mut moved = range.clone();
    let mut own = move || moved.next_back();
    println!("{:?} {:?}", own(), own());
    let mut late = range.clone();
    let asks = (0..3).map(|turn| (turn, late.next()));
    println!("{:?}", asks.collect::<Vec<_>>());
    println!("{late:?} {range:?}");
}

pub fn without_an_end(numbers: &mut RangeFrom<u8>) {
    println!("{:?} {:?}", numbers.next(), numbers.nth(1));
    println!("{numbers:?}");
    println!("{:?}", numbers.by_ref().skip(1).take(2).collect::<Vec<_>>());
    println!("{numbers:?}");
    println!("{:?}", numbers.find(|number| number % 5 == 0));
}
