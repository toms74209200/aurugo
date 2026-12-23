struct Pair {
    first: u8,
    second: u8,
}

fn larger(pair: Pair) -> u8 {
    match pair {
        Pair { first: 0, second: n }
        | Pair { first: n, .. } => n,
    }
}
