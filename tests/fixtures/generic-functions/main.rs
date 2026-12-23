mod sample;

use sample::{Area, Flat, Member, Square, Token};
use std::collections::HashMap;
use std::fmt::Debug;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn show(token: &Token) -> String {
    match token {
        Token::Word(word) => format!("word {word}"),
        Token::Numbers(numbers) => format!("numbers {}", numbers.len()),
        Token::End => "end".to_string(),
    }
}

fn member(name: &str, scores: Vec<u8>) -> Member {
    Member { name: name.to_string(), scores }
}

fn attempt<T: Debug>(calculate: impl FnOnce() -> T) {
    match catch_unwind(AssertUnwindSafe(calculate)) {
        Ok(value) => println!("{value:?}"),
        Err(_) => println!("stops"),
    }
}

fn at_limits<T: Copy + Debug>(values: &[T], calculations: &[fn(T, T) -> T]) {
    for a in values {
        for b in values {
            for calculate in calculations {
                attempt(|| calculate(*a, *b));
            }
        }
    }
}

macro_rules! at_limits {
    ($values:expr) => {
        at_limits(
            $values,
            &[
                sample::added,
                sample::added_in_place,
                sample::subtracted,
                sample::subtracted_in_place,
                sample::multiplied,
                sample::multiplied_in_place,
                sample::divided,
                sample::divided_in_place,
                sample::remaining,
                sample::remaining_in_place,
                sample::distance,
            ],
        );
        for a in $values {
            for b in $values {
                let orders = [sample::partial_order(*a, *b), sample::order(a, b)];
                let equalities = [
                    sample::equality(*a, *b),
                    sample::partial_equality(a, b),
                    sample::equality_of_keys(*a, *b),
                ];
                for found in orders.iter().chain(&equalities) {
                    println!("{}", found.iter().map(|holds| u8::from(*holds).to_string()).collect::<String>());
                }
                attempt(|| sample::changed(vec![*a, *b], *b)[0]);
            }
        }
    };
}

fn main() {
    std::panic::set_hook(Box::new(|_| ()));
    println!("{}", sample::largest(&[3u32, 9, 2], 5));
    println!("{}", sample::largest(&["b", "c", "a"], ""));
    for small in [vec![], vec![2], vec![7, 200]] {
        for large in [vec![], vec![-20, -4]] {
            println!("{}", sample::largest_of_each(&small, &large));
        }
    }
    println!("{} {}", sample::later("a", "b"), sample::later("x", "b"));
    for first in [false, true] {
        println!("{}", show(&sample::either_token(first)));
        println!("{} {}", sample::either_number(first), sample::either_vector(first).len());
        println!("{}", sample::from_the_result(first).len());
    }
    println!("{} {}", sample::total_of_bytes(&[250, 5]), sample::total_of_words(&[250, 5]));
    println!("{}", sample::total(&[1u8, 2], 3));
    for bytes in [vec![250, 5, 1], vec![1]] {
        match std::panic::catch_unwind(|| sample::total_of_bytes(&bytes)) {
            Ok(total) => println!("{total}"),
            Err(_) => println!("stops"),
        }
        match std::panic::catch_unwind(|| sample::without_bytes(bytes[0], 9)) {
            Ok(left) => println!("{left}"),
            Err(_) => println!("stops"),
        }
    }
    println!("{}", sample::without_bytes(9, 9));
    println!("{:?}", sample::position(&["a", "b"], &"b").is_some());
    let numbers = [vec![1u8], vec![1, 2]];
    let members = [member("a", vec![3])];
    let tokens = [Token::End, Token::Numbers(vec![4])];
    let words = ["b".to_string()];
    println!("{}", sample::has_each(&numbers, &members, &tokens, &words));
    println!("{}", sample::has_each(&numbers[..1], &[member("a", vec![4])], &tokens[..1], &[]));
    println!("{}", sample::kept(Some(1u8), 2).len() + sample::kept(None, "a").len());
    println!("{}", sample::copies_are_apart(&vec![member("a", vec![1, 2])]));
    println!("{}", sample::sizes(&words) + sample::sizes(&[]));
    println!("{}", sample::size(&HashMap::from([(1, 2), (2, 3)])));
    for side in [0, 1, 7] {
        for area in sample::areas_of_each(side) {
            println!("{area}");
        }
        println!("{}", sample::boxed(Square { side }).doubled());
    }
    println!("{}", sample::boxed(Flat::Line).area());
    println!("{}", sample::methods(member("a", vec![1])) + sample::methods(member("b", vec![])));
    at_limits!(&[i8::MIN, -127, -1, 0, 1, 2, i8::MAX]);
    at_limits!(&[u8::MIN, 1, 2, 16, 254, u8::MAX]);
    at_limits!(&[i64::MIN, -1, 0, 3, i64::MAX]);
    at_limits!(&[usize::MIN, 1, 3, usize::MAX]);
    for value in [i8::MIN, -127, 0, i8::MAX] {
        attempt(|| sample::negated(value));
    }
    for value in [i64::MIN, -7, i64::MAX] {
        attempt(|| sample::negated(value));
    }
    for (a, b) in [("", "a"), ("a", "a"), ("b", "ab")] {
        println!("{:?} {:?}", sample::partial_order(a, b)[..4].contains(&false), sample::equality(a, b)[0]);
        println!("{} {}", sample::order(&a.to_string(), &b.to_string())[0], sample::order(&a, &b)[3]);
    }
    println!("{}", sample::name_of_a_flat());
    println!("{}", sample::boxed_both(3).area());
}
