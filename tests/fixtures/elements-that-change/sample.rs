use std::collections::HashMap;
use std::fmt::Debug;

#[derive(Debug, Clone, PartialEq)]
struct Order {
    name: String,
    price: i32,
    parts: Vec<i32>,
}

impl Order {
    fn new(name: &str, price: i32) -> Self {
        let parts = vec![price, price * 2];
        let name = name.to_string();
        Order { name, price, parts }
    }

    fn raise(&mut self, by: i32) -> i32 {
        self.price += by;
        self.price
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(i32),
    Words { all: Vec<String> },
    End,
}

#[derive(Debug, Clone)]
enum Content {
    Numbers(Vec<i32>),
    Nothing,
}

#[derive(Debug, Clone)]
struct Boxed {
    values: Box<Vec<i32>>,
    next: Option<Box<Boxed>>,
}

trait Counter {
    fn count(&mut self, by: i32) -> i32;
}

struct Up(i32);

struct All {
    counts: Vec<i32>,
}

impl Counter for Up {
    fn count(&mut self, by: i32) -> i32 {
        self.0 += by;
        self.0
    }
}

impl Counter for All {
    fn count(&mut self, by: i32) -> i32 {
        let mut sum = 0;
        for count in &mut self.counts {
            *count += by;
            sum += *count;
        }
        sum
    }
}

struct Stock {
    orders: Vec<Order>,
    totals: Vec<i32>,
    turns: usize,
}

impl Stock {
    fn raise(&mut self) -> i32 {
        for order in self.orders.iter_mut() {
            for total in self.totals.iter_mut() {
                *total += order.price;
                self.turns += 1;
            }
            order.raise(self.turns as i32);
        }
        let Stock { orders, totals, .. } = self;
        for (order, total) in orders.iter_mut().zip(totals) {
            order.price -= *total;
            *total = 0;
        }
        self.orders[0].price
    }

    fn all(&mut self) -> &mut Vec<Order> {
        self.turns += 1;
        println!("all {}", self.turns);
        &mut self.orders
    }

