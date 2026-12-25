mod sample;

use std::panic::{AssertUnwindSafe, catch_unwind, set_hook};

fn main() {
    let values = [1, 2, 3, 4, 5];
    for value in sample::traced(&values) {
        println!("{value}");
    }
    println!("{}", sample::first_above(&values, 5).unwrap_or(-1));
    println!("{}", sample::first_above(&values, 6).unwrap_or(-1));
    println!("{}", sample::total(&[Some(1), Some(2)]).unwrap_or(-1));
    println!("{}", sample::total(&[Some(1), None, Some(2)]).unwrap_or(-1));
    println!("{}", sample::flattened(&[Some(1), None]).unwrap_or(-1));
    println!("{}", sample::flattened(&[None, Some(1)]).unwrap_or(-1));
    println!("{}", sample::flattened(&[]).unwrap_or(-1));
    println!("{}", sample::labels(&values, &[1, 2, 5, 3]));
    println!("{}", sample::patterns(&[(1, 1), (2, 2), (3, 3)]));
    println!("{}", sample::sum_beside_changes(&values));
    println!("{}", sample::next_beside_changes(&values));
    println!("{}", sample::collect_beside_changes(&values));
    println!("{}", sample::index_beside_changes(&values));
    println!("{}", sample::types(&[1, 2, 255]));
    println!("{}", sample::used(1));
    let mut basket = sample::Basket::new(3);
    println!("{} {}", basket.total(), basket.doubled());
    println!("{}", basket.into_prices().len());
    set_hook(Box::new(|_| ()));
    attempt(|| sample::small_sum(&[-100, -28, 127]) as i64);
    attempt(|| sample::small_sum(&[-100, -29, 127]) as i64);
    attempt(|| sample::small_sum(&[100, 27, 1, 5]) as i64);
    attempt(|| sample::checked(vec![1, 2, 253]) as i64);
    attempt(|| sample::checked(vec![1, 2, 254]) as i64);
    attempt(|| sample::checked(vec![1, 0, 254]) as i64);
}

fn attempt(calculate: impl Fn() -> i64) {
    match catch_unwind(AssertUnwindSafe(calculate)) {
        Ok(value) => println!("{value}"),
        Err(payload) => println!("panics: {}", payload.downcast_ref::<&str>().unwrap()),
    }
}
