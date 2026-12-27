struct ReversedIter {
    source: u8,
}

fn next_back(rev_iter: ReversedIter) -> u8 {
    rev_iter.source
}

fn twice(value: &i32) -> Vec<i32> {
    println!("twice {value}");
    vec![*value, *value + 10]
}

fn few(value: i32) -> Vec<i32> {
    println!("few {value}");
    match value {
        1 | 4 => vec![],
        2 => vec![value],
        _ => vec![value, 7, 8, 9],
    }
}

fn odd(value: &i32) -> bool {
    println!("odd {value}");
    value % 2 != 0
}

fn halved(value: i32) -> Option<i32> {
    println!("halved {value}");
    if value % 2 == 0 {
        Some(value / 2)
    } else {
        None
    }
}

fn loops(values: &[i32], names: Vec<String>, pairs: Vec<(i32, String)>, text: &str) {
    for value in values.iter().rev() {
        println!("{value}");
    }
    for &value in values.iter().rev() {
        if value == 3 {
            continue;
        }
        println!("{}", value + 1);
    }
    for mut value in values.iter().rev() {
        println!("{value}");
        value = &0;
        println!("{value}");
    }
    for _ in names.iter().rev() {
        println!("one");
    }
    for mut name in names.into_iter().rev() {
        name.push('!');
        println!("{name}");
    }
    for (number, name) in pairs.iter().rev() {
        println!("{number} {name}");
    }
    for (mut number, name) in pairs.into_iter().rev() {
        number += 1;
        println!("{number} {name}");
    }
    for character in text.chars().rev() {
        println!("{character}");
    }
    'lines: for line in text.lines().rev() {
        for word in line.split_whitespace().rev() {
            if word == "é" {
                continue 'lines;
            }
            println!("{word}");
        }
    }
    for (index, character) in text.char_indices().rev() {
        println!("{index} {character}");
    }
    for (index, value) in values.iter().rev().enumerate() {
        println!("{index} {value}");
    }
    for value in values.iter().rev().rev() {
        println!("{value}");
    }
    for value in values
        .iter()
        .copied()
        .inspect(|value| println!("seen {value}"))
        .rev()
    {
        println!("{value}");
    }
}

fn texts(text: &str) {
    println!("{:?}", text.chars().rev().collect::<Vec<_>>());
    println!("{:?}", text.char_indices().rev().collect::<Vec<_>>());
    println!("{:?}", text.bytes().rev().collect::<Vec<_>>());
    println!("{:?}", text.lines().rev().collect::<Vec<_>>());
    println!("{:?}", text.split_whitespace().rev().collect::<Vec<_>>());
    println!("{:?}", text.split('b').rev().collect::<Vec<_>>());
    let looked = |character: char| {
        println!("looks at {character:?}");
        character == 'b' || character == 'é'
    };
    println!("{:?}", text.split(looked).rev().collect::<Vec<_>>());
    let mut parts = text.split(looked);
    println!("{:?}", parts.next());
    println!("{:?}", parts.by_ref().rev().next());
    println!("{:?}", parts.next());
    println!("{:?}", parts.by_ref().rev().next());
    println!("{:?}", parts.collect::<Vec<_>>());
    let mut characters = text.char_indices();
    println!("{:?}", characters.next());
    println!("{:?}", characters.by_ref().rev().next());
    println!("{:?}", characters.next());
    println!("{:?}", characters.rev().collect::<Vec<_>>());
}

