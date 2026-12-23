use std::ops::Add;

pub fn next(a: u8) -> Option<u8> {
    if a < 3 { Some(a + 1) } else { None }
}

pub fn twice<T: Copy + Add<Output = T>>(a: T) -> T {
    a + a
}

pub struct Tree {
    pub value: u8,
    pub left: Option<&'static Tree>,
}
