use std::collections::HashMap;

fn increase(stock: &mut HashMap<u8, u8>) -> usize {
    stock.values_mut().map(|count| *count += 1).count()
}
