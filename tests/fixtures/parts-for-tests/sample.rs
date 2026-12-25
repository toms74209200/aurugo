#[cfg(test)]
use std::collections::BTreeMap as Vec;

#[cfg(test)]
use inner::size;

#[cfg(not(test))]
use inner::other_size as size;

#[cfg(test)]
pub const STEP: u8 = {
    1
};

#[cfg(test)]
pub static NAMES: [&str; 2] = ["a", "}"];

#[cfg(test)]
pub type Place = [u8; { 1 + 1 }];

#[cfg(not(test))]
pub struct Place {
    #[cfg(test)]
    pub x: String,
    #[cfg(not(test))]
    pub x: u8,
    pub y: u8,
    #[cfg(test)]
    seen: std::cell::Cell<u8>,
}

pub struct Pair(#[cfg(test)] pub u16, pub u8, #[cfg(test)] u8);

#[derive(Clone, Copy, PartialEq)]
pub enum Level {
    #[cfg(test)]
    None,
    Low,
    #[cfg(test)]
    Middle,
    High,
}

pub fn number(level: Level) -> u8 {
    level as u8
}

pub mod inner {
    #[cfg(test)]
    pub fn size() -> u8 {
        1
    }

    pub fn other_size() -> u8 {
        2
    }
}

#[cfg(test)]
macro_rules! check {
    ($value:expr) => {
        assert!($value);
    };
}

#[test]
fn when_sized_with_nothing_then_returns_one() {
    check!(sized() == 1);
}

#[cfg(test)]
#[inline]
pub const unsafe extern "C" fn sized() -> u8 {
    size()
}

#[cfg(not(test))]
pub fn sized() -> u8 {
    size()
}

pub trait Named {
    #[cfg(test)]
    const NAME: &'static str;

    #[cfg(test)]
    fn name(&self) -> String;

    fn length(&self) -> usize;
}

#[cfg(test)]
impl Named for Level {
    const NAME: &'static str = "test";

    fn name(&self) -> String {
        String::from("test")
    }

    fn length(&self) -> usize {
        4
    }
}

impl Named for Level {
    #[cfg(test)]
    const NAME: &'static str = "level";

    #[cfg(test)]
    fn name(&self) -> String {
        String::from("level")
    }

    #[cfg(not(test))]
    fn length(&self) -> usize {
        match self {
            #[cfg(test)]
            Level::None => 0,
            Level::Low => 3,
            #[cfg(test)]
            _ => 1,
            Level::High => 5,
        }
    }
}

impl Place {
    #[cfg(test)]
    pub fn new() -> Self {
        Place { x: 0, y: 0 }
    }

    #[cfg(not(test))]
    pub fn new(#[cfg(test)] x: u8, y: u8) -> Self {
        Place {
            #[cfg(test)]
            x: String::new(),
            #[cfg(not(test))]
            x: 7,
            y,
        }
    }

    pub fn sum(&self) -> u8 {
        let Place {
            #[cfg(test)]
            seen,
            x,
            y,
        } = self;
        #[cfg(test)]
        seen.set(1);
        *x + *y
    }
}

pub fn shadowed(value: u8) -> u8 {
    let count = value;
    #[cfg(test)]
    let count = 100;
    #[cfg(test)]
    {
        return count;
    }
    #[cfg(test)]
    if count > 3 {
        return 1;
    }
    #[cfg(test)]
    println!("{count}");
    count + 1
}

pub fn chosen() -> u8 {
    {
        1
    }
    #[cfg(test)]
    {
        2
    }
}

pub fn chosen_last() -> u8 {
    #[cfg(test)]
    {
        1
    }
    #[cfg(not(test))]
    {
        2
    }
}

pub fn chosen_before_the_rest(value: u8) -> u8 {
    if value > 3 {
        value
    } else {
        3
    }
    #[cfg(test)]
    use std::process;
    #[cfg(test)]
    process::exit(1);
    #[cfg(test)]
    value
}

pub fn with_items_inside() -> u8 {
    #[cfg(test)]
    use inner::other_size as size;
    #[cfg(test)]
    fn step() -> u8 {
        1
    }
    #[cfg(test)]
    const STEP: u8 = { 1 };
    let mut total = size();
    #[cfg(test)]
    for _ in 0..3 {
        total += step();
    }
    total += 1;
    total
}

pub fn listed(first: u8, second: u8) -> Vec<u8> {
    let add = |#[cfg(test)] first: u8, second: u8, #[cfg(test)] third: u8| second + 1;
    let add = add(#[cfg(test)] first, second, #[cfg(test)] 3);
    vec![#[cfg(test)] 1, first, #[cfg(test)] 2, add]
}

pub fn generic<#[cfg(test)] F: Fn(), T>(value: T, #[cfg(test)] change: F) -> (T, u8) {
    (value, 1)
}
