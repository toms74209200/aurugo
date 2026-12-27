fn seen<T: std::fmt::Debug>(name: &str, value: T) -> T {
    println!("{name} {value:?}");
    value
}

fn twice(value: &i32) -> Vec<i32> {
    println!("twice {value}");
    vec![*value, *value + 10]
}

fn is_palindrome(text: &str) -> bool {
    let mut characters = text.chars();
    while let (Some(first), Some(last)) = (characters.next(), characters.next_back()) {
        if first != last {
            return false;
        }
    }
    true
}

fn trimmed(text: &str) -> usize {
    let mut length = 0;
    let mut characters = text.char_indices();
    while let Some((index, character)) = characters.next_back() {
        if character != ' ' && character != '\n' {
            length = index + character.len_utf8();
            break;
        }
    }
    length
}

fn texts(text: &str) {
    println!("{} {}", is_palindrome(text), trimmed(text));
    println!("{:?}", text.chars().next_back());
    println!("{:?}", text.chars().nth_back(1));
    println!("{:?}", text.chars().rfind(|found| found.is_alphabetic()));
    println!("{:?}", text.char_indices().next_back());
    println!("{:?}", text.char_indices().rfind(|pair| pair.1 == 'b'));
    println!("{:?}", text.bytes().rposition(|byte| byte == b'b'));
    println!("{:?}", text.bytes().nth_back(2));
    println!("{:?}", text.lines().next_back());
    println!("{:?}", text.split(' ').next_back());
    println!("{:?}", text.split_whitespace().nth_back(1));
    let joined = text.chars().rfold(String::new(), |mut joined, character| {
        joined.push(character);
        joined
    });
    println!("{joined}");
    let mut parts = text.split(|character| seen("splits", character) == 'b');
    println!("{:?} {:?}", parts.next_back(), parts.next());
    println!("{:?}", parts.rfind(|part| !part.is_empty()));
    println!("{:?}", parts.collect::<Vec<_>>());
}

fn owned(names: Vec<String>) -> Option<String> {
    let mut names = names.into_iter();
    println!("{:?}", names.rposition(|name| name.is_empty()));
    let mut last = names.next_back()?;
    last.push('!');
    println!("{:?}", names.rfind(|name| name.len() > 1));
    println!("{:?}", names.nth_back(0));
    println!("{}", names.rfold(0, |sum, name| sum * 2 + name.len()));
    Some(last)
}

fn slices(values: &[i32], count: usize) {
    println!(
        "{:?} {:?}",
        values.iter().next_back(),
        values.iter().nth_back(count)
    );
    println!(
        "{:?}",
        values.iter().rfind(|value| seen("rfind", **value) % 2 == 0)
    );
    println!(
        "{:?}",
        values
            .iter()
            .rposition(|value| seen("rposition", *value) % 2 == 0)
    );
    println!(
        "{}",
        values
            .iter()
            .rfold(1, |sum, value| seen("rfold", sum * 3 + value))
    );
    let mut left = values.iter();
    println!("{:?}", left.rposition(|value| *value == 3));
    println!("{:?}", left.next_back());
    println!("{:?}", left.by_ref().rfind(|value| **value < 3));
    println!("{:?}", (&mut left).nth_back(count));
    let borrowed = &mut left;
    println!("{:?} {:?}", borrowed.next(), borrowed.next_back());
    println!("{:?}", borrowed.rposition(|value| *value > 0));
    let total = left.by_ref().rfold(0, |sum, value| sum * 2 + value);
    println!("{total} {:?} {:?}", left.next(), left.next_back());
    let mut into = Vec::new();
    let mut rest = values.iter().copied();
    into.push(rest.next_back().unwrap_or(1));
    into.extend(rest);
    let rposition_iter = into.iter().rposition(|value| *value > 2);
    println!(
        "{into:?} {rposition_iter:?} {:?}",
        into.iter().rposition(|value| *value < 2)
    );
    let mut backwards = values.iter().rev();
    println!("{:?} {:?}", backwards.next_back(), backwards.next());
    println!("{:?}", backwards.nth_back(0));
}

