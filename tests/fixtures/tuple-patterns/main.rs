mod sample;

use sample::{Entry, Named};
use std::collections::HashMap;

fn main() {
    println!("first {}", sample::first((1, 2)));
    println!("nested {}", sample::nested(((1, 2), 3), &(4, "five".to_string())));
    println!("lets {}", sample::lets((9, 2, 3, 4), &("name".to_string(), 5)));
    for a in [0, 1, 2, 3, 4] {
        for b in [None, Some(1), Some(3), Some(4), Some(9), Some(10)] {
            println!("matched {}", sample::matched((a, b)));
        }
    }
    for entry in [Entry::A((7, true)), Entry::A((7, false)), Entry::B] {
        for option in [None, Some((1, "a")), Some((0, "b")), Some((2, "b"))] {
            println!("in_enum {}", sample::in_enum(&entry, option));
        }
    }
    let texts = [(1, "one".to_string()), (2, "".to_string())];
    println!("over {}", sample::over(&texts, vec![((1, 2), 3), ((4, 5), 6)]));
    let numbers = HashMap::from([(1, 2), (3, 4)]);
    let pairs = HashMap::from([((1, 2), (3, 4)), ((5, 6), (7, 8))]);
    println!("maps {}", sample::maps(&numbers, pairs));
    println!("unknown {}", sample::unknown());
    for pair in [(0, None), (1, Some((5, 'b'))), (1, Some((5, 'B'))), (2, None)] {
        println!("in_struct {}", sample::in_struct(&Named { pair }));
    }
    for a in [1, 2, 3] {
        for c in [6, 7] {
            for option in [None, Some((1, 5)), Some((1, 6))] {
                println!("deep {}", sample::deep(&((a, (c, 9)), option)));
            }
        }
    }
    let (a, list) = sample::changed((4, vec![1]));
    println!("changed {a} {list:?}");
    println!("units {}", sample::units(vec![((), 1), ((), 2)]));
    let (a, (b, c)) = sample::generic(("a".to_string(), 2));
    println!("generic {a} {b} {c}");
}
