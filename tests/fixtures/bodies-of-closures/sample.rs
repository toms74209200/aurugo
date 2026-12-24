use std::collections::HashMap;
fn apply(f: impl Fn(i32) -> i32, n: i32) -> i32 {
    f(n)
}
fn run_it(f: impl FnOnce()) {
    f()
}
fn tr(s: &str, n: i32) -> i32 {
    println!("{s}");
    n
}
struct Acc {
    n: i32,
    v: Vec<i32>,
}
impl Acc {
    fn go(&mut self) -> i32 {
        let mut f = |x| {
            self.n += x;
            self.n
        };
        f(1);
        f(2)
    }
    fn read(&self) -> i32 {
        apply(|x| x + self.n, 1)
    }
    fn fill(&mut self, f: impl Fn(i32) -> i32) {
        for i in 0..3 {
            self.v.push(f(i));
        }
    }
}
fn try_it(s: Option<i32>) -> Option<i32> {
    let f = |a: Option<i32>| -> Option<i32> {
        let b = a?;
        Some(b + 1)
    };
    let x = f(s)?;
    Some(x * 2)
}
fn early(n: i32) -> i32 {
    let f = |k: i32| {
        if k > 3 {
            return k * 100;
        }
        for j in 0..10 {
            if j == k {
                return j;
            }
        }
        -1
    };
    f(n) + 1
}
fn count(mut f: impl FnMut() -> i32) -> i32 {
    f();
    f();
    f()
}
pub fn run() {
    let mut v = vec![1, 2];
    let mut push = |x: i32| v.push(x);
    push(3);
    push(4);
    println!("{}", v.len());
    let mut w = vec![1, 2];
    {
        let l = || w.len();
        println!("{}", l());
    }
    w = vec![9];
    println!("{}", w[0]);
    let g = move || w.len();
    w = vec![1, 2, 3];
    println!("{} {}", g(), w.len());
    let mut t = (1, 2);
    let h = move || t.0 + t.1;
    t.0 = 50;
    println!("{} {}", h(), t.0);
    let mut own = move || {
        t.0 += 1;
        t.0
    };
    println!("{} {} {}", own(), own(), t.0);
    println!("{}", count(own));
    let mut total = 0;
    for i in 0..3 {
        let mut add = |k| total += k * i;
        add(1);
        add(2);
        let m = move || i * 10;
        println!("{}", m());
    }
    println!("{total}");
    let x = 1;
    let f = |y: i32| x + y;
    let x = 100;
    println!("{} {}", f(1), x);
    let k = |a: i32, b: i32| a - b;
    println!("{}", k(tr("a", 5), tr("b", 3)));
    let mut c = 1;
    let mut bump = |n: i32| {
        c += n;
        c
    };
    println!("{}", bump(1) + bump(2) * bump(3));
    println!("{}", c);
    let mut a = Acc { n: 1, v: vec![] };
    println!("{} {}", a.go(), a.read());
    a.fill(|i| i * i);
    println!("{} {}", a.v[2], a.n);
    println!("{} {}", try_it(Some(1)).unwrap(), try_it(None).is_none());
    println!("{} {} {}", early(2), early(5), early(-1));
    run_it(|| println!("ran"));
    run_it(|| {
        let _ = 1;
    });
    let nested = |a: i32| {
        let inner = |b: i32| a + b;
        inner(1) + inner(2)
    };
    println!("{}", nested(10));
    let mut z = 0;
    let mut outer = || {
        let mut inner = || z += 1;
        inner();
        inner();
    };
    outer();
    outer();
    println!("{z}");
    let mut m: HashMap<String, i32> = HashMap::new();
    let mut ins = |k: &str, v| {
        m.insert(k.to_string(), v);
    };
    ins("a", 1);
    ins("b", 2);
    println!("{}", m.len());
    let s = "abc".to_string();
    let r = s.clone();
    let once = move || {
        let mut q = r;
        q.push('x');
        q
    };
    println!("{} {}", once(), s);
    let u = || {};
    u();
    let boom = |n: i32| -> i32 { if n > 0 { n } else { panic!("no") } };
    println!("{}", boom(1));
    let mut late = 1;
    let show = |n: i32| n + 1;
    late = show(late);
    println!("{late}");
    let res: Result<i32, String> = Ok(1);
    println!(
        "{}",
        res.and_then(|x| if x > 1 {
            Ok(x)
        } else {
            Err(format!("small {x}"))
        })
        .unwrap_or_else(|e| e.len() as i32)
    );
    let mut q = 0;
    let n: Option<i32> = Some(1);
    if n.map(|x| {
        q += x;
        q
    })
    .is_some()
        && q == 1
    {
        println!("yes {q}");
    }
    println!(
        "{}",
        n.ok_or_else(|| "none")
            .or_else(|e: &str| -> Result<i32, i32> { Err(1) })
            .is_ok()
    );
    println!(
        "{} {}",
        n.or_else(|| Some(2)).is_some(),
        n.is_some_and(|x| x == 1)
    );
    let lazy = || tr("lazy", 1);
    println!("before");
    println!("{}", lazy());
    let abc = (|a: i32| a + 1)(4);
    println!("{abc}");
}
