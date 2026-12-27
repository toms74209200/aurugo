#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    name: String,
    weight: u32,
}

fn weighed(name: &str, weight: u32) -> Item {
    Item {
        name: name.to_string(),
        weight,
    }
}

fn count(value: usize) -> usize {
    println!("count {value}");
    value
}

fn made(values: Vec<i32>) -> Vec<i32> {
    println!("made {}", values.len());
    values
}

fn traced(place: &str, value: i32) -> i32 {
    println!("{place} {value}");
    value
}

pub fn numbered(values: &[i32], items: Vec<Item>) {
    for (i, value) in values.iter().enumerate() {
        println!("{i} {value}");
    }
    for (i, _) in values.iter().enumerate() {
        println!("{i}");
    }
    for (_, value) in values.iter().enumerate() {
        println!("{value}");
    }
    for (_, _) in values.iter().enumerate() {
        println!("nothing");
    }
    for _ in values.iter().enumerate() {
        println!("nothing");
    }
    for pair in values.iter().enumerate() {
        println!("{} {}", pair.0, pair.1);
    }
    for (i, &value) in values.iter().enumerate() {
        println!("{}", i as i32 - value);
    }
    for (i, value) in values.iter().copied().enumerate() {
        println!("{}", i as i32 * value);
    }
    for (i, Item { name, weight }) in items.iter().enumerate() {
        println!("{i} {name} {weight}");
    }
    for (i, item) in items.into_iter().enumerate() {
        println!("{i} {item:?}");
    }
}

pub fn numbered_with_changes(mut values: Vec<i32>) {
    for (mut i, mut value) in values.clone().into_iter().enumerate() {
        i += 10;
        value *= 2;
        println!("{i} {value}");
    }
    for (i, value) in values.clone().iter().enumerate() {
        values[i] = value + values[0];
        values.push(*value);
    }
    println!("{values:?}");
    let mut left = vec![];
    for (i, value) in values.into_iter().enumerate() {
        values = vec![value];
        left = values;
        if i == 2 {
            break;
        }
    }
    println!("{left:?}");
}

pub fn numbers_kept(values: &[i32]) -> usize {
    let mut kept = 0;
    for (i, value) in values.iter().enumerate() {
        let add = |more: usize| i + more;
        kept += add(*value as usize);
        if kept > 100 {
            return kept;
        }
    }
    kept
}

pub fn indexes(values: &[i32]) -> usize {
    let mut last = 0;
    let mut sum = 0;
    for (i, value) in values.iter().enumerate() {
        if *value > 2 {
            last = i;
            continue;
        }
        sum += values.len() - i;
    }
    sum * 100 + last
}

pub fn numbered_text(text: &str) {
    for (i, c) in text.chars().enumerate() {
        println!("{i} {c}");
    }
    for (i, (at, c)) in text.char_indices().enumerate() {
        println!("{i} {at} {c}");
    }
    for (i, byte) in text.bytes().enumerate() {
        println!("{i} {byte}");
    }
    for (i, word) in text.split_whitespace().enumerate() {
        println!("{i} {word}");
    }
    for (i, line) in text.lines().enumerate().skip(1).take(2) {
        println!("{i} {line}");
    }
}

pub fn limits(values: &[i32]) {
    let traced = |value: &i32| traced("asked", *value);
    for n in 0..4 {
        let kept: Vec<i32> = values.iter().map(traced).take(n).collect();
        println!("take {n} {kept:?}");
        let kept: Vec<i32> = values.iter().map(traced).skip(n).collect();
        println!("skip {n} {kept:?}");
    }
    let past: i32 = values.iter().skip(100).sum();
    let all: i32 = values.iter().take(100).sum();
    println!("{past} {all}");
}

pub fn asked_again(values: &[i32]) {
    let mut skipped = values.iter().map(|value| traced("skip", *value)).skip(2);
    println!("not asked");
    println!("{:?}", skipped.next());
    println!("{:?}", skipped.next());
    let mut taken = values.iter().map(|value| traced("take", *value)).take(1);
    println!("{:?} {:?} {:?}", taken.next(), taken.next(), taken.next());
    let mut all = values.iter();
    let first: Vec<&i32> = (&mut all).take(2).collect();
    println!("{first:?} {:?}", all.next());
    let numbers: Vec<(usize, &i32)> = (&mut all).enumerate().collect();
    println!("{numbers:?} {:?}", all.next());
    let mut chained = values.iter().take(1).chain(values.iter().skip(4));
    println!(
        "{:?} {:?} {:?} {:?}",
        chained.next(),
        chained.next(),
        chained.next(),
        chained.next()
    );
}

