use std::collections::HashMap;

fn total(a: &HashMap<u8, u8>) -> u8 {
    a.iter().map(|(_, b)| *b).sum()
}
