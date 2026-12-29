use std::collections::{self, HashMap};

#[derive(Debug, Clone, PartialEq)]
pub struct HashSet {
    insert: u8,
}

impl HashSet {
    fn new() -> HashSet {
        HashSet { insert: 1 }
    }

    fn insert(&mut self, value: u8) -> u8 {
        self.insert += value;
        self.insert
    }

    fn contains(&self, value: &u8) -> bool {
        self.insert < *value
    }

    fn remove(&mut self, value: &u8) -> u8 {
        self.insert -= value;
        self.insert
    }
}

pub fn own_type() {
    let mut own = HashSet::new();
    let mut set = collections::HashSet::new();
    println!("{} {}", own.insert(2), set.insert(2u8));
    println!("{} {}", own.contains(&2), set.contains(&2));
    println!("{} {}", own.remove(&2), set.remove(&2));
    println!("{own:?} {set:?}");
}

fn insertMember(members: u8, member: u8) -> u8 {
    members + member
}

fn removeMember(delete: u8) -> u8 {
    delete
}

fn debugSets(debug: &str) -> String {
    format!("{debug:?}")
}

pub fn own_functions() {
    let mut delete = collections::HashSet::new();
    let hasKey = delete.insert(insertMember(1, 2));
    let inOrder = delete.remove(&removeMember(3));
    println!("{hasKey} {inOrder} {} {delete:?}", debugSets("a"));
    let mut maps = collections::HashSet::new();
    maps.insert('a');
    let mut found = maps.clone();
    for member in &maps {
        println!("{} {}", found.remove(member), maps == found);
    }
    let insertMember = found.insert('b');
    println!("{insertMember} {}", found.insert('b'));
}

#[derive(Debug, Clone, PartialEq, Default)]
struct Both {
    set: collections::HashSet<u8>,
    map: HashMap<u8, ()>,
}

pub fn units() {
    let mut both = Both::default();
    println!("{} {}", both.set.insert(1), both.map.insert(1, ()).is_none());
    println!("{} {}", both.set.insert(1), both.map.insert(1, ()).is_none());
    println!("{both:?}");
    println!("{both:#?}");
    let copy = both.clone();
    both.map.remove(&1);
    println!("{} {}", both == copy, both.set == copy.set);
    println!("{:?} {:?}", Some(both.set), vec![copy.map]);
}

struct Kind(&'static str);

impl From<collections::HashSet<u8>> for Kind {
    fn from(set: collections::HashSet<u8>) -> Kind {
        Kind(if set.is_empty() { "empty set" } else { "set" })
    }
}

impl From<HashMap<u8, ()>> for Kind {
    fn from(map: HashMap<u8, ()>) -> Kind {
        Kind(if map.is_empty() { "empty map" } else { "map" })
    }
}

pub fn conversions() {
    let set: collections::HashSet<u8> = collections::HashSet::new();
    let map: HashMap<u8, ()> = HashMap::new();
    println!("{} {}", Kind::from(set).0, Kind::from(map).0);
}

const MEMBER: u8 = 3;

pub fn constant() {
    let mut set = collections::HashSet::new();
    set.insert(MEMBER);
    println!("{} {}", set.insert(MEMBER), set.remove(&MEMBER));
}
