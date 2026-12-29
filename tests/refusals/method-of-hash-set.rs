use std::collections::HashSet;

pub fn even(mut a: HashSet<u8>) -> HashSet<u8> {
    a.retain(|b| b % 2 == 0);
    a
}
