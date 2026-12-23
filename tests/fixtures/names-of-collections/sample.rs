#[derive(Clone, PartialEq)]
pub struct Vec {
    pub clone: u8,
    pub equal: &'static [u8],
}

pub enum HashMap {
    New,
    Entry(u8),
}

pub fn len(a: &Vec) -> usize {
    a.equal.len()
}

pub fn is_same(a: &Vec, b: &Vec) -> bool {
    a == b && *b == a.clone()
}

pub fn new(a: u8) -> HashMap {
    if a == 0 { HashMap::New } else { HashMap::Entry(a) }
}

pub fn append(append: &[u8], delete: usize, maps: u8) -> u8 {
    let slices = append.len();
    let element_at = append[delete] + new_value(maps);
    let len = append.get(slices - 1);
    let same = match len {
        Some(range) => *range,
        None => maps,
    };
    let itself = append == append;
    if itself { element_at + same } else { 0 }
}

pub fn delete(r#int: &std::collections::HashMap<u8, u8>, map: u8) -> usize {
    let mut delete = int.clone();
    let maps = delete.remove(&map);
    delete.insert(map, 1);
    let clone_maps = delete.contains_key(&map);
    delete.remove(&map);
    let equal = delete == *int;
    if equal && clone_maps { delete.len() + 100 } else { delete.len() }
}

fn new_value(a: u8) -> u8 {
    a + 1
}
