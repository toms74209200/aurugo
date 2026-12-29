use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Token {
    Number(u8),
    Word(String),
}

#[derive(Debug, Clone, Default)]
pub struct Index {
    lines: HashMap<String, Vec<u32>>,
    seen: HashSet<u8>,
    by_group: HashMap<u8, HashSet<u8>>,
}

fn shown<V: Debug>(map: &HashMap<u8, V>) -> String {
    let mut shown = format!("{} entries:", map.len());
    for key in 0..=255 {
        if let Some(value) = map.get(&key) {
            shown += &format!(" {key}={value:?}");
        }
    }
    shown
}

fn members(set: &HashSet<u8>) -> Vec<u8> {
    let mut found = Vec::new();
    for member in 0..=255 {
        if set.contains(&member) {
            found.push(member);
        }
    }
    found
}

fn traced(what: &str, number: u8) -> u8 {
    println!("  {what} {number}");
    number
}

fn squares(numbers: &[u8]) -> HashMap<u8, u8> {
    numbers
        .iter()
        .map(|number| (*number, number * number))
        .collect()
}

fn count_of(map: HashMap<char, usize>, set: HashSet<char>) -> usize {
    map.len() * 10 + set.len()
}

pub fn collected() {
    println!("{}", shown(&squares(&vec![1, 2, 3, 2])));
    let pairs = vec![(1, "first"), (2, "second"), (1, "last")];
    let by_type: HashMap<u8, &str> = pairs.iter().copied().collect();
    println!("{}", shown(&by_type));
    let turbofish = pairs.into_iter().collect::<HashMap<_, _>>();
    println!("{}", shown(&turbofish));
    let distinct = vec![3u8, 1, 3].into_iter().collect::<HashSet<_>>();
    println!(
        "{:?} {}",
        members(&distinct),
        vec!['a', 'a'].iter().collect::<HashSet<_>>().len()
    );
    println!(
        "{}",
        count_of(
            "hello".char_indices().map(|(at, c)| (c, at)).collect(),
            "hello".chars().collect()
        )
    );
    let index = Index {
        lines: "a b a"
            .split_whitespace()
            .zip(1..)
            .map(|(word, line)| (word.to_string(), vec![line]))
            .collect(),
        seen: (1..4).collect(),
        by_group: (0..2)
            .map(|group| (group, (group..group + 2).collect()))
            .collect(),
    };
    println!(
        "{:?} {:?} {:?}",
        index.lines["a"],
        members(&index.seen),
        members(&index.by_group[&1])
    );
    let mut empty: HashMap<u8, u8> = Vec::new().into_iter().collect();
    empty.insert(1, 2);
    println!("{}", shown(&empty));
}

fn halves(numbers: &[u8]) -> Option<HashMap<u8, u8>> {
    let halves = numbers
        .iter()
        .map(|number| match traced("half of", *number) % 2 {
            0 => Some((*number, number / 2)),
            _ => None,
        });
    halves.collect()
}

fn parsed(texts: &[&str]) -> Result<HashSet<u8>, std::num::ParseIntError> {
    let parsed = texts.iter().map(|text| {
        println!("  parse {text}");
        text.parse::<u8>()
    });
    parsed.collect()
}

pub fn stopped() {
    println!("{:?}", halves(&vec![2, 4]).map(|halves| shown(&halves)));
    println!("{:?}", halves(&vec![2, 3, 4]).is_none());
    println!(
        "{:?}",
        parsed(&vec!["1", "7"]).map(|numbers| members(&numbers))
    );
    println!(
        "{:?}",
        parsed(&vec!["1", "x", "2"]).map(|numbers| members(&numbers))
    );
    let nested = vec![Some(Ok((1, 'a'))), Some(Err("wrong")), None];
    let nested: Option<Result<HashMap<u8, char>, &str>> = nested.into_iter().collect();
    println!("{:?}", nested.map(|found| found.map(|map| map.len())));
}

pub fn iterated() {
    let set: HashSet<u8> = vec![5, 3, 9].into_iter().collect();
    println!("{:?} {:?}", set.iter().max(), set.iter().min());
    println!("{}", set.iter().map(|member| *member as u32).sum::<u32>());
    println!("{}", set.iter().filter(|member| **member > 3).count());
    let mut order = Vec::new();
    for member in &set {
        order.push(*member);
    }
    let collected: Vec<u8> = set.iter().copied().collect();
    println!(
        "{} {}",
        order == collected,
        set.iter().zip(&order).all(|(a, b)| a == b)
    );
    for (at, member) in set.iter().enumerate() {
        if order[at] != *member {
            println!("another order");
        }
    }
    let texts: HashSet<&str> = vec!["one", "three"].into_iter().collect();
    println!("{}", texts.iter().map(|text| text.len()).sum::<usize>());
    let larger: HashSet<u8> = set.iter().map(|member| member + 1).collect();
    println!("{:?} {:?}", members(&set), members(&larger));
}

