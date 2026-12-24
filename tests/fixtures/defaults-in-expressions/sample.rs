struct T {
    n: u8,
}
impl Default for T {
    fn default() -> T {
        println!("T");
        T { n: 1 }
    }
}
#[derive(Default)]
struct D {
    a: T,
    b: T,
    k: u8,
}
fn see(n: &mut u8) -> u8 {
    *n += 1;
    println!("see {n}");
    *n
}
fn take(a: u8, d: D, b: u8) -> u8 {
    a + d.k + b
}
fn unit() {
    Default::default()
}
pub fn run() {
    let mut n = 0;
    println!("{}", take(see(&mut n), Default::default(), see(&mut n)));
    println!(
        "{}",
        take(
            n,
            D {
                k: see(&mut n),
                ..Default::default()
            },
            n
        )
    );
    println!(
        "{}",
        D {
            a: T { n: 5 },
            b: T { n: 6 },
            ..D::default()
        }
        .a
        .n
    );
    let _: () = Default::default();
    unit();
    let _ = D::default();
    D::default();
    let mut d = D::default();
    d.a = Default::default();
    d.b = T::default();
    let old = d.k;
    println!("{} {}", d.a.n + d.b.n, old);
    for t in vec![T::default(), T::default()] {
        println!("{}", t.n);
    }
    let some = Some(4u8);
    let v = match some {
        Some(x) if x == Default::default() => 1,
        Some(_) => Default::default(),
        None => 2,
    };
    println!("{v}");
    let make = || D::default();
    println!("{}", make().k);
    let r: Result<u8, String> = Ok(Default::default());
    println!("{}", r.is_ok());
    let x = some.unwrap_or(Default::default());
    println!("{x}");
}
