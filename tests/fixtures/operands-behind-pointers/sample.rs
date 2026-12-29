use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub n: i32,
    pub k: i32,
}

pub struct Shelf {
    pub first: Box<Item>,
    pub rest: Vec<Box<Item>>,
    pub count: i32,
}

pub struct Named<'a> {
    pub item: &'a Box<Item>,
}

#[derive(Debug)]
pub struct Pair {
    pub left: i32,
    pub right: i32,
}

#[derive(PartialEq)]
pub enum Side {
    Left(i32),
    Right(i32),
}

fn made(n: i32) -> Box<Item> {
    Box::new(Item { n, k: n + 1 })
}

fn made_shelf(n: i32) -> Shelf {
    Shelf { first: made(n), rest: vec![made(n + 1), made(n + 2)], count: n }
}

fn joined(a: i32, b: i32) -> i32 {
    a * 100 + b
}

fn change(item: &mut Item) -> i32 {
    item.n += 7;
    item.n
}

fn renew(item: &mut Box<Item>) -> i32 {
    *item = made(70);
    3
}

fn swap(a: &mut Item, b: &mut Item) -> i32 {
    let n = a.n;
    a.n = b.n;
    b.n = n;
    n
}

fn take(mut item: Box<Item>) -> i32 {
    item.n += 50;
    item.n
}

fn take_all(mut items: Vec<Box<Item>>) -> i32 {
    items[0].n += 40;
    items[0].n
}

fn run(mut change: impl FnMut() -> i32) -> i32 {
    change()
}

fn lent_part(a: &i32, b: i32) -> i32 {
    *a * 100 + b
}

fn lent_item(item: &Item, b: i32) -> i32 {
    item.n * 100 + b
}

fn lent_pair(pair: &(i32, i32), b: i32) -> i32 {
    pair.0 * 100 + b
}

fn lent_option(option: &Option<i32>, b: i32) -> i32 {
    option.unwrap_or(9) * 100 + b
}

fn lent_box(boxed: &Box<i32>, b: i32) -> i32 {
    **boxed * 100 + b
}

impl Item {
    fn plus(&self, other: i32) -> i32 {
        self.n * 100 + other
    }

    fn bump(&mut self) -> i32 {
        self.n += 9;
        self.k
    }
}

pub fn assigned(a: i32) -> String {
    let mut b = made(a);
    let x = &b;
    let pair = (x.n, { b.n = 7; 3 });
    let x = &b;
    let call = joined(x.n, { b.n = 8; 4 });
    let mut c = Box::new(a);
    let y = &c;
    let list = vec![**y, { *c = 7; 3 }];
    let x = &b;
    let fields = Pair { left: x.n, right: { b.n = 9; b.n } };
    let x = &b;
    let sum = x.n + { b.n = 10; b.n };
    let x = &b;
    let is_less = x.n < { b.n = 1; 5 };
    let x = &b;
    let nested = (x.k, (x.n, { b.k = 6; b.n = 2; 1 }), b.k);
    format!("{pair:?} {call} {list:?} {fields:?} {sum} {is_less} {nested:?}")
}

pub fn keys(a: i32) -> String {
    let mut b = made(a);
    let mut v = vec![1, 2, 3, 4, 5];
    let x = &b;
    v.insert(x.n as usize, { b.n = 2; 9 });
    let x = &b;
    v.insert(x.n as usize, { b.n = 0; 8 });
    let mut m = HashMap::new();
    let x = &b;
    m.insert(x.n, { b.n = 7; 3 });
    let x = &b;
    m.insert(x.n, { b.n = 6; 4 });
    let found: Vec<Option<&i32>> = (0..9).map(|n| m.get(&n)).collect();
    format!("{v:?} {found:?} {}", b.n)
}

