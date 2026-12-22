mod sample;

use sample::{Entry, Node, Person};

fn main() {
    println!("some {:?}", sample::present(0));
    println!("none {:?}", sample::absent());
    for a in [0, 1, 2, 7] {
        println!("half {:?}", sample::half(a));
        println!("with_paths {:?}", sample::with_paths(a));
        println!("wrap {:?}", sample::wrap(sample::half(a)));
        println!("literals {:?}", sample::literals(a));
        println!("later {:?}", sample::later(a));
        println!("later_error {:?}", sample::later_error(a));
        println!("unknown {:?}", sample::unknown(a));
    }
    for a in [None, Some(0), Some(9)] {
        println!("or {:?}", sample::or(a, 5));
    }
    for a in [None, Some(None), Some(Some(None)), Some(Some(Some(3)))] {
        println!("depth {:?}", sample::depth(a));
    }
    for a in [None, Some(""), Some("one"), Some("three")] {
        println!("text {:?}", sample::text(a));
    }
    for a in [None, Some(""), Some("a")] {
        println!("is_empty {:?}", sample::is_empty(&a.map(str::to_string)));
    }
    for a in [Ok(None), Ok(Some(0)), Ok(Some(2)), Ok(Some(3)), Err(""), Err("a")] {
        println!("kind {:?}", sample::kind(&a.map_err(str::to_string)));
    }
    println!("either {:?} {:?}", sample::either(Ok(0)), sample::either(Err(1)));

    let options = [None, Some(None), Some(Some(0)), Some(Some(1))];
    for a in options {
        println!("is_some_of_none {:?}", sample::is_some_of_none(&a));
        for b in options {
            println!("equal {:?}", sample::equal(a, b));
        }
    }

    let first: &'static Node = &Node { value: 1, next: None };
    let second: &'static Node = Box::leak(Box::new(sample::chain(first)));
    let nodes = [*first, *second, sample::chain(second), sample::chain(&Node { value: 1, next: None })];
    for a in nodes {
        println!("last {:?}", sample::last(&a));
        for b in nodes {
            println!("same_node {:?}", sample::same_node(&a, &b));
        }
    }

    let people: Vec<Person> = (0..4).map(|a| sample::new_person("".to_string(), a)).collect();
    for a in &people {
        let Person { name, middle, age } = a;
        println!("new_person {name:?} {middle:?} {age:?}");
        for b in &people {
            println!("same_person {:?}", sample::same_person(a, b));
        }
    }
    let entries: Vec<Entry> = (0..6).map(sample::new_entry).collect();
    for a in &entries {
        println!("weight {:?}", sample::weight(a));
        for b in &entries {
            println!("same_entry {:?}", sample::same_entry(a, b));
        }
    }
    println!("borrowed {:?}", sample::borrowed(Box::leak(Box::new("a".to_string()))));
    for a in [
        Ok(Ok(1)),
        Ok(Err(None)),
        Ok(Err(Some(false))),
        Ok(Err(Some(true))),
        Err(Ok(false)),
        Err(Ok(true)),
        Err(Err(2)),
    ] {
        println!("deepest {:?}", sample::deepest(a));
    }
    let shapes: Vec<_> = (0..4).map(sample::new_shape).collect();
    for a in 0..4 {
        println!("number_of_color {:?}", sample::number_of_color(sample::new_color(a)));
        let shape = &shapes[usize::from(a)];
        println!("size {:?}", sample::size(shape));
        println!("is_square {:?} {:?}", sample::is_square(shape, 1), sample::is_square(shape, 2));
        println!("small {:?}", sample::small(isize::from(a) - 1));
    }
}
