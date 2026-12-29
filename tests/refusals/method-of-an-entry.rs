use std::collections::HashMap;

fn count(a: &mut HashMap<u8, u8>, b: u8) {
    a.entry(b).key();
}
