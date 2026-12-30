use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
struct Order {
    name: String,
    price: i32,
    parts: Vec<i32>,
}

impl Order {
    fn new(name: &str, price: i32) -> Self {
        Order {
            name: name.to_string(),
            price,
            parts: vec![price],
        }
    }

    fn raise(&mut self, by: i32) {
        self.price += by;
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(i32),
    Word { text: String },
    End,
}

#[derive(Debug)]
struct Line {
    token: Token,
    number: Option<i32>,
}

fn orders() -> Vec<Order> {
    vec![Order::new("a", 3), Order::new("b", 5), Order::new("c", 5)]
}

fn tokens() -> Vec<Token> {
    let text = "b".to_string();
    vec![Token::Number(1), Token::Word { text }, Token::End]
}

fn seen(name: &str, value: i32) -> i32 {
    println!("{name} {value}");
    value
}

fn raise_named(orders: &mut Vec<Order>, name: &str) -> Option<i32> {
    let order = orders.iter_mut().find(|order| order.name == name)?;
    order.price += 1;
    orders.iter_mut().find(|order| order.name == "c")?.price += 10;
    Some(orders.len() as i32)
}

fn lower_largest(values: &mut [i32]) -> Result<i32, String> {
    let largest = values.iter_mut().max().ok_or("empty".to_string())?;
    *largest -= 100;
    Ok(*largest)
}

fn replace_first<T: Clone>(items: &mut [T], other: &T) -> bool {
    let first = items.iter_mut().next();
    let found = first.is_some();
    if let Some(item) = first {
        *item = other.clone();
    }
    found
}

pub fn consumers() {
    let mut v = vec![4, 1, 3, 1, 4];
    if let Some(x) = v.iter_mut().next() {
        *x += 10;
    }
    if let Some(x) = v.iter_mut().next_back() {
        *x += 20;
    }
    if let Some(x) = v.iter_mut().nth(2) {
        *x += 30;
    }
    println!("{v:?}");
    if let Some(x) = v.iter_mut().last() {
        *x = 1;
    }
    if let Some(x) = v.iter_mut().find(|x| seen("find", **x) == 1) {
        *x = 2;
    }
    if let Some(x) = v.iter_mut().nth(9) {
        *x = 0;
    } else {
        println!("none");
    }
    println!("{v:?}");
}

pub fn extremes() {
    let mut v = vec![2, 5, 1, 5, 1];
    *v.iter_mut().max().unwrap() = 50;
    *v.iter_mut().min().unwrap() = 10;
    println!("{v:?}");
    let mut v = vec![2, 5, 1, 5, 1];
    *v.iter_mut().rev().max().unwrap() = 50;
    *v.iter_mut().rev().min().unwrap() = 10;
    println!("{v:?}");
    let mut texts = vec!["b".to_string(), "a".to_string(), "b".to_string()];
    texts.iter_mut().max().unwrap().push('!');
    texts.iter_mut().min().unwrap().push('?');
    println!("{texts:?}");
    let mut orders = orders();
    if let Some(order) = orders
        .iter_mut()
        .max_by_key(|order| seen("key", order.price))
    {
        order.raise(-5);
    }
    if let Some(order) = orders.iter_mut().rev().max_by_key(|order| order.price) {
        order.parts.push(8);
    }
    if let Some(order) = orders.iter_mut().min_by_key(|order| order.parts.len()) {
        order.name.push('m');
    }
    println!("{orders:?}");
    let mut none: Vec<i32> = vec![];
    println!("{}", none.iter_mut().max().is_none());
}

pub fn chains() {
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let mut w = vec![7, 8, 9];
    if let Some(x) = v.iter_mut().filter(|x| **x % 2 == 0).skip(1).next() {
        *x = 0;
    }
    if let Some(x) = v.iter_mut().rev().step_by(2).last() {
        *x = -1;
    }
    if let Some((i, x)) = v.iter_mut().enumerate().find(|(i, x)| *i > 1 && **x > 0) {
        *x *= i as i32 * 10;
    }
    if let Some((i, x)) = v.iter_mut().enumerate().max_by_key(|(_, x)| **x) {
        *x = i as i32;
    }
    if let Some((x, y)) = v.iter_mut().zip(w.iter_mut()).last() {
        *x += *y;
        *y = 0;
    }
    if let Some((at, (x, y))) = v.iter_mut().zip(w.iter()).enumerate().nth(1) {
        *x += *y * at as i32;
    }
    if let Some(x) = v.iter_mut().chain(w.iter_mut()).max() {
        *x = -5;
    }
    println!("{v:?} {w:?}");
    let mut rows = vec![vec![1, 2], vec![], vec![3]];
    for (at, found) in rows.iter_mut().map(|row| row.iter_mut().max()).enumerate() {
        match found {
            Some(x) => *x += at as i32 * 10,
            None => println!("empty {at}"),
        }
    }
    for x in rows.iter_mut().map(|row| row.iter_mut().next()).flatten() {
        *x = 0;
    }
    println!("{rows:?}");
}

pub fn taken() {
    let mut v = vec![1, 2, 3];
    match v.iter_mut().next() {
        Some(x) if *x > 1 => *x = 100,
        Some(x) => *x += 5,
        None => println!("none"),
    }
    match v.iter_mut().last() {
        Some(1 | 2) => println!("small"),
        Some(x @ 3..=9) => *x += 1,
        Some(_) | None => println!("other"),
    }
    let mut empty: Vec<i32> = vec![];
    match empty.iter_mut().last() {
        Some(0) => println!("zero"),
        Some(x) => *x = 1,
        None => println!("none"),
    }
    let Some(x) = v.iter_mut().find(|x| **x == 2) else {
        return;
    };
    *x = 9;
    let x = match v.iter_mut().find(|x| **x == 9) {
        Some(x) => x,
        None => return,
    };
    *x += 1;
    *v.iter_mut().nth(1).expect("two items") -= 3;
    let last = v.iter_mut().last();
    println!("{}", last.is_some());
    if let Some(x) = last {
        *x -= 1;
    }
    println!("{v:?}");
    let mut orders = orders();
    println!("{:?}", raise_named(&mut orders, "a"));
    println!("{:?}", raise_named(&mut orders, "z"));
    println!("{:?}", raise_named(&mut vec![Order::new("a", 1)], "a"));
    println!("{orders:?}");
    println!(
        "{:?} {:?}",
        lower_largest(&mut v),
        lower_largest(&mut vec![])
    );
    println!("{} {v:?}", replace_first(&mut v, &7));
    println!("{}", replace_first(&mut empty, &7));
}

pub fn steps() {
    let mut v = vec![1, 2, 3, 4, 5];
    let mut left = v.iter_mut();
    let a = left.next().unwrap();
    let b = left.next_back().unwrap();
    *a += *b;
    *b = 0;
    while let Some(x) = left.next() {
        if *x == 3 {
            break;
        }
        *x = -*x;
    }
    for x in left {
        *x *= 7;
    }
    println!("{v:?}");
    let mut left = v.iter_mut();
    let skipped = left.by_ref().take(2).count();
    if let Some(x) = left.next() {
        *x += skipped as i32;
    }
    println!("{}", left.count());
    let mut left = v.iter_mut();
    let mut current = left.next();
    while let Some(x) = current {
        current = left.next();
        *x += 1;
    }
    let mut left = v.iter_mut();
    *left.next().unwrap() = *left.next().unwrap() * 2;
    println!("{v:?}");
}

pub fn enums() {
    let mut tokens = tokens();
    if let Some(Token::Number(n)) = tokens.iter_mut().next() {
        *n += 1;
    }
    match tokens.iter_mut().nth(1) {
        Some(Token::Word { text }) => text.push('c'),
        Some(token) => *token = Token::End,
        None => println!("none"),
    }
    if let Some((at, Token::End)) = tokens.iter_mut().enumerate().last() {
        println!("end {at}");
    }
    if let Some(token) = tokens.iter_mut().find(|token| **token == Token::End) {
        *token = Token::Number(9);
    }
    println!("{tokens:?}");
    let mut left = tokens.iter_mut();
    let mut current = left.next();
    if let Some(Token::Number(n)) = current {
        current = left.last();
        *n = 77;
    }
    if let Some(Token::Number(n)) = current {
        *n += 1;
    }
    println!("{tokens:?}");
    let mut none: Vec<Token> = vec![];
    if let Some(Token::Number(n)) = none.iter_mut().next() {
        *n += 1;
    } else {
        println!("no number");
    }
    match none.iter_mut().last().ok_or(3) {
        Ok(Token::Number(n)) => *n = 1,
        Ok(_) => println!("other"),
        Err(code) => println!("error {code}"),
    }
    let mut lines = vec![
        Line {
            token: Token::Number(1),
            number: Some(4),
        },
        Line {
            token: Token::End,
            number: None,
        },
    ];
    for at in 0..3 {
        match lines.iter_mut().nth(at) {
            Some(Line {
                token: Token::Number(n),
                number: Some(m),
            }) => {
                *n += *m;
                *m = 0;
            }
            Some(Line { number, .. }) => *number = Some(1),
            None => println!("no line"),
        }
    }
    println!("{lines:?}");
}

pub fn pairs() {
    let mut tokens = vec![Token::Number(1), Token::Number(2), Token::End];
    let mut left = tokens.iter_mut().enumerate();
    let mut pair = left.next().unwrap();
    if let (at, Token::Number(n)) = pair {
        pair = left.next().unwrap();
        *n = 7 + at as i32;
    }
    *pair.1 = Token::End;
    println!("{tokens:?}");
    let mut pairs = vec![(1, Some(2)), (3, None)];
    if let Some((a, Some(b))) = pairs.iter_mut().next() {
        *a += *b;
        *b = 0;
    }
    if let Some((3, b @ None)) = pairs.iter_mut().last() {
        *b = Some(4);
    }
    println!("{pairs:?}");
}

pub fn items() {
    let mut boxes = vec![Box::new(1), Box::new(2)];
    **boxes.iter_mut().last().unwrap() += 5;
    let mut numbers = vec![Some(1), None];
    if let Some(Some(n)) = numbers.iter_mut().next() {
        *n = 8;
    }
    if let Some(number) = numbers.iter_mut().last() {
        *number = Some(3);
    }
    let mut rows = vec![vec![1, 2], vec![3]];
    if let Some(row) = rows.iter_mut().max_by_key(|row| row.len()) {
        row.push(4);
        if let Some(x) = row.iter_mut().min() {
            *x = 0;
        }
    }
    let mut sets = vec![HashSet::new(), HashSet::new()];
    sets.iter_mut().last().unwrap().insert(1);
    let mut maps = vec![HashMap::new()];
    if let Some(map) = maps.iter_mut().next() {
        map.insert(1, 2);
    }
    println!("{boxes:?} {numbers:?} {rows:?}");
    println!("{} {} {maps:?}", sets[0].len(), sets[1].len());
}

pub fn methods() {
    let mut v = vec![1, 2, 3];
    let mut spare = 5;
    let old = v.iter_mut().next().map(|x| {
        *x += 1;
        *x
    });
    println!("{old:?}");
    let second = v.iter_mut().nth(1).and_then(|x| Some(x));
    *second.unwrap() = 20;
    *v.iter_mut().nth(7).unwrap_or(&mut spare) = 6;
    *v.iter_mut().find(|x| **x == 3).unwrap_or(&mut spare) = 30;
    if let Some(x) = v.iter_mut().max().filter(|x| **x > 40) {
        *x = 0;
    }
    println!("{}", v.iter_mut().min().is_some_and(|x| *x == 2));
    let mut orders = orders();
    let price = orders.iter_mut().next().map(|order| &mut order.price);
    if let Some(price) = price {
        *price = 1;
    }
    if let Ok(order) = orders.iter_mut().last().ok_or("none") {
        order.raise(2);
    }
    println!("{v:?} {spare} {orders:?}");
}