    fn after(&mut self, start: usize) -> &mut [Order] {
        &mut self.orders[start..]
    }
}

fn joined(first: i32, second: i32) -> i32 {
    first * 100 + second
}

fn increase(value: &mut i32) -> i32 {
    *value += 1;
    *value
}

pub fn numbers() {
    let mut v = vec![1, 2, 3];
    for x in &mut v {
        *x += 1;
    }
    for x in v.iter_mut() {
        *x *= *x;
    }
    for x in (&mut v).into_iter() {
        *x = -*x;
    }
    println!("{v:?}");
    let mut none: Vec<i32> = Vec::new();
    for x in &mut none {
        *x += 1;
    }
    for x in &mut vec![1, 2] {
        println!("{}", increase(x));
    }
    let mut floats = vec![2.25f64, 9.0];
    for x in &mut floats {
        *x = x.sqrt();
    }
    let mut texts = vec!["a".to_string(), "bc".to_string()];
    for text in &mut texts {
        let old = text.clone();
        text.push_str(&old);
        *text += "!";
        if text == "aa!" {
            text.clear();
        }
        println!("{old} {text} {}", text.len());
    }
    let mut flags = vec![true, false];
    for flag in &mut flags {
        *flag = !*flag;
    }
    println!("{none:?} {floats:?} {texts:?} {flags:?}");
}

fn halve(values: &mut [i32]) {
    for value in values {
        *value /= 2;
    }
}

fn raised(values: &mut Vec<i32>) -> usize {
    for value in values.iter_mut() {
        *value += 10;
    }
    for value in &mut *values {
        *value += 100;
    }
    values.push(0);
    for value in values.into_iter() {
        *value += 1;
    }
    values.len()
}

pub fn slice() {
    let mut v = vec![10, 20, 30];
    halve(&mut v);
    halve(&mut v[1..]);
    println!("{} {v:?}", raised(&mut v));
}

fn passed_down(values: &mut [i32], depth: i32) {
    for value in values.iter_mut() {
        *value += depth;
    }
    if values.len() > 1 {
        passed_down(&mut values[1..], depth * 10);
    }
}

pub fn part() {
    let mut v = vec![1, 2, 3, 4];
    for x in &mut v[1..] {
        *x += 1;
    }
    for x in v[1..3].iter_mut() {
        *x *= 2;
    }
    for x in v[..=1].iter_mut().rev() {
        *x = 0;
    }
    println!("{v:?}");
    passed_down(&mut v, 1);
    println!("{v:?}");
}

pub fn structs() {
    let mut orders = vec![Order::new("a", 1), Order::new("b", 2)];
    for order in &mut orders {
        let before = order.clone();
        order.price += 1;
        order.parts.push(order.price);
        order.name.push('!');
        println!("{before:?} {} {}", order.raise(5), before == *order);
        if order.price > 7 {
            *order = Order::new("new", 0);
        }
    }
    println!("{orders:?}");
    let mut points = vec![Point { x: 1, y: 2 }, Point { x: 3, y: 4 }];
    let mut last = Point { x: 0, y: 0 };
    let mut copies = Vec::new();
    for point in points.iter_mut() {
        let old = *point;
        point.x += last.x;
        last = *point;
        point.y = 0;
        copies.push(old);
        copies.push(*point);
        point.x *= 2;
    }
    println!("{points:?} {copies:?} {last:?}");
}

pub fn patterns() {
    let mut pairs = vec![(1, "a".to_string()), (2, "b".to_string())];
    for (number, text) in &mut pairs {
        *number += 1;
        text.push('!');
    }
    for (number, _) in pairs.iter_mut() {
        *number *= 2;
    }
    let mut orders = vec![Order::new("a", 1), Order::new("b", 2)];
    for Order { price, parts, .. } in &mut orders {
        for part in parts.iter_mut() {
            *part += *price;
            *price += 1;
        }
        parts.push(0);
    }
    for (index, Order { price, .. }) in orders.iter_mut().enumerate() {
        *price += index as i32;
    }
    let mut nested = vec![((1, 2), vec![3]), ((4, 5), vec![6])];
    for ((first, second), rest) in &mut nested {
        *first += *second;
        rest.push(*first);
    }
    println!("{pairs:?} {orders:?} {nested:?}");
}

pub fn enums() {
    let words = Token::Words {
        all: vec!["a".to_string()],
    };
    let mut tokens = vec![Token::Number(1), words, Token::End, Token::Number(9)];
    for token in &mut tokens {
        match token {
            Token::Number(n) if *n > 5 => *n = 0,
            Token::Number(n) => {
                *n += 1;
                if *n == 2 {
                    *token = Token::End;
                }
            }
            Token::Words { all } => {
                for word in all.iter_mut() {
                    word.push('?');
                }
                all.push("last".to_string());
            }
            Token::End => *token = Token::Number(7),
        }
    }
    println!("{tokens:?}");
    for pair in tokens.iter_mut().enumerate() {
        match pair {
            (index, Token::Number(n)) if *n == 7 => *n = index as i32,
            (0, token) => *token = Token::Number(1),
            (_, Token::Words { all }) if all.len() > 1 => all.clear(),
            (_, token) => println!("other {token:?}"),
        }
    }
    println!("{tokens:?}");
}

pub fn options() {
    let mut orders = vec![None, Some(Order::new("a", 1))];
    for order in &mut orders {
        if let Some(order) = order {
            order.raise(1);
        } else {
            *order = Some(Order::new("made", 3));
        }
        let Some(Order { price, .. }) = order else {
            continue;
        };
        *price += 1;
    }
    let mut results = vec![Ok(1), Err("a".to_string())];
    for result in &mut results {
        match result {
            Ok(value) => *value += 1,
            Err(text) => text.push('b'),
        }
    }
    println!("{orders:?} {results:?}");
}

pub fn numbered() {
    let mut v = vec![5, 5, 5];
    for (i, x) in v.iter_mut().enumerate() {
        *x += i as i32;
    }
    for (i, x) in v.iter_mut().enumerate().rev() {
        *x *= i as i32;
        println!("{i} {x}");
    }
    let mut sizes = vec![0; 3];
    for (i, _) in v.iter_mut().enumerate() {
        sizes[i] = i * 2;
    }
    for (i, size) in sizes[1..].iter_mut().enumerate() {
        *size -= i;
    }
    for (_, x) in v.iter_mut().enumerate() {
        *x += 1;
    }
    for pair in v.iter_mut().enumerate() {
        *pair.1 += pair.0 as i32;
        let mut change = || {
            *pair.1 += 1;
            *pair.1
        };
        println!("{}", joined(change(), change()));
        println!("{} {}", pair.0, increase(pair.1));
        let (i, x) = pair;
        *x -= i as i32;
    }
    println!("{v:?} {sizes:?}");
}

pub fn backward() {
    let mut v = vec![1, 2, 3];
    let mut sum = 0;
    for x in v.iter_mut().rev() {
        sum += *x;
        *x = sum;
    }
    println!("{v:?}");
}

pub fn grid() {
    let mut grid = vec![vec![1, 2], vec![3], Vec::new()];
    for row in &mut grid {
        for cell in row.iter_mut() {
            *cell += 1;
        }
        row.push(0);
        for cell in row {
            *cell += 1;
        }
    }
    'rows: for (y, row) in grid.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            match *cell {
                4 => continue 'rows,
                5 => break 'rows,
                _ => *cell = joined(x as i32, y as i32),
            }
        }
        row.insert(0, 50);
    }
    for row in grid[1..].iter_mut() {
        *row = vec![row.len() as i32];
    }
    println!("{grid:?}");
}

