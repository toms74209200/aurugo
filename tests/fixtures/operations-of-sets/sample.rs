use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Token {
    End,
    Number(u8),
    Word { text: String },
}

fn set(members: Vec<u8>) -> HashSet<u8> {
    members.into_iter().collect()
}

fn in_order(set: &HashSet<u8>) -> Vec<u8> {
    (0..=255).filter(|byte| set.contains(byte)).collect()
}

fn traced<'a>(what: &str, set: &'a HashSet<u8>) -> &'a HashSet<u8> {
    println!("  {what}");
    set
}

fn made(what: &str, end: u8) -> HashSet<u8> {
    println!("  make {what}");
    (0..end).collect()
}

fn at(what: &str, index: usize) -> usize {
    println!("  {what} {index}");
    index
}

fn add(set: &mut HashSet<u8>, member: u8) -> usize {
    set.insert(member);
    set.len()
}

fn members<T: Clone>(set: &HashSet<T>) -> Vec<T> {
    let mut members = Vec::new();
    for member in set {
        members.push(member.clone());
    }
    members
}

fn joined<T: Clone>(first: Vec<T>, second: Vec<T>) -> Vec<T> {
    first.into_iter().chain(second).collect()
}

fn without<T: Clone + Eq + Hash>(members: &[T], other: &HashSet<T>) -> Vec<T> {
    let left = members.iter().filter(|member| !other.contains(*member));
    left.cloned().collect()
}

fn have_the_order_of_loops<T: Clone + Eq + Hash + Debug>(a: &HashSet<T>, b: &HashSet<T>) -> bool {
    let of_a = members(a);
    let of_b = members(b);
    let only_a = without(&of_a, b);
    let only_b = without(&of_b, a);
    let union = match a.len() >= b.len() {
        true => joined(of_a.clone(), only_b.clone()),
        false => joined(of_b.clone(), only_a.clone()),
    };
    let intersection = match a.len() <= b.len() {
        true => without(&of_a, &only_a.iter().cloned().collect()),
        false => without(&of_b, &only_b.iter().cloned().collect()),
    };
    a.union(b).cloned().collect::<Vec<_>>() == union
        && a.intersection(b).cloned().collect::<Vec<_>>() == intersection
        && a.difference(b).cloned().collect::<Vec<_>>() == only_a
        && a.symmetric_difference(b).cloned().collect::<Vec<_>>() == joined(only_a, only_b)
}

fn agree<T: Clone + Eq + Hash>(a: &HashSet<T>, b: &HashSet<T>) -> bool {
    let has_all = |set: &HashSet<T>, of: Vec<&T>| {
        set.len() == of.len() && of.iter().all(|member| set.contains(*member))
    };
    has_all(&(a | b), a.union(b).collect())
        && has_all(&(a & b), a.intersection(b).collect())
        && has_all(&(a - b), a.difference(b).collect())
        && has_all(&(a ^ b), a.symmetric_difference(b).collect())
}

pub fn orders() {
    let few = set(vec![7, 3, 5]);
    let many = set(vec![1, 3, 9, 7, 2, 8]);
    let others = set(vec![11, 3, 0]);
    let none = HashSet::new();
    let sets = vec![few, many, others, none];
    for a in &sets {
        for b in &sets {
            println!("{} {}", have_the_order_of_loops(a, b), agree(a, b));
        }
    }
    let one = set(vec![1]);
    let two = set(vec![2]);
    println!("{:?}", one.union(&two).collect::<Vec<_>>());
    println!("{:?}", two.union(&one).collect::<Vec<_>>());
    println!("{:?}", one.symmetric_difference(&two).collect::<Vec<_>>());
    println!("{:?}", two.symmetric_difference(&one).collect::<Vec<_>>());
    let small: HashSet<(u8, char)> = vec![(9, 'a')].into_iter().collect();
    let large: HashSet<(u8, char)> = vec![(9, 'a'), (1, 'b')].into_iter().collect();
    println!("{:?}", small.union(&large).last() == large.iter().last());
}

