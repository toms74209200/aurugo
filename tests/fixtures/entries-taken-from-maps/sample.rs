use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
struct Item {
    name: String,
    parts: Vec<i32>,
}

#[derive(Clone, Debug, PartialEq)]
enum Shape {
    Dot,
    Line(i32),
    Named { name: String },
}

struct Shelf {
    stock: HashMap<String, i32>,
    deep: HashMap<i32, HashMap<i32, i32>>,
}

fn numbers() -> HashMap<i32, i32> {
    (0..7).map(|n| (n * 5, n)).collect()
}

fn words() -> HashMap<String, Vec<String>> {
    let mut words = HashMap::new();
    words.insert("one".to_string(), vec!["a".to_string()]);
    words.insert("two".to_string(), vec!["b".to_string(), "c".to_string()]);
    words.insert("three".to_string(), Vec::new());
    words
}

fn items() -> HashMap<char, Item> {
    let item = |name: &str, parts| Item {
        name: name.to_string(),
        parts,
    };
    let mut items = HashMap::new();
    items.insert('a', item("first", vec![1, 2]));
    items.insert('b', item("second", vec![3]));
    items
}

pub fn one_order() {
    let mut map = numbers();
    let keys: Vec<i32> = map.keys().copied().collect();
    let values: Vec<i32> = map.values().copied().collect();
    let entries: Vec<(i32, i32)> = map.iter().map(|(key, value)| (*key, *value)).collect();
    println!("{}", map.clone().into_keys().collect::<Vec<_>>() == keys);
    println!("{}", map.clone().into_values().collect::<Vec<_>>() == values);
    println!("{}", map.clone().into_iter().collect::<Vec<_>>() == entries);
    let numbered = map.clone().into_iter().enumerate();
    println!("{}", numbered.map(|(at, entry)| entries[at] == entry).all(|same| same));
    println!("{}", map.clone().into_iter().zip(entries.iter()).all(|(a, b)| a == *b));
    let mut at = 0;
    for (key, value) in map.clone().into_iter() {
        println!("{}", entries[at] == (key, value));
        at += 1;
    }
    println!("{}", map.drain().collect::<Vec<_>>() == entries);
    println!("{}", map.len());
}

pub fn consumed() {
    let map = numbers();
    println!("{}", map.clone().into_keys().sum::<i32>());
    println!("{:?}", map.clone().into_values().max());
    println!("{}", map.clone().into_iter().fold(0, |sum, (key, value)| sum + key * value));
    println!("{}", map.clone().into_iter().filter(|(key, _)| key % 2 == 0).count());
    println!("{:?}", map.clone().into_iter().find(|(_, value)| *value == 3));
    println!("{}", map.clone().into_iter().any(|entry| entry == (10, 2)));
    println!("{}", map.clone().into_values().skip(2).step_by(2).count());
    let mut seen = 0;
    map.clone().into_iter().for_each(|(key, value)| seen += key - value);
    println!("{seen}");
    let turned: HashMap<i32, i32> = map.into_iter().map(|(key, value)| (value, key)).collect();
    println!("{:?} {:?}", turned.get(&3), turned.get(&7));
    let names: Vec<String> = words().into_keys().collect();
    println!("{} {}", names.len(), names.contains(&"three".to_string()));
    let letters: Vec<String> = words().into_values().flatten().collect();
    println!("{} {}", letters.len(), letters.contains(&"c".to_string()));
}

pub fn owned_parts() {
    let kept = items();
    let mut found = Vec::new();
    for (key, mut item) in kept.clone() {
        item.parts.push(9);
        item.name.push(key);
        found.push(item);
    }
    for (_, mut item) in kept.clone().into_iter() {
        item.name.clear();
        found.push(item);
    }
    for mut item in kept.clone().into_values() {
        item.parts.clear();
        found.push(item);
    }
    println!("{}", found.iter().map(|item| item.parts.len()).sum::<usize>());
    println!("{}", found.iter().map(|item| item.name.len()).sum::<usize>());
    println!("{:?} {:?}", kept[&'a'], kept[&'b']);
    let mut longer: Vec<String> = Vec::new();
    for mut key in words().into_keys() {
        key.push('!');
        longer.push(key);
    }
    println!("{} {}", longer.len(), longer.contains(&"two!".to_string()));
    let mut counts = HashMap::new();
    for (word, letters) in words().into_iter() {
        counts.insert(letters.len(), word);
    }
    println!("{:?} {:?} {:?}", counts[&0], counts[&1], counts[&2]);
}

