fn of_one_alternative(a: f64, n: u8) -> u8 {
    match (a, n) {
        (0.0 | -0.0, 1) => 1,
        _ => 2,
    }
}

fn size(a: f64, n: u8) -> u8 {
    match (a, n) {
        (0.0, 1) => 1,
        (1.5, _) => 2,
        (-0.0, _) => 3,
        _ => 4,
    }
}
