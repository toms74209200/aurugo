fn call(mut f: impl FnMut() -> i32) -> i32 {
    f()
}
fn mk(n: i32) -> i32 {
    println!("mk {n}");
    n
}
#[derive(Clone)]
struct S {
    v: Vec<i32>,
    n: i32,
}
struct C {
    s: S,
    o: Option<i32>,
}
impl C {
    fn m(&mut self) -> i32 {
        self.s.v[0] = call(|| {
            self.s.v.push(1);
            self.s.v.len() as i32
        });
        self.o.map(|x| self.n2(x)).unwrap_or(-1) + self.s.n
    }
    fn n2(&self, x: i32) -> i32 {
        x + self.s.n
    }
    fn m2(mut self) -> i32 {
        let mut f = || {
            self.s.n += 1;
            self.s.n
        };
        f();
        f() + self.s.n
    }
    fn m3(&mut self) {
        let mut f = move || self.s.n += 5;
        f();
        f();
    }
}
fn cond(o: Option<i32>) -> &'static str {
    if let Some(x) = o
        && x > 1
    {
        "big"
    } else {
        "small"
    }
}
fn res(n: i32) -> Result<i32, String> {
    if n > 0 {
        Ok(n)
    } else {
        Err(format!("bad {n}"))
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
struct W(i32);
struct Named {
    a: i32,
}
impl W {
    fn new(n: i32) -> W {
        W(n)
    }
    fn get(&self) -> i32 {
        self.0
    }
}
impl From<i32> for W {
    fn from(n: i32) -> W {
        W(n * 2)
    }
}
fn unit_pass(f: impl Fn(i32)) {
    f(1);
    f(2);
}
fn unit_of(x: i32) {
    println!("unit {x}");
}
fn gen_id<T>(t: T) -> T {
    t
}
fn make<T>(f: impl Fn() -> T) -> T {
    f()
}
pub fn run() {
    let mut v = vec![1];
    v[0] = call(|| {
        v.push(5);
        v.push(6);
        v.push(7);
        9
    });
    println!("{} {}", v[0], v.len());
    let mut c = C {
        s: S { v: vec![0], n: 2 },
        o: Some(4),
    };
    println!("{} {}", c.m(), c.s.v[0]);
    c.m3();
    println!("{}", c.s.n);
    println!("{}", c.m2());
    let mut o = Some(3);
    if let Some(x) = o
        && call(|| {
            o = None;
            1
        }) == 1
        && x == 3
    {
        println!("in {x} {}", o.is_none());
    }
    if let Some(x) = o {
        println!("no {x}");
    } else if call(|| {
        o = Some(1);
        2
    }) == 2
    {
        println!("set {}", o.unwrap());
    }
    println!("{}", cond(o));
    let r = res(1).and_then(|n| res(n - 1)).map_err(|e| e + "!");
    println!(
        "{}",
        match r {
            Ok(_) => String::new(),
            Err(e) => e,
        }
    );
    println!(
        "{}",
        res(0)
            .or_else(|e| if e.is_empty() {
                Err(e)
            } else {
                Ok::<i32, String>(4)
            })
            .unwrap_or(0)
    );
    println!("{}", Some(3).map(W).map(|w| w.get()).unwrap());
    println!("{}", Some(3).map(W::new).unwrap().get());
    println!("{}", Some(3).map(W::from).unwrap().get());
    println!("{}", Some(W(4)).as_ref().map(W::get).unwrap());
    println!("{}", Some(3).map(Some).unwrap().unwrap());
    println!("{}", Some(3).and_then(Some).unwrap());
    println!("{}", Some(3).map(gen_id).unwrap());
    println!("{}", Some(3).filter(|x| *x == 3).is_some());
    unit_pass(unit_of);
    unit_pass(|x| unit_of(x + 1));
    unit_pass(|_| {});
    println!("{}", make(String::new).len());
    println!("{}", make(|| vec![1, 2]).len());
    println!(
        "{}",
        mk(1) + Some(2).map(|x| mk(x)).unwrap_or_else(|| mk(3)) + mk(4)
    );
    let e: Option<i32> = None;
    println!(
        "{}",
        mk(1) + e.map(|x| mk(x)).unwrap_or_else(|| mk(3)) + mk(4)
    );
    let s = S {
        v: vec![1, 2],
        n: 1,
    };
    let t = s.clone();
    let f = move || s.v.len() as i32 + s.n;
    println!("{} {} {}", f(), f(), t.n);
    let g = &f;
    println!("{}", g());
    let h = f;
    println!("{}", h());
    let name = "z";
    let hello = |a: &str| format!("{a} {name}");
    println!("{}", hello("hi"));
    let mut a = Named { a: 1 };
    let mut set = |n| a.a = n;
    set(4);
    println!("{}", a.a);
    let mut arr = vec![vec![1], vec![2]];
    let mut set = |i: usize, n| arr[i][0] = n;
    set(1, 7);
    println!("{}", arr[1][0]);
    let mut opt: Option<i32> = None;
    let mut fill = |n: i32| {
        if opt.is_none() {
            opt = Some(n);
        }
        opt.unwrap()
    };
    println!("{} {}", fill(1), fill(2));
    let sum = |v: &[i32]| {
        let mut t = 0;
        for x in v {
            t += *x;
        }
        t
    };
    println!("{}", sum(&vec![1, 2, 3]));
    let fact = |n: u64| {
        let mut r = 1;
        let mut i = n;
        while i > 0 {
            r *= i;
            i -= 1;
        }
        r
    };
    println!("{}", fact(5));
    let mx = |a: i32, b: i32| match a > b {
        true => a,
        false => b,
    };
    println!("{}", mx(1, 2));
    let cl = |x: i32| match x {
        0 => return 5,
        n if n > 3 => n,
        _ => {
            let q = x * 2;
            q
        }
    };
    println!("{} {} {}", cl(0), cl(9), cl(2));
    'a: for i in 0..3 {
        let k = |n: i32| n > i;
        for j in 0..3 {
            if k(j) {
                println!("{i}{j}");
                continue 'a;
            }
            if !k(j) && j == 2 {
                break 'a;
            }
        }
    }
    let mut cnt = 0;
    let mut mv = move |n: i32| {
        cnt += n;
        if cnt > 2 {
            return cnt;
        }
        -cnt
    };
    println!("{} {} {}", mv(1), mv(2), cnt);
    let mut st = String::from("a");
    let mut ms = move || {
        st.push('b');
        st.len()
    };
    println!("{} {}", ms(), ms());
    let mut u = 5u8;
    let mut dec = || {
        u -= 1;
        u
    };
    while dec() > 2 {}
    println!("{u}");
}