pub fn shared_source(values: &[i32], more: &[i32]) {
    let mut all = more.iter();
    let pairs: Vec<(&i32, &i32)> = values.iter().take(2).zip(&mut all).collect();
    println!("{pairs:?} {:?}", all.next());
    let joined: Vec<&i32> = values.iter().take(1).chain(&mut all).collect();
    println!("{joined:?} {:?}", all.next());
    let mut state = 0;
    let mut own = values.iter().map(move |value| {
        state += value;
        state
    });
    println!("{:?}", own.next());
    let pairs: Vec<(i32, &i32)> = own.zip(more).collect();
    println!("{pairs:?} {state}");
}

pub fn pairs(values: &[i32], names: Vec<String>, text: &str) {
    for (value, name) in values.iter().zip(&names) {
        println!("{value} {name}");
    }
    for ((value, name), c) in values.iter().zip(names.iter()).zip(text.chars()) {
        println!("{value} {name} {c}");
    }
    for (i, (a, b)) in values.iter().zip(&values[1..]).enumerate() {
        println!("{i} {}", b - a);
    }
    for (value, (i, c)) in values.iter().copied().zip(text.char_indices()) {
        println!("{value} {i} {c}");
    }
    let sum: i32 = values.iter().zip(values).map(|(a, b)| a * b).sum();
    println!("{sum}");
    let long: Vec<(usize, String)> = values
        .iter()
        .zip(names)
        .enumerate()
        .filter(|&(i, (value, _))| i as i32 + value > 2)
        .map(|(i, (_, name))| (i, name))
        .collect();
    println!("{long:?}");
    let ordered: Vec<i32> = values
        .iter()
        .zip(values.iter().map(|value| traced("right", *value)))
        .map(|(a, b)| traced("both", a * 10 + b))
        .take(2)
        .collect();
    println!("{ordered:?}");
    let uneven = values
        .iter()
        .zip(Vec::<i32>::new())
        .map(|(a, b)| a + b)
        .sum::<i32>();
    println!("{uneven}");
}

pub fn chains(values: &[i32], more: Vec<i32>, items: Vec<Item>) {
    let all: Vec<&i32> = values
        .iter()
        .chain(&more)
        .chain(more.iter())
        .chain(values)
        .collect();
    println!("{all:?}");
    let owned: Vec<i32> = values
        .iter()
        .copied()
        .chain(more)
        .chain(vec![7, 8])
        .collect();
    println!("{owned:?}");
    let joined: Vec<Item> = items
        .iter()
        .cloned()
        .chain(vec![weighed("new", 1)])
        .collect();
    println!("{joined:?} {}", joined[0] == items[0]);
    let traced: i32 = values
        .iter()
        .map(|value| traced("first", *value))
        .chain(values.iter().map(|value| traced("second", *value)))
        .skip(2)
        .take(3)
        .sum();
    println!("{traced}");
    for (i, c) in "ab".chars().chain("cd".chars()).enumerate() {
        println!("{i} {c}");
    }
}

pub fn order(values: &[i32]) {
    let mut n = 1;
    let kept: Vec<i32> = made(vec![1, 2, 3])
        .into_iter()
        .map(|value| traced("map", value))
        .skip(count(1))
        .take(count(2))
        .chain(made(vec![4]))
        .collect();
    println!("{kept:?}");
    let changed: Vec<(i32, i32)> = values
        .iter()
        .copied()
        .skip({
            n += 1;
            n as usize
        })
        .zip(vec![n, n + 1, n + 2])
        .collect();
    println!("{changed:?} {n}");
    let mut limit = 3;
    let mut reading = values.iter().map(|value| value + limit).chain(vec![limit]);
    println!("{:?}", reading.next());
    println!("{:?}", reading.skip(4).next());
    limit += 1;
    println!("{limit}");
}

pub fn held<'a>(mut from: &'a i32, other: &'a i32, values: &[i32]) {
    let reading = values.iter().zip(values.iter().map(|value| value + *from));
    from = other;
    let read: Vec<(&i32, i32)> = reading.collect();
    println!("{read:?} {from}");
}

pub fn ended(divisors: &[i32], values: &[i32]) {
    let first = divisors.iter().map(|value| 100 / value).zip(&values[..2]);
    let pairs = values.iter().map(|value| (*value, value));
    let all: Vec<(i32, &i32)> = first.chain(pairs).collect();
    println!("{all:?}");
    let mut past = values
        .iter()
        .skip(4)
        .chain(values.iter().skip(usize::MAX))
        .skip(3);
    println!("{:?} {:?}", past.next(), past.next());
}

