fn traced(value: i32) -> i32 {
    println!("traced {}", value);
    value
}

pub fn next_then_loop(values: Vec<i32>) -> usize {
    let mut changed = values.into_iter().map(|value| traced(value + 1));
    println!("made");
    let first = changed.next();
    println!("first {}", first.unwrap_or(0));
    let mut sum = 0;
    for value in &mut changed {
        sum += value;
        if value > 3 {
            break;
        }
    }
    println!("sum {}", sum);
    let left: Vec<i32> = changed.collect();
    left.len()
}

pub fn never_asked(values: &[i32]) -> i32 {
    let mut n = 1;
    let _unused = values.iter().map(|value| {
        n += value;
        n
    });
    n
}

pub fn subject_of_a_match(values: &[i32]) -> i32 {
    let mut asked = 0;
    let mut doubled = values
        .iter()
        .map(|value| {
            asked += 1;
            value * 2
        })
        .filter(|value| *value > 2);
    let first = match doubled.next() {
        Some(value) if value > 100 => 1,
        Some(value) => value,
        None => 0,
    };
    let both = match (doubled.next(), doubled.next()) {
        (Some(a), Some(b)) => a * 10 + b,
        _ => 7,
    };
    let mut sum = 0;
    while let Some(value) = doubled.next() {
        sum += value;
        if value == 10 {
            continue;
        }
        sum += 1;
    }
    if let Some(value) = doubled.next() {
        sum += value;
    }
    first * 10000 + both * 100 + sum * 10 + asked
}

pub fn conditions(values: &[i32]) -> i32 {
    let mut asked = 0;
    let mut turns = 0;
    let mut counted = values.iter().map(|value| {
        asked += 1;
        value
    });
    while counted.next().is_some() && traced(1) == 1 && counted.next().is_some() {
        turns += 1;
    }
    let mut other = values.iter().copied();
    let found = other.next() == Some(1) && other.next() == Some(3) || other.next() == Some(3);
    if found && other.next() == Some(4) {
        turns += 100;
    }
    turns * 10 + asked
}

pub fn operands(values: &[i32]) -> i32 {
    let mut iter = values.iter().copied();
    let calculated = iter.next().unwrap() - iter.next().unwrap() * iter.next().unwrap();
    let mut places = vec![0, 0, 0, 0, 0, 0, 0];
    let mut indexes = values.iter().map(|value| *value as usize);
    places[indexes.next().unwrap()] = indexes.next().unwrap() as i32;
    places[indexes.next().unwrap()] += indexes.next().unwrap() as i32;
    places.iter().sum::<i32>() * 100 + places[2] * 10 + places[3] + calculated
}

pub fn nested(values: &[i32]) -> i32 {
    let mut left = values.iter().copied();
    let mut sum = 0;
    while let Some(outer) = left.next() {
        for inner in &mut left {
            sum = sum * 10 + outer * inner;
            if inner % 2 == 0 {
                break;
            }
        }
    }
    sum
}

pub fn through_a_reference(values: &[i32]) -> i32 {
    let mut iter = values.iter();
    let borrowed = &mut iter;
    let first = borrowed.next().unwrap();
    let mut changed = borrowed.map(|value| value * 10);
    let second = changed.next().unwrap();
    first + second + iter.sum::<i32>() * 100
}

pub fn chosen(values: &[i32], others: &[i32], other: bool) -> i32 {
    let mut iter = if other { others.iter() } else { values.iter() };
    iter.next();
    let mut sum = 0;
    for value in iter {
        sum += value;
    }
    iter = others.iter();
    sum * 100 + iter.next().unwrap()
}

pub fn captured(values: &[i32], others: &[i32]) -> i32 {
    let mut iter = values.iter();
    let mut next = move || *iter.next().unwrap();
    iter = others.iter();
    let first = next() * 1000 + iter.next().unwrap() * 100;
    let mut others = others.iter();
    let products = values.iter().map(|value| value * others.next().unwrap());
    first + products.sum::<i32>() + next()
}

pub fn replaced_reference(values: &[i32]) -> i32 {
    let (one, two) = (1, 2);
    let mut factor = &one;
    let mut products = values.iter().map(|value| value * *factor);
    let first = products.next().unwrap();
    factor = &two;
    first * 1000 + products.sum::<i32>() * 10 + factor
}

pub fn replaced_beside_several_closures(values: &[i32]) -> i32 {
    let (one, two) = (1, 2);
    let mut factor = &one;
    let by = |value: &i32| value * *factor;
    let products = values.iter().map(by).filter(|value| *value > 1);
    let mut added = products.map(|value| value + 1);
    let mut next = || added.next().unwrap();
    factor = &two;
    next() * 100 + next() * 10 + factor
}

pub fn replaced_in_a_loop(values: &[i32]) -> i32 {
    let (one, two) = (1, 2);
    let mut factor = &one;
    let mut sum = 0;
    for value in values.iter().map(|value| value * *factor) {
        factor = &two;
        sum += value * *factor;
    }
    sum
}

pub fn names(iter: Vec<i32>) -> i32 {
    let next = iter.iter().copied();
    let mut map_iter = next.map(|value| value + 1);
    let values_of = map_iter.next().unwrap();
    let sum = values_of * 10;
    sum + map_iter.sum::<i32>()
}

pub struct Counter {
    count: i32,
}

impl Counter {
    pub fn new(count: i32) -> Counter {
        Counter { count }
    }

    pub fn next(&mut self) -> Option<i32> {
        self.count += 1;
        Some(self.count)
    }

    pub fn map(&self, change: impl Fn(i32) -> i32) -> i32 {
        change(self.count)
    }
}
