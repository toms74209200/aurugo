use std::collections::HashMap;

fn by_key(a: Vec<(u8, u8)>) -> usize {
    let b: HashMap<_, _> = a.into_iter().collect();
    b.len()
}
