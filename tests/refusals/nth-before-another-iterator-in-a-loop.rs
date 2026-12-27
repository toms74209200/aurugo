fn twice(value: &i32) -> Vec<i32> {
    println!("twice {value}");
    vec![*value, *value]
}

fn second(values: &[i32], count: usize) -> i32 {
    let mut sum = 0;
    let mut iter = values.iter().flat_map(twice).take(2).chain(vec![1, 2]);
    while sum < 10 {
        sum += iter.nth(1).unwrap_or(5);
        iter = values.iter().flat_map(twice).take(count).chain(vec![3, 4]);
    }
    sum
}
