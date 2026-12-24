mod sample;

use sample::{Held, Point, Shape, Slot};
use std::fmt::Display;

fn main() {
    for a in [None, Some(0), Some(3)] {
        for r in [Ok(1), Err("e".to_string())] {
            println!("holds {}", sample::holds(a, &r));
        }
    }
    for value in [1, 5, 6, 11] {
        println!("in_order {:?}", sample::in_order(value).values);
    }
    for (a, limit) in [(None, 1), (Some(2), 1), (Some(2), 5)] {
        println!("chained {}", result(sample::chained(a, limit)));
    }
    for a in [None, Some(Shape::Empty)] {
        println!("shapes {}", shape(&sample::shapes(a)));
    }
    let point = Point { x: 5, y: 6 };
    for a in [None, Some(point)] {
        for made in [sample::failed(a), sample::unknown(a)] {
            match made {
                Ok(point) => println!("made {} {}", point.x, point.y),
                Err(error) => println!("not made {}", shape(&error)),
            }
        }
        for r in [Ok(point), Err(1)] {
            let point = sample::points(a, r);
            println!("points {} {}", point.x, point.y);
        }
    }
    for r in [Ok(1), Err("e".to_string())] {
        let (ok, err) = sample::parts(r);
        println!("parts {} {}", option(ok), option(err));
    }
    for (a, b, c) in [(None, None, None), (Some(0.5), Some('x'), Some(-1))] {
        let (a, b, c) = sample::numbers(a, b, c);
        println!("numbers {a} {b} {}", result(c));
    }
    let named = || Shape::Named { name: "n".to_string(), sides: 4 };
    let shapes = [None, Some(Shape::Dot(point)), Some(named()), Some(Shape::Empty)];
    for shape in shapes {
        for names in [None, Some(vec!["a".to_string(), "b".to_string()])] {
            for read in [Ok(vec![1, 2, 3]), Err("bad".to_string())] {
                let shape = shape.clone();
                let names = names.clone();
                let mut held = Held { shape, names, read };
                println!("sides {}", sample::sides(&held));
                println!("borrowed {}", sample::borrowed(&held, &["none".to_string()]));
                let (names, count) = held.copies();
                println!("copies {} {count}", names.map_or("none".to_string(), |names| names.join(",")));
            }
        }
    }
    for a in [None, Some("".to_string()), Some("é".to_string())] {
        println!("text {} {}", sample::text(a.clone(), "b"), sample::text(a, ""));
    }
    for items in [&[][..], &[1], &[1, 2]] {
        let (byte, point, other) = sample::found(items, &[point; 2][..items.len()]);
        println!("found {} {} {other}", option(byte), option(point.map(|point| point.y)));
    }
    let list = |byte| vec![byte];
    println!("or_other {:?}", sample::or_other(&None, &list(1)));
    println!("or_other {:?}", sample::or_other(&Some(list(2)), &list(1)));
    for a in [None, Some(None), Some(Some(3))] {
        println!("nested {}", sample::nested(a));
    }
    println!("unit {} {}", sample::unit(None), sample::unit(Some(())));
    let (is_some, unwrap, unwrap_or, as_ref, ok) = sample::own(8);
    println!("own {is_some} {unwrap} {unwrap_or} {as_ref} {ok} {}", Slot::new(1).ok());
}

fn option(value: Option<impl Display>) -> String {
    value.map_or("none".to_string(), |value| format!("some {value}"))
}

fn result(value: Result<impl Display, impl Display>) -> String {
    value.map_or_else(|error| format!("err {error}"), |value| format!("ok {value}"))
}

fn shape(shape: &Shape) -> String {
    match shape {
        Shape::Dot(point) => format!("dot {} {}", point.x, point.y),
        Shape::Named { name, sides } => format!("named {name} {sides}"),
        Shape::Empty => "empty".to_string(),
    }
}
