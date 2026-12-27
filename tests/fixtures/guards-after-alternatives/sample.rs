#[derive(Clone, Debug)]
pub struct Sides {
    pub left: Option<u8>,
    pub right: Option<u8>,
}

#[derive(Clone, Debug)]
pub enum Nested {
    One(u8),
    Pair(u8, u8),
    Maybe(Option<u8>),
    Two(Sides),
    Texts(String, String),
}

struct Edges {
    first: (u8, u8),
    second: (u8, u8),
}

fn is_above(n: u8, limit: u8) -> bool {
    println!("asked {n}");
    n > limit
}

fn is_fourth(calls: &mut u8) -> bool {
    *calls += 1;
    println!("call {calls}");
    *calls > 3
}

fn larger_than_five(a: (Option<u8>, Option<u8>)) -> u8 {
    match a {
        (Some(n), _) | (_, Some(n)) if n > 5 => n,
        (Some(n), None) => n + 100,
        _ => 0,
    }
}

fn is_any_above(a: (Option<u8>, Option<u8>)) -> bool {
    match a {
        (Some(n), _) | (_, Some(n)) if is_above(n, 5) => true,
        _ => false,
    }
}

fn at_one_place(a: (u8, u8)) -> u8 {
    match a {
        (n, 1 | 3) | (n, _) if is_above(n, 5) => n,
        (n, _) => n + 10,
    }
}

fn is_first() -> bool {
    println!("asked first");
    false
}

fn without_names(a: i8) -> i8 {
    match a {
        1 | 2 if is_first() => 0,
        3 | _ if is_first() => 1,
        _ => 2,
    }
}

fn repeated(a: u8) -> u8 {
    let mut calls = 0;
    match a {
        1 | 1 | 1..=3 | _ if is_fourth(&mut calls) => 10 + calls,
        _ => calls,
    }
}

fn in_products(a: (u8, u8)) -> u8 {
    let mut calls = 0;
    match a {
        (1 | 2, _) | (_, 3 | 4)
            if {
                calls += 1;
                false
            } =>
        {
            0
        }
        (1 | _, 3 | _)
            if {
                calls += 10;
                calls > 40
            } =>
        {
            calls
        }
        _ => 100 + calls,
    }
}

fn in_order_of_the_pattern(edges: &Edges) -> u8 {
    match edges {
        Edges { second: (m, _) | (_, m), first: (n, _) | (_, n) } if is_above(n * 10 + m, 23) => {
            n * 10 + m
        }
        _ => 0,
    }
}

fn of_nested(value: &Nested) -> u8 {
    match value {
        Nested::One(n)
        | Nested::Two(Sides { left: Some(n), .. } | Sides { right: Some(n), .. })
            if is_above(*n, 5) =>
        {
            *n
        }
        Nested::One(n @ (1..=4 | 2..)) | Nested::Pair(n, _) | Nested::Pair(_, n)
            if is_above(*n, 3) =>
        {
            100 + *n
        }
        Nested::Maybe(whole @ Some(n)) | Nested::Maybe(whole @ Some(n)) if is_above(*n, 3) => {
            whole.unwrap() + *n
        }
        _ => 0,
    }
}

fn of_moved_texts(value: Nested) -> String {
    match value {
        Nested::Texts(text, _) | Nested::Texts(_, text)
            if {
                println!("tried {text}");
                text.len() > 2
            } =>
        {
            text
        }
        Nested::Texts(first, second) => first + &second,
        _ => String::new(),
    }
}

fn exchanged(texts: (String, String), limit: usize) -> String {
    match texts {
        (a, b) | (b, a) if a.len() > limit => a + "/" + &b,
        (a, _) => a,
    }
}

fn length(texts: (String, String)) -> usize {
    match texts {
        (ref text, _) | (_, ref text) if text.len() > 2 => text.len(),
        (ref text, _) => 100 + text.len(),
    }
}

fn changed_parts(mut a: (u8, u8)) -> (u8, u8) {
    match a {
        (ref mut n, _) | (_, ref mut n) if *n > 5 => {
            *n += 1;
            *n *= 2
        }
        _ => {}
    }
    a
}

fn change(a: &mut (Option<u8>, Option<u8>)) {
    match a {
        (Some(n), _) | (_, Some(n)) if is_above(*n, 5) => *n = 0,
        (n, _) => *n = Some(7),
    }
}

fn change_enum(a: &mut (Nested, u8)) {
    match a {
        (Nested::One(n), 1 | _) if is_first() || *n > 5 => *n = 1,
        (Nested::One(n), _) => *n += 1,
        _ => {}
    }
}

fn with_names_in_the_guard(a: (u8, u8), other: Option<u8>) -> u8 {
    match a {
        (n, _) | (_, n)
            if (if let Some(m) = other && m > n {
                let sum = m + n;
                is_above(sum, 9)
            } else {
                is_above(n, 7)
            }) =>
        {
            n
        }
        _ => 0,
    }
}