pub fn extended() {
    let mut map = squares(&vec![1, 2]);
    map.extend(vec![(2, 20), (3, 30), (3, 33)]);
    println!("{}", shown(&map));
    let other = squares(&vec![3, 4]);
    map.extend(&other);
    println!("{} {}", shown(&map), shown(&other));
    map.extend(other);
    map.extend(map.clone());
    println!("{}", shown(&map));
    let pairs: HashSet<(u8, u8)> = vec![(7, 70), (8, 80)].into_iter().collect();
    map.extend(pairs);
    println!("{}", shown(&map));
    let mut set: HashSet<u8> = HashSet::new();
    set.extend(vec![1, 2, 2]);
    set.extend(&vec![4]);
    set.extend(vec![6, 7].iter().map(|number| number * 10));
    set.extend(9..11);
    set.extend(set.clone());
    let more = set
        .iter()
        .map(|member| member + 100)
        .collect::<HashSet<_>>();
    set.extend(&more);
    set.extend(more);
    println!("{:?}", members(&set));
}

fn moved(number: usize) -> usize {
    println!("  index {number}");
    number
}

fn made(numbers: &[u8]) -> Vec<u8> {
    println!("  made {}", numbers.len());
    numbers.to_vec()
}

pub fn places() {
    let mut sets: Vec<HashSet<u8>> = vec![HashSet::new(), HashSet::new()];
    sets[moved(1)].extend(made(&vec![1, 2]));
    let mut at = 0;
    sets[at].extend({
        at = 1;
        vec![7]
    });
    sets[at].extend(vec![3, 4].into_iter().map(|number| {
        at = 0;
        number + 10
    }));
    println!("{:?} {:?} {at}", members(&sets[0]), members(&sets[1]));
    let mut index = Index::default();
    index
        .lines
        .entry("a".to_string())
        .or_default()
        .extend(vec![1, 2]);
    index.seen.extend(vec![1, 2].iter());
    index
        .by_group
        .entry(traced("group", 1))
        .or_default()
        .extend(vec![traced("member", 5)]);
    let seen = index.seen.clone();
    index.by_group.entry(1).or_default().extend(seen);
    index
        .by_group
        .get_mut(&1)
        .unwrap()
        .extend(index.seen.iter().map(|member| member * 3));
    println!("{:?} {:?}", index.lines["a"], members(&index.by_group[&1]));
    let borrowed = &mut index;
    borrowed.by_group.extend(vec![(2, HashSet::new())]);
    borrowed.seen.extend(vec![200]);
    println!("{} {:?}", index.by_group.len(), members(&index.seen));
    let mut boxed = Box::new(squares(&vec![2]));
    boxed.extend(squares(&vec![3]));
    println!("{}", shown(&boxed));
    let mut wrapped = Some(vec![1u8].into_iter().collect::<HashSet<u8>>());
    if let Some(inside) = &mut wrapped {
        inside.extend(vec![2]);
    }
    println!("{:?}", wrapped.map(|inside| members(&inside)));
}

fn added(before: usize, now: usize, after: usize) {
    println!("{before} {now} {after}");
}

pub fn operands() {
    let mut set: HashSet<u8> = HashSet::new();
    added(
        set.len(),
        {
            set.extend(vec![1, 2]);
            set.len() * 10
        },
        set.len(),
    );
    let sizes = (set.len(), set.extend(vec![3]), set.len());
    println!("{} {}", sizes.0, sizes.2);
    let mut other: HashSet<u8> = HashSet::new();
    set.extend({
        other.extend(vec![8, 9]);
        other.clone()
    });
    other.insert(10);
    println!("{:?} {:?}", members(&set), members(&other));
}

pub fn closures() {
    let mut calls = 0;
    let mut map: HashMap<u8, u8> = HashMap::new();
    map.extend(
        vec![4, 5, 6]
            .iter()
            .filter(|number| traced("keeps", **number) != 5)
            .map(|number| {
                calls += 1;
                (traced("pairs", *number), calls)
            }),
    );
    println!("{} {calls}", shown(&map));
    let other = squares(&vec![4, 6]);
    map.extend(
        vec![4, 6]
            .into_iter()
            .map(|key| (key + 1, other[&key] + calls)),
    );
    println!("{}", shown(&map));
    let mut numbers = vec![1, 2, 3, 4].into_iter();
    let mut set = numbers.by_ref().take(2).collect::<HashSet<u8>>();
    set.extend(&mut numbers.by_ref().take(1));
    println!("{:?} {:?}", members(&set), numbers.next());
    let mut add = |more: Vec<u8>| set.extend(more);
    add(vec![11]);
    add(vec![12]);
    println!("{:?}", members(&set));
}

