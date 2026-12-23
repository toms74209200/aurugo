use std::collections::HashMap;

fn f(
    a: &HashMap<Option<&'static [u8]>, u8>,
) -> usize {
    a.len()
}
