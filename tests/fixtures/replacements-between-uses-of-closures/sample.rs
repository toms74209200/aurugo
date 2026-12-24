#[derive(Clone, Copy)]
struct P {
    s: &'static str,
    n: u8,
}
enum E {
    A(&'static str),
    B,
}
impl E {
    fn next(&mut self) -> usize {
        let r = match self {
            E::A(s) => s.len(),
            E::B => 0,
        };
        let mut b = || match self {
            E::A(s) => s.len(),
            E::B => 7,
        };
        let r = r + b();
        *self = E::B;
        r
    }
}
struct W<T> {
    v: T,
    o: Option<&'static str>,
    l: Vec<&'static str>,
}
impl<T: Clone> W<T> {
    fn put(&mut self, v: T) -> T {
        let old = self.v.clone();
        self.v = v;
        old
    }
}
fn t3<A, B>(a: impl FnOnce() -> A, b: B, c: impl FnOnce() -> A) -> (A, B, A) {
    let x = a();
    (x, b, c())
}
pub fn run() {
    let mut e = E::A("abc");
    println!("{} {}", e.next(), e.next());
    let mut w = W {
        v: "a",
        o: Some("oo"),
        l: vec!["l"],
    };
    let b = || w.v.len();
    w.put("bbb");
    println!("{} {}", b(), w.v.len());
    let b = || w.v.len();
    let q = w.put("cccc").len();
    println!("{} {} {}", b(), w.v.len(), q);
    let b = || w.v.len();
    println!("{} {}", b() + w.put("dd").len() + b(), w.v.len());
    let mut s = "a";
    let t = t3(
        || s.len(),
        {
            s = "bb";
            s.len()
        },
        || s.len(),
    );
    println!("{} {} {}", t.0, t.1, t.2);
    let mut p = P { s: "a", n: 1 };
    let b = || p.s.len();
    p = P { s: "bbb", ..p };
    println!("{} {}", b(), p.n);
    let mut p = P { s: "a", n: 1 };
    let b = || p.s.len();
    let c = move || p.s.len();
    p.n += 1;
    p.s = {
        p.s = "zz";
        "yyy"
    };
    println!("{} {} {}", b(), c(), p.s);
    let mut s = "a";
    let b = || s.len();
    let r = &b;
    let x = match {
        s = "bbb";
        1
    } {
        1 if r() == 1 => "one",
        _ => "other",
    };
    println!("{x} {s}");
    let mut s = "a";
    let b = || s.len();
    let x = if s.len() == 1 {
        s = "bbb";
        b()
    } else {
        9
    };
    println!("{x} {s}");
    let mut s = "a";
    println!(
        "{}",
        Some(1).map(|x: usize| x + s.len()).unwrap_or({
            s = "bbb";
            5
        }) + s.len()
    );
    let mut s = "a";
    let v = vec![
        {
            let b = || s.len();
            b()
        },
        {
            s = "bbb";
            s.len()
        },
    ];
    println!("{} {}", v[0], v[1]);
    let mut s = "a";
    let b = || s.len();
    'o: loop {
        for i in 0..3 {
            if b() > 1 || i == 2 {
                break 'o;
            }
            s = "bbb";
        }
    }
    println!("{s}");
    let mut a = "x";
    let b;
    {
        let c = || a.len();
        a = "xyz";
        b = c;
    }
    println!("{} {a}", b());
    let mut a = "x";
    let b = loop {
        let c = || a.len();
        a = "xyz";
        break c;
    };
    println!("{} {a}", b());
    let mut a = "x";
    let mut n = 0;
    let b = || a.len();
    let mut c = || {
        n += b();
    };
    c();
    a = "xyz";
    c();
    println!("{n} {a}");
}
