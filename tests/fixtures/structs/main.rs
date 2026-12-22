mod sample;

use std::fmt::Display;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Nothing, Point, Shape};

fn show(what: &str, shape: &Shape) {
    let Shape { name, origin, r#type } = shape;
    println!("{what} = {name} {} {} {}", origin.x, origin.y, r#type);
}

fn attempt<T: Display>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(payload) => println!("{what} stops: {}", payload.downcast_ref::<&str>().unwrap()),
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    for first in [false, true] {
        let a = Shape { name: "a".to_string(), origin: Point { x: 1, y: -2 }, r#type: 3 };
        let b = Shape { name: "b".to_string(), origin: Point { x: 4, y: -5 }, r#type: 6 };
        show("same", sample::same(&a));
        println!("lower {}", sample::lower(&a));
        println!("lower {}", sample::lower(&b));
        println!("length {}", sample::length(&a));
        show("either", &sample::either(first, a, b));
        let a = Shape { name: "a".to_string(), origin: Point { x: 1, y: -2 }, r#type: 3 };
        let b = Shape { name: "b".to_string(), origin: Point { x: 4, y: -5 }, r#type: 6 };
        println!("of_branches {}", sample::of_branches(first, a, b));
        println!("field_at_the_end {}", sample::field_at_the_end(first, Point { x: 1, y: 2 }, Point { x: 3, y: 4 }));
        println!("borrowed {}", sample::borrowed(first, Point { x: 1, y: 2 }, Point { x: 3, y: 4 }));
    }
    println!("sum {}", sample::sum(Point { x: 7, y: -3 }));
    for (x, y) in [(1, 1), (1, 2), (28, 1), (1, 28), (28, 29)] {
        let a = Shape { name: "a".to_string(), origin: Point { x, y: 0 }, r#type: 0 };
        let b = Shape { name: "b".to_string(), origin: Point { x: 0, y }, r#type: 0 };
        attempt("order", || sample::order(a, b));
    }
    let Nothing {} = sample::empty(Nothing {});
}
