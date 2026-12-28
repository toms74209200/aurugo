use std::collections::HashMap;

fn known(a: Vec<Option<(u8, u8)>>) -> bool {
    let b = a.into_iter().collect::<Option<HashMap<_, _>>>();
    b.is_some()
}
