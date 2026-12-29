use std::collections::HashSet;

pub fn distinct(a: Vec<Vec<u8>>) -> usize {
    let b = a.into_iter();
    b.collect::<HashSet<_>>().len()
}
