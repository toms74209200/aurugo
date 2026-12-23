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
        println!("own_type {a} {}", sample::own_type(a));
        for which in [false, true] {
            println!("set_later {a} {which} {:?}", sample::set_later(a, which));
        }
        for b in texts {
            println!("joined {a} {b} {:?}", sample::joined_with_each_kind(a.to_string(), b, &"c".to_string()));
            println!("conditions {a} {b} {}", sample::conditions(a, b));
            println!("in_loops {a} {b} {:?}", sample::in_loops(&[a.to_string(), b.to_string()], b));
        }
    }
    let (a, b, c, d, e) = (i8::MIN, i16::MIN, i32::MIN, i64::MIN, isize::MIN);
    println!("of_signed smallest {}", sample::of_signed(a, b, c, d, e));
    let (a, b, c, d, e) = (i8::MAX, i16::MAX, i32::MAX, i64::MAX, isize::MAX);
    println!("of_signed largest {}", sample::of_signed(a, b, c, d, e));
    println!("of_signed between {}", sample::of_signed(-1, 0, 1, -10, 100));
    let (a, b, c, d, e) = (u8::MAX, u16::MAX, u32::MAX, u64::MAX, usize::MAX);
    println!("of_unsigned largest {}", sample::of_unsigned(a, b, c, d, e));
    println!("of_unsigned smallest {}", sample::of_unsigned(0, 0, 0, 0, 0));
    println!("of_references {}", sample::of_references(&i64::MIN, &true, &[0, 255]));
    println!("of_references empty {}", sample::of_references(&0, &false, &[]));
    println!("of_literals {:?}", sample::of_literals());
    println!("of_calculations {:?}", sample::of_calculations(-7, 7));
    println!("of_calculations even {:?}", sample::of_calculations(8, -9));
    println!("numbered {}", sample::numbered("", 5));
    println!("numbered longer {}", sample::numbered("x", 12));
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