fn asked_in_step(values: &[i32], divisors: &[i32], text: &str, change: impl Fn(&i32) -> i32) {
    let shares: i32 = divisors
        .iter()
        .map(|value| 100 / traced("left", *value))
        .zip(values.iter().take(2).filter(|value| **value > 0))
        .map(|(a, b)| a * b)
        .sum();
    println!("{shares}");
    for (c, value) in text
        .chars()
        .filter(|c| traced("char", *c as i32) != 32)
        .zip(values.to_vec())
    {
        println!("{c} {value}");
    }
    let mut words = text.split(' ');
    let pairs: Vec<(&str, i32)> = (&mut words).zip(values.iter().map(change)).collect();
    println!("{pairs:?} {:?}", words.next());
}

pub fn asked_by_index(
    divisors: &[i32],
    values: &[i32],
    change: impl Fn(&i32) -> i32 + Copy,
    items: &[Item],
) {
    let share = |value: &i32| 100 / traced("share", *value);
    let sum: i32 = divisors
        .iter()
        .map(share)
        .zip(values)
        .map(|(a, b)| a + b)
        .sum();
    println!("{sum}");
    let all: Vec<(&i32, i32)> = values.iter().zip(divisors.iter().map(share)).collect();
    println!("{all:?}");
    for (a, b) in divisors.iter().map(share).zip(values.iter().map(change)) {
        println!("{a} {b}");
    }
    let mut calls = 0;
    let counted = values.iter().map(|value| {
        calls += value;
        calls
    });
    let numbered: Vec<((usize, i32), &Item)> = counted.enumerate().zip(items).collect();
    println!("{numbered:?} {calls}");
    let mut pairs = divisors
        .iter()
        .map(share)
        .zip(values.iter().map(change).skip(1));
    println!("{:?} {:?} {:?}", pairs.next(), pairs.next(), pairs.next());
    let past = values.iter().map(change).skip(9);
    let none: Vec<(i32, i32)> = values.iter().map(change).skip(1).zip(past).collect();
    println!("{none:?}");
    let mut late = values.iter().map(change).skip(1);
    println!("{:?}", late.next());
    let inner = values
        .iter()
        .map(change)
        .enumerate()
        .skip(1)
        .zip("ab".bytes().map(|b| b + 1));
    for (i, (value, ((at, inside), byte))) in late.zip(inner).enumerate() {
        println!("{i} {value} {at} {inside} {byte}");
    }
}

pub struct Loud(i32);

impl Loud {
    pub fn new(value: i32) -> Loud {
        Loud(value)
    }
}

impl Clone for Loud {
    fn clone(&self) -> Loud {
        Loud(100 / traced("clone", self.0))
    }
}

pub fn cloned_by_index(all: &[Loud], values: &[i32], text: &str) {
    for (own, value) in all.iter().cloned().zip(values) {
        println!("{} {value}", own.0);
    }
    for (c, own) in text.chars().zip(all.iter().cloned()) {
        println!("{c} {}", own.0);
    }
    for (value, own) in values.to_vec().into_iter().zip(all.iter().cloned()) {
        println!("{value} {}", own.0);
    }
}

pub fn in_steps(values: &[i32], divisors: &[i32]) {
    asked_in_step(values, divisors, "a bc d e f", |value| {
        10 / traced("change", *value)
    });
}

pub struct Shelf {
    items: Vec<Item>,
}

impl Shelf {
    pub fn new() -> Shelf {
        Shelf {
            items: vec![weighed("a", 3), weighed("b", 1), weighed("c", 2)],
        }
    }

    pub fn heaviest(&self) -> Option<usize> {
        let mut found: Option<(usize, u32)> = None;
        for (i, item) in self.items.iter().enumerate() {
            match found {
                Some((_, weight)) if weight >= item.weight => {}
                _ => found = Some((i, item.weight)),
            }
        }
        found.map(|(i, _)| i)
    }

    pub fn rising(&self) -> usize {
        let next = self.items.iter().skip(1);
        let rising = self
            .items
            .iter()
            .zip(next)
            .filter(|(a, b)| a.weight < b.weight);
        rising.map(|_| 1).sum()
    }

    pub fn take(&self, count: usize) -> Vec<Item> {
        self.items.iter().take(count).cloned().collect()
    }

    pub fn zip(&self, name: &str) -> usize {
        self.items.len() + name.len()
    }
}
