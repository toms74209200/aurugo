use std::collections::HashMap;

fn count(names: HashMap<Box<String>, u8>) -> usize {
    names.len()
}
