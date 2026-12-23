mod sample;

use sample::{Area, Flat, Member, Square, Token};
use std::collections::HashMap;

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

fn main() {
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
}