fn with_jumps(list: &Vec<(u8, u8)>) -> u8 {
    let mut sum = 0;
    'outer: for a in list {
        for i in 0..2u8 {
            match *a {
                (n, _) | (_, n)
                    if {
                        if n == 0 {
                            continue;
                        }
                        if n == 9 {
                            continue 'outer;
                        }
                        if n == 8 {
                            break;
                        }
                        n + i > 5
                    } =>
                {
                    sum += n
                }
                (1, _) => break 'outer,
                (n, m) => sum += (n + m) / 2,
            }
            println!("at {i} {sum}");
        }
    }
    sum
}

fn with_question_marks(limits: (Option<u8>, Option<u8>), a: (u8, u8)) -> Option<u8> {
    let found = match a {
        (n, _) | (_, n) if limits.0? > n || limits.1? > n => n + 1,
        _ => 50,
    };
    Some(found)
}

fn with_returns(a: (u8, u8)) -> u8 {
    match a {
        (n, _) | (_, n)
            if {
                if n == 3 {
                    return 33;
                }
                n > 5
            } =>
        {
            return n;
        }
        _ => return 1,
    }
}

fn in_many_arms(a: u8, calls: &mut u8) -> u8 {
    match a {
        0 => 0,
        1 | _
            if {
                *calls += 1;
                a == 7
            } =>
        {
            1
        }
        2 if {
            *calls += 1;
            true
        } =>
        {
            2
        }
        3 | 3
            if {
                *calls += 1;
                false
            } =>
        {
            3
        }
        n if n > 100 => 4,
        n @ 4 | n @ ..=4
            if {
                *calls += 10;
                n == 3
            } =>
        {
            5
        }
        _ => 6,
    }
}

fn in_macros(a: (u8, u8)) -> u8 {
    let mut calls = 0;
    let is_late = matches!(a, (1 | _, 3 | _) if { calls += 1; calls > 3 });
    let is_beside_three = calls < 100 && matches!(a, (n, 3) | (3, n) if is_above(n, 2));
    if matches!(a, (n, 1) | (1, n) if n > 2) {
        calls += 50;
    }
    calls + is_late as u8 * 10 + is_beside_three as u8 * 100
}

fn in_closures(a: (u8, u8)) -> u8 {
    let mut sum = 0;
    let mut add = |limit: u8| match a {
        (n, _) | (_, n) if is_above(n, limit) => sum += n,
        _ => {}
    };
    add(3);
    add(5);
    sum
}

fn of_double(x: f64) -> u8 {
    let mut calls = 0;
    match x {
        1e39 | 1e40 if is_fourth(&mut calls) => 1,
        1e39 | 1e40 | 1.5
            if {
                calls += 3;
                calls > 3
            } =>
        {
            2
        }
        0.0..=1.0 | 0.5 | _ if is_fourth(&mut calls) => 3,
        _ => calls,
    }
}

fn of_tiny(x: f64) -> u8 {
    let mut calls = 0;
    match x {
        1e-46 | 1e-47 | 0.0 if is_fourth(&mut calls) => 1,
        -1e-47..=1e-47 | 1e-47 | 1e-46..=1e-46 if is_fourth(&mut calls) => 2,
        _ => 10 + calls,
    }
}

fn of_later_type(calls: &mut u8) -> f64 {
    let tiny = 1e-47;
    let found = match tiny {
        1e-46 | 1e-47 | 1e-47 if is_fourth(calls) => 1.5,
        _ => 2.5,
    };
    let sum: f64 = tiny + found;
    sum
}

fn of_single(x: f32) -> u8 {
    let mut calls = 0;
    match x {
        0.1 | 0.100000001 if is_fourth(&mut calls) => 1,
        0.0 | _ if is_fourth(&mut calls) => 2,
        _ => 10 + calls,
    }
}

struct Told(u8);

impl PartialEq for Told {
    fn eq(&self, other: &Told) -> bool {
        println!("compared {} {}", self.0, other.0);
        self.0 == other.0
    }
}

fn is_equal(a: u8, left: &Told, right: &Told) -> bool {
    match a {
        1 | _ if left == right => true,
        _ => false,
    }
}

fn values() -> Vec<Option<u8>> {
    vec![None, Some(1), Some(6), Some(9)]
}

pub fn options() {
    for left in values() {
        for right in values() {
            let both = (left, right);
            println!("{} {}", larger_than_five(both), is_any_above(both));
            println!("{:?}", with_question_marks(both, (2, 7)));
            println!("{}", of_nested(&Nested::Two(Sides { left, right })));
            let mut changed = both;
            change(&mut changed);
            println!("{changed:?}");
        }
        println!("{}", of_nested(&Nested::Maybe(left)));
    }
}

pub fn numbers() {
    for a in 0..10 {
        println!("{} {}", repeated(a), of_nested(&Nested::One(a)));
        let mut calls = 0;
        println!("{} after {calls}", in_many_arms(a, &mut calls));
        let mut changed = (Nested::One(a), a);
        change_enum(&mut changed);
        println!("{changed:?}");
    }
    for a in 0..5 {
        println!("{}", without_names(a));
        println!("{}", is_equal(a as u8, &Told(3), &Told(a as u8)));
    }
}

