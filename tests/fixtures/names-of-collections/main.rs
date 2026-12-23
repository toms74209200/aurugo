mod sample;

use std::collections::HashMap;

fn main() {
    let lists: [&'static [u8]; 3] = [&[], &[1, 2], &[1, 3]];
    let values = lists.map(|equal| sample::Vec { clone: equal.len() as u8, equal });
    for a in &values {
        println!("len {}", sample::len(a));
        for b in &values {
            println!("is_same {}", sample::is_same(a, b));
        }
    }
    for a in [0, 7] {
        match sample::new(a) {
            sample::HashMap::New => println!("new"),
            sample::HashMap::Entry(b) => println!("entry {b}"),
        }
    }
    for delete in [0, 1] {
        println!("append {}", sample::append(&[3, 4], delete, 5));
    }
    for map in [HashMap::new(), HashMap::from([(1, 2)]), HashMap::from([(1, 1), (2, 2)])] {
        println!("delete {}", sample::delete(&map, 1));
    }
}