pub fn answers() {
    let sets = vec![
        set(vec![]),
        set(vec![1, 2]),
        set(vec![2, 1]),
        set(vec![1, 2, 3]),
        set(vec![4]),
    ];
    for a in &sets {
        for b in &sets {
            let answers = (a.is_subset(b), a.is_superset(b), a.is_disjoint(b));
            println!("{answers:?} {} {}", a.is_subset(a), a.is_disjoint(a));
        }
    }
}

pub fn consumed() {
    let a = set(vec![1, 2, 3, 4]);
    let b = set(vec![3, 4, 5]);
    println!("{} {}", a.union(&b).count(), a.intersection(&b).count());
    println!("{:?}", a.difference(&b).max());
    println!("{:?}", a.symmetric_difference(&b).copied().min());
    println!("{}", a.union(&b).map(|n| *n as u32).sum::<u32>());
    println!("{}", a.union(&b).filter(|n| **n > 2).count());
    println!("{}", a.union(&b).filter(|&n| *n > 2).count());
    println!("{}", a.union(&b).filter(|&&n| n > 2).count());
    println!("{:?}", a.intersection(&b).max_by_key(|n| 10 - **n));
    println!("{}", a.intersection(&b).fold(0, |sum, &n| sum * 0 + n) > 2);
    println!("{}", a.union(&b).any(|n| *n == 5));
    println!("{}", a.union(&b).all(|n| *n < 5));
    println!("{:?}", a.difference(&b).find(|n| **n == 2));
    println!("{:?}", a.difference(&a).next());
    println!("{}", a.union(&a).count());
    let numbered = a.union(&b).enumerate().map(|(i, n)| i * 100 + *n as usize);
    println!("{}", numbered.sum::<usize>());
    let both = a.intersection(&b).chain(b.difference(&a)).copied();
    println!("{:?}", in_order(&both.collect()));
    println!("{}", a.union(&b).zip(a.iter()).count());
    println!("{}", vec![1, 2].iter().zip(a.union(&b)).count());
    let all: HashSet<u8> = a.union(&b).cloned().collect();
    println!("{:?}", in_order(&all));
    let sums: HashSet<u8> = a.union(&b).flat_map(|n| vec![*n, n + 10]).collect();
    println!("{:?}", in_order(&sums));
    let mut left = a.symmetric_difference(&b);
    println!("{} {}", left.next().is_some(), left.count());
    let nested = vec![a.clone(), b.clone()];
    println!("{}", nested.iter().flat_map(|set| set.union(&a)).count());
}

pub fn loops() {
    let a = set(vec![1, 2, 3, 4]);
    let b = set(vec![3, 4, 5]);
    let mut sum = 0;
    for n in a.union(&b) {
        sum += *n as u32;
    }
    for &n in a.intersection(&b) {
        sum += n as u32 * 10;
    }
    for (i, n) in a.difference(&b).enumerate() {
        sum += i as u32 * 1000 + *n as u32 * 100;
    }
    for n in &(&a ^ &b) {
        sum += *n as u32 * 10_000;
    }
    for n in &a - &b {
        sum += n as u32 * 1_000_000;
    }
    println!("{sum}");
    'outer: for n in a.symmetric_difference(&b) {
        for m in b.union(&a) {
            if *n == 5 && *m == 1 {
                println!("found");
                break 'outer;
            }
        }
    }
    if let Some(n) = a.intersection(&set(vec![4, 9])).next() {
        println!("{n}");
    }
}

