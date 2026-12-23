mod sample;

use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn show<T: std::fmt::Display>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(_) => println!("{what} stops"),
    }
}

fn shown(result: Result<bool, i64>) -> String {
    match result {
        Ok(value) => format!("ok {value}"),
        Err(error) => format!("err {error}"),
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    for a in [false, true] {
        show(&format!("call {a}"), || sample::set_by_a_call(a));
        show(&format!("locals {a}"), || sample::set_through_locals(a));
        show(&format!("result {a}"), || sample::set_by_the_result(a));
        show(&format!("error {a}"), || shown(sample::passed_error(a)));
        show(&format!("error later {a}"), || {
            shown(sample::passed_error_set_later(a))
        });
        show(&format!("converted {a}"), || sample::converted_number(a));
    }
    for a in [0, 1, 2, 3, 4, 5, 6, 100, 127, 128, 254, 255] {
        show(&format!("field {a}"), || sample::set_by_a_field(a));
        show(&format!("largest {a}"), || {
            sample::largest_sum(&vec![1, a, 7, a])
        });
        show(&format!("growth {a}"), || {
            sample::growth(&vec![1, 3, a, a, 2])
        });
        show(&format!("halves {a}"), || sample::halves(a));
        show(&format!("left {a}"), || sample::left_to_i32(a));
        show(&format!("parameter {a}"), || {
            sample::type_parameter_of_bytes(a)
        });
        show(&format!("borrowed {a}"), || sample::borrowed_values(a));
        show(&format!("numbers {a}"), || sample::borrowed_numbers(a));
        show(&format!("later {a}"), || {
            sample::set_by_a_later_calculation(a)
        });
        show(&format!("through {a}"), || {
            sample::set_through_later_calculations(a)
        });
        show(&format!("default {a}"), || sample::set_after_the_default(a));
    }
    for words in ["", "a", "a a", "b b a b", "c b a a"] {
        let words: Vec<String> = words.split(' ').map(str::to_string).collect();
        show(&format!("words {}", words.join(" ")), || {
            sample::repeated_words(&words)
        });
    }
    for sought in [vec![], vec![1], vec![1, 2]] {
        let lists = vec![vec![1], vec![1], vec![1, 2], vec![], vec![1]];
        show(&format!("lists {}", sought.len()), || {
            sample::repeated_lists(&lists, &sought)
        });
    }
}
