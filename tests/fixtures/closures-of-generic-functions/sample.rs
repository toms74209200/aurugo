use std::collections::HashMap;
#[derive(Clone, PartialEq)]
enum Shape {
    Circle(i32),
    Dot,
}
trait T {
    fn n(&self) -> i32;
}
struct A(i32);
struct B(i32);
impl T for A {
    fn n(&self) -> i32 {
        self.0
    }
}
impl T for B {
    fn n(&self) -> i32 {
        self.0 * 100
    }
}
fn area(s: Shape) -> i32 {
    match s {
        Shape::Circle(r) => r * r,
        Shape::Dot => 0,
    }
}
fn pick<X: Clone, F: Fn(X) -> bool>(x: X, f: F) -> Option<X> {
    if f(x.clone()) { Some(x) } else { None }
}
fn eqs<X: PartialEq + Clone>(x: X, y: X) -> bool {
    let same = |a: X| a == x;
    same(y.clone()) && same(y)
}
fn boxed(n: i32) -> Box<dyn T> {
    if n > 1 {
        Box::new(A(n))
    } else {
        Box::new(B(n))
    }
}
fn app<X, Y>(x: X, f: impl FnOnce(X) -> Y) -> Y {
    f(x)
}
struct St<X> {
    items: Vec<X>,
    f: i32,
}
impl<X: Clone> St<X> {
    fn each(&self, mut f: impl FnMut(&X, usize)) {
        let mut i = 0;
        for x in &self.items {
            f(x, i);
            i += 1;
        }
    }
    fn find(&self, f: impl Fn(&X) -> bool) -> Option<X> {
        for x in &self.items {
            if f(x) {
                return Some(x.clone());
            }
        }
        None
    }
    fn upd(&mut self, i: usize, f: impl FnOnce(&X) -> X) {
        let n = f(&self.items[i]);
        self.items[i] = n;
    }
}
#[derive(Clone, Debug)]
struct Pt {
    x: i32,
    tag: String,
}
fn chk(n: i32) -> Result<Shape, Shape> {
    if n > 0 {
        Ok(Shape::Circle(n))
    } else {
        Err(Shape::Dot)
    }
}
pub fn run() {
    println!("{}", Some(Shape::Circle(3)).map(area).unwrap_or(0));
    println!(
        "{}",
        Some(Shape::Circle(3))
            .filter(|s| *s == Shape::Dot)
            .map(area)
            .unwrap_or(-1)
    );
    println!("{}", area(None.unwrap_or_else(|| Shape::Circle(4))));
    println!("{}", area(Some(1).map(|n| Shape::Circle(n)).unwrap()));
    println!(
        "{}",
        area(
            Some(1)
                .and_then(|n| if n > 1 {
                    Some(Shape::Dot)
                } else {
                    Some(Shape::Circle(7))
                })
                .unwrap()
        )
    );
    println!("{}", Some(5).map(boxed).map(|b| b.n()).unwrap());
    println!(
        "{}",
        Some(1)
            .map(|n| -> Box<dyn T> { Box::new(B(n)) })
            .map(|b| b.n())
            .unwrap()
    );
    println!("{}", pick(Shape::Dot, |s| s == Shape::Dot).is_some());
    println!("{}", pick("a".to_string(), |s| s == "b").is_some());
    println!("{} {}", eqs(1, 1), eqs(Shape::Dot, Shape::Circle(1)));
    println!("{}", app(Shape::Circle(2), area));
    println!("{}", app(2u64, |n| n + 1));
    println!(
        "{}",
        area(
            chk(2)
                .or_else(|e| -> Result<Shape, i32> { Ok(e) })
                .unwrap_or(Shape::Dot)
        )
    );
    println!(
        "{}",
        chk(0).map_err(area).map(area).unwrap_or_else(|n| n - 1)
    );
    println!("{}", chk(0).is_ok_and(|s| area(s) > 1));
    let mut st = St {
        items: vec![1, 5, 9],
        f: 1,
    };
    let mut t = 0;
    st.each(|x, i| t += *x * i as i32);
    println!("{t}");
    println!("{}", st.find(|x| *x > 3).unwrap());
    st.upd(1, |x| x * 2);
    println!("{} {}", st.items[1], st.f);
    let lim = 4;
    println!("{}", st.find(|&x| x > lim * 4).is_none());
    let mut m: HashMap<String, Pt> = HashMap::new();
    m.insert(
        "k".to_string(),
        Pt {
            x: 1,
            tag: "t".to_string(),
        },
    );
    println!("{}", m.get("k").map(|p| p.x).unwrap_or(0));
    println!(
        "{}",
        m.get("k")
            .map(|p| p.tag.clone())
            .unwrap_or_else(String::new)
    );
    println!(
        "{}",
        m.remove("k")
            .map(|mut p| {
                p.x += 4;
                p
            })
            .unwrap()
            .x
    );
    let p = Pt {
        x: 1,
        tag: "q".to_string(),
    };
    let chg = |mut p: Pt| {
        p.x = 9;
        p.tag.push('!');
        p
    };
    let q = chg(p.clone());
    println!("{} {} {}", q.x, q.tag, p.x);
    let mut v = vec![1, 2];
    let vv = v.clone();
    let f = move || {
        let mut w = vv.clone();
        w.push(1);
        w.len()
    };
    v.push(4);
    println!("{} {}", f() + f(), v.len());
    let mut own = vec![1];
    let mut g = move || {
        own.push(1);
        own.len()
    };
    println!("{} {}", g(), g());
    println!(
        "{}",
        Some(2).map(|n| (n, n * 2)).map(|(a, b)| a + b).unwrap()
    );
    let t: Option<(i32, Shape)> = Some((1, Shape::Circle(3)));
    println!("{}", t.map(|(n, s)| n + area(s)).unwrap());
    println!("{}", Some(1).map(|_| ()).is_some());
    println!(
        "{}",
        Some(3)
            .ok_or_else(|| "e".to_string())
            .map(|n| n + 1)
            .unwrap_or(0)
    );
}
