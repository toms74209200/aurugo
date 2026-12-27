fn twice(value: &i32) -> Vec<i32> {
    println!("twice {value}");
    vec![*value, *value + 1]
}

fn halved(value: &i32) -> i32 {
    println!("halved {value}");
    value / 2
}

fn odd(value: i32) -> bool {
    println!("odd {value}");
    value % 2 != 0
}

fn both(pair: (i32, char)) -> Vec<i32> {
    println!("both {} {}", pair.0, pair.1);
    vec![pair.0, 0]
}

fn branches(values: &[i32], others: &[i32], other: bool, count: usize) -> usize {
    let plain = if other { others.iter() } else { values.iter() };
    let skipped = if other {
        others.iter().skip(1)
    } else {
        values.iter().skip(2)
    };
    let changed = if other {
        others.iter().map(halved).skip(1)
    } else {
        values.iter().map(halved).skip(count)
    };
    let taken = if other {
        others.iter().flat_map(twice).take(2)
    } else {
        values.iter().flat_map(twice).take(3)
    };
    println!("{:?}", skipped.zip(plain).collect::<Vec<_>>());
    println!("{:?}", changed.collect::<Vec<_>>());
    taken.take(count).count()
}

fn without_values(values: &[i32], count: usize) -> Option<i32> {
    let mut taken = match values.first() {
        Some(1) => values.iter().flat_map(twice).take(0),
        Some(2) => values.iter().flat_map(twice).take(1),
        _ => values.iter().flat_map(twice).take(count),
    };
    println!("{:?}", taken.nth(1));
    taken.take(2).last()
}

fn tried(values: &[i32], others: &[i32], count: usize) -> Vec<i32> {
    let mut left = count;
    let found = loop {
        if left == 0 {
            break values.iter().map(halved).take(2);
        }
        left -= 1;
        if left == 1 {
            break others.iter().map(halved).take(count);
        }
    };
    found.filter(|value| odd(*value)).collect()
}

fn set_later(values: &[i32], text: &str, count: usize) -> Option<i32> {
    let pairs;
    if let Some(1) = values.first() {
        pairs = values.iter().map(halved).zip(text.chars()).skip(0);
    } else {
        pairs = values.iter().map(halved).zip(text.chars()).skip(count);
    }
    pairs.flat_map(both).max()
}

fn replaced_in_a_loop(values: &[i32], others: &[i32], count: usize) -> Vec<i32> {
    let mut iter = values.iter().flat_map(twice).take(3);
    let mut found = Vec::new();
    for turn in 0..5 {
        match iter.next() {
            Some(value) => found.push(value),
            None => iter = others.iter().flat_map(twice).take(count),
        }
        println!("turn {turn}");
    }
    found
}

fn each_replaced(values: &[i32], others: &[i32]) -> Vec<usize> {
    let mut later = values.iter().flat_map(twice).take(2);
    let mut counts = Vec::new();
    for turn in 1..4 {
        let iter = later;
        later = others.iter().flat_map(twice).take(3);
        counts.push(iter.take(turn).count());
    }
    counts
}

fn asked_before(values: &[i32], others: &[i32], count: usize) -> Vec<i32> {
    let mut iter = values.iter().flat_map(twice).take(1).chain(vec![7, 8]);
    println!("{:?}", iter.nth(1));
    let left = if count > 1 {
        iter
    } else {
        others.iter().flat_map(twice).take(count).chain(vec![9])
    };
    left.collect()
}

fn returned(values: &[i32], others: &[i32], count: usize) -> i32 {
    let inside = values.iter().flat_map(|value| {
        if odd(*value) {
            return others.iter().map(halved).take(2);
        }
        others.iter().map(halved).take(count)
    });
    inside.take(4).sum()
}

fn through_a_reference(values: &[i32], others: &[i32], count: usize) -> Vec<i32> {
    let mut iter = values.iter().flat_map(twice).skip(1);
    let place = &mut iter;
    println!("{:?}", place.next());
    if count > 1 {
        *place = others.iter().flat_map(twice).skip(count);
    }
    iter.collect()
}

pub fn shown(values: &[i32], others: &[i32], count: usize) {
    println!("{values:?} {others:?} {count}");
    println!("{}", branches(values, others, true, count));
    println!("{}", branches(values, others, false, count));
    println!("{:?}", without_values(values, count));
    println!("{:?}", tried(values, others, count));
    println!("{:?}", set_later(values, "ab", count));
    println!("{:?}", replaced_in_a_loop(values, others, count));
    println!("{:?}", each_replaced(values, others));
    println!("{:?}", asked_before(values, others, count));
    println!("{}", returned(values, others, count));
    println!("{:?}", through_a_reference(values, others, count));
}
