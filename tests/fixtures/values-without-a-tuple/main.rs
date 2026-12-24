mod sample;

use sample::Shape;
use std::collections::HashMap;

fn main() {
    for n in [1, 3, 5, 15] {
        println!("fizz {}", sample::fizz(n));
    }
    for a in [None, Some(1)] {
        for b in [None, Some(2)] {
            println!("options {}", sample::options(a, b));
        }
    }
    for a in [None, Some("one".to_string())] {
        for b in [Ok(5), Err("error".to_string())] {
            println!("borrowed {}", sample::borrowed(&a, &b));
        }
    }
    let shapes = [
        Shape::Square(2),
        Shape::Rectangle {
            width: 3,
            height: 5,
        },
        Shape::Empty,
    ];
    for a in &shapes {
        for b in &shapes {
            println!("shapes {}", sample::shapes(a, b));
        }
    }
    for (a, b, c) in [
        (0, true, (1, 2)),
        (3, true, (2, 9)),
        (3, true, (3, 8)),
        (3, false, (4, 9)),
    ] {
        println!("nested {}", sample::nested(a, b, c));
    }
    for a in [0, 1, 3, 4] {
        println!("once {}", sample::once(a));
        println!("unread {}", sample::unread(a));
        println!("guarded {}", sample::guarded(a, 7));
        println!("changed {}", sample::changed(a));
        println!("one {}", sample::one(a));
        println!("swapped {}", sample::swapped(a, 2));
        println!("holes {}", sample::holes(a));
        println!("whole {}", sample::whole(a));
        println!("typed {}", sample::typed(a));
        println!("first_change {}", sample::first_change(a));
    }
    println!("texts {}", sample::texts("a", &[1]));
    println!("texts {}", sample::texts("a", &[4, 5]));
    println!("texts {}", sample::texts("b", &[3, 5]));
    println!("texts {}", sample::texts("d", &[3, 5]));
    println!("numbers {}", sample::numbers(-1, 'a'));
    println!("numbers {}", sample::numbers(-2, 'a'));
    println!("numbers {}", sample::numbers(-1, 'b'));
    println!("early {}", sample::early(Some(3)) == Some(4));
    println!("early {}", sample::early(None) == None);
    println!(
        "joined {}",
        sample::joined("s".to_string(), "t".to_string())
    );
    println!("branches {}", sample::branches(true));
    println!("branches {}", sample::branches(false));
    let map = HashMap::from([(1, (2, 3)), (4, (5, 6))]);
    println!("walked {}", sample::walked(&map));
}
