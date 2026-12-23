#[path = "sample.rs"]
mod sample;

use sample::shapes::{Shape, Side};

fn main() {
    let square = |length| Shape::Square(Side::new(length));
    let shapes = [square(3), Shape::Pair(vec![square(1), square(2)])];
    println!("{}", sample::total(&shapes));
    println!("{}", sample::total(&[]));
    for a in 4..9 {
        println!("{a} {} {}", sample::is_even(a), sample::is_seven(a));
    }
}
