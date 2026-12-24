mod sample;

use sample::Shape;
use std::fmt::Debug;

fn as_go_prints(value: impl Debug) -> String {
    let text = format!("{value:?}").replace(",)", ")");
    text.replace('(', "{").replace(')', "}").replace([',', '"'], "")
}

fn main() {
    for (a, b) in [(7, 2), (-7, 2), (0, 5)] {
        println!("divided {}", as_go_prints(sample::divided(a, b)));
        println!("sum_of {}", sample::sum_of(&(a, b)));
        println!("copied {}", sample::copied((a, b)));
        println!("in_order {}", as_go_prints(sample::in_order(a)));
        println!("length {}", sample::length(&Shape::Line((a, b))));
        println!("with_unit {}", as_go_prints(sample::with_unit(()).1));
    }
    println!("length {}", sample::length(&Shape::Dot));
    println!("single {}", as_go_prints(sample::single(3)));
    let ((a, b), (c, d)) = sample::nested(2);
    println!("nested {a} {b} {c} {}", as_go_prints(d));
    println!("known_later {}", sample::known_later());
    println!("declared {}", sample::declared());
    println!("changed {}", as_go_prints(sample::changed((1, (2, vec![3])))));
    let list = vec![(1, "a".to_string()), (2, "b".to_string())];
    for i in 0..2 {
        println!("elements {}", as_go_prints(sample::elements(list.clone(), i)));
    }
    println!("moved {}", as_go_prints(sample::moved(("a".to_string(), vec![1, 2]))));

    let texts = [(1, "a"), (1, "b"), (2, "a")].map(|(a, b)| (a, b.to_string()));
    for a in &texts {
        for b in &texts {
            println!("same {}", sample::same(a, b));
            println!("same_generic {}", sample::same_generic(a, b));
        }
    }
    let lists = [(1, vec![]), (1, vec![2]), (2, vec![2])];
    for a in &lists {
        for b in &lists {
            println!("same_lists {}", sample::same_lists(a, b));
            println!("same_generic {}", sample::same_generic(a, b));
        }
    }
    for a in [(1, (2, 'c')), (0, (2, 'c')), (1, (3, 'c')), (1, (2, 'd'))] {
        println!("different {}", sample::different(a));
    }
    let (a, b) = sample::wrapped(vec![1], 2);
    println!("wrapped {} {}", as_go_prints(a), as_go_prints(b.unwrap()));
    println!("swapped {}", as_go_prints(sample::swapped((true, "b"))));

    let counts = sample::counted(vec![(1, 2), (1, 0), (1, 2)]);
    for key in [(1, 2), (1, 0), (2, 0)] {
        println!("counted {}", as_go_prints(counts.get(&key).cloned().unwrap_or_default()));
    }

    let reading = sample::new_reading(4);
    let (changed, is_same) = sample::changed_copy(&reading);
    println!("reading {} {}", as_go_prints(reading.at), as_go_prints(reading.names));
    println!("changed_copy {} {}", as_go_prints(changed.at), as_go_prints(changed.names));
    println!("changed_copy {is_same}");

    for i in 0..3 {
        match sample::found(&[(5, 'a'), (6, 'b')], i) {
            Some((a, b)) => println!("found {a} {b}"),
            None => println!("found none"),
        }
    }
    println!("checked {}", as_go_prints(sample::checked(Ok((1, 2))).unwrap()));
    println!("checked {}", sample::checked(Err("e".to_string())).unwrap_err());
    println!("borrowed {}", as_go_prints(sample::borrowed("a", &"b".to_string())));
    let twelve = sample::twelve();
    println!("twelve {} {}", twelve.0, twelve.11);
    let (first, second) = sample::totals(4);
    println!("totals {} {}", first.0, second.0);
    println!("chained {}", sample::chained());
    println!("across {}", sample::across(&sample::corners_of((3, 4))));
}
