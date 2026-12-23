mod sample;

use std::collections::HashMap;
use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Color, Kind, Place};

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(reason) => {
            let written = reason.downcast_ref::<&str>().map(|text| text.to_string());
            match written.or(reason.downcast_ref::<String>().cloned()) {
                Some(text) if !text.starts_with("index") => println!("{what} stops with {text}"),
                _ => println!("{what} stops"),
            }
        }
    }
}

fn sorted<K: Debug + Ord + Clone, V: Debug + Clone>(map: &HashMap<K, V>) -> Vec<(K, V)> {
    let mut entries: Vec<(K, V)> = map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

fn flat(options: Vec<Option<u8>>) -> Vec<u8> {
    options.into_iter().map(|a| a.unwrap_or(77)).collect()
}

fn main() {
    set_hook(Box::new(|_| {}));
    attempt("empty", || sorted(&sample::empty()));
    attempt("by_its_path", || sorted(&sample::by_its_path()));
    for a in [0, 1, 2, 3, 6, 255] {
        attempt("inserted", || sorted(&sample::inserted(a)));
        attempt("replaced", || sample::replaced(a).unwrap_or(77));
        attempt("values_of_changes", || flat(sample::values_of_changes(a)));
        attempt("sizes", || sample::sizes(a));
        attempt("sizes_between_changes", || sample::sizes_between_changes(a));
        attempt("nested", || {
            let maps = sample::nested(a);
            (sorted(&maps[&1]), sorted(&maps[&2]), maps.len())
        });
        for b in 0..3 {
            attempt("in_a_vec", || {
                let maps = sample::in_a_vec(b, a);
                (sorted(&maps[0]), sorted(&maps[1]))
            });
        }
        for b in [0, 1, 6] {
            attempt("first_of_many", || {
                let map = HashMap::from([(0, vec![]), (1, vec![b, 2])]);
                sample::first_of_many(&map, a)
            });
        }
    }
    for map in [
        HashMap::new(),
        HashMap::from([(1, 2)]),
        HashMap::from([(0, 0), (3, 9), (100, 200), (7, 1)]),
    ] {
        attempt("sums", || sample::sums(&map));
        attempt("halved", || sorted(&sample::halved(map.clone())));
        for limit in [0, 9, 200] {
            attempt("above", || sample::above(&map, limit));
        }
    }
    let map = HashMap::from([("a".to_string(), 1), ("é".to_string(), 2)]);
    for a in ["", "a", "b", "é"] {
        attempt("removed", || sorted(&sample::removed(a)));
        attempt("found", || sample::found(&map, a));
        attempt("found_by_string", || sample::found_by_string(&map, &a.to_string()));
        attempt("entry", || sample::entry(&map, a));
    }
    let numbers = HashMap::from([(-1, 5), (0, 7), (1, i32::MAX), (2, 1)]);
    for a in [0, 1, 2, 3, i32::MIN] {
        attempt("by_number", || sample::by_number(&numbers, a));
    }
    for words in [vec![], vec!["a"], vec!["b", "a", "b", "", "b"]] {
        attempt("count", || sorted(&sample::count(&words)));
        attempt("count_of_borrowed", || sorted(&sample::count_of_borrowed(&words)));
        attempt("indexed", || {
            let words: Vec<String> = words.iter().map(|word| word.to_string()).collect();
            let index = sample::indexed(&vec![words.clone(), vec!["a".to_string()], words]);
            (index.name, sorted(&index.lines))
        });
    }
    for kind in [
        Kind::Plain,
        Kind::Named("a".to_string()),
        Kind::Named(String::new()),
        Kind::At { x: 1, y: -1 },
        Kind::At { x: 1, y: 1 },
    ] {
        attempt("of_kinds", || sample::of_kinds(kind.clone()));
    }
    for color in [Color::Red, Color::Green] {
        attempt("of_colors", || sample::of_colors(color).unwrap_or(77));
        attempt("to_kinds", || {
            let kinds = sample::to_kinds(color);
            (kinds.len(), kinds[&color] == Kind::Plain, kinds[&Color::Green] == Kind::Plain)
        });
    }
    let place = |name: &str, floor, inside| Place { name: name.to_string(), floor, inside };
    let inner: &'static Place = Box::leak(Box::new(place("a", None, None)));
    let other: &'static Place = Box::leak(Box::new(place("a", None, None)));
    let places = [
        place("a", None, None),
        place("a", Some(0), None),
        place("a", None, Some(inner)),
        place("a", None, Some(other)),
    ];
    for a in &places {
        for b in &places {
            attempt("of_places", || sample::of_places(a.clone(), b));
        }
    }
    for a in [None, Some(Ok(1)), Some(Ok(0)), Some(Err(true)), Some(Err(false))] {
        attempt("of_options", || sample::of_options(a));
    }
}
