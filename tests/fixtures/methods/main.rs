mod sample;

use std::fmt::Display;
use std::panic::{catch_unwind, set_hook};

use sample::{Light, Node, Point, Shape, Shelf};

fn attempt<T: Display>(what: &str, calculate: impl FnOnce() -> T + std::panic::UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} {value}"),
        Err(_) => println!("{what} stops"),
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    for (x, y) in [(0, 0), (1, 2), (5, 3), (4294967295, 1)] {
        attempt("of_point", || sample::of_point(x, y));
        attempt("of_call", || sample::of_call(x, y));
        attempt("of_literal", || sample::of_literal(x));
        attempt("with_path", || sample::with_path(x, y));
        attempt("of_reference", || {
            let shelf = Shelf::labeled("a").with(x);
            sample::of_reference(&Point::new(x, y), &shelf, &Shape::Square(y))
        });
        attempt("of_shelf", || sample::of_shelf(x, y));
        attempt("first", || sample::first(x));
        attempt("of_shape", || sample::of_shape(x, y));
        attempt("in_order", || sample::in_order(x));
        attempt("in_question", || sample::in_question(Some(Point::new(x, y))).unwrap());
        attempt("of_elements", || {
            sample::of_elements(&[Point::new(x, y), Point::new(1, 1)], x as usize)
        });
    }
    for count in 0..5 {
        println!("lights {}", sample::lights(count));
    }
    println!("in_question {}", sample::in_question(None).is_none());
    println!("of_field {}", sample::of_field(Shelf::labeled("abc").with(1)));
    println!("depth {}", sample::depth());
    println!("node {}", Node { value: 1, next: vec![] }.depth());
    println!("light {}", Light::Green.next().next().is_red());
    println!("empty {}", Shape::Empty.widened(1).area());
    let point = Point::new(6, 7);
    println!("point {} {} {}", point.is_large(), point.x(), point.y);
}
