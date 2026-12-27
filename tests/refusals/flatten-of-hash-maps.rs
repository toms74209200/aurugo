use std::collections::HashMap;

fn all(a: Vec<HashMap<u8, u8>>) -> Vec<(u8, u8)> {
    a.into_iter()
        .flatten()
        .collect()
}
