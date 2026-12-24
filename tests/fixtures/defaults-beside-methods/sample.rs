struct P {
    n: u8,
}
impl Default for P {
    fn default() -> Self {
        println!("P");
        P { n: 7 }
    }
}
impl P {
    fn fresh() -> Self {
        Self::default()
    }
    fn again(&self) -> P {
        P::default()
    }
}
struct Q {
    n: u8,
}
impl Q {
    fn fresh() -> Q {
        Default::default()
    }
}
pub trait Named {
    fn default(&self) -> u8;
}
impl Named for Q {
    fn default(&self) -> u8 {
        self.n
    }
}
impl Default for Q {
    fn default() -> Self {
        Q { n: 9 }
    }
}
#[derive(Default, Clone, PartialEq)]
struct R {
    f: f64,
    i: i32,
    v: Vec<u8>,
}
fn cut(v: &[u8]) -> u8 {
    v[usize::default()]
}
pub fn run() {
    println!("{}", -f64::default());
    println!("{}", -f32::default() + f32::default());
    println!("{}", f64::default() / f64::default());
    println!("{}", 1.5 / f64::default());
    println!("{}", !u8::default());
    println!("{}", i32::default() as u8);
    println!("{}", -i32::default());
    println!("{}", u64::default() << 3);
    println!("{}", 1u32 << u32::default());
    println!("{}", cut(&vec![3, 4]));
    println!("{}", P::fresh().again().n);
    println!("{}", Named::default(&Q::fresh()));
    println!(
        "{}",
        R::default()
            == R {
                f: 0.0,
                i: 0,
                v: Vec::new()
            }
    );
    println!("{}", bool::default() && true);
    println!("{}", String::default().len());
    println!("{} {}", String::default(), u8::default());
    println!("{}", f64::default() as i32);
    println!("{}", u8::default() < 1);
    println!("{}", R::default().f == -0.0);
    let s: &str = Default::default();
    println!("[{s}]");
    let c = char::default();
    println!("{}", c as u32);
}
