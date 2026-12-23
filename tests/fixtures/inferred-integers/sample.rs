use std::collections::HashMap;
use std::ops::Add;

pub struct Pair<T, U> {
    first: T,
    second: U,
}

impl<T> Pair<T, bool> {
    fn with(first: T) -> Self {
        Pair {
            first,
            second: true,
        }
    }
}

pub enum Step<T> {
    Stay,
    Go(T),
    Back { by: T },
}

fn same<T>(value: T) -> T {
    value
}

fn sum<T: Add<Output = T>>(first: T, second: T) -> T {
    first + second
}

fn larger<T: PartialOrd>(first: T, second: T) -> T {
    if first > second { first } else { second }
}

fn drop_it<T>(value: T) {}

pub fn above(over: bool) -> bool {
    let mut count = 2147483647;
    if over {
        count += 1;
    }
    count > 0
}

pub fn below(over: bool) -> bool {
    let mut count = -2147483648;
    if over {
        count -= 1;
    }
    count < 0
}

pub fn opposite(over: bool) -> bool {
    let count = if over { -2147483648 } else { -2147483647 };
    -count > 0
}

pub fn chain(over: bool) -> bool {
    let first = if over { 65536 } else { 32767 };
    let second = first;
    let third = second * 32768;
    let fourth = third + 1;
    fourth > first
}

pub fn literals() -> bool {
    1 < 2 && 1 + 2 == 3 && -7 / 2 == -3 && -7 % 3 == -1 && 2 - 3 < 0 && --5 != -5
}

pub fn unused(over: bool) -> bool {
    let first = 7;
    let second = first;
    1;
    -1;
    1 + 2;
    same(3);
    drop_it(4);
    over
}

pub fn declared_first(over: bool) -> bool {
    let count;
    if over {
        count = 2147483647;
    } else {
        count = 2;
    }
    count + 1 > 0
}

pub fn from_match(over: bool, a: u8) -> bool {
    let count = match a {
        0 => 1,
        1 => 2147483647,
        _ => 3,
    };
    count + (if over { 1 } else { 0 }) > 0
}

pub fn from_block(over: bool) -> bool {
    let count = {
        let inside = if over { 2147483647 } else { 5 };
        inside
    };
    count + 1 > 0
}

pub fn from_break(over: bool) -> bool {
    let count = loop {
        if over {
            break 2147483647;
        }
        break 5;
    };
    count + 1 > 0
}

pub fn matched(over: bool) -> bool {
    match 5 {
        5 => {}
        _ => return false,
    }
    let count = if over { 2147483647 } else { -3 };
    match count {
        -3 => true,
        0 => false,
        other => other + 1 > 0,
    }
}

pub fn ranges(turns: u8) -> usize {
    let mut lengths = Vec::new();
    for _ in 0..3 {
        lengths.push(true);
    }
    let mut total = 2147483640;
    for index in 0..=3 {
        if lengths.len() < 100 {
            lengths.push(turns > 7);
        }
        total += index;
    }
    for index in 0..3 {
        if turns > 7 {
            total -= index - 3;
        }
    }
    lengths.len()
}

pub fn elements(over: bool) -> bool {
    let listed = vec![1, 2147483646];
    let repeated = vec![1; 3];
    let mut pushed = Vec::new();
    pushed.push(listed[1]);
    pushed[0] += repeated[2];
    if over {
        pushed[0] += repeated[0];
    }
    pushed[0] > 0
}

pub fn entries(over: bool) -> bool {
    let mut counts = HashMap::new();
    counts.insert(1, 2147483646);
    counts.insert(-1, 1);
    let sum = counts[&1] + counts[&-1];
    let more = match counts.get(&2) {
        Some(more) => *more,
        None => 0,
    };
    if over { sum + 1 > more } else { sum > more }
}

pub fn options(over: bool) -> bool {
    let some = if over { Some(2147483647) } else { None };
    match some {
        Some(count) => count + 1 > 0,
        None => some == None,
    }
}

pub fn results(over: bool) -> bool {
    let result = if over { Ok(2147483647) } else { Err(-1) };
    match result {
        Ok(count) => count + 1 > 0,
        Err(count) => count < 0,
    }
}

pub fn fields(over: bool) -> bool {
    let mut pair = Pair {
        first: 2147483647,
        second: over,
    };
    let other = Pair::with(1);
    if pair.second && other.second {
        pair.first += other.first;
    }
    pair.first > 0
}

pub fn variants(which: u8) -> bool {
    let step = match which {
        0 => Step::Stay,
        1 => Step::Go(2147483647),
        2 => Step::Back { by: 2147483647 },
        _ => Step::Go(0),
    };
    match step {
        Step::Stay => true,
        Step::Go(count) => count + 1 > 1,
        Step::Back { by } => -by - 2 < 0,
    }
}

pub fn functions(over: bool) -> bool {
    let largest = larger(1, 2147483647);
    let more = if over { same(1) } else { same(-1) };
    sum(largest, more) > 0
}

pub fn references(over: bool) -> bool {
    let count = if over { 2147483647 } else { 3 };
    let borrowed = &count;
    let copied = borrowed.clone();
    borrowed + 1 > copied
}
