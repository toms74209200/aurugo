#[derive(Default)]
pub struct Holder<T> {
    item: T,
}
pub fn holder<T: Default>() -> Holder<T> {
    Holder::default()
}
