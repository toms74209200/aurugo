use std::collections::HashMap;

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

    fn raise(&mut self, by: i32) -> i32 {
        println!("raise {} by {by}", self.name);
        self.price += by;
        self.price
    }
}

#[derive(Debug, Clone)]
enum Token {
    Number(i32),
    Words(Vec<String>),
    End,
}

struct Stock {
    orders: Vec<Order>,
    total: i32,
}

impl Stock {
    fn raise(&mut self) -> i32 {
        let total = &mut self.total;
        self.orders.iter_mut().for_each(|order| {
            *total += order.price;
            order.price = *total;
        });
        self.total
    }

    fn all(&mut self) -> &mut Vec<Order> {
        println!("all");
        &mut self.orders
    }
}

fn increase(value: &mut i32) -> i32 {
    *value += 1;
    println!("increased to {value}");
    *value
}

fn joined(first: i32, second: i32) -> i32 {
    first * 100 + second
}

pub fn pairs() {
    let mut v = vec![1, 2, 3];
    let mut w = vec![10, 20];
    for (x, y) in v.iter_mut().zip(&w) {
        *x += *y;
    }
    for (x, y) in v.iter_mut().zip(w.iter_mut()) {
        println!("{x} {y}");
    }
    for (x, y) in w.iter().zip(&mut v) {
        *y -= x;
    }
    for (x, y) in v.iter_mut().zip(&mut w) {
        let old = *x;
        *x = *y;
        *y = old;
    }
    println!("{v:?} {w:?}");
    for pair in v.iter_mut().zip(w.iter_mut()) {
        let mut change = || {
            *pair.0 += 1;
            *pair.1 -= *pair.0;
            *pair.1
        };
        println!("{}", joined(change(), change()));
        println!("{}", joined(*pair.0, increase(pair.0)));
    }
    for (i, (x, y)) in v.iter_mut().zip(w.iter_mut()).enumerate() {
        *x += i as i32;
        *y += *x;
    }
    for (i, x) in v.iter_mut().rev().enumerate() {
        *x += i as i32 * 100;
    }
    v.iter_mut().enumerate().for_each(|(i, x)| *x -= i as i32);
    v.iter_mut()
        .enumerate()
        .for_each(|pair| *pair.1 *= pair.0 as i32);
    println!("{v:?} {w:?}");
}

pub fn patterns() {
    let words = Token::Words(vec!["a".to_string()]);
    let mut tokens = vec![Token::Number(1), words, Token::End];
    let mut others = vec![Token::Number(5), Token::Number(6), Token::End];
    for pair in tokens.iter_mut().zip(others.iter_mut()) {
        match pair {
            (Token::Number(x), Token::Number(y)) => {
                *x += *y;
                *y = 0;
            }
            (Token::Words(words), other) => {
                words.push("b".to_string());
                *other = Token::Words(words.clone());
            }
            (token, _) => *token = Token::Number(9),
        }
    }
    println!("{tokens:?} {others:?}");
    let mut orders = vec![Some(Order::new("a", 1)), None];
    orders
        .iter_mut()
        .enumerate()
        .for_each(|(i, order)| match order {
            Some(Order { price, parts, .. }) => {
                *price += 1;
                parts.push(i as i32);
            }
            None => *order = Some(Order::new("made", i as i32)),
        });
    println!("{orders:?}");
}

pub fn consumed() {
    let mut v = vec![1, 2, 3, 4];
    let sum = v.iter_mut().map(increase).sum::<i32>();
    let all = v.iter_mut().map(|x| increase(x)).collect::<Vec<_>>();
    println!("{sum} {all:?}");
    println!("{}", v.iter_mut().fold(0, |sum, x| sum * 2 + increase(x)));
    println!("{}", v.iter_mut().any(|x| increase(x) > 5));
    println!("{}", v.iter_mut().all(|x| increase(x) < 7));
    println!("{:?}", v.iter_mut().position(|x| increase(x) == 6));
    println!("{:?}", v.iter_mut().rposition(|x| increase(x) == 7));
    println!("{}", v.iter_mut().skip(1).count());
    let mut texts = vec!["a".to_string(), "b".to_string()];
    let text: String = texts
        .iter_mut()
        .map(|text| {
            text.push('!');
            text.clone()
        })
        .collect();
    println!("{text} {texts:?} {v:?}");
    let by_number: HashMap<usize, i32> = v.iter_mut().map(increase).enumerate().collect();
    println!("{:?}", by_number.get(&2));
}

