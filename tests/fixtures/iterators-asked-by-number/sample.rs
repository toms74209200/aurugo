fn kept(value: &i32) -> Option<i32> {
    println!("kept {value}");
    if value % 4 == 0 { None } else { Some(*value) }
}

fn both(pair: (i32, i32)) -> Vec<i32> {
    println!("both {} {}", pair.0, pair.1);
    vec![pair.0, pair.1]
}

fn twice(value: &i32) -> Vec<i32> {
    println!("twice {value}");
    vec![*value, *value + 1]
}

fn skipped(values: &[i32], others: &[i32]) {
    let kept_others = others.iter().filter_map(kept);
    let pairs = values.iter().filter_map(kept).zip(kept_others);
    println!("{:?}", pairs.flat_map(both).skip(1).nth(1));
    let kept_others = others.iter().filter_map(kept);
    let pairs = values.iter().filter_map(kept).zip(kept_others);
    println!("{:?}", pairs.flat_map(both).skip(2).nth(0));
    let kept_others = others.iter().filter_map(kept);
    let pairs = values.iter().filter_map(kept).zip(kept_others);
    println!("{}", pairs.flat_map(both).skip(1).skip(1).sum::<i32>());
    let kept_others = others.iter().filter_map(kept);
    let pairs = values.iter().filter_map(kept).zip(kept_others);
    let mut held = pairs.flat_map(both).skip(1);
    println!("{:?} {:?}", held.next(), held.nth(1));
    println!("{:?}", held.by_ref().skip(1).next());
    println!("{:?}", held.next());
}

fn chained(values: &[i32], others: &[i32], count: usize) {
    let kept_others = others.iter().filter_map(kept);
    let pairs = values.iter().filter_map(kept).zip(kept_others);
    let more = pairs.flat_map(both).skip(1).chain(vec![9]);
    println!("{:?}", more.take(2).skip(1).next());
    let kept_others = others.iter().filter_map(kept);
    let pairs = values.iter().filter_map(kept).zip(kept_others);
    let more = pairs.flat_map(both).chain(vec![9, 10]);
    println!("{:?}", more.skip(2).take(count).last());
    let kept_others = others.iter().filter_map(kept);
    let pairs = values.iter().filter_map(kept).zip(kept_others);
    let more = vec![7].into_iter().chain(pairs.flat_map(both));
    println!("{:?}", more.chain(vec![9]).nth(0));
    let flat = values.iter().copied().chain(others.iter().flat_map(twice));
    println!("{}", flat.take(count).take(count).count());
    let every = vec![values.to_vec(), others.to_vec()];
    let pairs = every.iter().flatten().zip(others.iter().filter_map(kept));
    let first = pairs.flat_map(|(value, other)| vec![*value, other]);
    println!("{}", first.skip(1).sum::<i32>());
}

fn used_up(values: &[i32], others: &[i32], count: usize) {
    let mut held = values.iter().flat_map(twice).take(2);
    println!("{:?}", held.next());
    println!("{}", held.by_ref().take(count).count());
    println!("{}", held.by_ref().take(3).count());
    println!("{:?}", held.next());
    let mut held = values.iter().flat_map(twice).take(3);
    println!("{:?}", held.nth(1));
    println!("{:?}", held.by_ref().chain(others.to_vec()).nth(1));
    println!("{:?}", held.next());
    let inner = values
        .iter()
        .flat_map(|_| others.iter().flat_map(twice).take(2));
    println!("{:?}", inner.skip(2).nth(count + 1));
}

pub fn shown(values: &[i32], others: &[i32], count: usize) {
    skipped(values, others);
    chained(values, others, count);
    used_up(values, others, count);
}
