use std::collections::HashMap;

pub fn traced(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .map(|value| {
            println!("map {}", value);
            value * 2
        })
        .filter(|doubled| {
            println!("filter {}", doubled);
            doubled % 3 != 0
        })
        .map(|kept| {
            println!("keep {}", kept);
            kept + 1
        })
        .collect()
}

pub fn first_above(values: &[i32], limit: i32) -> Option<i32> {
    for value in values.iter().map(|value| value * 2).filter(|value| value % 3 == 0) {
        if value > limit {
            return Some(value);
        }
    }
    None
}

pub fn total(values: &[Option<i32>]) -> Option<i32> {
    let mut sum = 0;
    for value in values.iter().map(|value| {
        println!("asked");
        *value
    }) {
        sum += value?;
    }
    Some(sum)
}

pub fn flattened(values: &[Option<i32>]) -> Option<i32> {
    let first = values.iter().copied().next()??;
    Some(first)
}

pub fn labels(left: &[i32], right: &[i32]) -> i32 {
    let mut sum = 0;
    'outer: for a in left.iter().map(|a| a + 1) {
        for b in right.iter().copied().filter(|b| *b != 2) {
            if a == 5 {
                break 'outer;
            }
            if b == 3 && a == 3 {
                continue 'outer;
            }
            if b == 1 {
                continue;
            }
            match a {
                2 => break,
                4 => {
                    sum += 1000;
                    continue 'outer;
                }
                _ => {}
            }
            sum += a * b;
        }
        sum += 10;
    }
    sum
}

pub fn patterns(pairs: &[(i32, u8)]) -> i32 {
    let mut sum = 0;
    for (a, b) in pairs.iter().filter(|(a, _)| *a > 1) {
        sum += a * *b as i32;
    }
    for &(a, _) in pairs.iter().filter(|&&(_, b)| b > 1) {
        sum += a;
    }
    for (mut a, _) in pairs.iter().copied() {
        a += 1;
        sum += a;
    }
    for _ in pairs.iter().map(|(a, _)| a) {
        sum += 1;
    }
    sum + pairs.iter().map(|&(a, _)| a).sum::<i32>()
}

fn joined(a: i32, b: i32, c: i32) -> i32 {
    a * 10000 + b * 100 + c
}

fn or_none(a: i32, b: Option<i32>, c: i32) -> i32 {
    joined(a, b.unwrap_or(0), c)
}

pub fn sum_beside_changes(values: &[i32]) -> i32 {
    let mut n = 1;
    joined(
        n,
        values
            .iter()
            .map(|value| {
                n += value;
                n
            })
            .sum(),
        n,
    )
}

pub fn next_beside_changes(values: &[i32]) -> i32 {
    let mut n = 1;
    or_none(
        n,
        values
            .iter()
            .map(|value| {
                n += value;
                n
            })
            .next(),
        n,
    )
}

pub fn collect_beside_changes(values: &[i32]) -> i32 {
    let mut n = 1;
    let changed = (
        n,
        values
            .iter()
            .map(|value| {
                n += value;
                n
            })
            .collect::<Vec<i32>>(),
        n,
    );
    joined(changed.0, changed.1[1], changed.2)
}

pub fn index_beside_changes(values: &[i32]) -> i32 {
    let numbers = vec![10, 20, 30, 40, 50, 60, 70];
    let mut n = 0;
    numbers[n]
        + values
            .iter()
            .map(|value| {
                n += 1;
                *value
            })
            .sum::<i32>()
        + numbers[n]
}

pub fn types(values: &[u8]) -> i64 {
    let wide: u64 = values.iter().map(|value| *value as u64).sum();
    let ones: Vec<_> = values.iter().map(|_| 1).collect();
    let later = values.iter().map(|value| value % 2 == 0).collect();
    let collected = values.iter().filter(|value| **value > 1).cloned().collect::<Vec<_>>();
    let nested = vec![vec![1, 2], vec![3]];
    let inside = nested.iter().map(|numbers| numbers.iter().sum::<i64>());
    let negated = |number: i64| -number;
    wide as i64 + sum_of(&ones) + holding(later) + collected.len() as i64
        - inside.map(negated).sum::<i64>()
}

fn sum_of(numbers: &Vec<i64>) -> i64 {
    numbers.iter().sum()
}

fn holding(values: Vec<bool>) -> i64 {
    values.into_iter().filter(|value| *value).map(|_| 1).sum()
}

pub fn kept<T: Clone, U>(values: &[T], change: impl Fn(T) -> U, holds: impl Fn(&U) -> bool) -> Vec<U> {
    values.iter().cloned().map(change).filter(holds).collect()
}

pub fn used(limit: u8) -> usize {
    let words = vec!["a".to_string(), "bcd".to_string(), "ef".to_string()];
    let lengths = kept(&words, |word| word.len() as u8, |length| *length > limit);
    let mut found = HashMap::new();
    found.insert("lengths", lengths.iter().map(|length| *length as usize).collect::<Vec<_>>());
    let mut sum = 0;
    for (_, lengths) in &found {
        sum += lengths.iter().sum::<usize>();
    }
    sum
}

pub struct Basket {
    prices: Vec<u32>,
    factor: u32,
}

impl Basket {
    pub fn new(factor: u32) -> Basket {
        Basket { prices: vec![1, 2, 3], factor }
    }

    pub fn total(&self) -> u32 {
        self.prices.iter().map(|price| price * self.factor).sum()
    }

    pub fn doubled(&mut self) -> u32 {
        self.prices = self.prices.iter().map(|price| price * 2).collect();
        for price in self.prices.iter().filter(|price| **price > 2) {
            self.factor += price;
        }
        self.factor
    }

    pub fn into_prices(self) -> Vec<u32> {
        self.prices.into_iter().filter(|price| *price > 2).collect()
    }
}

pub fn small_sum(values: &[i8]) -> i8 {
    values
        .iter()
        .map(|value| {
            println!("add {}", value);
            value
        })
        .sum()
}

pub fn checked(values: Vec<u8>) -> u8 {
    let checked = values.into_iter().map(|value| {
        if value == 0 {
            panic!("no zero");
        }
        value
    });
    checked.filter(|value| *value > 1).sum()
}
