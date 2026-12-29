use std::collections::HashMap;

fn count<'a>(mut a: &'a mut HashMap<u8, u8>, b: &'a mut HashMap<u8, u8>) -> usize {
    let c = a.entry(1).or_insert(0);
    a = b;
    *c += 1;
    a.len()
}