fn owned(values: &mut Vec<i32>) -> &mut Vec<i32> {
    println!("owned");
    values
}

fn next(index: &mut usize) -> usize {
    *index += 1;
    *index - 1
}

pub fn once() {
    let mut v = vec![1, 2];
    for x in owned(&mut v) {
        *x += 1;
    }
    for x in owned(&mut v).iter_mut().rev() {
        *x += 1;
    }
    let mut grid = vec![vec![1, 2], vec![3, 4]];
    let mut index = 0;
    for x in grid[next(&mut index)].iter_mut() {
        *x += next(&mut index) as i32;
    }
    let orders = vec![Order::new("a", 1), Order::new("b", 2), Order::new("c", 3)];
    let mut stock = Stock {
        orders,
        totals: vec![1, 2],
        turns: 0,
    };
    for order in stock.all() {
        order.price += 1;
    }
    for (i, order) in stock.after(1).iter_mut().enumerate() {
        order.price += i as i32;
    }
    println!("{v:?} {grid:?} {index} {:?}", stock.orders);
}

pub fn moved_index() {
    let mut grid = vec![vec![1, 2, 3], vec![4, 5, 6]];
    let mut i = 0;
    for x in grid[i].iter_mut() {
        i += 1;
        *x += i as i32;
    }
    let mut start = 1;
    for x in &mut grid[1][start..] {
        start += 1;
        *x = start as i32;
    }
    println!("{grid:?} {i} {start}");
}

pub fn replaced() {
    let (mut v, mut w, mut u) = (vec![1, 2, 3], vec![4, 5, 6], vec![7]);
    let mut r = &mut v;
    let mut other = &mut w;
    for x in r.iter_mut() {
        *x += 1;
        if *x == 3 {
            r = other;
            other = &mut u;
            break;
        }
    }
    for (i, x) in r.iter_mut().enumerate().rev() {
        *x = i as i32;
        if i == 1 {
            r = other;
            break;
        }
    }
    r.push(1);
    println!("{v:?} {w:?} {u:?}");
}

fn until(values: &mut Vec<i32>, limit: i32) -> Option<usize> {
    for (i, value) in values.iter_mut().enumerate() {
        if *value > limit {
            return Some(i);
        }
        *value = 0;
    }
    None
}

fn checked(values: &mut [i32]) -> Result<i32, String> {
    let mut sum = 0;
    for value in values {
        *value += 1;
        sum += positive(*value)?;
    }
    Ok(sum)
}

fn positive(value: i32) -> Result<i32, String> {
    match value > 0 {
        true => Ok(value),
        false => Err(format!("{value} is not positive")),
    }
}

pub fn leaves() {
    let mut v = vec![1, 2, 3, 4];
    println!("{:?} {:?}", until(&mut v, 2), until(&mut v, 9));
    println!("{v:?}");
    let mut w = vec![1, -5, 3];
    println!("{:?} {w:?}", checked(&mut w));
    println!("{:?} {w:?}", checked(&mut w[2..]));
    for x in &mut w {
        if *x < 0 {
            continue;
        }
        *x = 9;
    }
    println!("{w:?}");
}

pub fn kept() {
    let mut v = vec![3, 9, 4];
    let mut none = 0;
    let mut best = &mut none;
    for x in &mut v {
        if *x > *best {
            best = x;
        }
    }
    *best = 100;
    println!("{v:?}");
    let mut content = Content::Numbers(vec![1, 2]);
    let mut last = &mut none;
    if let Content::Numbers(numbers) = &mut content {
        for number in numbers.iter_mut() {
            last = number;
        }
    }
    *last = 5;
    println!("{content:?} {none}");
}

fn first_above(values: &mut Vec<i32>, limit: i32) -> &mut i32 {
    for value in values.iter_mut() {
        if *value > limit {
            return value;
        }
    }
    panic!("nothing above {limit}")
}

pub fn returned() {
    let mut v = vec![1, 5, 9];
    *first_above(&mut v, 3) = 0;
    let found = first_above(&mut v, 3);
    *found += 1;
    println!("{v:?}");
}

pub fn fields() {
    let orders = vec![Order::new("a", 1), Order::new("b", 2)];
    let mut stock = Stock {
        orders,
        totals: vec![10, 20],
        turns: 0,
    };
    println!(
        "{} {:?} {:?} {}",
        stock.raise(),
        stock.orders,
        stock.totals,
        stock.turns
    );
}

