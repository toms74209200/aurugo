#[derive(Debug, Clone, PartialEq)]
struct Counter {
    n: u8,
    inner: Vec<u8>,
}
fn longer<'a>(b: bool, t: &'a Counter, y: &'a Box<Counter>) -> u8 {
    let x = if b { t } else { &*y };
    x.n
}
fn raise(b: bool, first: &mut Counter, second: &mut Box<Counter>) {
    let x = if b { &mut *first } else { &mut **second };
    x.n += 1;
    x.inner.push(9);
}
fn raise_boxed(b: bool, first: &mut Counter, second: &mut Box<Counter>) {
    let x: &mut Counter = match b {
        true => first,
        false => second,
    };
    x.n += 1;
}
fn raise_alike(b: bool, first: &mut Counter, second: &mut Box<Counter>) {
    let x = match b {
        true => first,
        false => &mut *second,
    };
    x.n += 1;
}
fn main() {
    let mut p = Counter {
        n: 1,
        inner: vec![1],
    };
    let mut q = Box::new(Counter {
        n: 5,
        inner: vec![],
    });
    println!("{} {}", longer(true, &p, &q), longer(false, &p, &q));
    for b in vec![true, false, false] {
        raise(b, &mut p, &mut q);
        raise_boxed(b, &mut p, &mut q);
        raise_alike(b, &mut p, &mut q);
        println!("{p:?} {q:?}");
    }
    let deep = Box::new(Box::new("x".to_string()));
    let r = &deep;
    let s = if q.n > 3 { &**r } else { &*r };
    println!("{}", s.len());
}
