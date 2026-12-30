use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
enum Shape {
    Dot,
    Line(i32),
    Named { name: String },
}

#[derive(Clone, Debug, PartialEq)]
struct Item {
    name: String,
    parts: Vec<i32>,
    at: (i32, i32),
    shape: Shape,
}

impl Item {
    fn grow(&mut self, by: i32) {
        self.at.1 += by;
    }
}

struct Shelf {
    stock: HashMap<String, i32>,
    deep: HashMap<i32, HashMap<i32, i32>>,
}

impl Shelf {
    fn more(&mut self) {
        for count in self.stock.values_mut() {
            *count += 1;
        }
    }

    fn lent(&mut self) -> &mut HashMap<String, i32> {
        &mut self.stock
    }
}

fn numbers() -> HashMap<i32, i32> {
    (0..7).map(|n| (n * 5, n)).collect()
}

fn told(map: &HashMap<i32, i32>) -> i32 {
    map.iter().map(|(key, value)| (key + 1) * value).sum()
}

fn add(value: &mut i32, by: i32) {
    *value += by;
}

pub fn one_order() {
    let mut map = numbers();
    let keys: Vec<i32> = map.keys().copied().collect();
    let mut at = 0;
    for (key, value) in map.iter_mut() {
        println!("{}", keys[at] == *key);
        *value = at as i32;
        at += 1;
    }
    let values: Vec<i32> = map.values().copied().collect();
    println!("{values:?}");
    at = 0;
    for value in map.values_mut() {
        println!("{}", *value == at as i32);
        at += 1;
    }
}

pub fn sources() {
    let mut map = numbers();
    for value in map.values_mut() {
        *value += 1;
    }
    for (key, value) in map.iter_mut() {
        *value += *key;
    }
    for (_, value) in &mut map {
        *value *= 2;
    }
    println!("{}", told(&map));
    let lent = &mut map;
    for (key, value) in lent.into_iter() {
        *value -= key;
    }
    for value in lent.values_mut() {
        add(value, 1);
        add(&mut *value, 2);
    }
    for (_, value) in &mut *lent {
        *value += 1;
    }
    for (key, value) in lent {
        *value = key - *value;
    }
    println!("{}", told(&map));
    let mut boxed = Box::new(numbers());
    for value in boxed.values_mut() {
        *value += 3;
    }
    println!("{}", told(&boxed));
    let mut turns = 0;
    for _ in map.values_mut() {
        turns += 1;
    }
    for _ in &mut map {
        turns += 10;
    }
    for (key, _) in map.iter_mut() {
        turns += *key;
    }
    for (.., value) in map.iter_mut() {
        turns += *value;
    }
    println!("{turns}");
}

pub fn places() {
    let mut shelf = Shelf {
        stock: HashMap::new(),
        deep: HashMap::new(),
    };
    shelf.stock.insert("x".to_string(), 4);
    shelf.stock.insert("three".to_string(), 3);
    shelf.more();
    for count in shelf.lent().values_mut() {
        *count *= 3;
    }
    for (name, count) in shelf.stock.iter_mut() {
        *count += name.len() as i32;
    }
    println!("{} {}", shelf.stock["x"], shelf.stock["three"]);
    shelf.deep.insert(1, numbers());
    shelf.deep.insert(2, numbers());
    for (outer, inside) in shelf.deep.iter_mut() {
        for (key, value) in inside.iter_mut() {
            *value += outer * key;
        }
        inside.insert(100, *outer);
    }
    println!("{} {}", told(&shelf.deep[&1]), told(&shelf.deep[&2]));
    for value in shelf.deep.get_mut(&1).unwrap().values_mut() {
        *value = 1;
    }
    println!("{} {}", told(&shelf.deep[&1]), told(&shelf.deep[&2]));
    for map in shelf.deep.values_mut() {
        *map = numbers();
        map.insert(3, 3);
    }
    println!("{} {}", told(&shelf.deep[&1]), told(&shelf.deep[&2]));
    let mut list = vec![numbers(), numbers()];
    let mut index = 0;
    for value in list[index].values_mut() {
        index = 1;
        *value += 1;
    }
    println!("{index} {} {}", told(&list[0]), told(&list[1]));
    for map in list.iter_mut() {
        for value in map.values_mut() {
            *value += 2;
        }
    }
    println!("{} {}", told(&list[0]), told(&list[1]));
    let mut shelves = HashMap::new();
    shelves.insert('a', shelf);
    for shelf in shelves.values_mut() {
        shelf.more();
        for count in shelf.stock.values_mut() {
            *count += 1;
        }
    }
    println!("{}", shelves[&'a'].stock["x"]);
}

