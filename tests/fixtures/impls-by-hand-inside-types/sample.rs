#[derive(Debug)]
pub struct P {
    n: u8,
    m: u8,
}
impl Clone for P {
    fn clone(&self) -> P {
        println!("clone {} {}", self.n, self.m);
        if self.n == 99 {
            panic!("no clone");
        }
        P {
            n: self.n + 1,
            m: self.m,
        }
    }
}
impl std::cmp::PartialEq for P {
    fn eq(&self, other: &Self) -> bool {
        println!("eq {} {}", self.n, other.n);
        self.m == other.m
    }
}
mod other {
    use super::P;
    pub trait Copied {
        fn clone(&self) -> u8;
        fn eq(&self, a: u8) -> u8;
    }
    impl Copied for P {
        fn clone(&self) -> u8 {
            println!("other clone");
            self.n
        }
        fn eq(&self, a: u8) -> u8 {
            a
        }
    }
    pub fn both(p: &P) -> u8 {
        Copied::clone(p) + Copied::eq(p, 3)
    }
}
#[derive(Clone, PartialEq)]
enum Tree {
    Leaf(P),
    Two(Vec<Tree>, P),
    Empty,
}
struct Node {
    next: Option<P>,
    other: Vec<P>,
    t: (P, u8),
}
impl Clone for Node {
    fn clone(&self) -> Self {
        println!("clone node");
        Self {
            next: self.next.clone(),
            other: self.other.clone(),
            t: self.t.clone(),
        }
    }
}
struct Pair<A, B> {
    a: A,
    b: B,
}
impl<B: Clone, A: Clone> Clone for Pair<A, B> {
    fn clone(&self) -> Self {
        println!("clone pair");
        let b = self.b.clone();
        Pair {
            a: self.a.clone(),
            b,
        }
    }
}
impl<X: PartialEq, Y: PartialEq> PartialEq for Pair<X, Y> {
    fn eq(&self, other: &Self) -> bool {
        println!("eq pair");
        self.b == other.b && self.a == other.a
    }
}
enum Either<A, B> {
    Left(A),
    Right(B),
    No,
}
impl<B: Clone, A: Clone> Clone for Either<A, B> {
    fn clone(&self) -> Self {
        println!("clone either");
        match self {
            Either::Left(a) => Either::Left(a.clone()),
            Either::Right(b) => Either::Right(b.clone()),
            Either::No => Either::No,
        }
    }
}
impl<X: PartialEq, Y: PartialEq> PartialEq for Either<X, Y> {
    fn eq(&self, other: &Self) -> bool {
        println!("eq either");
        match (self, other) {
            (Either::Left(a), Either::Left(b)) => a == b,
            (Either::Right(a), Either::Right(b)) => a == b,
            _ => false,
        }
    }
}
#[derive(Clone, PartialEq)]
struct Holds<T> {
    p: Pair<T, u8>,
    e: Either<u8, T>,
    n: u16,
}
fn made(n: u8) -> P {
    println!("made {n}");
    P { n, m: n }
}
fn first(a: P, b: u8, c: P) -> P {
    println!("first {b}");
    if b == 0 { a } else { c }
}
fn twice<T: Clone + PartialEq>(x: &Holds<T>) -> bool {
    let y = x.clone();
    y == *x && y.clone() != y
}
fn chosen(p: &P, v: &[u8], i: usize) -> P {
    first(p.clone(), v[i], p.clone())
}
fn next(p: &P) -> Option<P> {
    Some(p.clone())
}
pub fn run() {
    let p = made(1);
    println!("{}", other::both(&p));
    let q = P { m: 7, ..p.clone() };
    println!("{} {}", q.n, q.m);
    println!("{}", p.clone() == q.clone());
    println!("{}", made(3) == made(4) || made(5) == made(5));
    if let Some(x) = next(&p) {
        println!("{}", x.n);
    }
    match p.clone() {
        P { n: 2, m } => println!("two {m}"),
        P { n, .. } => println!("{n}"),
    }
    let c = |x: &P| x.clone();
    println!("{}", c(&p).n);
    let o = Some(made(9));
    println!("{}", o.as_ref().map(|x| x.clone()).unwrap().n);
    let mut v = vec![made(1), made(2)];
    v.push(v[0].clone());
    v[1] = v[2].clone();
    for x in v.clone() {
        println!("{}", x.n);
    }
    let t = Tree::Two(vec![Tree::Leaf(made(1)), Tree::Empty], made(2));
    println!("{}", t == t.clone());
    let n = Node {
        next: Some(made(1)),
        other: v,
        t: (made(5), 5),
    };
    let n2 = n.clone();
    println!("{} {} {}", n2.t.0.n, n2.other.len(), n2.next == n.next);
    println!(
        "{}",
        twice(&Holds {
            p: Pair { a: made(1), b: 2 },
            e: Either::Right(made(3)),
            n: 5
        })
    );
    println!(
        "{}",
        twice(&Holds {
            p: Pair { a: 1u8, b: 2 },
            e: Either::Left(1),
            n: 5
        })
    );
    println!(
        "{}",
        Pair {
            a: made(1),
            b: vec![made(2)]
        }
        .clone()
        .a
        .n
    );
    let e: Either<P, Vec<P>> = Either::Right(vec![made(2)]);
    println!("{}", e == e.clone());
    println!("{}", chosen(&p, &vec![0, 1], 0).n);
    println!("{}", chosen(&p, &vec![0, 1], 1).n);
    let w = vec![Either::<u8, P>::No; 3];
    println!("{}", w.len());
    let w = vec![Either::<P, P>::Left(made(4)); 3];
    println!("{}", w[1] == w[2]);
    let mut k = made(1);
    k = k.clone();
    k = k.clone();
    println!("{}", k.n);
    while k != made(1) {
        k = made(1);
    }
    let mut s = Some(k);
    s = s.clone();
    println!("{}", s.map(|k| k.n).unwrap());
    let z = 0usize;
    chosen(&p, &vec![1], z);
    println!("{}", p.clone().n);
}