fn adapters(values: &[i32], others: &[i32], count: usize) {
    let changed = values.iter().map(|value| {
        println!("changes {value}");
        value * 2
    });
    println!("{:?}", changed.rev().collect::<Vec<_>>());
    println!(
        "{:?}",
        values.iter().cloned().rev().take(count).collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        values
            .iter()
            .filter(|value| odd(value))
            .rev()
            .skip(count)
            .last()
    );
    println!(
        "{:?}",
        values
            .iter()
            .copied()
            .filter_map(halved)
            .rev()
            .enumerate()
            .next()
    );
    let both = values.iter().chain(others).rev();
    println!("{:?}", both.zip(others.iter().rev()).collect::<Vec<_>>());
    println!("{:?}", values.iter().flat_map(twice).rev().nth(count));
    println!(
        "{:?}",
        values
            .iter()
            .copied()
            .flat_map(few)
            .rev()
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        values.iter().flat_map(|value| halved(*value)).rev().count()
    );
    println!(
        "{:?}",
        values
            .iter()
            .flat_map(|_| others.iter().rev())
            .rev()
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        values
            .iter()
            .rev()
            .skip_while(|value| odd(value))
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        values.iter().rev().take_while(|value| odd(value)).count()
    );
    println!(
        "{:?}",
        values.iter().rev().map_while(|value| halved(*value)).max()
    );
    println!("{:?}", values.iter().rev().position(|value| *value == 3));
    println!("{:?}", values.iter().rev().max_by_key(|value| *value % 2));
    println!(
        "{:?}",
        values.iter().rev().fold(0, |sum, value| sum * 3 + value)
    );
    println!("{:?}", values.iter().rev().any(odd));
    println!("{}", values.iter().rev().sum::<i32>());
}

fn numbered(values: &[i32], names: Vec<String>, text: &str) {
    for (index, value) in values.iter().enumerate().rev() {
        println!("{index} {value}");
    }
    for (mut place, name) in names.iter().enumerate().rev() {
        if place == 1 {
            continue;
        }
        place += 10;
        println!("{place} {name}");
    }
    for (index, _) in text.bytes().enumerate().rev() {
        println!("{index}");
    }
    for pair in values.iter().copied().enumerate().rev() {
        println!("{pair:?}");
    }
    for (index, mut name) in names.into_iter().enumerate().rev() {
        name.push('?');
        println!("{index} {name}");
    }
}

fn seen<T: std::fmt::Debug>(name: &str, value: T) -> T {
    println!("{name} {value:?}");
    value
}

fn counted(values: &[i32], others: &[i32], count: usize) {
    for (value, other) in values.iter().zip(others).rev() {
        println!("{value} {other}");
    }
    for value in values.iter().skip(count).rev() {
        println!("{value}");
    }
    for value in values.iter().take(count).rev() {
        println!("{value}");
    }
    let mapped = values.iter().map(|value| seen("map", value * 2));
    println!("{:?}", mapped.enumerate().rev().collect::<Vec<_>>());
    let first = values.iter().map(|value| seen("first", value));
    println!("{:?}", first.skip(count).rev().collect::<Vec<_>>());
    let first = values.iter().map(|value| seen("first", value));
    println!("{:?}", first.take(count).rev().collect::<Vec<_>>());
    let first = values.iter().map(|value| seen("first", value));
    let second = others.iter().map(|value| seen("second", value));
    println!("{:?}", first.zip(second).rev().collect::<Vec<_>>());
    let first = values.iter().inspect(|value| {
        seen("first", **value);
    });
    let second = others.iter().rev().map(|value| seen("second", value));
    let pairs = first.zip(second).enumerate().skip(count).take(2);
    for (index, (value, other)) in pairs.rev() {
        println!("{index} {value} {other}");
    }
    let first = values.iter().map(|value| seen("first", value));
    println!("{:?}", first.take(3).rev().nth(count));
    let first = values.iter().rev().map(|value| seen("first", value));
    println!("{:?}", first.take(3).rev().skip(1).last());
    let nested = values.iter().flat_map(|value| {
        let numbered = others.iter().map(|other| seen("inner", other)).enumerate();
        numbered.map(move |(index, other)| (value, index, other))
    });
    println!("{:?}", nested.rev().collect::<Vec<_>>());
    let chained = values.iter().take(count).chain(others.iter().skip(1));
    println!("{:?}", chained.rev().collect::<Vec<_>>());
    let paired = values
        .iter()
        .zip(others)
        .map(|(value, other)| value * other);
    println!("{:?}", paired.rev().max_by_key(|value| value % 3));
    let twice = values.iter().take(2).take(count).enumerate().rev();
    println!("{:?}", twice.collect::<Vec<_>>());
    println!("{}", values.iter().take(1).take(3).rev().count());
    let position = values.iter().enumerate().rev().find(|pair| *pair.1 == 3);
    println!("{position:?}");
}

