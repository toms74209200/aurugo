#[derive(PartialEq)]
struct Counter {
    turns: u8,
}

impl PartialOrd for Counter {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        None
    }
}
