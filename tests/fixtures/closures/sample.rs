#[derive(Clone, Copy)]
struct P {
    x: i32,
    y: i32,
}
enum Shape {
    Circle(i32),
    Dot,
}
fn apply(f: impl Fn(i32) -> i32, n: i32) -> i32 {
    f(n)
}
fn twice<F: FnMut(i32) -> i32>(mut f: F) -> i32 {
    f(1) + f(2)
}
fn once<F>(f: F) -> String
where
    F: FnOnce() -> String,
{
    f()
}
fn each(mut f: impl FnMut(&str)) {
    f("a");
    f("b");
}
fn by_ref(f: &impl Fn(i32) -> i32) -> i32 {
    f(5)
}
fn generic<T, U>(t: T, f: impl Fn(T) -> U) -> U {
    f(t)
}
fn double(n: i32) -> i32 {
    n * 2
}
fn area(s: Shape) -> i32 {
    match s {
        Shape::Circle(r) => r * r,
        Shape::Dot => 0,
    }
}
fn log(n: i32) {
    println!("log {n}");
}
pub fn run() {
    let add = |a: i32, b: i32| a + b;
    println!("{}", add(1, 2));
    let mut count = 0;
    let mut inc = || {
        count += 1;
        count
    };
    let a = inc();
    let b = inc();
    println!("{a} {b} {count}");
    let n = 5;
    println!("{}", apply(|x| x * n, 3));
    println!(
        "{}",
        twice(|x| {
            count += x;
            count
        })
    );
    println!("{count}");
    let s = String::from("hi");
    println!("{}", once(move || s));
    let mut all = String::new();
    each(|t| all.push_str(t));
    println!("{all}");
    let f = |x| x + 1;
    println!("{} {}", by_ref(&f), f(2));
    println!("{}", generic(3, |x| x == 3));
    println!("{}", apply(double, 21));
    let mut c = 10;
    let mut own = move || {
        c += 1;
        c
    };
    println!("{} {} {c}", own(), own());
    let k = move || c;
    c += 5;
    println!("{} {c}", k());
    let o = Some(4);
    println!("{}", o.map(|x| x + 1).unwrap_or(0));
    println!("{}", o.map(double).unwrap_or(0));
    println!("{}", o.map(Shape::Circle).map(area).unwrap_or(0));
    println!(
        "{}",
        o.and_then(|x| if x > 3 { Some(x * 2) } else { None })
            .unwrap_or(0)
    );
    println!("{}", o.filter(|x| *x > 4).is_none());
    println!("{}", o.filter(|&x| x > 2).is_some());
    let none: Option<i32> = None;
    println!(
        "{}",
        none.unwrap_or_else(|| {
            count += 1;
            count
        })
    );
    println!(
        "{}",
        o.unwrap_or_else(|| {
            count += 1;
            count
        })
    );
    println!("{count}");
    o.map(log);
    o.map(|x| count += x);
    println!("{count}");
    let r: Result<i32, String> = Err("bad".to_string());
    println!("{}", r.map_err(|e| e.len()).unwrap_or_else(|n| n as i32));
    let p = P { x: 1, y: 2 };
    let q = Some(p).map(|P { x, y }| x + y);
    println!("{}", q.unwrap());
    println!("{}", generic((1, 2), |(a, b)| a - b));
    println!("{}", Some("x").map(String::from).unwrap());
}
