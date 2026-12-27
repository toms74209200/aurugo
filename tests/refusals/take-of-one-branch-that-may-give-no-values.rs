fn twice(value: &i32) -> Vec<i32> {
    println!("twice {value}");
    vec![*value, *value]
}

fn asked(values: &[i32], many: bool, count: usize) -> usize {
    let taken = if many {
        values.iter().flat_map(twice).take(2)
    } else {
        values.iter().flat_map(twice).take(count)
    };
    taken.take(2).count()
}
