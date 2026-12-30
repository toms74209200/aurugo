use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
struct Order {
    name: String,
    price: i32,
    parts: Vec<i32>,
}

trait Priced {
    fn is_dear(&self) -> bool;
}

impl Priced for Order {
    fn is_dear(&self) -> bool {
        self.price > 2
    }
}

impl Order {
    fn new(name: &str, price: i32) -> Self {
        Order {
            name: name.to_string(),
            price,
            parts: vec![price],
        }
    }

    fn is_named(&self, name: &str) -> bool {
        self.name == name
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(i32),
    Word { text: String },
    End,
}

struct Stock {
    orders: Vec<Order>,
    limit: i32,
}

impl Stock {
    fn raise(&mut self) {
        let limit = self.limit;
        for order in self.orders.iter_mut().filter(|order| order.price > limit) {
            order.price += self.limit;
            self.limit += 1;
        }
    }
}

fn seen(name: &str, value: &i32) -> bool {
    println!("{name} {value}");
    *value % 2 == 1
}

fn is_long(text: &str) -> bool {
    text.len() > 1
}

fn sum(values: &[i32]) -> i32 {
    values.iter().sum()
}

fn is_dear(priced: &dyn Priced) -> bool {
    priced.is_dear()
}

fn raise_dear<T: Priced + Clone>(items: &mut Vec<T>, other: T) -> usize {
    let mut raised = 0;
    for item in items.iter_mut().filter(|item| item.is_dear()) {
        *item = other.clone();
        raised += 1;
    }
    raised
}

fn above<T: PartialOrd>(items: &mut [T], limit: T) -> usize {
    items.iter_mut().filter(|item| **item > limit).count()
}

pub fn adapters() {
    let mut v = vec![1, 2, 3, 4, 5];
    for x in v.iter_mut().filter(|x| seen("filter", x)) {
        *x += 10;
        println!("body {x}");
    }
    for x in v.iter_mut().inspect(|x| println!("inspect {x} {x:?}")) {
        *x -= 1;
        println!("body {x}");
    }
    for x in v.iter_mut().skip_while(|x| **x > 9 || !seen("skip", x)) {
        *x *= 2;
        println!("body {x}");
    }
    for x in v.iter_mut().take_while(|x| seen("take", *x) || **x > 5) {
        *x = 0;
        println!("body {x}");
    }
    println!("{v:?}");
    v.iter_mut()
        .inspect(|x| println!("before {x}"))
        .filter(|x| **x < 10)
        .skip_while(|x| seen("skip", x))
        .inspect(|x| println!("after {x}"))
        .take_while(|x| **x < 9)
        .for_each(|x| *x += 1);
    println!("{v:?}");
}

pub fn pairs() {
    let mut v = vec![1, 2, 3, 4];
    let mut w = vec![4, 2, 3, 1];
    for (i, x) in v.iter_mut().enumerate().filter(|(i, x)| *i > 0 && **x < 4) {
        *x += i as i32;
    }
    for (i, x) in v
        .iter_mut()
        .enumerate()
        .skip_while(|&(i, ref x)| i < 1 || **x < 3)
    {
        *x += i as i32;
    }
    for pair in v
        .iter_mut()
        .enumerate()
        .take_while(|pair| pair.0 < 3 && *pair.1 < 9)
    {
        *pair.1 += 1;
    }
    println!("{v:?}");
    for (x, y) in v.iter_mut().zip(w.iter_mut()).filter(|(x, y)| x > y) {
        let old = *x;
        *x = *y;
        *y = old;
    }
    for (x, y) in v.iter_mut().zip(w.iter_mut()).filter(|(x, y)| *x == *y) {
        *x = 0;
        *y = 0;
    }
    println!("{v:?} {w:?}");
    v.iter_mut()
        .zip(w.iter())
        .enumerate()
        .inspect(|(i, (x, y))| println!("{i} {x} {y}"))
        .filter(|(i, pair)| *i != 1 && *pair.0 != *pair.1)
        .for_each(|(i, (x, y))| *x = *y * i as i32);
    println!("{v:?}");
}

pub fn reads() {
    let mut v = vec![1, 2, 3];
    v.iter_mut()
        .filter(|x| {
            let y = x;
            let z: &i32 = x;
            **y > 1 && *z < 3 && x.pow(2) == 4 && -**x < 0
        })
        .for_each(|x| *x = 7);
    v.iter_mut()
        .inspect(|x| println!("{:>3}{:03}{}", x, **x, x.to_string()))
        .filter(|x| (1..3).contains(*x) || vec![3].contains(x))
        .for_each(|x| *x = 8);
    println!("{v:?}");
    let mut texts = vec!["a".to_string(), "bc".to_string(), String::new()];
    texts
        .iter_mut()
        .filter(|text| is_long(text) || text.is_empty())
        .inspect(|text| println!("{text:?} {}", text.chars().count()))
        .for_each(|text| text.push('!'));
    texts
        .iter_mut()
        .filter(|text| **text == "a" || *text == "!")
        .for_each(|text| *text += "?");
    println!("{texts:?}");
    let mut rows = vec![vec![1, 2], vec![], vec![5]];
    for row in rows
        .iter_mut()
        .filter(|row| sum(row) > 2 && row[0] != 5 || row.is_empty())
    {
        row.push(9);
    }
    for row in rows
        .iter_mut()
        .filter(|row| row[..].len() == 1 && row.iter().any(|n| *n == 9))
    {
        row.clear();
    }
    println!("{rows:?}");
}

pub fn items() {
    let mut orders = vec![Order::new("a", 1), Order::new("b", 3), Order::new("c", 5)];
    for order in orders.iter_mut().filter(|order| order.price > 1) {
        order.price += 1;
    }
    for order in orders
        .iter_mut()
        .filter(|order| order.is_named("b") && is_dear(*order))
    {
        order.parts.push(order.price);
    }
    println!("{}", raise_dear(&mut orders, Order::new("n", 0)));
    println!("{orders:?}");
    println!("{}", above(&mut vec![1, 2, 3], 1));
    println!("{}", above(&mut vec!["a", "b"], "a"));
    let mut boxes = vec![Box::new(1), Box::new(2)];
    for x in boxes.iter_mut().filter(|x| ***x > 1 && !seen("box", x)) {
        **x = 5;
    }
    let mut numbers = vec![Some(1), None, Some(3)];
    for number in numbers
        .iter_mut()
        .filter(|number| number.is_none() || number.is_some_and(|n| n > 1))
    {
        *number = Some(number.unwrap_or(0) + 1);
    }
    println!("{boxes:?} {numbers:?}");
    let mut sets = vec![HashSet::new(), HashSet::new()];
    sets[0].insert(1);
    for set in sets.iter_mut().filter(|set| set.contains(&1)) {
        set.insert(2);
    }
    println!("{} {}", sets[0].len(), sets[1].len());
    let names = vec!["x".to_string(), "yz".to_string()];
    let mut refs = vec![&names[0], &names[1]];
    for name in refs
        .iter_mut()
        .filter(|name| name.len() > 1 && is_long(name))
    {
        *name = &names[0];
    }
    println!("{refs:?}");
}

pub fn comparisons() {
    let mut v = vec![1, 2, 3, 2];
    let two = 2;
    let limit = &two;
    let n = v.iter_mut().filter(|x| *x == &2).count();
    let m = v.iter_mut().filter(|x| *x == &mut 2 || limit < *x).count();
    let same = v.iter_mut().filter(|x| x == x && x <= x).count();
    println!("{n} {m} {same}");
    let wanted = Order::new("b", 2);
    let mut orders = vec![Order::new("a", 1), wanted.clone()];
    for order in orders.iter_mut().filter(|order| **order == wanted) {
        order.price = 9;
    }
    for order in orders.iter_mut().filter(|order| *order != &wanted) {
        order.parts.clear();
    }
    println!("{orders:?}");
    let known = vec![3, 1];
    for x in v.iter_mut().filter(|x| known.iter().any(|y| y == *x)) {
        *x = -*x;
    }
    println!("{v:?}");
}

pub fn patterns() {
    let word = Token::Word {
        text: "b".to_string(),
    };
    let mut tokens = vec![Token::Number(1), word, Token::End, Token::Number(4)];
    for token in tokens.iter_mut().filter(|token| match token {
        Token::Number(n) => *n > 1,
        Token::Word { text } => text == "b",
        Token::End => false,
    }) {
        match token {
            Token::Number(n) => *n += 1,
            Token::Word { text } => text.push('c'),
            Token::End => println!("never"),
        }
    }
    for token in tokens
        .iter_mut()
        .filter(|token| matches!(token, Token::End))
    {
        *token = Token::Number(0);
    }
    for token in tokens.iter_mut().filter(|token| {
        let Token::Number(n) = token else {
            return false;
        };
        *n < 5
    }) {
        *token = Token::End;
    }
    println!("{tokens:?}");
    let mut orders = vec![Order::new("a", 1), Order::new("b", 2)];
    for order in orders
        .iter_mut()
        .filter(|Order { price, name, .. }| *price > 1 && name == "b")
    {
        order.price = 7;
    }
    let mut pairs = vec![(1, "a".to_string()), (2, "b".to_string())];
    for (n, text) in pairs.iter_mut().filter(|(n, text)| *n == 2 && text == "b") {
        *n += 1;
        text.push('b');
    }
    let mut v = vec![1, 2, 3];
    for x in v
        .iter_mut()
        .filter(|&&mut n| n > 1)
        .skip_while(|ref x| ***x < 3)
    {
        *x = 0;
    }
    println!("{orders:?} {pairs:?} {v:?}");
}

pub fn names() {
    let mut orders = vec![Order::new("a", 1), Order::new("b", 2)];
    for order in orders.iter_mut().filter(|order| {
        let same = order.clone();
        let mut copy = (**order).clone();
        copy.price += 1;
        same.price == order.price && copy.price == 3
    }) {
        order.price = 5;
    }
    println!("{orders:?}");
    let mut v = vec![1, 2, 3];
    for x in v.iter_mut().filter(|x| {
        let same = |a, b| a == b;
        let is_big = |n: &i32| *n > 1;
        let later;
        later = x;
        same(x, later) && is_big(later)
    }) {
        *x = 6;
    }
    let turns = vec![5, 6];
    for x in v.iter_mut().filter(|x| {
        let mut sum = 0;
        for y in turns.iter().map(|_| x) {
            sum += **y;
        }
        sum == 12 && turns.iter().filter(|y| y == x).map(|_| x).all(|y| y == x)
    }) {
        *x = 8;
    }
    println!("{v:?}");
}

pub fn branches() {
    let mut v = vec![1, 2, 3, 4];
    let five = 5;
    for x in v.iter_mut().filter(|x| {
        let y = if **x > 2 { x } else { &five };
        let z = match **x {
            4 => &0,
            _ => x,
        };
        let same = if *y > 3 { x } else { x };
        println!("{y} {z} {same}");
        *y > *z
    }) {
        *x += 10;
    }
    println!("{v:?}");
}

pub fn places() {
    let orders = vec![Order::new("a", 1), Order::new("b", 2), Order::new("c", 3)];
    let mut stock = Stock { orders, limit: 1 };
    stock.raise();
    for price in stock
        .orders
        .iter_mut()
        .filter(|order| order.price > 3)
        .map(|order| &mut order.price)
        .filter(|price| **price < 9)
    {
        *price = 0;
    }
    println!("{:?} {}", stock.orders, stock.limit);
    let mut v = vec![1, 2, 3, 4];
    v[1..].iter_mut().filter(|x| **x != 3).for_each(|x| *x = 0);
    println!("{v:?}");
}

pub fn captured() {
    let mut v = vec![3, 1, 3, 2];
    let mut before = HashSet::new();
    for x in v.iter_mut().filter(|x| before.insert(**x)) {
        *x *= 10;
    }
    let mut largest = 0;
    let mut counts: HashMap<i32, i32> = HashMap::new();
    v.iter_mut()
        .inspect(|x| largest = largest.max(**x))
        .filter(move |x| {
            *counts.entry(**x).or_insert(0) += 1;
            counts.len() > 1
        })
        .for_each(|x| *x += 1);
    println!("{v:?} {largest} {}", before.len());
}

pub fn consumed() {
    let mut v = vec![1, 2, 3, 4, 5];
    let raised: Vec<i32> = v
        .iter_mut()
        .filter(|x| **x % 2 == 1)
        .map(|x| {
            *x += 1;
            *x
        })
        .collect();
    let sum: i32 = v.iter_mut().skip_while(|x| **x < 4).map(|x| *x).sum();
    let folded = v.iter_mut().take_while(|x| **x < 5).fold(0, |n, x| {
        *x += n;
        n + *x
    });
    println!("{raised:?} {sum} {folded}");
    println!("{}", v.iter_mut().filter(|x| **x > 2).any(|x| *x == 6));
    println!("{}", v.iter_mut().filter(|x| **x > 2).all(|x| *x == 6));
    println!(
        "{:?}",
        v.iter_mut().filter(|x| **x > 2).position(|x| *x == 6)
    );
    println!("{}", v.iter_mut().inspect(|x| println!("{x}")).count());
    let mut w = vec![8, 9];
    for x in v
        .iter_mut()
        .rev()
        .filter(|x| **x > 2)
        .chain(w.iter_mut().filter(|x| **x > 8))
        .skip(1)
        .step_by(2)
    {
        *x = -*x;
    }
    for x in v.iter_mut().filter(|x| **x < 0).rev().take(1) {
        *x = 0;
    }
    println!("{v:?} {w:?}");
}

pub fn nested() {
    let mut rows = vec![vec![1, 2], vec![3], vec![]];
    for x in rows
        .iter_mut()
        .filter(|row| !row.is_empty())
        .flat_map(|row| row.iter_mut().filter(|x| **x != 2))
    {
        *x += 10;
    }
    'rows: for row in rows.iter_mut().filter(|row| row.len() > 0) {
        let is_last = row.len() == 1;
        for x in row.iter_mut().take_while(|x| **x > 10) {
            *x = 0;
            if is_last {
                break 'rows;
            }
        }
        row.push(4);
    }
    println!("{rows:?}");
}

pub fn resumed() {
    let mut v = vec![1, 2, 3, 4, 5];
    let mut left = v.iter_mut().filter(|x| **x != 2);
    for x in left.by_ref() {
        *x = 0;
        break;
    }
    left.for_each(|x| *x += 1);
    println!("{v:?}");
    let mut left = v.iter_mut();
    for x in left.by_ref().take_while(|x| **x < 4) {
        *x += 100;
    }
    left.for_each(|x| *x = 7);
    println!("{v:?}");
    let mut later = v.iter_mut().filter(|x| seen("later", x)).map(|x| *x);
    println!("made");
    println!("{:?} {:?}", later.next(), later.next());
}
