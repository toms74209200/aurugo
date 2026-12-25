mod sample;

use sample::{Level, Named, Pair, Place};

fn main() {
    println!("sized {}", sample::sized());
    println!("sum {}", Place::new(4).sum());
    println!("pair {}", Pair(5).0);
    println!("length {} {}", Level::Low.length(), Level::High.length());
    println!("numbers {} {}", sample::number(Level::Low), sample::number(Level::High));
    println!("shadowed {}", sample::shadowed(9));
    println!("chosen {} {}", sample::chosen(), sample::chosen_last());
    for value in [2, 8] {
        println!("before_the_rest {}", sample::chosen_before_the_rest(value));
    }
    println!("with_items_inside {}", sample::with_items_inside());
    let listed = sample::listed(3, 4);
    println!("listed {} {} {}", listed.len(), listed[0], listed[1]);
    let (value, count) = sample::generic(6);
    println!("generic {value} {count}");
}
