#[path = "sample.rs"]
mod sample;

use sample::Größe;
use sample::図形::形;

fn main() {
    for shape in [形::点, sample::élan(7), sample::四角(3, 4)] {
        println!("size {}", shape.größe());
        println!("is square {}", shape == sample::四角(3, 4));
    }
    for number in [0, 9] {
        println!("shadowed {}", sample::shadowed(number));
        println!("kana {}", sample::がぎ(number));
        println!("both {}", sample::both(number, 5));
        println!("syllable {}", sample::한(number));
        println!("sharp s {}", sample::ßa(number));
        println!("hidden {}", sample::_数_é(number));
        println!("multiple {}", sample::最初の倍数(&[4, 9, 6], number + 3));
        println!("in other order {}", sample::in_other_order(number, 4));
        println!("vowel {}", sample::𖵨(number));
        println!("first {}", sample::first_of(&number, &5));
        println!("larger {}", sample::長い方(&number, &5));
    }
}