pub fn kinds() {
    let mut shapes = HashMap::new();
    shapes.insert(1, Shape::Dot);
    shapes.insert(2, Shape::Line(4));
    shapes.insert(3, Shape::Named { name: "x".to_string() });
    let before = shapes.clone();
    for (key, shape) in &mut shapes {
        match shape {
            Shape::Dot => *shape = Shape::Line(*key),
            Shape::Line(length) => *length += 1,
            Shape::Named { name } => name.push('!'),
        }
    }
    println!("{:?} {:?} {:?}", shapes[&1], shapes[&2], shapes[&3]);
    println!("{:?} {:?} {:?}", before[&1], before[&2], before[&3]);
    let mut options: HashMap<i32, Option<i32>> = HashMap::new();
    options.insert(1, Some(1));
    options.insert(2, None);
    for option in options.values_mut() {
        if let Some(inside) = option {
            *inside += 1;
        } else {
            *option = Some(0);
        }
    }
    println!("{:?} {:?}", options[&1], options[&2]);
    let mut boxes: HashMap<bool, Box<i32>> = HashMap::new();
    boxes.insert(true, Box::new(2));
    let copy = boxes.clone();
    for inside in boxes.values_mut() {
        **inside += 1;
    }
    for inside in boxes.values_mut() {
        *inside = Box::new(**inside * 2);
    }
    println!("{} {}", boxes[&true], copy[&true]);
    let mut sets: HashMap<char, HashSet<i32>> = HashMap::new();
    sets.entry('a').or_default().insert(1);
    for (_, set) in sets.iter_mut() {
        set.insert(2);
        set.remove(&1);
    }
    println!("{:?}", sets[&'a']);
    let mut lists: HashMap<(i32, bool), Vec<String>> = HashMap::new();
    lists.insert((1, true), vec!["a".to_string()]);
    for (key, list) in lists.iter_mut() {
        list.push(key.0.to_string());
        for text in list.iter_mut() {
            text.push('?');
        }
        list[0].push('.');
    }
    println!("{:?}", lists[&(1, true)]);
    let mut words = HashMap::new();
    words.insert("a", "b".to_string());
    for word in words.values_mut() {
        *word += "c";
        word.push_str("d");
        *word = word.repeat(2);
    }
    println!("{:?}", words["a"]);
}

fn items() -> HashMap<String, Item> {
    let item = |name: &str, at| Item {
        name: name.to_string(),
        parts: vec![1, 2],
        at: (at, at + 1),
        shape: Shape::Line(at),
    };
    let mut items = HashMap::new();
    items.insert("a".to_string(), item("first", 1));
    items.insert("b".to_string(), item("second", 5));
    items
}

pub fn parts_of_values() {
    let mut items = items();
    let kept = items.clone();
    for item in items.values_mut() {
        item.name.push('!');
        item.parts.push(3);
        item.at.0 += 1;
        item.grow(10);
        for part in item.parts.iter_mut() {
            *part += 1;
        }
        if let Shape::Line(length) = &mut item.shape {
            *length *= 2;
        }
    }
    println!("{:?} {:?}", items["a"], items["b"]);
    for (key, Item { name, at: (x, _), .. }) in &mut items {
        name.push_str(key);
        *x = 9;
    }
    println!("{:?} {:?}", items["a"], items["b"]);
    println!("{:?} {:?}", kept["a"], kept["b"]);
    let mut pairs = HashMap::new();
    pairs.insert(1, (1, "p".to_string()));
    pairs.insert(2, (2, "q".to_string()));
    for (&key, (number, text)) in pairs.iter_mut() {
        *number += key;
        text.push('r');
    }
    for (_, pair) in pairs.iter_mut() {
        let more = &mut pair.0;
        *more += 1;
        let mut twice = || pair.1.push('s');
        twice();
        twice();
    }
    println!("{:?} {:?}", pairs[&1], pairs[&2]);
}