pub fn adapted() {
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let mut w = vec![7, 8];
    for x in v.iter_mut().skip(1).take(3) {
        *x += 10;
    }
    for x in v.iter_mut().step_by(2).rev() {
        println!("{}", increase(x));
    }
    for x in v.iter_mut().chain(&mut w).skip(4) {
        *x = -*x;
    }
    v.iter_mut()
        .rev()
        .chain(w.iter_mut().rev())
        .take(4)
        .for_each(|x| {
            increase(x);
        });
    println!("{v:?} {w:?}");
    let mut left = v.iter_mut();
    for x in left.by_ref().take(2) {
        *x = 0;
    }
    left.for_each(|x| *x += 1);
    let mut rows = vec![vec![1, 2], vec![3]];
    for x in rows.iter_mut().flat_map(|row| row.iter_mut()) {
        *x *= 2;
    }
    for part in rows.iter_mut().map(|row| &mut row[1..]) {
        for x in part {
            *x += 100;
        }
    }
    rows.iter_mut().for_each(|row| row.push(0));
    println!("{v:?} {rows:?}");
}

pub fn places() {
    let mut orders = vec![Order::new("a", 1), Order::new("b", 2)];
    for price in orders.iter_mut().map(|order| &mut order.price) {
        *price += 1;
    }
    orders
        .iter_mut()
        .map(|order| &mut order.parts)
        .for_each(|parts| parts.iter_mut().for_each(|part| *part += 5));
    println!("{orders:?}");
    let mut stock = Stock { orders, total: 0 };
    println!("{} {}", stock.raise(), stock.total);
    stock.all().iter_mut().skip(1).for_each(|order| {
        order.raise(3);
    });
    println!("{:?}", stock.orders);
}

pub fn operands() {
    let mut orders = vec![Order::new("a", 1), Order::new("b", 2)];
    let a = joined(
        orders[0].price,
        orders.iter_mut().map(|order| order.raise(1)).sum(),
    );
    let b = orders[0].price + orders.iter_mut().map(|order| order.raise(2)).sum::<i32>();
    let row = vec![
        orders[1].price,
        orders.iter_mut().fold(0, |sum, order| sum + order.raise(3)),
        orders[1].price,
    ];
    println!("{a} {b} {row:?}");
    let c = joined(orders[0].price, {
        orders.iter_mut().for_each(|order| order.price = 7);
        orders[0].price
    });
    println!("{c}");
    let mut v = vec![1, 2, 3];
    if v[0] == 1 && v.iter_mut().any(|x| increase(x) == 3) && v[0] == 2 {
        println!("{v:?}");
    }
    match v[2] + 0 {
        _ if v.iter_mut().all(|x| increase(x) < 4) => println!("small"),
        n => println!("{n} {v:?}"),
    }
}

pub fn lazy() {
    let mut v = vec![1, 2, 3];
    let mut calls = 0;
    let mut later = v.iter_mut().map(|x| {
        calls += 1;
        increase(x)
    });
    println!("made");
    println!("{:?} {:?}", later.next(), later.next());
    println!("{calls} {v:?}");
    v.iter_mut()
        .map(increase)
        .take(1)
        .for_each(|x| println!("{x}"));
    let mut w = vec![9];
    let mut r = &mut v;
    let items = r.iter_mut();
    r = &mut w;
    r.push(8);
    items.for_each(|x| *x *= 2);
    println!("{v:?} {w:?}");
}