fn with_all(map: &mut HashMap<u8, u8>, texts: &[&str]) -> Result<usize, std::num::ParseIntError> {
    map.extend(vec![(0, texts[0].parse()?)]);
    let numbers = texts.iter().map(|text| text.parse::<u8>());
    map.extend(
        numbers
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|number| (number, 1)),
    );
    Ok(map.len())
}

pub fn early_returns() {
    let mut map = HashMap::new();
    println!("{:?} {}", with_all(&mut map, &vec!["7", "8"]), shown(&map));
    println!(
        "{:?} {}",
        with_all(&mut map, &vec!["9", "x"]).is_err(),
        shown(&map)
    );
    println!(
        "{:?} {}",
        with_all(&mut map, &vec!["y", "1"]).is_err(),
        shown(&map)
    );
}

pub fn copies() {
    let mut source = vec![(1, vec![1])];
    let mut map: HashMap<u8, Vec<u8>> = source.iter().cloned().collect();
    source[0].1[0] = 50;
    println!("{}", shown(&map));
    map.extend(source.clone());
    source[0].1.push(60);
    println!("{}", shown(&map));
    let mut other = map.clone();
    other.extend(map.clone());
    map.get_mut(&1).unwrap()[0] = 70;
    println!("{} {}", shown(&map), shown(&other));
    let groups: HashMap<u8, HashSet<u8>> = vec![(1, (0..3).collect())].into_iter().collect();
    let mut changed = groups.clone();
    changed.get_mut(&1).unwrap().extend(vec![9]);
    println!("{:?} {:?}", members(&groups[&1]), members(&changed[&1]));
}

fn distinct<T: Hash + Eq + Clone>(items: &[T]) -> usize {
    let mut set: HashSet<T> = items.iter().cloned().collect();
    set.extend(items.iter().cloned());
    set.len()
}

pub fn keys() {
    let tokens = vec![
        Token::Number(1),
        Token::Word("a".to_string()),
        Token::Number(1),
    ];
    let set: HashSet<Token> = tokens.iter().cloned().collect();
    let by_token: HashMap<Token, usize> = tokens
        .iter()
        .cloned()
        .enumerate()
        .map(|(at, token)| (token, at))
        .collect();
    println!(
        "{} {}",
        set.contains(&Token::Word("a".to_string())),
        by_token[&Token::Number(1)]
    );
    println!("{} {}", distinct(&tokens), distinct(&vec!["a", "b", "a"]));
    let text = "to be or not to be".to_string();
    let mut words = HashSet::new();
    words.extend(text.split_whitespace());
    let mut lengths = HashMap::new();
    lengths.extend(words.iter().map(|word| (*word, word.len())));
    println!("{} {}", words.len(), lengths["not"]);
    let numbers = vec![4u8, 5, 4];
    let borrowed: HashSet<&u8> = numbers.iter().collect();
    let mut owned = HashSet::new();
    owned.extend(&numbers);
    owned.extend(borrowed.clone());
    owned.insert(6);
    println!("{} {:?}", borrowed.len(), members(&owned));
}

struct Bag {
    items: Vec<u8>,
}

impl Bag {
    fn extend(&mut self, more: u8) {
        self.items.push(more);
    }

    fn iter(&self) -> usize {
        self.items.len()
    }

    fn collect(&self) -> u8 {
        self.items[0]
    }
}

pub fn own_methods() {
    let mut bag = Bag { items: Vec::new() };
    bag.extend(3);
    bag.extend(4);
    println!("{} {}", bag.iter(), bag.collect());
}

pub fn without_a_place(at: usize) {
    let mut sets: Vec<HashSet<u8>> = vec![HashSet::new()];
    sets[at].extend(vec![traced("evaluated", 1)]);
}

pub fn without_a_value(key: u8) {
    let mut groups: HashMap<u8, HashSet<u8>> = HashMap::new();
    groups.insert(1, HashSet::new());
    groups
        .get_mut(&key)
        .unwrap()
        .extend(vec![traced("evaluated", 1)]);
}

pub fn division(numbers: &[u8]) {
    let mut map = HashMap::new();
    map.extend(
        numbers
            .iter()
            .map(|number| (*number, 100 / traced("divides by", *number))),
    );
    println!("{}", shown(&map));
    let set: HashSet<u8> = numbers
        .iter()
        .map(|number| 200 + traced("adds", *number))
        .collect();
    println!("{:?}", members(&set));
}
