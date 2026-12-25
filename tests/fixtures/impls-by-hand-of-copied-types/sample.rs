pub struct Tag(u8);
impl Tag {
    fn n(&self) -> u8 {
        self.0
    }
}
#[derive(Clone, PartialEq)]
struct K<T> {
    t: T,
}
trait Own {
    fn clone(&self) -> u8;
    fn into(&self) -> u8;
}
impl Own for K<u8> {
    fn clone(&self) -> u8 {
        1
    }
    fn into(&self) -> u8 {
        2
    }
}
impl From<K<u32>> for Tag {
    fn from(k: K<u32>) -> Tag {
        println!("from {}", k.t);
        Tag(7)
    }
}
struct Copies<T: Copy> {
    t: T,
}
impl<T: Copy> Clone for Copies<T> {
    fn clone(&self) -> Self {
        println!("copies");
        Copies { t: self.t.clone() }
    }
}
struct Q(u8);
impl Copy for Q {}
impl Clone for Q {
    fn clone(&self) -> Q {
        println!("q");
        *self
    }
}
#[derive(Clone, Copy)]
struct A(Q);
#[derive(Copy, Clone)]
struct B(Q);
#[derive(Clone)]
struct C(Q);
impl Copy for C {}
struct Zero;
impl Clone for Zero {
    fn clone(&self) -> Zero {
        println!("zero");
        Zero
    }
}
impl PartialEq for Zero {
    fn eq(&self, _: &Zero) -> bool {
        println!("zero eq");
        false
    }
}
trait Shown {
    fn shown(&self) -> u8;
}
impl<T: Copy + Shown> Shown for Copies<T> {
    fn shown(&self) -> u8 {
        self.t.shown()
    }
}
fn all<T: Copy>(v: &Vec<T>) -> Vec<T> {
    v.clone()
}
struct Vars {
    clone: u8,
}
impl Clone for Vars {
    fn clone(&self) -> Self {
        println!("vars");
        Vars { clone: self.clone }
    }
}
pub fn run() {
    let k = K { t: 5u32 };
    println!("{}", k.clone().t);
    println!("{}", k == k.clone());
    let t: Tag = k.into();
    println!("{}", t.n());
    let c = Copies { t: Q(1) };
    let d = c.clone();
    println!("{}", d.t.0);
    let _ = A(Q(1)).clone();
    println!("-");
    let _ = B(Q(1)).clone();
    println!("-");
    let _ = C(Q(1)).clone();
    println!("{}", Zero == Zero.clone());
    println!("{}", vec![Zero, Zero] == vec![Zero.clone(), Zero]);
    println!("{}", all(&vec![Q(1), Q(2)]).len());
    println!("{}", all(&vec![1, 2]).len());
    println!("{}", Vars { clone: 3 }.clone().clone);
}
