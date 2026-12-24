#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    Empty,
    Large(u8),
}

pub fn nothing() {}
pub fn declared() -> () {}
pub fn written(a: u8) -> () {
    let _b = a;
    ()
}
pub fn checked(a: u8) -> Result<(), Failure> {
    if a == 0 {
        return Err(Failure::Empty);
    }
    if a > 100 {
        return Err(Failure::Large(a));
    }
    Ok(())
}
pub fn both(a: u8, b: u8) -> Result<(), Failure> {
    checked(a)?;
    checked(b)
}
pub fn all(list: &[u8]) -> Result<u8, Failure> {
    let mut n = 0;
    for a in list {
        checked(*a)?;
        n += 1;
    }
    Ok(n)
}
pub fn present(a: u8) -> Option<()> {
    if a > 1 { Some(()) } else { None }
}
pub fn id<T>(a: T) -> T {
    a
}
pub fn values(a: u8) -> (u8, ()) {
    let b = nothing();
    let c = {
        let d = a;
        println!("{d}");
    };
    let e = ();
    id(b);
    id(());
    id(nothing());
    let _ = id(c) == e;
    (a, println!("in a tuple"))
}
pub fn arms(a: u8) {
    match a {
        0 => id(()),
        1 => println!("one"),
        2 => (),
        3 => {}
        _ => nothing(),
    }
}
pub fn returned(a: u8) {
    if a == 1 {
        return id(());
    }
    if a == 2 {
        return ();
    }
    if a == 3 {
        return nothing();
    }
    println!("{a}")
}
pub fn branches(a: u8) -> Option<()> {
    Some(if a == 1 { id(()) } else { println!("other") })
}
pub fn each(a: Vec<()>) -> usize {
    for b in &a {
        *b
    }
    a.len()
}
pub fn try_unit(a: Option<()>) -> Option<u8> {
    let b = a?;
    let _c = b;
    Some(1)
}
pub struct Marked {
    pub mark: (),
    pub n: u8,
}
pub fn new_marked(n: u8) -> Marked {
    Marked { mark: (), n }
}
pub trait Run {
    fn run(&self) -> ();
}
impl Run for Marked {
    fn run(&self) {}
}
pub fn left(a: u8) -> () {
    let b = loop {
        println!("left");
        if a == 1 {
            break id(());
        }
        break;
    };
    b
}

pub fn deep(a: Result<(), Failure>) -> Result<Vec<()>, Failure> {
    Ok(vec![a?, ()])
}

pub fn matched(a: &Result<(), Failure>) -> u8 {
    match a {
        Ok(_) => 0,
        Err(Failure::Empty) => 1,
        Err(_) => 2,
    }
}

pub fn passed(a: ()) -> () {
    a
}

fn told(text: &str, a: u8) -> u8 {
    println!("{text}");
    a
}

pub fn in_order(a: u8) -> (u8, (), u8) {
    (told("first", a), println!("second"), told("third", a))
}

pub fn last_error(a: u8) -> () {
    checked(a);
}

pub fn same(a: Option<()>, b: Result<(), u8>) -> (bool, bool) {
    (a == Some(()), b == Err(1))
}

pub fn blocks_with_variables(a: u8) -> (u8, Option<()>) {
    let mut n = a;
    let value = Some({
        println!("{}", if a == 3 { "three" } else { "other" });
        let b = a + 1;
        n += b;
    });
    let second = ({
        let b = a * 2;
        n += b;
    },);
    let () = second.0;
    (n, value)
}
