fn heard(value: &i32) -> i32 {
    println!("heard {value}");
    value * 10
}

fn width(value: usize) -> usize {
    println!("width {value}");
    value
}

pub fn forwards(values: &[i32], step: usize) {
    for value in values.iter().map(heard).step_by(step) {
        println!("gives {value}");
    }
    println!(
        "{:?}",
        values.iter().step_by(step).map(heard).collect::<Vec<_>>()
    );
    println!("{}", values.iter().map(heard).step_by(step).sum::<i32>());
    println!(
        "{:?}",
        values.iter().map(heard).step_by(step).take(2).last()
    );
    let odd = values.iter().filter(|value| heard(value) % 20 != 0);
    println!("{:?}", odd.step_by(step).collect::<Vec<_>>());
    let twice = values.iter().flat_map(|value| vec![heard(value), 1]);
    println!("{:?}", twice.step_by(step).enumerate().collect::<Vec<_>>());
    let pairs = values.iter().step_by(step).zip(values);
    println!("{:?}", pairs.collect::<Vec<_>>());
}

pub fn one_by_one(values: &[i32], step: usize) {
    let mut held = values.iter().map(heard).step_by(step);
    println!("{:?}", held.next());
    println!("{:?}", held.nth(1));
    println!("{:?}", held.next());
    let mut lent = values.iter().map(heard);
    println!("{:?}", lent.by_ref().step_by(step).take(2).last());
    println!("{:?}", lent.next());
}

pub fn from_the_end(values: &[i32], step: usize) {
    for value in values.iter().map(heard).step_by(step).rev() {
        println!("gives {value}");
    }
    for value in values.iter().map(heard).rev().step_by(step) {
        println!("gives {value}");
    }
    let mut held = values.iter().map(heard).step_by(step);
    println!("{:?}", held.next());
    println!("{:?}", held.next_back());
    println!("{:?} {:?}", held.next_back(), held.next());
}

pub fn bytes(start: u8, end: u8, step: usize) {
    println!("{:?}", (start..end).step_by(step).collect::<Vec<_>>());
    println!("{:?}", (start..=end).step_by(step).collect::<Vec<_>>());
    println!("{:?}", (start..end).step_by(step).rev().collect::<Vec<_>>());
    println!(
        "{:?}",
        (start..=end).rev().step_by(step).collect::<Vec<_>>()
    );
    let mut held = (start..=end).step_by(step);
    println!("{:?} {:?}", held.next(), held.next_back());
    let whole = start..end;
    println!("{:?}", whole.step_by(step).count());
    for number in (start..end).step_by(100) {
        println!("{number}");
    }
    for number in (start..=end).step_by(100) {
        println!("{number}");
    }
    for number in (start..=end).step_by(300) {
        println!("{number}");
    }
    for number in (0u8..=255).step_by(100) {
        println!("{number}");
    }
    for number in (0u8..200).step_by(50) {
        println!("{number}");
    }
}

pub fn signed(start: i8, end: i8, step: usize) {
    println!("{:?}", (start..=end).step_by(step).collect::<Vec<_>>());
    for number in (start..end).step_by(step) {
        println!("{number}");
    }
    for number in (start..=end).step_by(100) {
        println!("{number}");
    }
    for number in (0..end).step_by(60) {
        println!("{number}");
    }
    for number in (start..20).step_by(60) {
        println!("{number}");
    }
}

pub fn far(start: i64, end: i64, step: usize) {
    let numbers = (start..end).step_by(step).take(5);
    println!("{:?}", numbers.collect::<Vec<_>>());
    let numbers = (start..=end).step_by(step).take(5);
    println!("{:?}", numbers.collect::<Vec<_>>());
    let mut turns = 0;
    for number in (start..=end).step_by(4_000_000_000) {
        println!("{number}");
        turns += 1;
        if turns == 5 {
            break;
        }
    }
    for number in (0..end).step_by(4_000_000_000) {
        println!("{number}");
        turns += 1;
        if turns > 9 {
            break;
        }
    }
    println!("{:?}", (start..).step_by(step).take(3).collect::<Vec<_>>());
}

pub fn far_unsigned(start: u64, end: u64, step: usize) {
    let numbers = (start..end).step_by(step).take(5);
    println!("{:?}", numbers.collect::<Vec<_>>());
    let numbers = (start..=end).step_by(step).take(5);
    println!("{:?}", numbers.collect::<Vec<_>>());
    let mut turns = 0;
    for number in (start..end).step_by(4_000_000_000) {
        println!("{number}");
        turns += 1;
        if turns == 5 {
            break;
        }
    }
    for number in (start..=end).step_by(4_000_000_000) {
        println!("{number}");
        turns += 1;
        if turns > 9 {
            break;
        }
    }
    println!("{:?}", (start..).step_by(step).take(3).collect::<Vec<_>>());
}

pub fn places(mut end: usize, step: usize) {
    for place in (0..end).step_by(step) {
        end += 1;
        println!("{place} {end}");
    }
    for place in (width(1)..=width(end)).step_by(width(step)) {
        println!("{place}");
    }
    for mut place in (0..end).step_by(2) {
        place *= 3;
        println!("{place}");
    }
    for place in (usize::MAX - end..=usize::MAX).step_by(step) {
        println!("{}", usize::MAX - place);
    }
    'outer: for place in (0..end).step_by(3) {
        for inner in (place..end).step_by(step) {
            if inner == 4 {
                continue 'outer;
            }
            println!("{place} {inner}");
        }
    }
}

pub fn elements(values: &[i32]) {
    for place in (0..values.len()).step_by(2) {
        println!("{}", values[place]);
    }
}

pub fn without_an_end(start: u8, step: usize, count: usize) {
    for number in (start..).step_by(step).take(count) {
        println!("{number}");
    }
}

pub fn characters(end: char, step: usize) {
    for letter in ('\u{d7fd}'..=end).step_by(step) {
        println!("{}", letter as u32);
    }
}

pub fn never_asked(values: &[i32], step: usize) {
    let held = values.iter().map(heard).step_by(step);
    println!("not asked");
    println!("{}", held.count());
}