pub fn entries(a: i32) -> String {
    let mut b = made(a);
    let mut m: HashMap<i32, i32> = HashMap::new();
    let x = &b;
    m.entry(x.n).or_insert({ b.n = 7; 3 });
    let x = &b;
    *m.entry(x.n).or_insert({ b.n = a; 5 }) += 1;
    let mut lists: HashMap<i32, Vec<i32>> = HashMap::new();
    let x = &b;
    lists.entry(x.n).or_default().push({ b.n = 8; 3 });
    let x = &b;
    lists.entry(x.n).or_default().push({ b.n = a; 4 });
    *m.get_mut(&a).unwrap() += { b.n = 9; 2 };
    let mut w: Vec<HashMap<i32, i32>> = vec![HashMap::new(), HashMap::new()];
    b.n = 1;
    let x = &b;
    *w[x.n as usize].entry({ b.n = 7; 1 }).or_insert(0) += 1;
    format!("{} {} {:?} {:?} {}", m[&a], m[&7], lists[&a], lists[&8], w[1][&1])
}

pub fn changed_by_calls(a: i32) -> String {
    let mut b = made(a);
    let x = &b;
    let first = (x.n, change(&mut b), b.n);
    let x = &b;
    let second = (x.n, b.bump(), b.n);
    let x = &b;
    let third = (x.n, run(|| { b.n += 1; b.n }), b.n);
    let mut other = made(a + 20);
    let x = &b;
    let fourth = (x.n, swap(&mut b, &mut other), other.n);
    let x = &b;
    let fifth = (x.n, renew(&mut b), b.n);
    let x = &b;
    let last = (x.n, { for i in 0..3 { b.n += i; } 2 }, b.n);
    format!("{first:?} {second:?} {third:?} {fourth:?} {fifth:?} {last:?}")
}

pub fn moved(a: i32) -> String {
    let b = made(a);
    let first = (b.n, take(b));
    let b = made(a);
    let second = joined(b.n, joined(1, take(b)));
    let b = made(a);
    let third = b.n - take(b);
    let shelf = made_shelf(a);
    let fourth = (shelf.first.n, shelf.rest[0].n, take(shelf.first), take_all(shelf.rest));
    let b = made(a);
    let last = (b.n, { let mut c = b; c.n = 9; c.n });
    format!("{first:?} {second} {third} {fourth:?} {last:?}")
}

pub fn moved_by_functions(a: i32) -> String {
    let held = Some(made(a));
    let x = held.as_ref().unwrap();
    let first = (x.n, held.map(take));
    let items = vec![made(a), made(a + 1)];
    let x = &items[1];
    let second = (x.n, items.into_iter().map(take).sum::<i32>());
    let taking = |mut item: Box<Item>| { item.n = 6; item.n };
    let held = Some(made(a));
    let x = held.as_ref().unwrap();
    let third = (x.n, held.map(taking));
    format!("{first:?} {second:?} {third:?}")
}

pub fn short_circuits(a: i32) -> String {
    let b = made(a);
    let c = made(a);
    let first = a > 1 && b.n + 50 == take(b);
    let second = a < 2 || c.n == take(c);
    let d = made(a);
    let third = if d.n < take(d) { 1 } else { 2 };
    format!("{first} {second} {third}")
}

pub fn elements(a: i32) -> String {
    let mut v = vec![made(a), made(a + 1)];
    let x = &v[0];
    let first = (x.n, { v[0].n = 9; 1 }, v[0].n);
    let mut numbers = vec![a, 2, 3];
    let y = &numbers;
    let second = (y[0], y.len(), y.contains(&2), { numbers[0] = 8; numbers[1] = 7; 1 });
    let mut m = HashMap::new();
    m.insert(1, made(a));
    let x = &m[&1];
    let third = (x.n, { m.get_mut(&1).unwrap().n = 5; 1 }, m[&1].n);
    let y = &m;
    let last = (y.len(), { m.insert(2, made(1)); 1 }, m.len());
    format!("{first:?} {second:?} {third:?} {last:?}")
}

fn of_shelf(shelf: &mut Shelf) -> (i32, i32, i32) {
    (shelf.first.n, { let Shelf { first, .. } = shelf; first.n += 5; 3 }, shelf.first.n)
}

fn through_another(item: &mut Box<Item>) -> (i32, i32) {
    (item.n, { let other = item; other.n = 60; 4 })
}

fn twice(item: &Box<Item>, owned: Box<Item>) -> i32 {
    joined(item.n, take(owned)) + item.n
}

pub fn parameters(a: i32) -> String {
    let mut whole = made_shelf(a);
    let first = of_shelf(&mut whole);
    let second = through_another(&mut whole.first);
    let third = twice(&whole.first, made(a));
    format!("{first:?} {second:?} {third} {} {}", whole.count, whole.first.n)
}

