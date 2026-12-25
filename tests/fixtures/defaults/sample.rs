use std::collections::HashMap;
pub struct Turns {
    count: u8,
    name: String,
}
impl Default for Turns {
    fn default() -> Self {
        println!("turns");
        Turns {
            count: 3,
            name: String::from("start"),
        }
    }
}
#[derive(Default)]
struct Point {
    x: u8,
    y: i64,
    f: f64,
    g: f32,
    c: char,
    b: bool,
    s: String,
    t: &'static str,
}
#[derive(Default)]
struct Outer {
    first: Turns,
    point: Point,
    list: Vec<Turns>,
    map: HashMap<u8, Turns>,
    some: Option<Turns>,
    pair: (Turns, u8, Turns),
    unit: (),
    next: Option<&'static Outer>,
    last: Turns,
}
#[derive(Default)]
struct Empty;
#[derive(Default)]
struct Tuple(u8, Turns, Holder<Turns>);
#[derive(Default)]
struct Holder<T> {
    value: T,
    values: Vec<T>,
    maybe: Option<T>,
}
struct Generic<A, B> {
    a: Vec<A>,
    b: Option<B>,
    n: u8,
}
impl<B, A> Default for Generic<A, B> {
    fn default() -> Self {
        println!("generic");
        Self {
            a: Vec::new(),
            b: None,
            n: 9,
        }
    }
}
enum Shape {
    Dot(u8),
    Line,
}
impl Default for Shape {
    fn default() -> Shape {
        println!("shape");
        Shape::Dot(4)
    }
}
enum Way {
    Up,
    Down,
}
impl std::default::Default for Way {
    fn default() -> Way {
        Way::Down
    }
}
struct Own {
    n: u8,
}
impl Own {
    fn default() -> Own {
        println!("own");
        Own { n: 1 }
    }
}
#[derive(Default)]
struct Nested {
    a: Generic<u8, String>,
    b: Shape,
    c: Way,
    d: Holder<Holder<u8>>,
}
fn noisy(n: u8) -> u8 {
    println!("noisy {n}");
    n
}
fn number(w: &Way) -> u8 {
    match w {
        Way::Up => 1,
        Way::Down => 2,
    }
}
fn dot(s: &Shape) -> u8 {
    match s {
        Shape::Dot(n) => *n,
        Shape::Line => 0,
    }
}
fn made() -> Turns {
    Default::default()
}
fn taken(t: Turns, n: u8) -> u8 {
    t.count + n
}
fn length<T>(g: Generic<T, T>) -> usize {
    g.a.len()
}
fn any<T>() -> Generic<T, u8> {
    Generic::default()
}
pub fn run() {
    let t = Turns::default();
    println!("{} {}", t.count, t.name);
    let o = Outer::default();
    println!(
        "{} {} {} {}",
        o.first.count,
        o.list.len(),
        o.map.len(),
        o.pair.0.count + o.pair.2.count + o.last.count
    );
    println!("{} {} {}", o.some.is_none(), o.next.is_none(), o.pair.1);
    let p = &o.point;
    println!(
        "{} {} {} {} [{}] {} [{}] [{}]",
        p.x, p.y, p.f, p.g, p.c, p.b, p.s, p.t
    );
    let _ = Empty::default();
    let _e: Empty = Default::default();
    let u = Tuple::default();
    println!("{} {} {}", u.0, u.1.count, u.2.value.count);
    println!("{} {}", u.2.values.len(), u.2.maybe.is_none());
    let h: Holder<u16> = Holder::default();
    println!("{}", h.value);
    let h = Holder::<String>::default();
    println!("[{}]", h.value);
    let n = Nested::default();
    println!(
        "{} {} {} {}",
        n.a.n,
        dot(&n.b),
        number(&n.c),
        n.d.value.value
    );
    println!("{}", Own::default().n);
    println!("{}", made().count);
    println!("{}", taken(Default::default(), Default::default()));
    let s = Outer {
        point: Point {
            x: noisy(5),
            ..Default::default()
        },
        first: Turns {
            count: noisy(6),
            ..Turns::default()
        },
        ..Default::default()
    };
    println!("{} {}", s.point.x, s.first.count);
    println!("{}", length::<u8>(Default::default()));
    println!("{}", any::<bool>().n);
    let a: u8 = Default::default();
    let b = u64::default() + 1;
    let c = i32::default() - 1;
    let d = (
        u8::default(),
        String::default(),
        f64::default(),
        bool::default(),
        char::default() == '\0',
    );
    println!("{a} {b} {c} {} [{}] {} {} {}", d.0, d.1, d.2, d.3, d.4);
    let v: Vec<u8> = Vec::default();
    let m = HashMap::<u8, u8>::default();
    let q = Option::<u8>::default();
    println!("{} {} {}", v.len(), m.len(), q.is_none());
    let mut later = Default::default();
    println!("{}", later == 5u8);
    later = 5u8;
    println!("{later}");
    let mut turns = vec![Turns::default()];
    turns.push(Default::default());
    println!("{}", turns.len());
    let k: (u8, Turns) = Default::default();
    println!("{} {}", k.0, k.1.count);
    if n.b == Default::default() {
        println!("same");
    }
    let x: u8 = if a == 0 { Default::default() } else { 1 };
    println!("{x} {}", 1.0 / f64::default());
}
impl PartialEq for Shape {
    fn eq(&self, o: &Self) -> bool {
        println!("eq");
        dot(self) == dot(o)
    }
}