pub fn kinds() {
    let mut shapes = HashMap::new();
    shapes.insert(1, Shape::Dot);
    shapes.insert(2, Shape::Line(4));
    shapes.insert(3, Shape::Named { name: "x".to_string() });
    let mut sum = 0;
    for shape in shapes.clone().into_values() {
        sum += match shape {
            Shape::Dot => 1,
            Shape::Line(length) => length * 10,
            Shape::Named { name } => name.len() as i32 * 100,
        };
    }
    println!("{sum} {}", shapes.drain().filter(|(_, shape)| *shape != Shape::Dot).count());
    let mut options: HashMap<(i32, bool), Option<Box<i32>>> = HashMap::new();
    options.insert((1, true), Some(Box::new(5)));
    options.insert((2, false), None);
    let some = options.into_iter().filter_map(|((number, _), inside)| inside.map(|n| *n + number));
    println!("{:?}", some.collect::<Vec<_>>());
    let mut sets: HashMap<char, HashSet<i32>> = HashMap::new();
    sets.entry('a').or_default().insert(1);
    sets.entry('b').or_default().insert(2);
    let mut all = HashSet::new();
    for (_, set) in sets.drain() {
        all.extend(set);
    }
    println!("{} {}", all.len(), sets.is_empty());
    let boxed: Box<HashMap<i32, i32>> = Box::new(numbers());
    println!("{}", boxed.into_iter().map(|(key, _)| key).sum::<i32>());
}

pub fn emptied() {
    let mut map = numbers();
    map.drain();
    println!("{}", map.len());
    map = numbers();
    println!("{}", map.drain().next().is_some());
    println!("{}", map.len());
    map = numbers();
    println!("{}", map.drain().any(|(_, value)| value < 7));
    println!("{}", map.len());
    map = numbers();
    println!("{} {}", map.drain().take(2).count(), map.len());
    map = numbers();
    println!("{:?}", map.drain().find(|(key, _)| *key == 15));
    println!("{}", map.len());
    map = numbers();
    let _ = map.drain().map(|(key, _)| println!("never {key}"));
    println!("{}", map.len());
    map = numbers();
    let mut turns = 0;
    for (_, value) in map.drain() {
        turns += 1;
        if value < 7 {
            break;
        }
    }
    println!("{turns} {}", map.len());
    map.insert(1, 2);
    println!("{map:?}");
    {
        let mut drained = map.drain();
        println!("{:?} {:?}", drained.next(), drained.next());
    }
    println!("{}", map.is_empty());
}

fn first_above(map: &mut HashMap<i32, i32>, least: i32) -> Option<i32> {
    for (_, value) in map.drain() {
        if value > least {
            return Some(least);
        }
    }
    None
}

fn refilled(map: &mut HashMap<i32, i32>) -> i32 {
    let sum = map.drain().map(|(key, value)| key + value).sum();
    map.insert(sum, 1);
    sum
}

pub fn places() {
    let mut map = numbers();
    println!("{:?} {}", first_above(&mut map, 3), map.len());
    map = numbers();
    println!("{} {map:?}", refilled(&mut map));
    let mut shelf = Shelf {
        stock: HashMap::new(),
        deep: HashMap::new(),
    };
    shelf.stock.insert("x".to_string(), 4);
    shelf.deep.insert(1, numbers());
    shelf.deep.insert(2, numbers());
    println!("{:?} {}", shelf.stock.drain().collect::<Vec<_>>(), shelf.stock.len());
    let inside = shelf.deep.get_mut(&1).unwrap();
    println!("{}", inside.drain().count());
    inside.insert(7, 7);
    println!("{:?} {}", shelf.deep[&1], shelf.deep[&2].len());
    println!("{}", shelf.deep.entry(2).or_default().drain().count());
    println!("{}", shelf.deep[&2].len());
    println!("{}", shelf.deep.into_iter().map(|(key, _)| key).sum::<i32>());
    let mut list = vec![numbers(), numbers()];
    println!("{}", list[1].drain().map(|(_, value)| value).sum::<i32>());
    println!("{} {}", list[0].len(), list[1].len());
    for map in list.iter_mut() {
        println!("{}", map.drain().count());
    }
    println!("{} {}", list[0].len(), list[1].len());
    let mut boxed = Box::new(numbers());
    println!("{} {}", boxed.drain().count(), boxed.len());
    let copy = numbers();
    let mut emptied = copy.clone();
    println!("{} {} {}", emptied.drain().count(), emptied.len(), copy.len());
    let lent = &copy;
    println!("{}", lent.into_iter().map(|(key, value)| key + value).sum::<i32>());
    for (key, value) in lent.into_iter() {
        println!("{}", copy[key] == *value);
    }
}

pub fn assigned_while_walked() {
    let mut map = numbers();
    let mut turns = 0;
    for (key, value) in map {
        map = HashMap::new();
        map.insert(key, value);
        turns += 1;
    }
    println!("{turns}");
    let mut map = numbers();
    println!("{:?}", (map.len(), map.drain().count(), map.len()));
}

fn told(what: &str, map: HashMap<i32, i32>) -> HashMap<i32, i32> {
    println!("{what}");
    map
}

pub fn lazy() {
    let chain = told("made", numbers()).into_iter().map(|(key, _)| {
        println!("never");
        key
    });
    println!("before");
    let _ = chain;
    let mut runs = 0;
    let found = told("asked", numbers()).into_values().map(|value| {
        runs += 1;
        value
    });
    println!("{}", found.take(3).count());
    println!("{runs}");
    let merged = told("a", numbers()).into_keys().chain(told("b", numbers()).into_values());
    println!("{}", merged.sum::<i32>());
}