pub fn captured() {
    let mut v = vec![1, 2, 3];
    let mut turns = 0;
    let mut raise = |by: i32| {
        for x in &mut v {
            turns += 1;
            *x += by;
            if *x > 12 {
                return *x;
            }
        }
        0
    };
    println!("{}", joined(raise(1), raise(9)));
    println!("{v:?} {turns}");
    let mut kept: Vec<i32> = Vec::new();
    for x in &mut v {
        let mut twice = || {
            *x *= 2;
            *x
        };
        kept.push(twice() + twice());
    }
    println!("{v:?} {kept:?}");
}

pub fn asked() {
    let mut v = vec![1, 2, 3];
    for x in &mut v {
        if x == &mut 2 {
            println!("two");
        }
        println!("{x} {x:?} {:>3}", x);
        println!("{}", joined(*x, increase(x)));
    }
    let row = vec![
        v[0],
        {
            for x in &mut v {
                *x += 1;
            }
            v[0]
        },
        v[0],
    ];
    println!("{row:?}");
}

fn walked(token: &mut Token, by: i32) {
    if let Token::Number(n) = token {
        *n += by;
    }
}

pub fn calls() {
    let mut tokens = vec![Token::Number(1), Token::End];
    for (i, token) in tokens.iter_mut().enumerate() {
        walked(token, i as i32 + 5);
    }
    let mut counters: Vec<Box<dyn Counter>> =
        vec![Box::new(Up(1)), Box::new(All { counts: vec![1, 2] })];
    for (i, counter) in counters.iter_mut().enumerate() {
        println!("{}", counter.count(i as i32));
    }
    for counter in &mut counters {
        println!("{}", counter.count(1));
        *counter = Box::new(Up(counter.count(0)));
    }
    println!("{tokens:?} {}", counters[1].count(0));
}

pub fn holders() {
    let mut content = Content::Numbers(vec![1, 2]);
    if let Content::Numbers(numbers) = &mut content {
        for number in numbers.iter_mut() {
            *number += 1;
        }
        numbers.push(4);
        for number in numbers {
            *number += 1;
        }
    }
    println!("{content:?} {:?}", Content::Nothing);
    let mut stock: HashMap<&str, Vec<i32>> = HashMap::new();
    for count in stock.entry("a").or_insert(vec![1, 2]) {
        *count += 1;
    }
    for (i, count) in stock.get_mut("a").unwrap().iter_mut().enumerate() {
        *count += i as i32;
    }
    for count in stock.entry("b").or_default().iter_mut() {
        *count += 1;
    }
    println!("{:?} {:?}", stock.get("a"), stock.get("b"));
    let inner = Boxed {
        values: Box::new(vec![1]),
        next: None,
    };
    let mut boxed = Boxed {
        values: Box::new(vec![2, 3]),
        next: Some(Box::new(inner)),
    };
    let copy = boxed.clone();
    for value in boxed.values.iter_mut() {
        *value += 1;
    }
    if let Some(next) = &mut boxed.next {
        for value in &mut *next.values {
            *value += 10;
        }
    }
    println!("{boxed:?} {copy:?}");
}

fn filled<T: Clone + Debug>(values: &mut [T], with: &T) {
    for (i, value) in values.iter_mut().enumerate() {
        let old = value.clone();
        if i % 2 == 0 {
            *value = with.clone();
        }
        println!("{old:?} {value:?}");
    }
}

pub fn generics() {
    let mut v = vec![1, 2, 3];
    filled(&mut v, &9);
    let mut texts = vec!["a".to_string(), "b".to_string()];
    filled(&mut texts[1..], &"c".to_string());
    println!("{v:?} {texts:?}");
}

pub fn names() {
    let mut index = vec![1, 2];
    for index in &mut index {
        *index += 1;
    }
    for (index, items) in index[1..].iter_mut().enumerate() {
        *items += index as i32;
    }
    let mut items = vec![vec![1], vec![2]];
    for items in items[0].iter_mut() {
        *items += 1;
    }
    let mut value = vec![1, 2];
    for value in value.iter_mut().enumerate() {
        let (index, items) = value;
        *items += index as i32;
    }
    println!("{index:?} {items:?} {value:?}");
}

pub fn retargeted() {
    let mut first = vec![Token::Number(1), Token::End, Token::Number(5)];
    let mut second = vec![Token::End, Token::Number(100)];
    let mut third = second.clone();
    for mut pair in first.iter_mut().enumerate() {
        for other in second.iter_mut().enumerate() {
            if let (at, Token::Number(n)) = pair {
                pair = other;
                *n = 7 + at as i32;
            }
        }
        for other in third.iter_mut().enumerate() {
            if let Token::Number(n) = pair.1 {
                pair = other;
                *n *= 2;
            }
        }
        *pair.1 = Token::Number(3);
    }
    println!("{first:?} {second:?} {third:?}");
}