fn counted_from_both_ends(values: &[i32], others: &[i32], order: &[bool]) {
    let mapped = values.iter().map(|value| seen("numbered", value));
    let mut numbered = mapped.enumerate();
    let inspected = values.iter().inspect(|value| {
        seen("skipped", **value);
    });
    let mut skipped = inspected.skip(1);
    let mapped = others.iter().map(|value| seen("taken", value));
    let mut taken = mapped.take(3);
    let first = values.iter().rev().inspect(|value| {
        seen("left", **value);
    });
    let second = others.iter().map(|value| seen("right", value));
    let mut trimmed = first.zip(second);
    let mut paired = values.iter().zip(others).skip(1).take(2);
    let seen_values = values.iter().map(|value| seen("beside", value));
    let beside = seen_values.inspect(|_| {}).zip(std::env::args());
    let mut arguments = beside.flat_map(|(value, _)| vec![*value, 1]);
    for front in order {
        if *front {
            println!("{:?} {:?}", numbered.next(), skipped.next());
            println!("{:?}", arguments.next());
            println!(
                "{:?} {:?} {:?}",
                taken.next(),
                trimmed.next(),
                paired.next()
            );
        } else {
            let last = numbered.by_ref().rev().next();
            println!("{last:?} {:?}", skipped.by_ref().rev().next());
            println!("{:?}", arguments.by_ref().rev().next());
            let last = taken.by_ref().rev().next();
            let trimmed = trimmed.by_ref().rev().next();
            println!("{last:?} {trimmed:?} {:?}", (&mut paired).rev().next());
        }
    }
    println!("{:?}", numbered.rev().collect::<Vec<_>>());
    println!("{:?}", skipped.collect::<Vec<_>>());
    println!("{:?}", taken.rev().collect::<Vec<_>>());
    println!("{:?}", trimmed.rev().collect::<Vec<_>>());
    println!("{:?}", paired.rev().collect::<Vec<_>>());
}

fn taken_by_branch(values: &[i32], others: &[i32], other: bool) -> Vec<i32> {
    let either = if other {
        others.iter().take(1).skip(2)
    } else {
        values.iter().take(3).skip(1)
    };
    either.rev().skip(1).copied().collect()
}

pub fn both_ends(values: &[i32], others: &[i32], order: &[bool]) {
    let mut flat = values.iter().copied().flat_map(few);
    let mut chained = values.iter().filter(|value| odd(value)).chain(others);
    let mut nested = values
        .iter()
        .flat_map(|_| others.iter().copied().flat_map(few))
        .rev();
    for front in order {
        if *front {
            println!("{:?} {:?} {:?}", flat.next(), chained.next(), nested.next());
        } else {
            let flat = flat.by_ref().rev().next();
            let chained = (&mut chained).rev().next();
            println!("{flat:?} {chained:?} {:?}", nested.by_ref().rev().next());
        }
    }
    println!("{:?}", flat.collect::<Vec<_>>());
    println!("{:?}", chained.rev().collect::<Vec<_>>());
    println!("{:?}", nested.collect::<Vec<_>>());
    counted_from_both_ends(values, others, order);
}

fn branches(values: &[i32], others: &[i32], other: bool) -> Vec<i32> {
    let either = if other {
        others.iter().flat_map(twice)
    } else {
        values.iter().flat_map(twice)
    };
    let mut reversed = match values.first() {
        Some(1) => values.iter().rev(),
        _ => others.iter().rev(),
    };
    println!("{:?}", reversed.next());
    if other {
        reversed = values.iter().rev();
    }
    println!("{:?}", reversed.rev().collect::<Vec<_>>());
    either.rev().collect()
}

pub fn shown(values: &[i32], others: &[i32], text: &str) {
    let slices = next_back(ReversedIter { source: 3 });
    println!("{slices}");
    let names: Vec<_> = text.split(' ').map(|name| name.to_string()).collect();
    let pairs = values.iter().copied().zip(names.clone()).collect();
    numbered(values, names.clone(), text);
    loops(values, names, pairs, text);
    texts(text);
    for count in 0..3 {
        adapters(values, others, count);
        counted(values, others, count);
    }
    println!("{:?}", branches(values, others, true));
    println!("{:?}", branches(values, others, false));
    println!("{:?}", taken_by_branch(values, others, true));
    println!("{:?}", taken_by_branch(values, others, false));
}
