const LARGEST: u8 = u8::MAX;

fn seen<T: std::fmt::Debug>(name: &str, value: T) -> T {
    println!("{name} {value:?}");
    value
}

pub fn small(a: u8, b: u8) {
    println!("small {a} {b}");
    println!("{:?}", (a..b).take(4).collect::<Vec<_>>());
    println!("{:?}", (a..=b).take(4).collect::<Vec<_>>());
    println!("{:?}", (a..b).rev().take(4).collect::<Vec<_>>());
    println!("{:?}", (a..=b).rev().take(4).collect::<Vec<_>>());
    println!("{} {}", (a..b).count(), (a..=b).count());
    println!("{:?} {:?}", (a..b).last(), (a..=b).last());
    println!("{:?} {:?}", (a..b).min(), (a..=b).max());
    println!("{:?} {:?}", (a..b).nth(2), (a..=b).nth(2));
    println!("{:?} {:?}", (a..b).nth_back(2), (a..=b).nth_back(2));
    println!("{:?}", (a..b).enumerate().rev().next());
    println!("{:?}", (a..=b).enumerate().rev().next());
    println!("{:?}", (a..b).skip(3).rev().next());
    println!("{:?}", (a..=b).skip(3).rev().next());
    println!("{:?}", (a..b).take(3).rev().next());
    println!("{:?}", (a..=b).take(3).rev().next());
    println!("{:?}", (a..b).rposition(|value| value % 7 == 3));
    println!("{:?}", (a..=b).rposition(|value| value % 7 == 3));
    println!("{:?}", (a..=b).zip(a..b).rev().next());
    println!("{:?}", (a..b).zip(a..=LARGEST).last());
    println!("{}", (a..=b).map(|value| value as u32).sum::<u32>());
}

pub fn signed(a: i8, b: i8) {
    println!("signed {a} {b}");
    println!("{} {}", (a..b).count(), (a..=b).count());
    println!("{:?} {:?}", (a..b).next(), (a..=b).next());
    println!("{:?} {:?}", (a..b).next_back(), (a..=b).next_back());
    println!("{:?}", (a..b).enumerate().rev().next());
    println!("{:?}", (a..=b).enumerate().rev().next());
    println!("{:?}", (a..=b).skip(3).rev().last());
    println!("{}", (a..=b).map(|value| value as i32).sum::<i32>());
}

pub fn large(a: u64, b: i64, values: &[i32]) {
    println!("large {a} {b}");
    println!("{:?}", (a..u64::MAX).take(3).collect::<Vec<_>>());
    println!("{:?}", (a..=u64::MAX).take(3).collect::<Vec<_>>());
    println!("{:?}", (a..=u64::MAX).rev().take(3).collect::<Vec<_>>());
    println!("{:?}", (0..=a).rev().take(3).collect::<Vec<_>>());
    println!("{:?}", (i64::MIN..b).take(3).collect::<Vec<_>>());
    println!("{:?}", (i64::MIN..=b).rev().take(3).collect::<Vec<_>>());
    println!("{:?}", (b..=i64::MAX).rev().take(3).collect::<Vec<_>>());
    for pair in values.iter().zip(0..u64::MAX) {
        println!("{pair:?}");
    }
    let left = values.iter().map(|value| seen("left", *value));
    for pair in left.zip(u64::MAX - 2..u64::MAX) {
        println!("{pair:?}");
    }
    for pair in values.iter().zip(i64::MIN..i64::MAX) {
        println!("{pair:?}");
    }
    for pair in values.iter().zip(0..=u64::MAX) {
        println!("{pair:?}");
    }
    for pair in values.iter().zip(isize::MIN..isize::MIN + 9).rev() {
        println!("{pair:?}");
    }
}

pub fn characters(a: char, b: char) {
    println!("characters {} {}", a as u32, b as u32);
    let numbers = |character| character as u32;
    println!("{:?}", (a..b).take(4).map(numbers).collect::<Vec<_>>());
    println!("{:?}", (a..=b).take(4).map(numbers).collect::<Vec<_>>());
    println!("{:?}", (a..b).rev().take(4).map(numbers).last());
    println!("{:?}", (a..=b).rev().take(4).map(numbers).last());
    println!("{} {}", (a..b).count(), (a..=b).count());
    println!("{:?}", (a..=char::MAX).next_back().map(numbers));
    println!("{:?}", ('\u{0}'..b).nth(0xd800).map(numbers));
    println!(
        "{:?}",
        ('\u{d7fe}'..='\u{e001}').map(numbers).collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        ('a'..='e')
            .filter(|letter| *letter != 'c')
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        (b'a'..=b'e')
            .map(|byte| byte as char)
            .rev()
            .collect::<Vec<_>>()
    );
    println!("{:?}", "xyz".chars().zip('a'..='b').last());
}

