#[derive(Clone, Copy)]
struct Q {
    s: &'static str,
}
impl Q {
    fn set(&mut self, s: &'static str) {
        self.s = s;
    }
    fn run(&mut self, f: impl Fn() -> usize) -> usize {
        self.s = "bbb";
        f()
    }
}
struct H {
    s: &'static str,
    n: usize,
    q: Q,
}
fn t2(a: impl Fn() -> usize, b: usize) -> usize {
    a() * 10 + b
}
impl H {
    fn set(&mut self, s: &'static str) {
        self.s = s;
    }
    fn run(&mut self, f: impl Fn() -> usize) -> usize {
        self.s = "bbb";
        f()
    }
    fn get(&self) -> usize {
        self.s.len()
    }
    fn own(&mut self) -> usize {
        let b = || self.s.len();
        self.s = "bbb";
        b() * 10 + self.s.len()
    }
    fn two(&mut self) -> usize {
        let b = || self.s.len() + self.q.s.len();
        self.q.set("xyz");
        self.set("four");
        b() * 10 + self.get()
    }
    fn read(&mut self) -> usize {
        let b = || self.get();
        b()
    }
}
fn held(s: &'static str) -> H {
    H {
        s,
        n: 0,
        q: Q { s: "q" },
    }
}
pub fn run() {
    let mut s = "a";
    println!(
        "{}",
        t2(|| s.len(), {
            s = "bbb";
            1
        })
    );
    println!("{s}");
    let mut s = "a";
    let b = || s.len();
    println!(
        "{}",
        t2(b, {
            s = "bbb";
            1
        })
    );
    println!("{s}");
    let mut s = "a";
    let b = || s.len();
    println!(
        "{}",
        t2(&b, {
            s = "bbb";
            1
        })
    );
    println!("{s}");
    let mut p = held("a");
    let b = || p.s.len();
    p.set("bbb");
    println!("{} {}", b(), p.s);
    let mut p = held("a");
    let b = || p.s.len();
    {
        let mut c = || p.set("bbb");
        c();
    }
    println!("{} {}", b(), p.s);
    let mut p = held("a");
    println!("{} {}", p.run(|| p.s.len()), p.s);
    let mut p = held("a");
    let b = || p.q.s.len();
    p.q.set("bbb");
    println!("{} {}", b(), p.q.s);
    let mut p = held("a");
    println!("{} {}", p.own(), p.two());
    println!("{}", p.read());
    let mut s = "a";
    let b = |x: usize| s.len() + x;
    println!(
        "{}",
        b({
            s = "bbb";
            1
        })
    );
    println!("{s}");
    let mut s = "a";
    let b = |x: usize| s.len() + x;
    println!(
        "{}",
        (b)({
            s = "bbb";
            1
        })
    );
    println!("{s}");
    let mut s = "a";
    let b = || s.len();
    let t = (
        b(),
        {
            s = "bbb";
            1
        },
        b(),
        s.len(),
    );
    println!("{} {} {} {}", t.0, t.1, t.2, t.3);
    let mut s = "a";
    let b = || s.len();
    for i in 0..2 {
        println!("{}", b());
        let mut d = || s = "bbbb";
        d();
        println!("{s}");
    }
    let mut s = "a";
    let b = || s.len();
    while {
        s = "bb";
        b()
    } > 1
    {}
    println!("{s}");
    let mut s = "a";
    let mut r = "zzzz";
    let b = || s.len();
    (s, r) = (r, s);
    println!("{} {s} {r}", b());
    let mut s = "a";
    let b = || s.len();
    let c = || b() + 1;
    println!(
        "{}",
        t2(c, {
            s = "bbb";
            1
        })
    );
    println!("{s}");
    let mut s = "a";
    let b = || s.len();
    let mut d = || {
        println!("{}", b());
        s = "bbb";
    };
    d();
    d();
    println!("{s}");
    let mut s = "a";
    let b = || s.len();
    b();
    s = "bbb";
    println!("{s}");
    let mut s = "a";
    let b = || s.len();
    if let Some(x) = {
        s = "bbb";
        Some(1)
    } && b() == 1
    {
        println!("yes {s}");
    }
}
