use std::collections::HashMap;

fn raise(a: &mut HashMap<u8, u8>, b: u8) {
    if let Some(c) = a.get_mut(&b) {
        *c += 1;
    }
}
