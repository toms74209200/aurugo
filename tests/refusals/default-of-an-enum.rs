#[derive(Default)]
pub enum Way {
    #[default]
    Up,
    Down,
}
pub fn started() -> Way {
    Way::default()
}
