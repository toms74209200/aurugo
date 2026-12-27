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
    loops(values, names, pairs, text);
    texts(text);
    for count in 0..3 {
        adapters(values, others, count);
    }
    println!("{:?}", branches(values, others, true));
    println!("{:?}", branches(values, others, false));
}
