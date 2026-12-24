mod sample;

use sample::Pair;

fn main() {
    println!("swapped {}", sample::swapped(3, 4));
    println!("fibonacci {}", sample::fibonacci(50));
    println!("greatest_divisor {}", sample::greatest_divisor(48, 180));
    let pair = Pair {
        first: 5,
        second: (6, "old".to_string()),
    };
    let mut pair = sample::places(pair, vec![1, 20, 3]);
    println!("places {} {} {}", pair.first, pair.second.0, pair.second.1);
    pair.turn();
    println!("turn {} {} {}", pair.first, pair.second.0, pair.second.1);
    for c in [true, false] {
        println!("assigned_later {}", sample::assigned_later(c));
    }
    for c in [None, Some(0), Some(3)] {
        if let Some(chosen) = sample::chosen(c) {
            println!("chosen {chosen}");
        }
    }
}
