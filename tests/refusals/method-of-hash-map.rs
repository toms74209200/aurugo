use std::collections::HashMap;

fn has(a: &mut HashMap<u8, u8>, b: u8) -> bool {
    a.get_mut(&b).is_some()
}
