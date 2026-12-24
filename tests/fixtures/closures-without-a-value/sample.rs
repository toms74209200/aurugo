fn made<T>(a: impl FnOnce() -> T) -> T {
    a()
}
fn done(a: impl Fn()) {
    a()
}
fn show(a: u8) {
    println!("show {a}");
}
pub fn run() {
    let c = || println!("c");
    made(c);
    made(c);
    let c = |a: u8| show(a);
    Some(3).map(c);
    println!("{}", Some(3).map(c).is_some());
    let c = || made(|| ());
    let d = || ();
    made(d);
    done(c);
    let c = || println!("c");
    made({ c });
    made(&c);
    let mut n = 0;
    let k = || n += 1;
    made(k);
    println!("{n}");
    let mut n = 1;
    let k = move || {
        n += 1;
        println!("k {n}")
    };
    made(k);
    println!("{n}");
}