pub fn pairs() {
    for a in vec![1, 2, 3, 6] {
        for b in vec![1, 3, 4, 8] {
            println!("{} {}", at_one_place((a, b)), in_products((a, b)));
            println!("{} {}", in_macros((a, b)), in_closures((a, b)));
            println!("{} {:?}", with_returns((a, b)), changed_parts((a, b)));
            println!("{}", of_nested(&Nested::Pair(a, b)));
            println!("{}", with_names_in_the_guard((a, b), Some(5)));
            println!("{}", with_names_in_the_guard((a, b), None));
            let edges = Edges { first: (a, b), second: (b, 4) };
            println!("{}", in_order_of_the_pattern(&edges));
        }
    }
    let list = vec![(2, 7), (0, 7), (7, 0), (3, 9), (8, 1), (4, 4), (1, 2), (6, 6)];
    println!("{}", with_jumps(&list));
}

pub fn texts() {
    for (a, b) in vec![("a", "b"), ("abc", "d"), ("a", "bcd"), ("abcd", "efg")] {
        let both = (a.to_string(), b.to_string());
        println!("{}", of_moved_texts(Nested::Texts(a.to_string(), b.to_string())));
        println!("{} {}", exchanged(both.clone(), 2), length(both));
    }
}

pub fn floats() {
    let zero = 0.0;
    for x in vec![0.0, 0.5, 1.5, 1e39, 1e40, zero / zero] {
        println!("{}", of_double(x));
    }
    for x in vec![0.0, 1e-47, 1e-46, 1.0] {
        println!("{}", of_tiny(x));
    }
    println!("{} {}", of_later_type(&mut 0), of_later_type(&mut 2));
    for x in vec![0.0, 0.1, 0.5] {
        println!("{}", of_single(x));
    }
}

struct Point {
    x: f64,
    y: f64,
}

enum Measured {
    Length(f64, u8),
    Weight(f64, u8),
}

fn by_zero_alone(x: f64, is_first: bool) -> u8 {
    match x {
        1.5 | 0.0 if is_first => 1,
        0.0 => 2,
        -0.0 => 3,
        _ => 4,
    }
}

fn by_either_zero(x: f64, n: u8, is_first: bool) -> u8 {
    match (x, n) {
        (0.0 | -0.0..=0.0, 1) if is_first => 1,
        (-0.0 | 1.5 | 0.0..=0.0, 1 | 2) => 2,
        (-0.0..=0.0 | 0.0, _) => 3,
        _ => 4,
    }
}

fn by_the_same_zero(x: f64, n: u8, calls: &mut u8) -> u8 {
    match (x, n) {
        (0.0, 1) => 1,
        (0.0 | 0E5, 2) if is_fourth(calls) => 2,
        (0.0..=0.0, 2) => 3,
        (-1.0..=-0.0, 3) => 4,
        (0.0, _) => 5,
        _ => 6,
    }
}

fn by_different_places(point: &Point) -> u8 {
    match point {
        Point { x: 0.0, y: -0.0 } => 1,
        Point { x: 0.0, y: 1.5 } => 2,
        Point { y: -0.0, .. } => 3,
        _ => 4,
    }
}

fn by_variant(measured: &Measured) -> u8 {
    match measured {
        Measured::Length(0.0, 1) => 1,
        Measured::Weight(-0.0, _) => 2,
        Measured::Length(0.0, _) => 3,
        Measured::Length(..) | Measured::Weight(..) => 4,
    }
}

fn by_result(result: Result<(f32, u8), (f32, u8)>) -> u8 {
    match result {
        Ok((7e-46, 1)) => 1,
        Err((-7e-46, _)) => 2,
        Ok((0.0, _)) => 3,
        _ => 4,
    }
}

fn after_zero_in_an_option(x: Option<f64>) -> u8 {
    if let Some(0.0) | Some(-0.0..=0.0) = x { 1 } else { 2 }
}

pub fn zeros() {
    let mut calls = 0;
    for x in vec![0.0, -0.0, 1.5, -0.5] {
        println!("{} {}", by_zero_alone(x, true), by_zero_alone(x, false));
        for n in vec![1, 2, 3] {
            println!("{} {}", by_either_zero(x, n, true), by_either_zero(x, n, false));
            println!("{}", by_the_same_zero(x, n, &mut calls));
            println!("{}", by_variant(&Measured::Length(x, n)));
            println!("{}", by_variant(&Measured::Weight(x, n)));
        }
        for y in vec![0.0, -0.0, 1.5] {
            println!("{}", by_different_places(&Point { x, y }));
            println!("{}", matches!((x, y), (0.0, 1.5) | (_, -0.0)));
        }
        println!("{}", after_zero_in_an_option(Some(x)));
    }
    for x in vec![0.0f32, -0.0, 1.5] {
        for n in vec![1, 2] {
            println!("{} {}", by_result(Ok((x, n))), by_result(Err((x, n))));
        }
    }
    println!("{}", after_zero_in_an_option(None));
}
