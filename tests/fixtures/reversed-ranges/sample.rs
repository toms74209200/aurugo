pub struct Limits {
    pub first: u8,
    pub last: u8,
}

fn bound<T>(name: &str, value: T) -> T {
    print!(" {name}");
    value
}

fn small(value: u8) -> u8 {
    if value > 200 {
        panic!("too large");
    }
    print!(" {value}");
    value
}

pub fn bytes(a: u8, b: u8) {
    let mut turns = 0;
    for i in (a..b).rev() {
        turns += 1;
        print!(" {i}");
        if turns == 4 {
            break;
        }
    }
    println!();
    for i in (a..=b).rev() {
        turns += 1;
        print!(" {i}");
        if turns >= 8 {
            break;
        }
    }
    println!();
}

pub fn signed_bytes(a: i8, b: i8) {
    let mut turns = 0;
    for i in (a..b).rev() {
        turns += 1;
        print!(" {i}");
        if turns == 4 {
            break;
        }
    }
    println!();
    for i in (a..=b).rev() {
        turns += 1;
        print!(" {i}");
        if turns >= 8 {
            break;
        }
    }
    println!();
}

pub fn numbers(a: u64, b: u64) {
    let mut turns = 0;
    for i in (a..b).rev() {
        turns += 1;
        print!(" {i}");
        if turns == 4 {
            break;
        }
    }
    println!();
    for i in (a..=b).rev() {
        turns += 1;
        print!(" {i}");
        if turns >= 8 {
            break;
        }
    }
    println!();
}

pub fn signed_numbers(a: i64, b: i64) {
    let mut turns = 0;
    for i in (a..b).rev() {
        turns += 1;
        print!(" {i}");
        if turns == 4 {
            break;
        }
    }
    println!();
    for i in (a..=b).rev() {
        turns += 1;
        print!(" {i}");
        if turns >= 8 {
            break;
        }
    }
    println!();
}

pub fn sizes(a: usize, b: usize) {
    let mut turns = 0;
    for i in (a..b).rev() {
        turns += 1;
        print!(" {i}");
        if turns == 4 {
            break;
        }
    }
    println!();
    for i in (a..=b).rev() {
        turns += 1;
        print!(" {i}");
        if turns >= 8 {
            break;
        }
    }
    println!();
}

pub fn signed_sizes(a: isize, b: isize) {
    let mut turns = 0;
    for i in (a..b).rev() {
        turns += 1;
        print!(" {i}");
        if turns == 4 {
            break;
        }
    }
    println!();
    for i in (a..=b).rev() {
        turns += 1;
        print!(" {i}");
        if turns >= 8 {
            break;
        }
    }
    println!();
}

pub fn characters(a: char, b: char) {
    let mut turns = 0;
    for c in (a..b).rev() {
        turns += 1;
        print!(" {}", c as u32);
        if turns == 4 {
            break;
        }
    }
    println!();
    for c in (a..=b).rev() {
        turns += 1;
        print!(" {}", c as u32);
        if turns >= 8 {
            break;
        }
    }
    println!();
}

pub fn literals() {
    let mut count = 0;
    let mut last = 1;
    for i in (0..=255u8).rev() {
        count += 1;
        last = i;
    }
    println!("{count} {last}");
    for i in (1..=255u8).rev() {
        count += 1;
        last = i;
    }
    println!("{count} {last}");
    for i in (-128..=127i8).rev() {
        count += 1;
        last = i as u8;
    }
    println!("{count} {last}");
    for i in (-127..=-125i8).rev() {
        print!(" {i}");
    }
    for i in (-2..2).rev() {
        print!(" {i}");
    }
    for i in (-1..=1).rev() {
        print!(" {i}");
    }
    for i in (3..3).rev() {
        print!(" {i}");
    }
    for i in (3..=3).rev() {
        print!(" {i}");
    }
    for c in ('\u{d7fe}'..='\u{e001}').rev() {
        print!(" {}", c as u32);
    }
    for c in ('\0'..='\u{1}').rev() {
        print!(" {}", c as u32);
    }
    println!();
}

