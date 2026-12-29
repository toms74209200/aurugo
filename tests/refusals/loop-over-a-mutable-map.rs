use std::collections::HashMap;

fn increase(stock: &mut HashMap<u8, u8>) {
    for (_, count) in stock {
        *count += 1;
    }
}
