struct Sides {
    left: Option<u8>,
    right: Option<u8>,
}

enum Nested {
    One(u8),
    Two(Sides),
}

fn size(nested: &Nested) -> u8 {
    match nested {
        Nested::One(n)
        | Nested::Two(
            Sides { left: Some(n), .. }
            | Sides { right: Some(n), .. },
        ) if *n > 5 => *n,
        _ => 0,
    }
}
