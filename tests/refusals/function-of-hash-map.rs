use std::collections::HashMap;

fn reserved(a: usize) -> HashMap<u8, u8> {
    HashMap::with_capacity(a)
}
