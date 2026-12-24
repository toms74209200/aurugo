struct P {
    x: i32,
    name: String,
}
fn id(n: i32) -> i32 {
    n
}
fn two(a: i32, b: i32) -> i32 {
    a * 1000 + b
}
fn call(mut f: impl FnMut() -> i32) -> i32 {
    f()
}
fn fwd(mut f: impl FnMut(i32) -> i32) -> i32 {
    let mut g = |x| f(x) + 1;
    g(1) + g(2)
}
fn pass(f: impl Fn(i32) -> i32) -> i32 {
    inner(f)
}
fn inner(f: impl Fn(i32) -> i32) -> i32 {
    f(7)
}
struct A {
    n: i32,
    v: Vec<i32>,
}
impl A {
    fn a(&mut self) -> i32 {
        let o = Some(3);
        self.n
            + o.map(|x| {
                self.n += x;
                self.n
            })
            .unwrap_or(0)
            + self.n
    }
    fn b(&mut self) -> i32 {
        let mut f = || {
            self.n += 1;
            self.n
        };
        f() * 10 + self.n
    }
}
pub fn run() {
    let o = Some(3);
    let mut c = 1;
    let r = c + o
        .map(|x| {
            c += x;
            c
        })
        .unwrap_or(0);
    println!("{r} {c}");
    let r = two(
        c,
        o.map(|x| {
            c += x;
            c
        })
        .unwrap_or(0),
    );
    println!("{r} {c}");
    let r = two(
        o.map(|x| {
            c += x;
            c
        })
        .unwrap_or(0),
        c,
    );
    println!("{r} {c}");
    let mut b = |k| {
        c += k;
        c
    };
    let r = two(b(1), c);
    println!("{r} {c}");
    let mut b = |k| {
        c += k;
        c
    };
    println!("{} {}", b(1), c);
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let mut i = 0;
    v[i] = o
        .map(|x| {
            i += 1;
            x * 10
        })
        .unwrap_or(0);
    println!("{} {} {i}", v[0], v[1]);
    let mut nx = || {
        i += 1;
        i
    };
    v[nx()] = id(9);
    println!("{} {}", v[2], i);
    v[i] += call(|| {
        i += 1;
        5
    });
    println!("{} {} {}", v[2], v[3], i);
    c += o
        .map(|x| {
            c = 100;
            x
        })
        .unwrap_or(0);
    println!("{c}");
    let t = (
        c,
        call(|| {
            c += 1;
            c
        }),
        c,
    );
    println!("{} {} {}", t.0, t.1, t.2);
    let ok = c > 0
        && call(|| {
            c = -5;
            c
        }) < 0
        && c < 0;
    println!("{ok}");
    println!(
        "{}",
        if call(|| {
            c += 1;
            c
        }) == c
        {
            "eq"
        } else {
            "ne"
        }
    );
    let a = vec![
        c,
        call(|| {
            c += 1;
            c
        }),
        c,
        id(c),
    ];
    println!("{} {} {} {}", a[0], a[1], a[2], a[3]);
    println!(
        "{} {}",
        fwd(|x| {
            c += x;
            c
        }),
        pass(|x| x * 2)
    );
    let mut a = A { n: 1, v: vec![] };
    println!("{}", a.a());
    println!("{}", a.b());
    let mut p = P {
        x: 1,
        name: "n".to_string(),
    };
    let g = || p.name;
    p.x = 5;
    println!("{} {}", g(), p.x);
    let mut w = vec![1];
    let g = || {
        let z = w;
        z.len()
    };
    w = vec![1, 2, 3];
    println!("{} {}", g(), w.len());
    let mut fs = 0;
    for k in 0..3 {
        let mut st = move || {
            fs += k;
            fs
        };
        println!("{} {}", st(), st());
        fs += 1;
    }
    println!("{fs}");
    let mut n = 0;
    while {
        let mut e = || {
            n += 1;
            n
        };
        e()
    } < 3
    {
        println!("w {n}");
    }
    let x = match call(|| {
        n += 1;
        n
    }) {
        4 if n == 4 => "four",
        _ => "other",
    };
    println!("{x}");
    let s = String::from("a");
    let t = s + &o.map(|x| x.to_string()).unwrap_or_else(|| String::new());
    println!("{t}");
    let y = loop {
        let q = move || n;
        n += 1;
        if q() > 6 {
            break q;
        }
    };
    println!("{} {n}", y());
    let mut last = 0;
    let z = o.map(|x| {
        last = x;
        for i in 0..x {
            if i == 1 {
                return i;
            }
        }
        9
    });
    println!("{} {}", z.unwrap(), last);
    let mut text = String::new();
    let mut put = |t: &str| {
        text.push_str(t);
        text.len()
    };
    let l = put("ab") + put("c");
    println!("{l} {text} {}", text.len());
    let neg = |b: bool| !b;
    if neg(false) && !neg(true) {
        println!("neg");
    }
    let unit = |x: i32| -> () { println!("{x}") };
    unit(1);
    let never = || -> i32 { panic!("x") };
    if n < 0 {
        never();
    }
    let sq = |x: f64| x * x;
    println!("{}", sq(1.5));
    let ch = |c: char, b: u8| (c, b);
    println!("{}", ch('a', 200).1);
    let f = |P { x, .. }: P| x;
    println!(
        "{}",
        f(P {
            x: 3,
            name: String::new()
        })
    );
    let f = |&(a, _): &(i32, i32), _: i32| a;
    println!("{}", f(&(1, 2), 1));
}
