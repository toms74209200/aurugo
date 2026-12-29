fn taken(mut next: impl FnMut() -> usize) -> usize {
    next() * 10 + next()
}
fn first_of(mut next: impl FnMut() -> usize) -> Option<usize> {
    Some(next())
}

fn in_one_branch_of_two(first: bool) -> usize {
    let mut count = 1;
    let next = move || {
        count += 1;
        count
    };
    if first {
        taken(next)
    } else {
        taken(next) + 100
    }
}
fn in_one_arm(arm: u8) -> usize {
    let mut count = 1;
    let mut next = move || {
        count += 1;
        count
    };
    match arm {
        0 => taken(next),
        1 => next() + next(),
        2 if first_of(next) == Some(2) => 1,
        _ => 0,
    }
}
fn before_a_return(early: Option<usize>) -> usize {
    let mut count = 1;
    let mut next = move || {
        count += 1;
        count
    };
    let Some(more) = early else {
        return taken(next);
    };
    if more == 0 {
        return taken(next) + 1;
    }
    next() + more + next()
}
fn before_the_end_of_a_loop(until: usize) -> usize {
    let mut count = 1;
    let mut next = move || {
        count += 1;
        count
    };
    loop {
        if next() > until {
            break taken(next);
        }
    }
}
fn before_the_end_of_an_outer_loop(until: usize) -> usize {
    let mut count = 1;
    let mut next = move || {
        count += 1;
        count
    };
    let mut total = 0;
    'outer: for a in 0..9 {
        while a > 0 {
            if next() > until {
                total += taken(next);
                break 'outer;
            }
            total += 1;
            continue 'outer;
        }
    }
    total
}
fn given_back_by_an_assignment() -> usize {
    let mut count = 1;
    let mut next = move || {
        count += 1;
        count
    };
    let mut total = 0;
    for _ in 0..3 {
        let mut other = next;
        total = total * 10 + other();
        next = other;
    }
    total * 10 + next()
}
fn new_in_each_round() -> usize {
    let mut total = 0;
    for a in 0..3 {
        let mut count = a;
        let next = move || {
            count += 1;
            count
        };
        let mut other = next;
        total += other() * other();
    }
    total
}
fn moved_into_a_closure(mut values: Vec<usize>) -> usize {
    let next = move || {
        values.push(1);
        values.len()
    };
    let once = || taken(next);
    once()
}
fn behind_a_reference() -> usize {
    let mut count = 1;
    let next = move || {
        count += 1;
        count
    };
    let borrowed = &next;
    let mut other = *borrowed;
    other() * 10 + other()
}
fn in_the_index_after_the_value() -> Vec<usize> {
    let mut count = 1;
    let mut next = move || {
        count += 1;
        count
    };
    let mut values = vec![0; 40];
    values[taken(next)] = next();
    values
}
fn in_the_index_after_the_added_value() -> Vec<usize> {
    let mut count = 1;
    let mut next = move || {
        count += 1;
        count
    };
    let mut values = vec![5; 40];
    values[taken(next)] += next();
    values
}
fn given_back_after_an_early_end(values: &[usize]) -> usize {
    let mut count = 0;
    let mut next = move || {
        count += 1;
        count
    };
    let mut added = |value: Option<&usize>| -> Option<usize> {
        let value = value?;
        let mut other = next;
        let sum = other() + value;
        next = other;
        Some(sum)
    };
    let first = added(values.first()).unwrap_or(0);
    let missing = added(values.get(9)).unwrap_or(0);
    let last = added(values.last()).unwrap_or(0);
    (first * 100 + missing) * 10 + last
}

pub fn run() {
    println!("{}", given_back_after_an_early_end(&vec![4, 5]));
    println!(
        "{} {}",
        in_one_branch_of_two(true),
        in_one_branch_of_two(false)
    );
    for arm in 0..4 {
        println!("{}", in_one_arm(arm));
    }
    for early in vec![None, Some(0), Some(7)] {
        println!("{}", before_a_return(early));
    }
    println!("{}", before_the_end_of_a_loop(4));
    println!("{}", before_the_end_of_an_outer_loop(4));
    println!("{}", given_back_by_an_assignment());
    println!("{}", new_in_each_round());
    println!("{}", moved_into_a_closure(vec![4, 5]));
    println!("{}", behind_a_reference());
    println!("{:?}", in_the_index_after_the_value());
    println!("{:?}", in_the_index_after_the_added_value());
}
