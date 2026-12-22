mod sample;

use std::fmt::Display;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Nothing, Point, Shape};

struct Pair(Point);

impl Display for Pair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{{} {}}}", self.0.x, self.0.y)
    }
}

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
    for (x, y) in [(1, 2), (28, 1), (1, 28), (28, 29), (-128, 3), (2, 3), (7, 5)] {
        attempt("order_of_fields", || Pair(sample::order_of_fields(x, y)));
        attempt("order_of_plain_fields", || Pair(sample::order_of_plain_fields(x, y)));
        attempt("moved", || Pair(sample::moved(&Point { x, y }, 100)));
        attempt("parts_of_literals", || sample::parts_of_literals(x));
        attempt("order_of_equality", || sample::order_of_equality(x, y));
        attempt("conditions", || sample::conditions(Point { x, y }));
        show("named_shape", &sample::named_shape("name".to_string(), x));
    }
    for (x, y) in [(0, 0), (1, 1), (0, 1), (2, 2)] {
        println!("equal_to_literals {}", sample::equal_to_literals(Point { x, y }));
        let a = Shape { name: "a".to_string(), origin: Point { x, y }, r#type: 3 };
        for (name, x, r#type) in [("a", 0, 3), ("b", 0, 3), ("a", 1, 3), ("a", 0, 4)] {
            let b = Shape { name: name.to_string(), origin: Point { x, y: 0 }, r#type };
            println!("equal {}", sample::equal(a.clone(), &b));
        }
    }
    for first in [false, true] {
        attempt("literals_in_branches", || Pair(sample::literals_in_branches(first)));
    }
    let Nothing {} = sample::empty(Nothing {});
}
