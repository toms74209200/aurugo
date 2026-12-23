pub enum Reading {
    Missing,
    Level(i16),
    Pair { low: u8, high: u8 },
}

fn class(n: u8) -> u8 {
    match n {
        0 => 0,
        1..=5 => 1,
        6..10 => 2,
        20 | 30..=39 | 50.. => 3,
        _ => 4,
    }
}

fn signed(n: i8) -> i8 {
    match n {
        ..-100 => -2,
        ..=-1 => -1,
        0 => 0,
        1..100i8 => 1,
        100.. => 2,
    }
}

fn negative(n: i32) -> bool {
    match n {
        -20..=-10 | -5..-3 | -1 => true,
        _ => false,
    }
}

fn whole(n: u8) -> u8 {
    match n {
        0..=127 => 1,
        128..=255 => 2,
    }
}

fn is_edge_u16(n: u16) -> bool {
    match n {
        1..=65534 => false,
        ..=0 | 65535.. => true,
    }
}

fn is_edge_u32(n: u32) -> bool {
    match n {
        1..=4294967294 => false,
        ..1 | 4294967295.. => true,
    }
}

fn is_edge_u64(n: u64) -> bool {
    match n {
        1..=18446744073709551614 => false,
        _ => true,
    }
}

fn is_edge_usize(n: usize) -> bool {
    match n {
        1..=0xFFFF_FFFF_FFFF_FFFE => false,
        _ => true,
    }
}

fn is_edge_i16(n: i16) -> bool {
    match n {
        -32767..=32766 => false,
        -32768..=-32768 | 32767.. => true,
    }
}

fn is_edge_i64(n: i64) -> bool {
    match n {
        -9223372036854775807..=9223372036854775806 => false,
        -9223372036854775808..=-1 | 0.. => true,
    }
}

fn is_edge_isize(n: isize) -> bool {
    match n {
        -9223372036854775807..=9223372036854775806 => false,
        _ => true,
    }
}

fn level(reading: &Reading) -> i16 {
    match reading {
        Reading::Missing => 0,
        Reading::Level(..0) => -1,
        Reading::Level(0..=9 | 90..=99) => 1,
        Reading::Level(..=50) => 50,
        Reading::Level(_) => 2,
        Reading::Pair { low: 1.., high: ..5 | 7 } => 3,
        Reading::Pair { low, high: 5.. } if low == &0 => 4,
        Reading::Pair { .. } => 5,
    }
}

fn of_library(value: Option<Result<u8, i8>>) -> u8 {
    match value {
        Some(Ok(1..=9)) => 1,
        Some(Err(-9..=-1) | Ok(200..)) => 2,
        Some(Ok(n)) => n,
        Some(Err(_)) => 3,
        None => 4,
    }
}

fn guarded(n: i32, is_open: bool) -> i32 {
    match n {
        1..=5 | 7..=9 if is_open => 1,
        ..3 if n % 2 == 0 => 2,
        3..=9 => 3,
        _ => 4,
    }
}

pub fn integers() {
    for n in vec![0, 1, 5, 6, 9, 10, 20, 21, 29, 30, 39, 40, 49, 50, 255] {
        println!("{} {}", class(n), whole(n));
    }
    println!("{} {}", whole(127), whole(128));
    for n in vec![-128, -101, -100, -1, 0, 1, 99, 100, 127] {
        println!("{}", signed(n));
    }
    for n in -22..2 {
        println!("{} {}", n, negative(n));
    }
}

pub fn edges() {
    for n in vec![0, 1, 65534, 65535] {
        println!("{}", is_edge_u16(n));
    }
    for n in vec![0, 1, 4294967294, 4294967295] {
        println!("{}", is_edge_u32(n));
    }
    for n in vec![0, 1, 18446744073709551614, 18446744073709551615] {
        println!("{}", is_edge_u64(n));
    }
    for n in vec![0, 1, 18446744073709551614, 18446744073709551615] {
        println!("{}", is_edge_usize(n));
    }
    for n in vec![-32768, -32767, 32766, 32767] {
        println!("{}", is_edge_i16(n));
    }
    for n in vec![-9223372036854775808, -9223372036854775807, 9223372036854775807] {
        println!("{}", is_edge_i64(n));
    }
    for n in vec![-9223372036854775808, -9223372036854775807, 9223372036854775807] {
        println!("{}", is_edge_isize(n));
    }
}

pub fn inside() {
    let readings = vec![
        Reading::Missing,
        Reading::Level(-1),
        Reading::Level(9),
        Reading::Level(10),
        Reading::Level(95),
        Reading::Level(51),
        Reading::Pair { low: 1, high: 4 },
        Reading::Pair { low: 1, high: 7 },
        Reading::Pair { low: 0, high: 5 },
        Reading::Pair { low: 1, high: 5 },
    ];
    for reading in &readings {
        println!("{}", level(reading));
    }
    for value in vec![Ok(0), Ok(9), Ok(200), Ok(199), Err(-9), Err(0)] {
        println!("{}", of_library(Some(value)));
    }
    println!("{}", of_library(None));
}

pub fn with_guards() {
    for n in -1..11 {
        println!("{} {}", guarded(n, true), guarded(n, false));
    }
}
