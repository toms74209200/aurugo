use std::collections::HashSet;

pub fn taken(mut a: HashSet<u8>) -> Option<u8> {
    a.take(&2)
}
