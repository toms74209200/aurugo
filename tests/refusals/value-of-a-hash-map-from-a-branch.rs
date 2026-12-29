use std::collections::HashMap;

fn count(a: &mut HashMap<u8, u8>, b: bool) {
    let c = if b { a.entry(1).or_insert(0) } else { a.entry(2).or_insert(0) };
    *c += 1;
}
