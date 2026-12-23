use std::ops::Add;

pub struct Item {
    size: u8,
}

pub enum Failure {
    Byte(u8),
    Number(i32),
}

impl From<u8> for Failure {
    fn from(byte: u8) -> Self {
        Failure::Byte(byte)
    }
}

impl From<i32> for Failure {
    fn from(number: i32) -> Self {
        Failure::Number(number)
    }
}

fn is_large(a: u8) -> bool {
    a > 200
}

fn is_wide(a: i64) -> bool {
    a > 2147483647
}

fn size_of(item: &Item) -> u8 {
    item.size
}

fn is_same<T: PartialEq>(first: &T, second: &T) -> bool {
    first == second
}

pub fn set_by_a_call(more: bool) -> bool {
    let mut count = 250;
    if more {
        count += 10;
    }
    is_large(count)
}

pub fn set_through_locals(more: bool) -> bool {
    let first = 2147483647;
    let second = first + if more { 1 } else { 0 };
    let third = second;
    let listed = vec![third];
    is_wide(listed[0])
}

pub fn set_by_a_field(a: u8) -> u8 {
    let mut size = 250;
    size += a;
    let item = Item { size };
    size_of(&item)
}

pub fn set_by_the_result(more: bool) -> i64 {
    let count = 2147483647;
    if more {
        return count + 1;
    }
    3
}

pub fn largest_sum(items: &Vec<u8>) -> u8 {
    let mut before = None;
    let mut largest = 0;
    for item in items {
        match before {
            Some(last) => {
                let sum = last + item;
                let same = item + last;
                if sum > largest && sum == same {
                    largest = sum;
                }
                if last < item {
                    largest += 1;
                }
            }
            None => {}
        }
        before = Some(item);
    }
    largest
}

pub fn growth(items: &Vec<u8>) -> u8 {
    let mut first = None;
    let mut second = None;
    let mut total = 0;
    for item in items {
        match first {
            Some(older) => match second {
                Some(newer) => {
                    let mut both = older + newer;
                    both *= 2;
                    both -= 1;
                    if older < newer {
                        total = both / 2;
                    }
                    if older == newer {
                        total += 1;
                    }
                }
                None => total += older * 2,
            },
            None => {}
        }
        first = second;
        second = Some(*item);
    }
    total
}

pub fn halves(a: u8) -> u8 {
    let mut listed = Vec::new();
    for turn in 0..3 {
        if turn > 0 {
            listed[0] += turn;
            listed[0] /= 2;
        }
        listed.push(a);
    }
    listed[0]
}

pub fn left_to_i32(turns: u8) -> bool {
    let mut before = None;
    for _ in 0..turns {
        before = match before {
            Some(count) => Some(count + 1),
            None => Some(2147483645),
        };
    }
    before != None
}

pub fn in_a_type_parameter<T: Copy + PartialOrd + Add<Output = T>>(items: &Vec<T>, start: T) -> T {
    let mut before = None;
    let mut found = start;
    for item in items {
        match before {
            Some(last) => {
                if last < *item {
                    found = last + *item;
                }
            }
            None => {}
        }
        before = Some(*item);
    }
    found
}

pub fn type_parameter_of_bytes(a: u8) -> u8 {
    in_a_type_parameter(&vec![1, 3, a], 0)
}

pub fn repeated_words(words: &Vec<String>) -> usize {
    let mut before = None;
    let mut found = vec![];
    for word in words {
        match before {
            Some(last) => {
                if last == *word {
                    found.push(1);
                }
                if *word != last {
                    found.push(2);
                }
                if last == "a" {
                    found.push(3);
                }
                if "b" != last {
                    found.push(4);
                }
                if last < "b".to_string() {
                    found.push(5);
                }
            }
            None => {}
        }
        before = Some(word.clone());
    }
    found.len()
}

