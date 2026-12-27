fn is_first() -> bool {
    println!("asked");
    true
}

fn half(a: f32) -> f32 {
    a / 2.0
}

fn of_double(a: f64) -> i8 {
    match a {
        1e-46 | -1e-47 if is_first() => 1,
        _ => 2,
    }
}

fn of_later_type() -> i8 {
    let a = 1.0;
    let found = match a {
        1e-46
        | -1e-47 if is_first() => 1,
        _ => 2,
    };
    println!("{}", half(a));
    found
}