pub fn names_of_the_smallest_and_the_largest() {
    let mut count = 0u32;
    for i in (u8::MIN..=u8::MAX).rev() {
        count += i as u32;
    }
    for i in (i8::MIN..i8::MIN).rev() {
        count += i as u32;
    }
    for i in (i64::MIN..=i64::MIN).rev() {
        print!(" {i}");
    }
    for i in (u64::MAX..=u64::MAX).rev() {
        print!(" {i}");
    }
    println!(" {count}");
}

pub fn in_parentheses(a: u8) {
    for i in (0..a) {
        print!(" {i}");
    }
    for i in ((a..=a + 1)) {
        print!(" {i}");
    }
    for i in ( 0
        .. a ).rev() {
        print!(" {i}");
    }
    for i in ((a..={ a + 1 }).rev()) {
        print!(" {i}");
    }
    println!();
}

pub fn jumps(a: u8) {
    'rows: for i in (0..a).rev() {
        for j in (0..=i).rev() {
            if j == 1 {
                continue 'rows;
            }
            if j % 2 == 0 {
                continue;
            }
            if i == 3 {
                break 'rows;
            }
            if j == 9 {
                break;
            }
            print!(" {i}.{j}");
        }
        print!(" row");
    }
    println!();
}

pub fn assigned_variable(a: u8) {
    for mut i in (0..a).rev() {
        i /= 2;
        if i == 1 {
            continue;
        }
        print!(" {i}");
    }
    for mut i in (0..=a).rev() {
        print!(" {i}");
        i = 7;
        print!(" {i}");
    }
    for mut i in (1..=a).rev() {
        i += 1;
        print!(" {i}");
    }
    for mut c in ('\u{d7fe}'..'\u{e002}').rev() {
        print!(" {}", c as u32);
        c = 'a';
        print!(" {c}");
    }
    println!();
}

pub fn without_variable(a: u8) -> u8 {
    let mut count = 0;
    for _ in (0..a).rev() {
        count += 1;
    }
    for _ in (0..=a).rev() {
        count += 10;
    }
    count
}

pub fn kept_by_closures(a: u32) {
    for i in (0..a).rev() {
        let twice = || i * 2;
        let next = move |by: u32| i + by;
        print!(" {} {}", twice(), next(1));
    }
    for mut i in (0..=a).rev() {
        let mut add = |by: u32| {
            i += by;
            i
        };
        add(2);
        print!(" {}", add(3));
        print!(" {i}");
    }
    println!();
}

pub fn order_of_bounds(a: u8, b: u8) {
    for i in (small(a)..small(b)).rev() {
        print!(" ({i})");
    }
    for i in (small(a)..=small(b)).rev() {
        print!(" ({i})");
    }
    for i in (small(a)..b).rev() {
        print!(" ({i})");
    }
    for i in (a..=small(b)).rev() {
        print!(" ({i})");
    }
    for c in (bound("start", 'x')..=bound("end", 'z')).rev() {
        print!(" ({c})");
    }
    println!();
}

pub fn changed_bounds(mut limits: Limits) {
    for i in (limits.first..limits.last).rev() {
        limits.first += 1;
        limits.last = 0;
        print!(" {i}");
    }
    let mut start = limits.first;
    for i in (start..=limits.first + 2).rev() {
        start += 1;
        print!(" {i}");
    }
    for i in (start..{ start += 3; start }).rev() {
        print!(" {i}");
    }
    for i in ({ start -= 2; start }..=start).rev() {
        print!(" {i}");
    }
    println!(" {start}");
}

pub fn types_known_later(values: &[u64]) -> u64 {
    let mut sum = 0;
    let count = 3;
    for i in (0..count).rev() {
        sum += i;
    }
    for i in (1..=4).rev() {
        sum = sum * 10 + i;
    }
    for i in (0..values.len()).rev() {
        sum = sum * 10 + values[i];
    }
    sum
}

pub fn equal_names(start: u8, i: u8) {
    let more = 2;
    for i in (start + 1..=i).rev() {
        for start in (i..i + more).rev() {
            print!(" {i} {start}");
        }
    }
    println!(" {start} {i}");
}
