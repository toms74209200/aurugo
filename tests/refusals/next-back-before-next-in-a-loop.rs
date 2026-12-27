fn from_both_ends(values: &[i32], others: &[i32]) {
    let seen = values.iter().inspect(|value| println!("sees {value}"));
    let mut pairs = seen.zip(others).take(3);
    while let Some(last) = pairs.next_back() {
        println!("{last:?} {:?}", pairs.next());
    }
}
