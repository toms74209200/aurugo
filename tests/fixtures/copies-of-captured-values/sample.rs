#[derive(Clone, Copy, Debug, PartialEq)]
struct P {
    n: i32,
    m: i32,
}
impl P {
    fn inc(&mut self) -> i32 {
        self.n += 1;
        self.n
    }
    fn sum(self) -> i32 {
        self.n + self.m
    }
}
struct Q {
    v: Vec<i32>,
    s: String,
    p: P,
}
fn call(mut f: impl FnMut() -> i32) -> i32 {
    f() + f()
}
fn with(f: impl FnOnce(i32) -> i32) -> i32 {
    f(3)
}
struct Label {
    text: &'static str,
}
impl Label {
    fn set(&mut self, text: &'static str) {
        self.text = text;
    }
}
fn tenfold(a: impl Fn() -> usize, b: usize) -> usize {
    a() * 10 + b
}
fn replaced_references() {
    let mut text = "a";
    println!(
        "{}",
        tenfold(|| text.len(), {
            text = "bbb";
            1
        })
    );
    let mut text = "a";
    let size = || text.len();
    println!(
        "{}",
        tenfold(size, {
            text = "bbb";
            1
        })
    );
    let mut label = Label { text: "a" };
    let size = || label.text.len();
    label.set("bbb");
    println!("{} {}", size(), label.text);
    let mut label = Label { text: "a" };
    let size = || label.text.len();
    let mut set = || label.set("bbb");
    set();
    println!("{} {}", size(), label.text);
}
pub fn run() {
    replaced_references();
    let mut p = P { n: 1, m: 2 };
    let mut f = move || p.inc();
    println!("{} {} {}", f(), f(), p.n);
    let g = move || p.sum();
    p.inc();
    println!("{} {}", g(), p.sum());
    let mut h = || p.inc();
    h();
    h();
    println!("{}", p.n);
    let mut q = Q {
        v: vec![1, 2],
        s: "a".to_string(),
        p,
    };
    let g = move || q.v.len();
    println!("{}", g());
    q.v = vec![];
    println!("{} {}", q.v.len(), q.s);
    let (mut a, mut b) = (1, 2);
    let g = move || a * 10 + b;
    (a, b) = (b, a);
    println!("{} {a} {b}", g());
    for mut i in 0..3 {
        let g = move || i;
        i += 10;
        println!("{} {i}", g());
    }
    let o = Some(4);
    if let Some(mut x) = o {
        let g = move || x;
        x += 1;
        println!("{} {x}", g());
        let mut k = || {
            x += 1;
            x
        };
        println!("{}", k() + k());
    }
    match o {
        Some(x) if (|| x > 2)() => println!("g {x}"),
        _ => println!("none"),
    }
    let x = 1;
    let g = |y: i32| {
        let x = x + y;
        let y = x * 2;
        x + y
    };
    println!("{} {x}", g(1));
    'a: for i in 0..3 {
        let g = |n: i32| {
            'b: for j in 0..5 {
                for k in 0..5 {
                    if j * k == n {
                        break 'b;
                    }
                    if j + k > 6 {
                        return j;
                    }
                }
            }
            n
        };
        if g(i) == 2 {
            break 'a;
        }
        println!("{}", g(i + 9));
    }
    let mut total = 0;
    let r = with(|n| {
        total += n;
        match n {
            3 => return total,
            _ => {}
        }
        total * 2
    });
    println!("{r} {total}");
    let mut s = String::new();
    println!(
        "{}",
        call(|| {
            s += "ab";
            s.len() as i32
        })
    );
    println!("{s}");
    let mut c = 0;
    let t = 0;
    let z = P {
        n: call(|| {
            c += 1;
            c
        }),
        ..P { n: 0, m: c + t }
    };
    println!("{}", z == P { n: 3, m: 2 });
    let mut w = vec![vec![1], vec![2]];
    let first = w[0].clone();
    let fl = move || first.len();
    w[0].push(4);
    println!("{} {}", fl(), w[0].len());
    let mut d = 5;
    let k = move |n: i32| {
        let mut m = d;
        m += n;
        m
    };
    d = k(1);
    println!("{d}");
    d = k(d) + d;
    println!("{d}");
    let e: Option<i32> = Some(1);
    let mut hits = 0;
    let u = e
        .filter(|_| {
            hits += 1;
            false
        })
        .map(|v| {
            hits += 10;
            v
        })
        .or_else(|| {
            hits += 100;
            None
        })
        .unwrap_or_else(|| {
            hits += 1000;
            hits
        });
    println!("{u} {hits}");
    let mut st = P { n: 0, m: 0 };
    let mut set = |v| {
        st = P { n: v, ..st };
        st.m += 1;
    };
    set(1);
    set(2);
    println!("{} {}", st.n, st.m);
    let (l, mut m) = (3, 4);
    let mut mm = move || {
        m += l;
        m
    };
    println!("{} {} {m}", mm(), mm());
    let mut n = 0;
    let mut one = move || {
        n += 1;
        let mut two = move || {
            n += 10;
            n
        };
        two() + two() + n
    };
    println!("{} {} {n}", one(), one());
}
