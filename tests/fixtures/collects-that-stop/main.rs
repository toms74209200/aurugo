mod sample;

use sample::{Item, bytes, chained, check_all, endless, grid, items, largest, left, nested};
use sample::{options, owned, totals};

fn texts(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}

fn item(name: &str, count: u8) -> Item {
    let name = name.to_string();
    Item { name, count }
}

fn main() {
    for lines in [
        texts(&["a=1", "b", "c=3"]),
        texts(&["a=1", "b=x", ""]),
        texts(&["", "a=1"]),
        texts(&[]),
    ] {
        match items(&lines) {
            Ok(items) => println!(
                "{} items, last {}",
                items.len(),
                items.last().map_or(0, |item| item.count)
            ),
            Err(error) => println!("{}", error.text()),
        }
    }
    for text in ["3, 9,4", "1,,2", "7"] {
        match largest(text) {
            Ok(number) => println!("{number}"),
            Err(error) => println!("{}", error.text()),
        }
    }
    for text in ["1 2 255", "1 256 x", "1 x 256", ""] {
        bytes(text);
    }
    for text in ["1 2\n3 4", "1 2\n3 -4\n5", ""] {
        match grid(text) {
            Ok(grid) => println!("{} rows, {} cells", grid.len(), grid.concat().len()),
            Err(error) => println!("{error}"),
        }
    }
    for limit in [9, 3, 0] {
        println!("{}", options(&[1, 2, 3, 4], limit).is_some());
    }
    println!("{}", options(&[], 0).is_some());
    let held = vec![Ok("a".to_string()), Err(1), Err(2)];
    println!("{}", owned(held).unwrap_err());
    println!("{}", owned(vec![Ok("a".to_string())]).unwrap().len());
    println!("{}", owned(vec![]).unwrap().len());
    left(vec![Some(1), Some(2), None, None, Some(3), None, Some(4)]);
    endless(3);
    endless(9);
    for items in [
        vec![item("a", 1), item("b", 0)],
        vec![item("a", 1), item("", 2), item("c", 3)],
        vec![],
    ] {
        match check_all(&items) {
            Ok(count) => println!("{count}"),
            Err(error) => println!("{}", error.text()),
        }
    }
    let err = |text: &str| Err(text.to_string());
    nested(vec![Ok(Some(1)), Ok(Some(2))]);
    nested(vec![Ok(Some(1)), Ok(None), err("late")]);
    nested(vec![Ok(Some(1)), err("early"), Ok(None)]);
    nested(vec![]);
    for (values, texts) in [
        (vec![Some(2), Some(3)], vec!["1.5", "2"]),
        (vec![Some(2), None, Some(3)], vec!["1.5", "x", "2"]),
        (vec![], vec![]),
    ] {
        match totals(&values, &texts) {
            Ok(product) => println!("{product}"),
            Err(error) => println!("{error}"),
        }
    }
    chained(&[1, 2, 3, 4, 5, 6]);
    chained(&[6, 12]);
}
