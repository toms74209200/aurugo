use std::collections::HashMap;

fn count(a: &mut HashMap<u8, u8>, b: u8) {
    let c = a.entry(b).or_insert(0);
    *c += 1;
}
