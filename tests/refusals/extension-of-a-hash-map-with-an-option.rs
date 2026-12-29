use std::collections::HashMap;

pub fn with_one(mut a: HashMap<u8, u8>, b: Option<(u8, u8)>) -> usize {
    a.extend(
        b,
    );
    a.len()
}
