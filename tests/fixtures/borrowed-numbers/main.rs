mod sample;

use sample::Limits;

fn main() {
    println!("{}", sample::largest(&[]));
    println!("{}", sample::largest(&[3, 9, 8]));
    for a in 0..6 {
        println!("{} {}", sample::same(a, true), sample::same(a, false));
        println!("{}", sample::named(&a));
        println!("{}", sample::before_the_change(a as i8 - 3));
    }
    for a in [-1, 0, 5, 9, 10] {
        println!("{}", sample::between(&Limits { low: &0, high: Some(&9) }, a));
        println!("{}", sample::between(&Limits { low: &5, high: None }, a));
    }
}
