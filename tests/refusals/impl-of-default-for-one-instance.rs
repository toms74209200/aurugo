pub struct Shelf<T> {
    items: Vec<T>,
}
impl Default for Shelf<u8> {
    fn default() -> Self {
        Shelf { items: vec![1] }
    }
}
pub fn first() -> u8 {
    let shelf: Shelf<u8> = Shelf::default();
    shelf.items[0]
}
