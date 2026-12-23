mod sample;

use std::panic::{catch_unwind, set_hook};

fn main() {
    set_hook(Box::new(|_| ()));
    let texts = ["", "a", "ab", "é値"];
    for a in texts {
        println!("from_each_kind {a} {:?}", sample::from_each_kind(a, &a.to_string(), a.to_string()));
        println!("order_of_changes {a} {:?}", sample::order_of_changes(a));
        println!("changed_alone {a} {:?}", sample::changed_alone(a));
        println!("read_while_changed {a} {:?}", sample::read_while_changed(a));
        println!("names_of_go {a} {:?}", sample::names_of_go(a));
        for which in [false, true] {
            println!("set_later {a} {which} {:?}", sample::set_later(a, which));
        }
        for b in texts {
            println!("joined {a} {b} {:?}", sample::joined_with_each_kind(a.to_string(), b, &"c".to_string()));
            println!("conditions {a} {b} {}", sample::conditions(a, b));
            println!("in_loops {a} {b} {:?}", sample::in_loops(&[a.to_string(), b.to_string()], b));
        }
    }
    for form in 0..3 {
        for (index, limit) in [(0, 2), (0, 1), (0, 9), (1, 2), (1, 9)] {
            let result = match catch_unwind(|| sample::order_of_stops(form, index, limit)) {
                Ok(text) => text,
                Err(payload) => match payload.downcast_ref::<&str>() {
                    Some(message) => message.to_string(),
                    None => "index out of range".to_string(),
                },
            };
            println!("order_of_stops {form} {index} {limit} {result}");
        }
    }
}