pub fn operators() {
    let a = set(vec![1, 2, 3, 4]);
    let b = set(vec![3, 4, 5]);
    let c = set(vec![4, 5, 6]);
    println!("{:?}", in_order(&(&a | &b)));
    println!("{:?}", in_order(&(&a & &b)));
    println!("{:?}", in_order(&(&a - &b)));
    println!("{:?}", in_order(&(&a ^ &b)));
    println!("{:?}", in_order(&(&(&a | &b) - &c)));
    println!("{:?}", in_order(&(&a | &(&b & &c))));
    println!("{:?}", in_order(&(&(&a - &b) ^ &(&b & &(&c | &a)))));
    println!("{} {}", (&a & &b) == set(vec![4, 3]), &a | &b == a);
    println!("{} {}", (&a & &b).len(), (&a - &a).is_empty());
    println!("{:?}", &set(vec![1]) | &set(vec![1]));
    println!("{}", (&a | &b).union(&(&b | &c)).count());
    println!("{}", (&a & &b).is_subset(&(&a | &c)));
    println!("{:?}", (&a - &b).iter().max());
    let (x, y, on) = (6u8, 3u8, true);
    println!("{} {} {} {}", &x & &y, &x | y, x ^ &y, &x - &y);
    println!("{} {} {}", &on & &false, on | false, &on ^ &true);
    println!("{}", x & y | x ^ y - 1);
}

pub fn new_sets() {
    let mut a = set(vec![1, 2]);
    let b = set(vec![2, 3]);
    let none = HashSet::new();
    let mut same = &a | &none;
    same.insert(9);
    let mut kept = &a & &a;
    a.insert(7);
    kept.remove(&1);
    println!(
        "{:?} {:?} {:?}",
        in_order(&a),
        in_order(&same),
        in_order(&kept)
    );
    let mut empty = &none & &b;
    empty.insert(4);
    println!("{:?} {}", empty, none.len());
    a = &a - &b;
    a = &a | &a;
    println!("{:?} {:?}", in_order(&a), in_order(&b));
    let mut all = set(vec![]);
    for n in 0..4 {
        all = &all | &set(vec![n, n * 2]);
    }
    println!("{:?}", in_order(&all));
}

struct Graph {
    seen: HashSet<u8>,
    open: HashSet<u8>,
    edges: HashMap<u8, HashSet<u8>>,
    levels: Vec<HashSet<u8>>,
}

impl Graph {
    fn left(&self) -> HashSet<u8> {
        &self.open - &self.seen
    }

    fn seen(&self) -> &HashSet<u8> {
        println!("  seen");
        &self.seen
    }

    fn step(&mut self) -> usize {
        let new: Vec<u8> = self.open.difference(&self.seen).copied().collect();
        self.seen.extend(&new);
        self.open = &self.open & &self.edges[&1];
        new.len()
    }

    fn is_part_of(&self, other: &Graph) -> bool {
        self.seen.is_subset(&other.seen) && !self.open.is_disjoint(other.seen())
    }
}

fn started() -> Graph {
    let mut edges = HashMap::new();
    edges.insert(1, set(vec![2, 3]));
    edges.insert(2, set(vec![3, 5]));
    Graph {
        seen: set(vec![1, 2]),
        open: set(vec![2, 3, 4]),
        edges,
        levels: vec![set(vec![1]), set(vec![2, 3]), set(vec![3, 4, 5])],
    }
}

pub fn operands() {
    let a = set(vec![1, 2, 3]);
    let b = set(vec![3, 4]);
    println!("{}", traced("a", &a).union(traced("b", &b)).count());
    println!("{}", (traced("a", &a) | traced("b", &b)).len());
    println!("{}", traced("a", &a).is_subset(traced("b", &b)));
    println!("{}", made("x", 3).difference(&made("y", 2)).count());
    println!("{}", (&made("x", 3) ^ &made("y", 5)).len());
    let mut graph = started();
    println!("{} {}", graph.left().len(), graph.seen().union(&a).count());
    println!("{} {:?}", graph.step(), in_order(&graph.seen));
    println!("{} {}", graph.open.len(), graph.is_part_of(&graph));
    let levels = &graph.levels;
    let common = levels[at("left", 1)].intersection(&levels[at("right", 2)]);
    println!("{:?}", common.collect::<Vec<_>>());
    println!(
        "{}",
        (&levels[at("left", 0)] | &levels[at("right", 1)]).len()
    );
    let near = graph.edges.get(&1).unwrap().union(&graph.edges[&2]);
    println!("{}", near.count());
    println!("{}", graph.edges.entry(7).or_default().union(&a).count());
    let edges = &mut graph.edges;
    println!("{}", a.union(edges.entry(8).or_default()).count());
    println!("{}", a.is_subset(edges.get_mut(&1).unwrap()));
    edges.entry(7).or_default().insert(200);
    println!("{}", (&*graph.edges.entry(7).or_default() - &a).len());
    let mut s = set(vec![1]);
    let counts = (
        (&s | &b).len(),
        add(&mut s, 9),
        s.union(&b).count(),
        add(&mut s, 10) + (&s - &b).len(),
        s.is_subset(&a),
    );
    println!("{counts:?}");
    println!(
        "{}",
        (&s & &a).len() * 100 + add(&mut s, 2) + s.intersection(&a).count()
    );
    let mut turn = 0;
    let chosen = &graph.levels[{
        turn += 1;
        turn
    }] | &graph.levels[turn + 1];
    println!("{:?} {turn}", in_order(&chosen));
}

