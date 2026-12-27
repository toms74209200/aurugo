use std::collections::{BTreeMap, BTreeSet};

use crate::program::Until;

pub const SHOWN: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Base(usize),
    Adapter(usize),
    ByRef(Until),
    Use(usize),
    Resumed(usize),
}

#[derive(Default)]
pub struct Tally {
    pub accepted: u64,
    pub refused: u64,
    pub compared: u64,
    pub by_next: u64,
    pub rightly_refused: u64,
    pub refused_alike: u64,
    pub refused_unseen: u64,
    pub ranges: u64,
    pub helpers: BTreeSet<&'static str>,
    pub accepted_parts: BTreeSet<Part>,
    pub refused_parts: BTreeMap<Part, String>,
    pub differences: Vec<String>,
    pub unread: Vec<String>,
}

impl Tally {
    pub fn and(self, other: Self) -> Self {
        Tally {
            accepted: self.accepted + other.accepted,
            refused: self.refused + other.refused,
            compared: self.compared + other.compared,
            by_next: self.by_next + other.by_next,
            rightly_refused: self.rightly_refused + other.rightly_refused,
            refused_alike: self.refused_alike + other.refused_alike,
            refused_unseen: self.refused_unseen + other.refused_unseen,
            ranges: self.ranges + other.ranges,
            helpers: self.helpers.into_iter().chain(other.helpers).collect(),
            accepted_parts: &self.accepted_parts | &other.accepted_parts,
            refused_parts: self
                .refused_parts
                .into_iter()
                .chain(other.refused_parts)
                .collect(),
            differences: shortest(self.differences, other.differences),
            unread: shortest(self.unread, other.unread),
        }
    }
}

fn shortest(first: Vec<String>, second: Vec<String>) -> Vec<String> {
    let mut both = [first, second].concat();
    both.sort_by_key(String::len);
    both.truncate(SHOWN);
    both
}
