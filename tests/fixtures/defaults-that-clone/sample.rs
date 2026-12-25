struct C {
    n: u8,
}
impl Clone for C {
    fn clone(&self) -> C {
        println!("clone {}", self.n);
        C { n: self.n + 1 }
    }
}
struct G<T> {
    v: Vec<T>,
    k: usize,
}
fn twice<T: Clone>(v: &Vec<T>) -> Vec<T> {
    v.clone()
}
impl<T: Clone> Default for G<T> {
    fn default() -> Self {
        let v: Vec<T> = Vec::new();
        let w = twice(&v);
        G { v: w.clone(), k: 3 }
    }
}
#[derive(Default)]
struct O {
    g: G<C>,
    h: G<u8>,
    s: G<Vec<C>>,
}
#[derive(Default)]
struct W<T> {
    t: T,
}
struct Two<A, B> {
    a: Vec<A>,
    b: Vec<B>,
}
impl<Y: Clone, X: Clone + PartialEq> Default for Two<X, Y> {
    fn default() -> Self {
        let a: Vec<X> = Vec::new();
        let b: Vec<Y> = Vec::new();
        println!("{}", a == a);
        Two {
            a: a.clone(),
            b: b.clone(),
        }
    }
}
fn inner<T: Clone>() -> G<T> {
    G::default()
}
fn wrapped<T: Clone>() -> W<G<T>> {
    Default::default()
}
pub fn run() {
    println!("{}", G::<C>::default().k);
    let o = O::default();
    println!("{} {} {}", o.g.k, o.h.v.len(), o.s.k);
    println!("{}", inner::<C>().k + wrapped::<C>().t.k);
    let t: Two<u8, C> = Default::default();
    println!("{} {}", t.a.len(), t.b.len());
    let w: W<Two<String, u8>> = W::default();
    println!("{}", w.t.a.len());
    let c: C = vec![C { n: 1 }][0].clone();
    println!("{}", c.n);
}
