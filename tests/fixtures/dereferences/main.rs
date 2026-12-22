mod sample;

use sample::{Point, Side};

fn main() {
    let points = [(1, 2), (2, 1), (-3, 7)].map(|(x, y)| Point { x, y });
    for a in &points {
        let Point { x, y } = sample::copied(a);
        println!("copied {x} {y}");
        println!("field {}", sample::field(a));
        for b in &points {
            println!("equal {}", sample::equal(a, *b));
            for first in [false, true] {
                let Point { x, y } = sample::in_branches(first, a, b);
                println!("in_branches {x} {y}");
            }
        }
    }
    let sides = [Side::Left, Side::Right(0), Side::Right(1)];
    for a in &sides {
        for b in &sides {
            println!("same_side {}", sample::same_side(a, b));
        }
    }
    for a in ["", "a", "ab"] {
        println!("text {}", sample::text(&a.to_string(), "ab"));
    }
}
