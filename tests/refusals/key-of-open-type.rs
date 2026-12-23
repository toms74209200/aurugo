use std::collections::HashMap;

fn f(a: Vec<u8>) -> usize {
    let mut b = HashMap::new();
    b.insert(a, true);
    b.len()
}
