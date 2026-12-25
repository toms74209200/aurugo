struct Raw {
    n: u8,
}
struct Tag<T> {
    item: Vec<T>,
    n: u8,
}
impl<T> Clone for Tag<T> {
    fn clone(&self) -> Self {
        println!("tag {}", self.n);
        Tag {
            item: Vec::new(),
            n: self.n + 1,
        }
    }
}
impl<T> PartialEq for Tag<T> {
    fn eq(&self, other: &Self) -> bool {
        println!("tags {} {}", self.n, other.n);
        self.n == other.n
    }
}
fn copied<T>(tag: &Tag<T>) -> Tag<T> {
    tag.clone()
}
fn listed<T>(tags: &Vec<Tag<T>>) -> Vec<Tag<T>> {
    tags.clone()
}
fn matching<T>(first: &Tag<T>, second: &Tag<T>) -> bool {
    first == second
}
#[derive(Clone, PartialEq)]
struct Both<T> {
    tag: Tag<T>,
    value: T,
}
enum Shape<A, B> {
    Of(A),
    Two(B, A),
}
impl<X: PartialEq, Y: PartialEq> PartialEq for Shape<Y, X> {
    fn eq(&self, other: &Self) -> bool {
        println!("shapes");
        match self {
            Shape::Of(a) => match other {
                Shape::Of(b) => a == b,
                _ => false,
            },
            Shape::Two(a, b) => match other {
                Shape::Two(c, d) => b == d && a == c,
                _ => false,
            },
        }
    }
}
struct Loud {
    n: u8,
}
impl PartialEq for Loud {
    fn eq(&self, other: &Self) -> bool {
        println!("loud {} {}", self.n, other.n);
        self.n == other.n
    }
}
#[derive(Clone, Copy)]
struct Quiet {
    n: u8,
}
impl PartialEq for Quiet {
    fn eq(&self, _other: &Self) -> bool {
        println!("quiet");
        true
    }
}
#[derive(Clone, Copy, PartialEq)]
struct Outer {
    quiet: Quiet,
    n: u8,
}
fn pairs<T: PartialEq, U>(a: &T, b: &T, _c: U) -> bool {
    a == b
}
impl<T: Clone> Loop<T> {
    fn again(&self) -> Loop<T> {
        self.clone()
    }
}
struct Loop<T> {
    inner: Vec<Loop<T>>,
    value: Vec<T>,
    n: u8,
}
impl<T: Clone> Clone for Loop<T> {
    fn clone(&self) -> Self {
        println!("loop {}", self.n);
        Loop {
            inner: Vec::new(),
            value: self.value.clone(),
            n: self.n + 1,
        }
    }
}
struct Unused<T> {
    n: Option<T>,
}
impl<T: Clone> Clone for Unused<T> {
    fn clone(&self) -> Self {
        println!("unused");
        Unused { n: None }
    }
}
fn spared<T: Clone>(u: &Unused<T>) -> Vec<Unused<T>> {
    vec![u.clone(), u.clone()].clone()
}
pub fn run() {
    let tag = Tag {
        item: vec![Raw { n: 1 }],
        n: 4,
    };
    let copy = copied(&tag);
    println!("{} {} {}", copy.n, copy.item.len(), matching(&tag, &copy));
    println!("{}", listed(&vec![copied(&tag), copy]).len());
    println!("{}", tag.item[0].n);
    let both = Both {
        tag: Tag {
            item: vec![1u8],
            n: 1,
        },
        value: 3u8,
    };
    println!("{}", both.clone() == both);
    let shape = Shape::Two(5u8, "a".to_string());
    println!("{}", shape == Shape::Two(5, "a".to_string()));
    println!(
        "{}",
        Shape::Two(5u8, Loud { n: 1 }) == Shape::Two(5, Loud { n: 2 })
    );
    println!(
        "{}",
        Shape::<Loud, u8>::Of(Loud { n: 1 }) == Shape::Of(Loud { n: 1 })
    );
    println!("{}", vec![Shape::<u8, bool>::Of(1)] == vec![Shape::Of(1)]);
    let outer = Outer {
        quiet: Quiet { n: 1 },
        n: 2,
    };
    println!(
        "{}",
        outer
            == Outer {
                quiet: Quiet { n: 9 },
                n: 2
            }
    );
    println!("{}", pairs(&outer, &outer, Raw { n: 2 }));
    println!("{}", outer.quiet.n);
    let l = Loop {
        inner: Vec::new(),
        value: vec!["x".to_string()],
        n: 1,
    };
    println!("{} {}", l.again().again().n, l.again().inner.len());
    println!("{}", spared(&Unused { n: Some(1u8) }).len());
}
