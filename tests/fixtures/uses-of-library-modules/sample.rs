use ::std::vec::Vec as List;
use std::clone;
use std::collections::{self, HashMap};
use std::fmt as shown;
use {
    core::cmp::{self, PartialOrd},
    operators::AddAssign as Grow,
    std::{convert, default, ops as operators},
};

pub mod fmt {
    pub fn width() -> usize {
        8
    }
}

#[derive(shown::Debug)]
pub struct Steps(pub u8);

impl clone::Clone for Steps {
    fn clone(&self) -> Self {
        Steps(self.0 + 1)
    }
}

impl convert::From<u8> for Steps {
    fn from(count: u8) -> Self {
        Steps(count * 2)
    }
}

impl default::Default for Steps {
    fn default() -> Self {
        Steps(77)
    }
}

impl cmp::PartialEq for Steps {
    fn eq(&self, other: &Self) -> bool {
        self.0 % 10 == other.0 % 10
    }
}

pub struct Vec {
    pub count: u8,
}

pub fn steps_of(count: u8) -> u8 {
    let steps: Steps = count.into();
    let started = Steps::default();
    steps.clone().0 + started.0
}

pub fn is_same(first: u8, second: u8) -> bool {
    Steps(first) == Steps(second)
}

pub fn grown<T: Grow + operators::Mul<Output = T> + Copy>(mut value: T, by: T) -> T {
    value += by;
    value * by
}

pub fn larger<T: PartialOrd>(first: T, second: T) -> T {
    if first > second { first } else { second }
}

pub fn counts(texts: &[&'static str]) -> collections::HashMap<&'static str, usize> {
    let mut counts: HashMap<&'static str, usize> = collections::HashMap::new();
    for text in texts {
        counts.insert(*text, text.len() + fmt::width());
    }
    counts
}

pub fn lists(count: u8) -> usize {
    let own = Vec { count };
    let mut first: List<u8> = List::new();
    first.push(own.count);
    let second: ::std::vec::Vec<u8> = ::core::option::Option::Some(first).unwrap();
    second.len() + second[0] as usize
}