pub fn repeated_lists(lists: &Vec<Vec<u8>>, sought: &[u8]) -> usize {
    let mut before = None;
    let mut found = vec![];
    for list in lists {
        match before {
            Some(last) => {
                if last == sought {
                    found.push(1);
                }
                if sought == last {
                    found.push(2);
                }
                if last != *list {
                    found.push(3);
                }
            }
            None => {}
        }
        before = Some(list.clone());
    }
    found.len()
}

pub fn borrowed_values(a: u8) -> u8 {
    let mut before = None;
    let mut total = 0;
    for turn in 0..3 {
        match before {
            Some(last) => {
                let borrowed = &last;
                total += size_of(borrowed) / 2 + size_of(&last) / 4;
            }
            None => {}
        }
        before = Some(Item { size: a / 2 + turn });
    }
    total
}

pub fn borrowed_numbers(a: u8) -> bool {
    let mut before = None;
    let mut all = true;
    for turn in 0..3 {
        match before {
            Some(last) => {
                let borrowed = &last;
                all = all && *borrowed + 1 > a && is_same(borrowed, &last) && &last == borrowed;
            }
            None => {}
        }
        before = Some(a + turn);
    }
    all
}

pub fn passed_error(fails: bool) -> Result<bool, i64> {
    let mut code = 2147483647;
    let result = if fails { Err(code) } else { Ok(true) };
    let value = result?;
    code += 1;
    if is_wide(code) { Err(code) } else { Ok(value) }
}

pub fn passed_error_set_later(fails: bool) -> Result<bool, i64> {
    let mut result = Ok(true);
    let first = result?;
    if fails {
        result = Err(5i64);
    }
    let second = result?;
    Ok(first && second)
}

pub fn converted_number(a: bool) -> bool {
    let mut number = 2147483646;
    if a {
        number += 1;
    }
    match Failure::from(number) {
        Failure::Byte(_) => false,
        Failure::Number(number) => number == 2147483647,
    }
}

pub enum Attempt {
    Failed(u8),
    Done(i32),
}

impl From<Result<i32, u8>> for Attempt {
    fn from(result: Result<i32, u8>) -> Self {
        match result {
            Ok(number) => Attempt::Done(number),
            Err(byte) => Attempt::Failed(byte),
        }
    }
}

impl From<Result<u8, u8>> for Attempt {
    fn from(result: Result<u8, u8>) -> Self {
        match result {
            Ok(byte) | Err(byte) => Attempt::Failed(byte),
        }
    }
}

pub fn set_by_a_later_calculation(turns: u8) -> bool {
    let mut first = None;
    let mut second = None;
    let mut is_wide = false;
    for _ in 0..turns {
        match first {
            Some(value) => {
                let next = value + 1;
                is_wide = next > 5;
            }
            None => {}
        }
        match second {
            Some(value) => {
                first = Some(value + value);
            }
            None => {}
        }
        second = Some(2147483647i64);
    }
    is_wide
}

pub fn set_through_later_calculations(a: u8) -> bool {
    let mut first = None;
    let mut second = None;
    let mut third = None;
    let mut is_same = false;
    for _ in 0..4 {
        match first {
            Some(value) => {
                let mut next = value;
                next += 1;
                is_same = value == next - 1 && *&value < next;
            }
            None => {}
        }
        match second {
            Some(value) => first = Some(value * 2),
            None => {}
        }
        match third {
            Some(value) => second = Some(1 + value),
            None => {}
        }
        third = Some(a);
    }
    is_same
}

pub fn set_after_the_default(a: u8) -> u8 {
    let mut result = Ok(2147483647);
    let mut total = a;
    for _ in 0..2 {
        match result {
            Ok(_) => {}
            Err(value) => {
                let twice = value + value;
                total = twice / 2;
            }
        }
        match Attempt::from(result) {
            Attempt::Failed(byte) => total += byte,
            Attempt::Done(number) => {
                total += 1;
                result = Ok(number - 2147483647);
            }
        }
    }
    total
}
