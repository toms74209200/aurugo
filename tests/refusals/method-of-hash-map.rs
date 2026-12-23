use std::collections::HashMap;

fn count(a: HashMap<u8, u8>, b: u8) -> HashMap<u8, u8> {
    let mut c = a;
    c.entry(b).or_insert(0);
    c
}
