use std::collections::HashMap;

fn increase(stock: &mut HashMap<u8, u8>) {
    for entry in stock {
        *entry.1 += 1;
    }
}
