#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Low,
    High,
}

fn lowest(cards: &[(Rank, u8)]) -> Option<&(Rank, u8)> {
    cards.iter().min_by_key(|card| card.0)
}
