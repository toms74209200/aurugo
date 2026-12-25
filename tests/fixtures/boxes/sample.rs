use std::collections::HashMap;

#[derive(Clone, PartialEq, Default)]
pub struct Item {
    pub count: i32,
    pub name: Box<String>,
    pub sizes: (Box<i32>, i32),
    pub more: Vec<Box<i32>>,
}

impl Item {
    pub fn total(&self) -> i32 {
        self.count + *self.sizes.0 + self.sizes.1
    }

    pub fn grow(&mut self, by: i32) -> &mut Item {
        self.count += by;
        self
    }

    pub fn into_name(self) -> String {
        *self.name
    }

    pub fn size(&mut self) -> &mut i32 {
        &mut self.sizes.0
    }

    pub fn boxed_size(&self) -> &Box<i32> {
        &self.sizes.0
    }
}

fn made(count: i32) -> Box<Item> {
    Box::new(Item {
        count,
        name: Box::new(format!("n{count}")),
        sizes: (Box::new(count * 2), 3),
        more: vec![Box::new(count + 1); 2],
    })
}

fn show(item: &Item) -> String {
    let mut text = format!("{} {} {}", item.count, item.name, item.sizes.0);
    for size in &item.more {
        text += &format!(",{size}");
    }
    text
}

pub fn operators(a: i32) -> String {
    let b = Box::new(a);
    let c = Box::new(4);
    let mut d = Box::new(*b - 1);
    *d += *c;
    *d = *d * 2;
    let is_even = Box::new(*b % 2 == 0);
    let half = Box::new(1.5f64);
    let either = if *is_even && !(*b > 5) { *b } else { -*c };
    format!("{d} {is_even} {either} {} {} {:.2} {b:>4}", b == c, *b < *c, half)
}

fn sum(a: f64, b: f64) -> f64 {
    a + b
}

fn halved(a: f64, by: &mut f64) -> f64 {
    *by *= 2.0;
    sum(a / *by, 1.0)
}

pub fn ratios(a: i32) -> String {
    let mut b = Box::new(a as f64 + 0.5);
    let c = sum(3.0 / *b, 2.0 * *b) + sum(1.0 - *b, *Box::new(*b + 1.0));
    format!("{c} {} {}", halved(9.0, &mut b), sum(*b - 8.0 / *b, 1.0))
}

pub fn moves(a: i32) -> String {
    let mut b = Box::new(a);
    let c = *b;
    b = Box::new(c + 1);
    let mut d = b;
    *d += 1;
    let mut e = made(a);
    let f = *e;
    *e = Item { count: 50, ..*made(a + 1) };
    let name = e.name;
    e.name = Box::new(*name + "!");
    format!("{c} {d} {} {}", show(&f), show(&e))
}

pub fn copies(a: i32) -> String {
    let b = made(a);
    let mut c = b.clone();
    let is_same = b == c && *b == *c;
    c.count += 1;
    *c.sizes.0 += 1;
    c.name.push('x');
    *c.more[1] = 9;
    let mut d = (*b).clone();
    *d.more[0] = 7;
    let mut twice = Box::new(Box::new(a));
    let once = (*twice).clone();
    **twice += 1;
    format!("{} {} {} {is_same} {} {once} {twice}", show(&b), show(&c), show(&d), b == c)
}

pub fn conversions(a: i32) -> String {
    let mut b = made(a);
    let c: &Item = &b;
    let size: &i32 = &c.sizes.0;
    let first = c.total() + *size + **b.boxed_size();
    b.grow(1).grow(2);
    *b.size() += 5;
    let d = &mut b;
    d.grow(3);
    *d.size() += 5;
    let e = show(d);
    let nested = Box::new(made(a));
    let deep = nested.total() + nested.count;
    format!("{first} {e} {deep} {} {}", show(&nested), b.into_name())
}

pub fn in_collections(a: i32) -> String {
    let mut map: HashMap<String, Box<Item>> = HashMap::new();
    map.insert("a".to_string(), made(a));
    let mut other = map.clone();
    other.insert("a".to_string(), made(a / 2));
    let is_same = map == other;
    let found = match map.get("a") {
        Some(item) => item.total(),
        None => -1,
    };
    let option = Some(Box::new(a));
    let mapped = option.clone().map(|b| Box::new(*b + 1));
    let result: Result<Box<i32>, Box<String>> = match a % 3 {
        0 => Err(Box::new("none".to_string())),
        _ => Ok(option.unwrap()),
    };
    let text = match result.clone() {
        Ok(value) => format!("{value}"),
        Err(error) => *error,
    };
    let is_equal = result == Ok(Box::new(a));
    format!("{is_same} {found} {} {text} {is_equal} {}", mapped.unwrap(), map["a"].count)
}

pub fn defaults(a: i32) -> String {
    let mut b = Item::default();
    *b.sizes.0 += a;
    b.name.push('d');
    let c: Box<i32> = Default::default();
    let d = Item { count: a, ..Default::default() };
    format!("{} {c} {}", show(&b), show(&d))
}

fn checked(a: i32) -> Result<Box<i32>, String> {
    if a > 5 {
        return Err(format!("{a} is too large"));
    }
    Ok(Box::new(a))
}

pub fn question(a: i32) -> Result<Box<i32>, String> {
    let b = checked(a)?;
    let c = *checked(a + 1)?;
    Ok(Box::new(*b * c))
}

pub fn known_later(a: i32) -> String {
    let mut list = Vec::new();
    let mut found = None;
    let empty = Box::new(None);
    for b in 0..a {
        if b == 2 {
            found = Some(Box::new(b));
        }
        list.push(Box::new(b));
    }
    let empty: Box<Option<bool>> = empty;
    let count = list.len();
    match found {
        Some(b) => format!("{count} {b} {}", *empty == None),
        None => format!("{count} {}", *empty != Some(true)),
    }
}