pub fn references() {
    let a = set(vec![1, 2, 3]);
    let b = set(vec![3, 4]);
    let mut r = &a;
    let chain = r.union(&b);
    r = &b;
    println!("{} {}", chain.count(), r.len());
    let sum = r | {
        r = &a;
        r
    };
    println!("{:?} {}", in_order(&sum), r.len());
    let mut more = set(vec![8]);
    let changed = &mut more;
    changed.insert(3);
    println!("{} {}", a.union(changed).count(), changed.union(&a).count());
    println!("{:?}", in_order(&(&*changed | &a)));
    println!("{}", changed.is_disjoint(changed));
    let boxed = Box::new(b.clone());
    println!(
        "{} {}",
        a.union(&boxed).count(),
        boxed.difference(&a).count()
    );
    let mut limit = &3;
    let below = a.union(&b).filter(|n| *n < limit);
    limit = &4;
    println!("{} {limit}", below.count());
    let which = if a.len() > 2 { &a } else { &b };
    println!(
        "{}",
        which
            .intersection(if b.len() > 2 { &a } else { &b })
            .count()
    );
}

pub fn sources() {
    let a = set(vec![1, 2, 3]);
    let b = set(vec![3, 4]);
    let mut all = set(vec![9]);
    all.extend(a.union(&b));
    all.extend(&(&a ^ &b));
    all.extend(&a - &b);
    println!("{:?}", in_order(&all));
    let mut listed: Vec<u8> = vec![];
    listed.extend(a.intersection(&b));
    listed.extend(a.difference(&b).map(|n| n + 100));
    println!("{}", listed.iter().map(|n| *n as u32).sum::<u32>());
    let squares: HashMap<u8, u8> = a.union(&b).map(|n| (*n, n * n)).collect();
    println!("{}", squares[&4]);
    let checked: Option<HashSet<u8>> = a
        .union(&b)
        .map(|n| if *n > 0 { Some(n - 1) } else { None })
        .collect();
    println!("{:?}", checked.map(|set| in_order(&set)));
}

pub fn kinds() {
    let first: HashSet<&str> = "a b c".split(' ').collect();
    let second: HashSet<&str> = "c d".split(' ').collect();
    println!("{:?}", first.intersection(&second).collect::<Vec<_>>());
    println!(
        "{}",
        first.intersection(&second).copied().collect::<String>()
    );
    println!("{}", (&first | &second).contains("d"));
    let texts: HashSet<String> = first.iter().map(|text| text.to_string()).collect();
    let others: HashSet<String> = vec!["b".to_string()].into_iter().collect();
    println!(
        "{}",
        texts.union(&others).map(|text| text.len()).sum::<usize>()
    );
    println!("{:?} {}", &texts & &others, agree(&texts, &others));
    println!("{}", have_the_order_of_loops(&texts, &others));
    let points = |x: i32| -> HashSet<Point> { (x..5).map(|x| Point { x, y: -x }).collect() };
    println!("{:?}", points(1).difference(&points(2)).next());
    println!("{}", have_the_order_of_loops(&points(-3), &points(2)));
    let text = "x".to_string();
    let tokens: HashSet<Token> = vec![Token::End, Token::Number(3), Token::Word { text }]
        .into_iter()
        .collect();
    let numbers: HashSet<Token> = vec![Token::Number(3), Token::Number(4)]
        .into_iter()
        .collect();
    println!("{:?}", tokens.intersection(&numbers).collect::<Vec<_>>());
    println!(
        "{} {}",
        (&tokens ^ &numbers).len(),
        agree(&tokens, &numbers)
    );
    println!("{}", have_the_order_of_loops(&tokens, &numbers));
    let pairs: HashSet<(char, Option<bool>)> =
        vec![('a', None), ('b', Some(true))].into_iter().collect();
    let found = pairs.union(&pairs).find(|(_, b)| b.is_some());
    println!("{found:?}");
}