pub fn lent(a: i32) -> String {
    let b = made(a);
    let c = made(a + 5);
    let mut x = &b;
    let first = lent_part(&x.n, { x = &c; 3 }) + x.n;
    let mut y = &b;
    let second = y.plus({ y = &c; 4 }) + y.n;
    let mut named = Box::new(Named { item: &b });
    let third = named.item.plus({ named.item = &c; 5 }) + named.item.n;
    format!("{first} {second} {third}")
}

pub fn lent_values(a: i32) -> String {
    let mut i = a;
    let mut b = made(a);
    let items = vec![
        lent_item(&Item { n: i, k: 1 }, { i += 5; 3 }),
        Item { n: i, k: 1 }.plus({ i += 5; 3 }),
        lent_item(&Item { n: b.n, k: 1 }, { b.n += 5; 3 }),
    ];
    let read_out = vec![
        lent_part(&{ i }, { i += 5; 3 }),
        lent_part(&{ b.n }, { b.n += 5; 3 }),
    ];
    let others = vec![
        lent_pair(&(i, 1), { i += 5; 3 }),
        lent_option(&Some(i), { i += 5; 3 }),
        lent_box(&Box::new(i), { i += 5; 3 }),
    ];
    let is_equal = &Item { n: i, k: 1 } == &{ i += 5; Item { n: i, k: 1 } };
    let c = made(a);
    let is_same = Side::Left(b.n) == Side::Right(take(b));
    let moved = lent_pair(&(c.n, 1), take(c));
    format!("{items:?} {read_out:?} {others:?} {is_equal} {is_same} {moved}")
}

pub fn patterns(a: i32) -> String {
    let mut whole = made_shelf(a);
    let Shelf { first: x, .. } = &whole;
    let first = (x.n, { whole.first.n = 30; 1 });
    let x = &whole.first;
    let second = match (x.n, { whole.first.n = a; 1 }) {
        (30, _) => 1,
        (_, k) => k + 1,
    };
    let x = &whole.first;
    let third = if let (n, 2) = (x.n, { whole.first.n = 4; 2 }) { n } else { 0 };
    format!("{first:?} {second} {third}")
}

pub fn loops(a: i32) -> String {
    let mut b = made(a + 2);
    let mut found = Vec::new();
    for i in 0..b.n {
        b.n -= 1;
        found.push(i);
    }
    let x = &b;
    for i in (x.n..{ b.n = 0; 5 }) {
        found.push(i);
    }
    while b.n < { b.n += 1; 3 } {
        found.push(b.n);
    }
    format!("{found:?}")
}

pub fn updates(a: i32) -> String {
    let mut b = made(a);
    let x = &b;
    let mut total = 1;
    total += x.n + { b.n = 4; 1 };
    let x = &b;
    total = total * 10 + x.n + { b.n = 5; 1 };
    let mut c = made(a);
    let y = &c;
    b.n = y.n - { c.n = 9; 2 };
    let start = Pair { left: 0, right: 5 };
    let y = &c;
    let pair = Pair { left: y.n + { c.n = 1; c.n }, ..start };
    format!("{total} {b:?} {pair:?}")
}

pub fn texts(a: i32) -> String {
    let mut words = vec![String::from("a"), String::from("b")];
    let mut chars = vec!['c', 'd'];
    let x = &words;
    let y = &chars;
    let first = (x.join("-"), x.concat(), y.iter().collect::<String>(), {
        words[0] = a.to_string();
        chars[1] = 'e';
        2
    });
    let mut b = made(a);
    let x = &b;
    let second = format!("{} {}", { x.n }, { b.n = 6; b.n });
    let x = &b;
    let mut text = String::new();
    text += &(x.n.to_string() + { b.n = 3; "k" });
    format!("{first:?} {second} {text} {words:?} {chars:?}")
}

pub fn unchanged(a: i32) -> String {
    let b = made(a);
    let c = made(a + 1);
    let mut numbers = vec![a];
    let x = &b;
    let first = (x.n, x.plus(a), numbers.len());
    let second = (b.n, take(c));
    let third = (b.n, { numbers.push(1); 2 });
    format!("{first:?} {second:?} {third:?}")
}
