use std::collections::HashMap;

pub struct Shape;

pub fn count(shapes: HashMap<u8, Shape>) -> u8 {
    let mut count = 0;
    for (_, Shape) in shapes {
        count += 1;
    }
    count
}