fn first_large(map: &mut HashMap<i32, i32>, turns: &mut i32) -> Option<i32> {
    for (key, value) in map {
        *turns += 1;
        *value += 100;
        let small = if *value > 103 { None } else { Some(*key) };
        small?;
    }
    Some(1)
}

fn returned(map: &mut HashMap<i32, i32>, turns: &mut i32) -> i32 {
    for value in map.values_mut() {
        *value += 100;
        *turns += 1;
        if *value > 103 {
            return *value - 103;
        }
        add(value, 0);
    }
    0
}

fn labelled(map: &mut HashMap<i32, i32>, turns: &mut i32) {
    'all: for value in map.values_mut() {
        *turns += 1;
        for step in 0..3 {
            match *value {
                6 => {
                    *value += 100;
                    break 'all;
                }
                100.. => {
                    *value += 1;
                    continue 'all;
                }
                _ => *value += 100 - step,
            }
            *value += step;
        }
        *turns += 1000;
    }
}

pub fn left_early() {
    let above = |map: &HashMap<i32, i32>| map.values().filter(|value| **value >= 100).count();
    let (mut map, mut turns) = (numbers(), 0);
    println!("{:?}", first_large(&mut map, &mut turns));
    println!("{}", above(&map) as i32 == turns);
    (map, turns) = (numbers(), 0);
    println!("{}", returned(&mut map, &mut turns) > 0);
    println!("{}", above(&map) as i32 == turns);
    (map, turns) = (numbers(), 0);
    labelled(&mut map, &mut turns);
    println!("{}", above(&map) as i32 == turns);
    (map, turns) = (numbers(), 0);
    for value in map.values_mut() {
        if *value % 2 == 0 {
            *value = 200;
            continue;
        }
        *value = 100;
        turns += 1;
    }
    println!("{turns} {}", map.values().sum::<i32>());
}

pub fn key_that_is_replaced() {
    let mut map = numbers();
    let other = 7;
    for (mut key, value) in map.iter_mut() {
        if *key > 10 {
            key = &other;
        }
        *value += *key;
    }
    println!("{}", told(&map));
}

pub fn new_target() {
    let (mut first, mut second) = (numbers(), numbers());
    let mut lent = &mut first;
    let mut turns = 0;
    for _ in lent.values_mut() {
        turns += 1;
    }
    lent.insert(turns, 1);
    lent = &mut second;
    for value in lent.values_mut() {
        *value += turns;
    }
    println!("{} {}", told(&first), told(&second));
}

pub fn overflow(by: i32) {
    let mut map = numbers();
    for value in map.values_mut() {
        *value *= by;
    }
    println!("{}", map[&5]);
}

pub fn for_each() {
    let mut map = numbers();
    let mut turns = 0;
    map.values_mut().for_each(|value| {
        turns += 1;
        *value += 1;
    });
    map.iter_mut().for_each(|(key, value)| *value += *key);
    let lent = &mut map;
    lent.values_mut().for_each(|value| add(value, 2));
    lent.into_iter().for_each(|(key, value)| {
        for step in 0..3 {
            if key % 2 == step {
                return;
            }
            *value -= step;
        }
        *value *= 10;
    });
    println!("{} {turns}", told(&map));
    let mut nested = HashMap::new();
    nested.insert(1, numbers());
    nested.insert(2, numbers());
    nested.iter_mut().for_each(|(outer, inside)| {
        inside.values_mut().for_each(|value| {
            if *value == 3 {
                return;
            }
            *value *= outer;
        });
        inside.insert(3, 3);
    });
    println!("{} {}", told(&nested[&1]), told(&nested[&2]));
}

pub fn found_first(key: i32) {
    let mut nested = HashMap::new();
    nested.insert(1, numbers());
    nested.insert(2, numbers());
    for (inner, value) in match nested.get_mut(&key) {
        Some(inside) => inside,
        None => return,
    } {
        *value += *inner;
    }
    (match nested.get_mut(&key) {
        Some(inside) => inside,
        None => return,
    })
    .values_mut()
    .for_each(|value| *value += 1);
    println!("{} {}", told(&nested[&1]), told(&nested[&2]));
}
