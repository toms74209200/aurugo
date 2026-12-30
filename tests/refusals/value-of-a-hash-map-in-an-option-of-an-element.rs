use std::collections::HashMap;

fn increase(a: &mut Vec<u8>, b: &mut HashMap<u8, u8>) {
    let mut found = a.iter_mut().next();
    if let Some(c) = b.get_mut(&1) {
        found = Some(c);
    }
    if let Some(c) = found {
        *c += 1;
    }
}
