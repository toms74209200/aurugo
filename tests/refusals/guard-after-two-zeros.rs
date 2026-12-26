fn is_first() -> bool {
    println!("asked");
    true
}

fn size(a: f64) -> i8 {
    match a {
        0.0 | 1.5 if is_first() => 0,
        0.0
        | -0.0 if is_first() => 1,
        _ => 2,
    }
}