pub fn known_later() {
    let a = set(vec![1, 2, 3]);
    let mut new = HashSet::new();
    println!("{} {}", new.union(&a).count(), a.difference(&new).count());
    new.insert(300u16 as u8);
    println!("{:?}", in_order(&new));
    let mut left = HashSet::new();
    let right = HashSet::new();
    println!("{} {}", left.is_subset(&right), (&right | &left).len());
    left.insert("a");
    println!("{:?}", &left - &right);
    println!("{}", (&a | &(2..5).collect()).len());
    println!("{}", (&(2..5).collect() & &a).len());
    let seen = vec![a.clone(), set(vec![4])];
    let all = seen.iter().fold(HashSet::new(), |all, one| &all | one);
    println!("{:?}", in_order(&all));
    let either = |one: &HashSet<u8>, other: &HashSet<u8>| one | other;
    println!("{}", either(&a, &seen[1]).len());
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Flags(u8);

impl Flags {
    fn union(self, other: Flags) -> Flags {
        Flags(self.0 | other.0)
    }

    fn difference(&self, other: &Flags) -> Vec<u8> {
        vec![self.0 & !other.0]
    }

    fn is_subset(self, other: Flags) -> bool {
        self.0 & other.0 == self.0
    }
}

trait Combined {
    fn union(&self, other: u8) -> u8;
}

impl Combined for Flags {
    fn union(&self, other: u8) -> u8 {
        other
    }
}

fn union_of(set_of: &HashSet<u8>, difference_of: &HashSet<u8>) -> usize {
    let is_subset = set_of.is_subset(difference_of);
    let keys_of = set_of | difference_of;
    keys_of.len() + difference_of.union(set_of).count() + is_subset as usize
}

pub fn own_methods() {
    let (a, b) = (Flags(5), Flags(1));
    println!("{:?} {:?} {}", a.union(b), a.difference(&b), b.is_subset(a));
    println!("{}", Combined::union(&a, 9));
    println!("{}", union_of(&set(vec![1]), &set(vec![1, 2])));
}

struct View<'a> {
    first: &'a HashSet<u8>,
    second: &'a HashSet<u8>,
    both: Vec<&'a u8>,
}

impl<'a> View<'a> {
    fn largest(&self) -> Option<&'a u8> {
        self.first.union(self.second).max()
    }

    fn see(&mut self) -> usize {
        self.both = self.first.intersection(self.second).collect();
        self.both.len()
    }
}

pub fn places() {
    let a = set(vec![1, 2, 3]);
    let b = set(vec![3, 4]);
    let both = Vec::new();
    let mut view = View {
        first: &a,
        second: &b,
        both,
    };
    println!("{:?} {} {:?}", view.largest(), view.see(), view.both);
    let answer = match (&a & &b).len() {
        0 => "none",
        n if n == a.union(&b).count() => "all",
        _ if a.is_superset(&b) => "part",
        _ => "some",
    };
    println!("{answer}");
    let mut open = a.clone();
    let mut rounds = 0;
    while !open.is_disjoint(&a) && rounds < 9 {
        rounds += 1;
        open = &open - &set(vec![rounds]);
    }
    println!("{rounds} {}", open.len());
}

pub fn total(factor: u8) {
    let a = set(vec![1, 2]);
    let b = set(vec![2]);
    println!("{}", a.union(&b).map(|n| n * factor).sum::<u8>());
}
