mod sample;

use sample::{Nothing, Point, Shape};

fn show(what: &str, shape: &Shape) {
    let Shape { name, origin, r#type } = shape;
    println!("{what} = {name} {} {} {}", origin.x, origin.y, r#type);
}

fn main() {
    for first in [false, true] {
        let a = Shape { name: "a".to_string(), origin: Point { x: 1, y: -2 }, r#type: 3 };
        let b = Shape { name: "b".to_string(), origin: Point { x: 4, y: -5 }, r#type: 6 };
        show("same", sample::same(&a));
        show("either", &sample::either(first, a, b));
        println!("borrowed {}", sample::borrowed(first, Point { x: 1, y: 2 }, Point { x: 3, y: 4 }));
    }
    let Nothing {} = sample::empty(Nothing {});
}
