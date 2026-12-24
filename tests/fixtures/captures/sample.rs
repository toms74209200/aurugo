#[derive(Clone, Copy)]
struct R<'a> {
    s: &'a str,
    n: i32,
}
struct Q {
    n: i32,
    name: String,
}
fn references() {
    let mut s = "a";
    let f = || s.len();
    s = "bcd";
    println!("{} {}", f(), s);
    let (a, b) = (
        Q {
            n: 1,
            name: String::new(),
        },
        Q {
            n: 2,
            name: String::new(),
        },
    );
    let mut r = &a;
    let f = || r.n;
    r = &b;
    println!("{} {}", f(), r.n);
    let mut p = R { s: "x", n: 1 };
    let f = || p.s.len();
    p.s = "yyy";
    println!("{} {}", f(), p.s);
}
fn in_loops() {
    let mut v = vec![1];
    let mut p = |x: i32| v.push(x);
    p(1);
    p(2);
    v = vec![7];
    println!("{}", v.len());
    for i in 0..3 {
        let mut p = |x: i32| v.push(x);
        p(i);
        println!("{}", v.len());
        v = vec![1, 2];
    }
    let mut p = |x: i32| v.push(x);
    p(3);
    for i in 0..2 {
        v = vec![i];
    }
    println!("{}", v[0]);
    let mut a = R { s: "a", n: 1 };
    let f = || a.s.len() as i32;
    for i in 0..2 {
        println!("{}", f());
        a.s = "abc";
    }
    println!("{}", a.n);
    let mut w = vec![1];
    let f = || w;
    let g = || f().len();
    w = vec![1, 2, 3];
    println!("{} {}", g(), w.len());
    let mut s = "x";
    let f = || s.len();
    let r = &f;
    s = "xyz";
    println!("{} {s}", r());
    let mut s = "x";
    let f = || s.len();
    println!("{}", f());
    s = "xyz";
    println!("{s}");
}
pub fn run() {
    references();
    in_loops();
}
