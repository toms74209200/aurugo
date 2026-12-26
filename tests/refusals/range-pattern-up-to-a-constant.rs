const LARGEST: f64 = 0.5 + 1.0;

fn is_small(a: f64) -> bool {
    match a {
        0.0..=LARGEST => true,
        _ => false,
    }
}
