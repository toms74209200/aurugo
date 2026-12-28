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
    pub by_shorter: u64,
    pub rightly_refused: u64,
    pub refused_alike: u64,
    pub refused_unseen: u64,
    pub plain_loops: u64,
    pub helpers: BTreeSet<&'static str>,
    pub accepted_parts: BTreeSet<Part>,
    pub refused_parts: BTreeMap<Part, String>,
    pub differences: Vec<String>,
    pub unread: Vec<String>,
}

impl Tally {
    pub fn and(mut self, other: Self) -> Self {
        self.helpers.extend(other.helpers);
        self.accepted_parts.extend(other.accepted_parts);
        self.refused_parts.extend(other.refused_parts);
        Tally {
            accepted: self.accepted + other.accepted,
            refused: self.refused + other.refused,
            compared: self.compared + other.compared,
            by_shorter: self.by_shorter + other.by_shorter,
            rightly_refused: self.rightly_refused + other.rightly_refused,
            refused_alike: self.refused_alike + other.refused_alike,
            refused_unseen: self.refused_unseen + other.refused_unseen,
            plain_loops: self.plain_loops + other.plain_loops,
            differences: shortest(self.differences, other.differences),
            unread: shortest(self.unread, other.unread),
            ..self
        }
    }
}

fn shortest(first: Vec<String>, second: Vec<String>) -> Vec<String> {
    let mut both = [first, second].concat();
    both.sort_by_key(String::len);
    both.truncate(SHOWN);
    both
}
