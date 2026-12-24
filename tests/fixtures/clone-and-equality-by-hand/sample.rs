use std::collections::HashMap;

pub struct P(u8);
impl Clone for P {
    fn clone(&self) -> P {
        println!("clone {}", self.0);
        P(self.0 + 10)
    }
}
impl PartialEq for P {
    fn eq(&self, other: &P) -> bool {
        println!("eq {} {}", self.0, other.0);
        self.0 % 10 == other.0 % 10
    }
}
pub struct Q(u8);
impl Copy for Q {}
impl Clone for Q {
    fn clone(&self) -> Self {
        println!("clone Q {}", self.0);
        *self
    }
}
#[derive(Clone, PartialEq)]
struct O {
    a: P,
    n: u8,
    b: P,
    c: usize,
}
#[derive(Clone, PartialEq)]
enum E {
    A(P, u8, P),
    B { x: P },
    C,
}
#[derive(Clone, Copy)]
struct Whole {
    q: Q,
}
#[derive(Clone)]
struct Part {
    q: Q,
}
#[derive(Clone, Copy)]
struct Generic<T> {
    q: Q,
    t: T,
}
enum Shape {
    Dot(u8),
    Line(P, u8),
    None,
}
impl Clone for Shape {
    fn clone(&self) -> Self {
        println!("clone shape");
        match self {
            Shape::Dot(n) => Shape::Dot(*n),
            Shape::Line(p, n) => Shape::Line(p.clone(), *n),
            Shape::None => Shape::None,
        }
    }
}
impl PartialEq for Shape {
    fn eq(&self, other: &Self) -> bool {
        println!("eq shape");
        match (self, other) {
            (Shape::Dot(a), Shape::Dot(b)) => a == b,
            (Shape::Line(a, _), Shape::Line(b, _)) => a == b,
            _ => false,
        }
    }
}
#[derive(Debug)]
enum Unit {
    A,
    B,
}
impl PartialEq for Unit {
    fn eq(&self, _other: &Self) -> bool {
        println!("eq unit");
        true
    }
}
impl Eq for Unit {}
struct W<T> {
    t: T,
    n: u8,
}
impl<T: Clone> Clone for W<T> {
    fn clone(&self) -> Self {
        println!("clone W {}", self.n);
        W {
            t: self.t.clone(),
            n: self.n,
        }
    }
}
impl<T: PartialEq> PartialEq for W<T> {
    fn eq(&self, other: &Self) -> bool {
        println!("eq W {}", self.n);
        self.t == other.t
    }
}
struct Free<T> {
    t: Vec<T>,
}
impl<T> Clone for Free<T> {
    fn clone(&self) -> Self {
        println!("clone free");
        Free { t: Vec::new() }
    }
}
fn dup<T: Clone>(t: &T) -> (T, T) {
    (t.clone(), t.clone())
}
fn dup_copy<T: Copy>(t: &T) -> T {
    t.clone()
}
fn same<T: PartialEq>(a: &T, b: &T) -> bool {
    a == b
}
fn many<T: Clone>(t: T, n: usize) -> Vec<T> {
    vec![t; n]
}
fn freed<T>(t: &Free<T>) -> Free<T> {
    t.clone()
}
fn moved(p: P) -> P {
    let q = p;
    q
}
fn show(p: &P) {
    println!("{}", p.0);
}

pub fn run() {
    let v = vec![P(1), P(2), P(3)];
    let w = v.clone();
    println!("{}", v == w);
    println!("{}", v != vec![P(1), P(3), P(3)]);
    println!("{}", v == vec![P(1)]);
    let o = O {
        a: P(1),
        n: 2,
        b: P(3),
        c: 1,
    };
    let o2 = o.clone();
    println!("{}", o == o2);
    println!(
        "{}",
        o == O {
            a: P(1),
            n: 9,
            b: P(3),
            c: 1
        }
    );
    println!(
        "{}",
        o != O {
            a: P(1),
            n: 2,
            b: P(4),
            c: 2
        }
    );
    println!(
        "{}",
        o != O {
            a: P(1),
            n: 2,
            b: P(3),
            c: 2
        }
    );
    let e = E::A(P(1), 2, P(3));
    println!("{}", e == e.clone());
    println!("{}", e == E::A(P(1), 3, P(3)));
    println!("{}", e == E::B { x: P(1) });
    println!("{}", E::C == E::C);
    let whole = Whole { q: Q(1) };
    let _a = whole.clone();
    let _b = Part { q: Q(2) }.clone();
    let _c = Generic { q: Q(3), t: Q(4) }.clone();
    let _d = Generic { q: Q(3), t: 5u8 }.clone();
    let q = Q(7);
    let _e = q;
    let _f = q.clone();
    let _g = Some(&q).cloned();
    let _h = Some(&q).copied();
    let s = Shape::Line(P(4), 2);
    println!("{}", s == s.clone());
    println!("{}", Shape::Dot(1) != Shape::Dot(1));
    println!("{}", Shape::None == Shape::None);
    println!("{}", Unit::A == Unit::B);
    println!("{}", Unit::A != Unit::B);
    println!("{}", Some(Unit::A) == Some(Unit::B));
    let x = W { t: P(1), n: 1 };
    println!("{}", x == x.clone());
    let y = W {
        t: W {
            t: vec![P(5)],
            n: 2,
        },
        n: 3,
    };
    println!("{}", y == y.clone());
    println!("{}", W { t: 1u8, n: 1 }.clone() == W { t: 1u8, n: 2 });
    let (a, b) = dup(&P(6));
    println!("{}", same(&a, &b));
    let (a, b) = dup(&W {
        t: Some(P(7)),
        n: 4,
    });
    println!("{}", same(&a, &b));
    let (a, b) = dup(&s);
    println!("{}", same(&a, &b));
    dup_copy(&q);
    dup_copy(&Generic { q: Q(8), t: Q(9) });
    for p in &many(P(1), 3) {
        show(p);
    }
    for p in &vec![P(1); 0] {
        show(p);
    }
    println!("{}", vec![vec![P(1); 2]; 2] == vec![vec![P(1); 2]; 2]);
    freed(&Free { t: vec![P(1)] });
    show(&moved(P(9)));
    let mut m = HashMap::new();
    m.insert(1u8, P(1));
    println!("{}", m == m.clone());
    let t = (P(1), 2u8, P(3));
    println!("{}", t == t.clone());
    let r: Result<P, Q> = Ok(P(1));
    r.clone();
    let _ = P(5).clone();
    P(6).clone();
    twice(&P(8));
}
fn twice(p: &P) {
    for q in &vec![p] {
        let _r = q.clone();
    }
}
