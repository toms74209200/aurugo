use std::collections::HashMap;

pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Word(pub String);

pub struct Marker;

pub struct Entry {
    pub key: String,
    pub at: Point,
    pub scores: Vec<u8>,
}

pub enum Only {
    One(u8, Point),
}

pub enum Single {
    Unit,
}

pub enum Either {
    Left(u8),
    Right { value: u8 },
}

pub struct Both(pub Result<u8, u8>, pub Either);

pub trait Moving {
    fn moved(&self, by: Point) -> i32;

    fn twice(&self, by: Point) -> i32 {
        let Point { x, y } = by;
        self.moved(Point { x: x * 2, y: y * 2 })
    }
}

impl Moving for Point {
    fn moved(&self, Point { x, y }: Point) -> i32 {
        let Self { x: own, .. } = self;
        own + self.y + x * y
    }
}

impl Point {
    fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    fn sum(Self { x, y }: Self) -> i32 {
        x + y
    }

    fn width(&Point { x, .. }: &Point) -> i32 {
        x
    }

    fn height(mut y: i32, Point { y: more, .. }: &Point) -> i32 {
        y += *more;
        y
    }

    fn scaled(self, _: i32, by: i32) -> i32 {
        let Self { x, mut y } = self;
        y *= by;
        x + y
    }

    fn all(mut whole @ Point { x, .. }: Point) -> i32 {
        whole.x += 1;
        whole.x * 10 + x
    }
}

fn next() -> Point {
    println!("next");
    Point::new(3, 4)
}

fn text(Word(text): Word) -> String {
    text
}

fn length(Word(text): &Word, Marker: Marker, _: u8, _: u8) -> usize {
    text.len()
}

fn first((n): u8, &m: &u8, value: u8) -> u8 {
    n + m + value
}

fn named(all @ Entry { key, at: Point { x, .. }, .. }: &Entry) -> i32 {
    if key.is_empty() { all.at.y } else { *x }
}

fn unread(Point { x: _, .. }: Point, Word(_): Word) -> u8 {
    1
}

fn of_only(Only::One(n, Point { x, .. }): Only) -> i32 {
    if n == 1 { x } else { 0 }
}

fn of_result((Ok(n) | Err(n)): Result<u8, u8>) -> u8 {
    n
}

fn of_both(Both(Ok(a) | Err(a), Either::Left(b) | Either::Right { value: b }): Both) -> u8 {
    a * 10 + b
}

pub fn lets() {
    let Point { x, y } = next();
    println!("{x} {y}");
    let Point { x: other, .. } = next();
    println!("{other}");
    let _ = next();
    let Point { .. } = next();
    let Word(word) = Word("word".to_string());
    println!("{word}");
    let point = Point::new(1, 2);
    let Point { x: ref a, y: mut b } = point;
    b += *a;
    println!("{} {b}", point.y);
    let all @ Point { x, .. } = &point;
    println!("{} {x}", all.y);
    let Entry { key, at: Point { y, .. }, scores } = made("a", 5);
    println!("{key} {y} {}", scores.len());
    let Entry { mut scores, .. } = made("a", 5);
    scores.push(3);
    println!("{}", scores.len());
    let Marker = Marker;
    let (n): u8 = 5;
    let &m = &n;
    let mut k = m;
    k += 1;
    println!("{n} {k}");
    let Word(_) = Word("unused".to_string());
    let x = {
        let Point { x, .. } = next();
        x + 1
    };
    println!("{x}");
    let Point { mut x, .. } = point;
    x = 5;
}

pub fn enums() {
    let Only::One(a, Point { y, .. }) = Only::One(7, Point::new(8, 9));
    println!("{a} {y}");
    let Only::One(..) = Only::One(7, Point::new(8, 9));
    let Single::Unit = Single::Unit;
    let whole @ Only::One(..) = Only::One(1, Point::new(8, 9));
    println!("{}", of_only(whole));
    let left: Result<u8, u8> = Ok(1);
    let (Ok(value) | Err(value)) = left;
    println!("{value} {} {}", of_result(Ok(2)), of_result(Err(3)));
    let (Ok(_) | Err(_)) = left;
    println!("{}", of_both(Both(Ok(1), Either::Left(2))));
    println!("{}", of_both(Both(Err(3), Either::Right { value: 4 })));
    let (Either::Left(mut n) | Either::Right { value: mut n }) = Either::Left(5);
    n += 1;
    println!("{n}");
}

fn made(key: &str, x: i32) -> Entry {
    Entry { key: key.to_string(), at: Point::new(x, x + 1), scores: vec![1, 2] }
}

pub fn parameters() {
    println!("{} {}", Point::sum(Point::new(1, 2)), Point::width(&Point::new(1, 2)));
    println!("{}", Point::height(5, &Point::new(1, 2)));
    println!("{}", Point::new(1, 2).scaled(9, 3));
    println!("{}", Point::all(Point::new(4, 2)));
    println!("{} {}", Point::new(1, 2).moved(Point::new(3, 4)), Point::new(1, 2).twice(next()));
    println!("{} {}", text(Word("a".to_string())), length(&Word("abc".to_string()), Marker, 1, 2));
    println!("{}", first(1, &2, 3));
    println!("{} {}", named(&made("a", 1)), named(&made("", 1)));
    println!("{}", unread(Point::new(1, 2), Word("a".to_string())));
}

pub fn loops() {
    let entries = vec![made("a", 1), made("b", 2)];
    for Entry { key, at: Point { x, .. }, .. } in &entries {
        println!("{key} {x}");
    }
    for &Entry { at: Point { mut y, .. }, .. } in &entries {
        y += 1;
        println!("{y}");
    }
    for Entry { key, mut scores, .. } in entries {
        scores.push(1);
        println!("{key} {}", scores.len());
    }
    for Marker in vec![Marker, Marker] {
        println!("marker");
    }
    for Word(_) in vec![Word("a".to_string())] {
        println!("word");
    }
    for Point { mut x, .. } in vec![next()] {
        x = 1;
    }
    for Only::One(n, _) in vec![Only::One(1, next())] {
        println!("{n}");
    }
    for (Ok(n) | Err(n)) in vec![Ok(1), Err(2)] {
        if n == 1 {
            continue;
        }
        println!("{n}");
    }
    for all @ n in 0..2 {
        println!("{}", all + n);
    }
    for (n) in 1..=2 {
        println!("{n}");
    }
    for &n in &vec![4, 5] {
        println!("{}", n + 1);
    }
    let mut words = HashMap::new();
    words.insert(1, made("c", 3));
    for (&n, Entry { key, at, .. }) in &words {
        println!("{n} {key} {}", at.x);
    }
    for (ref n, _) in &words {
        println!("{n}");
    }
    for (all @ _, Entry { at: Point { x, y }, .. }) in words {
        println!("{all} {}", x + y);
    }
}