pub fn both_ends(a: u8, b: u8, order: &[bool]) {
    let mut excluded = (a..b).into_iter();
    let mut included = (a..=b).map(|value| seen("included", value));
    let mut letters = ('\u{d7fe}'..='\u{e001}').into_iter();
    for front in order {
        if *front {
            println!("{:?} {:?}", excluded.next(), included.next());
            println!("{:?}", letters.next().map(|letter| letter as u32));
        } else {
            println!("{:?} {:?}", excluded.next_back(), included.next_back());
            println!("{:?}", letters.next_back().map(|letter| letter as u32));
        }
    }
    println!("{:?} {:?}", excluded.next(), included.next());
}

pub fn zips(values: &[i32], a: i32, b: i32) {
    println!("zips {a} {b}");
    for (value, number) in values.iter().map(|value| seen("left", *value)).zip(a..b) {
        println!("{value} {number}");
    }
    let left = values.iter().map(|value| seen("left", *value));
    println!("{}", left.zip(a..b).count());
    let left = values.iter().map(|value| seen("left", *value));
    println!("{:?}", left.zip((a..b).skip(1)).last());
    let left = values.iter().map(|value| seen("left", *value));
    println!(
        "{:?}",
        left.zip((a..b).map(|number| seen("right", number))).count()
    );
    let left = (a..b).map(|number| seen("number", number));
    println!("{:?}", left.zip(values).any(|pair| *pair.1 > 3));
    for (number, value) in (a..=b).zip(values.iter().map(|value| seen("right", *value))) {
        println!("{number} {value}");
    }
    let right = values.iter().map(|value| seen("right", *value));
    println!("{:?}", (a..=b).zip(right).collect::<Vec<_>>());
    let right = (a..=b).map(|number| seen("number", number));
    println!("{:?}", values.iter().zip(right).last());
    let right = ('a'..='c').map(|letter| seen("letter", letter));
    println!("{}", values.iter().zip(right).count());
}

pub fn bounds(values: &mut Vec<u8>, mut a: u8) {
    println!("bounds {a}");
    let numbers = (seen("start", a)..seen("end", a + 3)).map(|value| seen("item", value));
    println!("before");
    println!("{}", numbers.count());
    for pair in (seen("first", 1)..seen("second", 3)).zip(seen("third", a)..=seen("fourth", 9)) {
        println!("{pair:?}");
    }
    let numbers = (a..={
        a += 2;
        a
    })
        .map(|value| value + a);
    println!("{:?}", numbers.collect::<Vec<_>>());
    let lengths = (values.len()..{
        values.push(a);
        values.len() + 1
    })
        .rev();
    println!("{:?}", lengths.collect::<Vec<_>>());
}

pub fn literals(count: u64, is_short: bool) {
    println!("literals {count} {is_short}");
    let numbers = (0..5).map(|value| value * 2);
    let total: u64 = numbers.sum();
    println!("{total}");
    println!("{:?}", (0..3).map(|value| value - 1).collect::<Vec<_>>());
    println!("{:?}", (-3..=-1).rev().collect::<Vec<i64>>());
    println!("{:?}", (1 + 1..2 * 3).map(|value| value as u8).max());
    let numbers = if is_short {
        (0..3).rev()
    } else {
        (0..count).rev()
    };
    println!("{:?}", numbers.collect::<Vec<_>>());
    let numbers = if is_short {
        (0..count).rev()
    } else {
        (0..3).rev()
    };
    println!("{:?}", numbers.collect::<Vec<_>>());
    let numbers = if is_short {
        (0..=count).skip(1)
    } else {
        (0..=2).skip(1)
    };
    println!("{:?}", numbers.last());
    println!("{:?}", (0..LARGEST).rev().next());
}

pub fn uses(values: &[i32], count: usize) -> Vec<(usize, usize)> {
    println!("uses {count}");
    let mut all = Vec::new();
    all.extend(0..count);
    all.extend((0..=count).rev());
    all.extend((1..4).map(|value| value * count));
    println!("{all:?}");
    let chained = values.iter().copied().chain(0..3).chain(-2..=0);
    println!("{:?}", chained.rev().collect::<Vec<_>>());
    let is_sorted = (1..values.len()).all(|index| values[index - 1] <= values[index]);
    println!("{is_sorted}");
    println!(
        "{:?}",
        (0..values.len()).rev().find(|index| values[*index] == 3)
    );
    for index in (0..count).filter(|index| index % 2 == 0) {
        println!("{index}");
    }
    for (index, value) in (5..8).enumerate() {
        println!("{index} {value}");
    }
    for index in (0..count).into_iter() {
        println!("{index}");
    }
    let mut index = (0..9).inspect(|value| println!("asked {value}"));
    println!("{}", index.by_ref().take(count).count());
    println!("{:?}", index.next());
    println!(
        "{:?}",
        (0..count).fold(1, |product, value| product * (value + 1))
    );
    (0..count).for_each(|value| println!("{value}"));
    (0..count)
        .flat_map(|row| (row..=count).map(move |column| (row, column)))
        .collect()
}