fn adapters(values: &[i32], others: &[i32], count: usize) {
    let mut mapped = values.iter().map(|value| seen("map", value * 2));
    println!("{:?} {:?}", mapped.next_back(), mapped.nth_back(count));
    println!("{:?}", mapped.rposition(|value| value > 2));
    let mut filtered = values.iter().filter(|value| seen("filter", **value) > 1);
    println!("{:?}", filtered.rfind(|value| **value % 2 != 0));
    println!("{:?} {:?}", filtered.next_back(), filtered.next());
    let numbered = values.iter().map(|value| seen("number", value)).enumerate();
    println!("{:?}", numbered.skip(count).rposition(|pair| pair.0 == 2));
    let mut numbered = values.iter().enumerate();
    println!("{:?} {:?}", numbered.nth_back(count), numbered.next());
    println!("{:?}", numbered.rfold(0, |sum, pair| sum * 2 + pair.0));
    let first = values.iter().map(|value| seen("first", value));
    let second = others.iter().map(|value| seen("second", value));
    println!("{:?}", first.zip(second).rposition(|pair| pair.0 == pair.1));
    let zipped = values.iter().inspect(|value| {
        seen("zip", **value);
    });
    let mut zipped = zipped.zip(others).skip(count);
    while let Some((value, other)) = zipped.next_back() {
        println!("{value} {other}");
    }
    let mut taken = values.iter().map(|value| seen("take", value)).take(3);
    println!("{:?}", taken.rfind(|value| **value < 3));
    println!("{:?}", values.iter().take(count).nth_back(1));
    let mut chained = values.iter().chain(others);
    println!("{:?} {:?}", chained.next_back(), chained.next());
    println!("{:?}", chained.rfind(|value| **value % 2 == 0));
    println!(
        "{}",
        chained.rfold(0, |sum, value| seen("chain", sum * 2 + value))
    );
    let mut flat = values.iter().flat_map(twice);
    println!("{:?} {:?}", flat.next(), flat.next_back());
    println!("{:?} {:?}", flat.nth_back(count), flat.next());
    println!("{:?}", flat.rfind(|value| *value < 13));
    println!("{}", flat.rfold(0, |sum, value| sum * 2 + value));
    let halved = values.iter().filter_map(|value| match value % 2 {
        0 => Some(value / 2),
        _ => None,
    });
    println!(
        "{:?}",
        halved.rfold(String::new(), |text, half| format!("{text}{half},"))
    );
}

pub fn in_order(values: &[i32], others: &[i32], order: &[bool]) {
    let mut numbered = values.iter().map(|value| seen("number", value)).enumerate();
    let first = values.iter().map(|value| seen("left", value));
    let mut zipped = first.zip(others);
    let mut skipped = others.iter().map(|value| seen("skip", value)).skip(1);
    let mut flat = values.iter().flat_map(twice);
    for front in order {
        if *front {
            println!("{:?} {:?}", numbered.next(), zipped.next());
            println!("{:?} {:?}", skipped.next(), flat.next());
        } else {
            println!("{:?} {:?}", numbered.next_back(), zipped.next_back());
            println!("{:?} {:?}", skipped.next_back(), flat.next_back());
        }
    }
    println!("{:?}", numbered.rposition(|pair| pair.0 == 1));
    println!("{:?}", numbered.rfind(|pair| pair.0 == 0));
    println!(
        "{:?}",
        zipped.rfold(0, |sum, pair| sum * 2 + pair.0 * pair.1)
    );
    println!("{:?}", skipped.nth_back(1));
    println!("{:?}", flat.rfind(|value| *value % 3 == 0));
}

pub fn shown(values: &[i32], others: &[i32], text: &str) {
    texts(text);
    println!(
        "{:?}",
        owned(text.split(' ').map(|part| part.to_string()).collect())
    );
    for count in 0..3 {
        slices(values, count);
        adapters(values, others, count);
    }
}
